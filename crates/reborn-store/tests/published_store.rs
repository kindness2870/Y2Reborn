//! The whole way with the published store: the files of `site/skins/store` over HTTP and `curl`, the
//! signature with Reborn's own key, every package unpacked and installed.
use reborn_store::{catalog, fetch, install, Catalog};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    thread,
};

fn store() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/skins/store")
}

fn answer(mut stream: TcpStream) {
    let mut line = String::new();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    reader.read_line(&mut line).unwrap();
    let mut header = String::new();
    while reader.read_line(&mut header).unwrap() > 2 {
        header.clear();
    }
    let path = line.split(' ').nth(1).unwrap().trim_start_matches('/');
    let (status, body) = match path {
        "moved" => {
            let head = "HTTP/1.1 302 Found\r\nLocation: file:///etc/passwd\r\n";
            let _ = write!(
                stream,
                "{head}Content-Length: 0\r\nConnection: close\r\n\r\n"
            );
            return;
        }
        // No announced size, more than was asked for.
        "endless" => {
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
            while stream.write_all(&[7; 4096]).is_ok() {}
            return;
        }
        path => fs::read(store().join(path)).map_or(("404 Not Found", vec![]), |b| ("200 OK", b)),
    };
    let size = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n"
    );
    let _ = stream.write_all(&body);
}

#[test]
fn every_published_skin_downloads_and_installs() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    // This test is alone in its process: nothing else reads the environment meanwhile.
    std::env::set_var(
        "REBORN_SKIN_STORE",
        format!("http://{}/", listener.local_addr().unwrap()),
    );
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(move || answer(stream));
        }
    });
    let progress = fetch::Progress::default();
    let list = Catalog::read(
        &fetch::catalog(&fetch::SKINS, &progress).unwrap(),
        catalog::KEYS,
    )
    .unwrap();
    assert!(!list.skins.is_empty());
    let skins = std::env::temp_dir().join(format!("reborn-published-{}", std::process::id()));
    let _ = fs::remove_dir_all(&skins);
    for entry in &list.skins {
        let gzip = fetch::file(
            &fetch::SKINS,
            &entry.package,
            &entry.sha256,
            entry.size,
            &progress,
        )
        .unwrap();
        assert_eq!(progress.bytes.load(Ordering::Relaxed), entry.size);
        install::install(&skins, entry, &gzip, &|dir| {
            let there = dir.join("skin.json").is_file();
            there.then_some(()).ok_or_else(|| "no skin.json".into())
        })
        .unwrap();
        let dir = skins.join(&entry.id);
        assert_eq!(install::receipt(&dir).unwrap().revision, entry.revision);
        assert!(!install::edited(&dir));
        for picture in &entry.pictures {
            let limit = catalog::PICTURE_MAX;
            assert!(fetch::file(
                &fetch::SKINS,
                &picture.path,
                &picture.sha256,
                limit,
                &progress
            )
            .is_ok());
        }
    }
    assert_eq!(fs::read_dir(&skins).unwrap().count(), list.skins.len());
    fs::remove_dir_all(&skins).unwrap();

    let file =
        |path: &str, limit| fetch::file(&fetch::SKINS, path, &"0".repeat(64), limit, &progress);
    assert_eq!(file("nothing", 100), Err(fetch::Error::Missing));
    assert_eq!(
        file(&list.skins[0].package, 1 << 20),
        Err(fetch::Error::Damaged)
    );
    assert_eq!(
        file(&list.skins[0].package, 100),
        Err(fetch::Error::Damaged)
    );
    assert_eq!(file("endless", 100_000), Err(fetch::Error::Damaged));
    assert!(file("moved", 100_000).is_err(), "never to another protocol");
    progress.cancel.store(true, Ordering::Relaxed);
    assert_eq!(file("endless", 100_000), Err(fetch::Error::Cancelled));
}
