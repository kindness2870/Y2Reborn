//! Audiobooks: which files are books, how they form books and in what order
//! their parts play.
//!
//! A file is a book when a folder named Audiobooks or Hörbücher (any case,
//! anywhere in its path) holds it, when it is an `.m4b`, or when its genre
//! says Audiobook or Hörbuch. Nothing here is stored: it follows from the
//! path and the tags, so a rule change needs no rescan.
//!
//! A book is the file's folder. Folders such as `CD 2` or `Part 1` fold into
//! the book above them, never past the first folder below the Audiobooks
//! folder (`Audiobooks/Part 1/` stays a book). `.m4b` files are whole books:
//! in one folder they are separate books unless they share an album tag
//! (`Book Part 1.m4b`, `Book Part 2.m4b`). A file lying directly in the
//! Audiobooks folder is a book of its own.
//!
//! Books form a series (Y2Linux #144) when two or more share a SERIES (or
//! MVNM, or grouping) tag, or else the folder that holds them below the
//! Audiobooks folder (`Audiobooks/<Series>/<Book>/`, `Audiobooks/<Series>/*.m4b`).
//! A series plays in the tagged order (SERIES-PART, MVIN), then by title.
//!
//! Podcast episodes are books of one file each (same resume, speed and chapters) that a folder named
//! Podcasts holds or whose genre says Podcast. Their series is the show: the first folder below
//! Podcasts. They stand in a place of their own, not among the audiobooks.
use crate::{sort::fold, Track};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::HashMap, path::Path};

/// Folder names (folded) that hold audiobooks.
const FOLDERS: [&str; 11] = [
    "audiobooks",
    "audiobook",
    "audio books",
    "horbucher",
    "horbuch",
    "hoerbuecher",
    "hoerbuch",
    "horspiele",
    "horspiel",
    "hoerspiele",
    "hoerspiel",
];
/// Genres (folded) that mark a file as a book.
const GENRES: [&str; 10] = [
    "audiobook",
    "audiobooks",
    "audio book",
    "horbuch",
    "horbucher",
    "hoerbuch",
    "horspiel",
    "horspiele",
    "hoerspiel",
    "audio drama",
];

/// Folder names (folded) that hold podcasts, and genres that mark an episode.
const PODCAST_FOLDERS: [&str; 2] = ["podcasts", "podcast"];
const PODCAST_GENRES: [&str; 2] = ["podcast", "podcasts"];

pub(crate) fn is_m4b(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("m4b"))
}

/// Where the Audiobooks folder is among `path`'s folders (component index).
fn marker(path: &Path) -> Option<usize> {
    named_folder(path, &FOLDERS)
}

/// Where the first folder with one of `names` (folded) is among `path`'s folders.
pub fn named_folder(path: &Path, names: &[&str]) -> Option<usize> {
    path.parent()?
        .components()
        .position(|c| names.contains(&fold(&c.as_os_str().to_string_lossy()).as_str()))
}

/// Where the folder is that a spoken file's own place starts at (Podcasts, or Audiobooks).
pub fn shelf_folder(path: &Path, podcast: bool) -> Option<usize> {
    if podcast {
        named_folder(path, &PODCAST_FOLDERS)
    } else {
        marker(path)
    }
}

/// `Disc 2`, `CD1`, `Part 3`, `Vol. 1`, `Side A` and the like.
pub(crate) fn subdivision(name: &str) -> bool {
    let folded = fold(name);
    let mut words = folded.split(' ');
    let (Some(word), rest) = (words.next(), words.collect::<Vec<_>>()) else {
        return false;
    };
    const NAMES: [&str; 11] = [
        "disc", "disk", "cd", "part", "pt", "vol", "volume", "tape", "side", "teil", "tl",
    ];
    // "cd1" or "cd 1": a name, then a number (or a side letter).
    let (name, number) = match word.find(|c: char| c.is_ascii_digit()) {
        Some(at) if rest.is_empty() => (&word[..at], word[at..].to_string()),
        _ if rest.len() == 1 => (word, rest[0].to_string()),
        _ => return false,
    };
    NAMES.contains(&name)
        && (number.chars().all(|c| c.is_ascii_digit()) && !number.is_empty()
            || (name == "side" && number.len() == 1))
}

/// Whether a name can fold to one of the names above at all: they all begin with one of three
/// letters. Asked of every folder of every song when the library loads, so nothing is copied.
fn worth_folding(name: &str) -> bool {
    match name.chars().find(|c| c.is_alphanumeric()) {
        Some(first) if first.is_ascii() => {
            matches!(first.to_ascii_lowercase(), 'a' | 'h' | 'p')
        }
        first => first.is_some(),
    }
}

/// Whether `track` is a podcast episode. An Audiobooks folder wins: people who kept their podcasts
/// there find them where they were.
pub fn is_podcast(track: &Track) -> bool {
    kind(track).1
}

/// Whether `track` is a part of a book and whether it is an episode, in one walk over its path.
fn kind(track: &Track) -> (bool, bool) {
    if track.is_radio() {
        return (false, false);
    }
    let (mut book, mut podcast) = (false, false);
    for folder in track.path.parent().into_iter().flat_map(Path::components) {
        let name = folder.as_os_str().to_string_lossy();
        if worth_folding(&name) {
            let name = fold(&name);
            book |= FOLDERS.contains(&name.as_str());
            podcast |= PODCAST_FOLDERS.contains(&name.as_str());
        }
    }
    if !book && !podcast && worth_folding(&track.genre) {
        let genre = fold(&track.genre);
        podcast = PODCAST_GENRES.contains(&genre.as_str());
        book = !podcast && GENRES.contains(&genre.as_str());
        podcast &= !track.is_video();
        return (book || is_m4b(&track.path), podcast);
    }
    podcast &= !book && !track.is_video();
    (book || is_m4b(&track.path), podcast)
}

/// Sets what `track` is (once, when the library loads).
pub fn mark(track: &mut Track) {
    let (book, podcast) = kind(track);
    track.podcast = podcast;
    track.book = podcast || book;
}

/// Whether `track` is a part of an audiobook.
pub fn is_book(track: &Track) -> bool {
    kind(track).0
}

/// The folder that may hold a book's series: the book's own folder when
/// other books share it (`.m4b` files side by side), else the folder above
/// it (`Series/Book/Book.m4b` too); only one below the Audiobooks folder.
fn series_folder(track: &Track, dir: &Path, shared_dir: bool) -> Option<std::path::PathBuf> {
    let mark = marker(&track.path)?;
    let folder = if shared_dir { dir } else { dir.parent()? };
    (folder.components().count() > mark + 1).then(|| folder.to_path_buf())
}

/// The book a file belongs to: its stable key, the folder it is named after
/// and whether the file alone is the book (then its title names it).
fn identity(track: &Track) -> (String, std::path::PathBuf, bool) {
    let parent = track.path.parent().unwrap_or(Path::new("")).to_path_buf();
    if track.podcast {
        let key = format!("{}|{}", track.source_id, track.path.display());
        return (key, parent, true);
    }
    let mark = marker(&track.path);
    let depth = parent.components().count();
    // Directly in the Audiobooks folder: a book of its own.
    if mark.is_some_and(|m| m + 1 == depth) && !is_m4b(&track.path) {
        return (
            format!("{}|{}", track.source_id, track.path.display()),
            parent,
            true,
        );
    }
    // Fold disc folders into the book, never above the first folder below
    // the Audiobooks folder.
    let floor = mark.map_or(1, |m| m + 2);
    let mut dir = parent;
    while dir.components().count() > floor
        && dir
            .file_name()
            .is_some_and(|n| subdivision(&n.to_string_lossy()))
    {
        dir.pop();
    }
    let mut key = format!("{}|{}", track.source_id, dir.display());
    let mut alone = false;
    if is_m4b(&track.path) {
        let album = fold(&track.album);
        if album.is_empty() {
            key.push('|');
            key.push_str(&track.filename);
            alone = true;
        } else {
            key.push_str("|album:");
            key.push_str(&album);
        }
    }
    (key, dir, alone)
}

/// One audiobook: its parts in play order, as indexes into the library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Book {
    /// Stable identity (source, folder, and for `.m4b` the album or file).
    pub key: String,
    pub title: String,
    /// The album artist or artist all parts share, else an author folder.
    pub author: String,
    pub parts: Vec<usize>,
    /// Sum of the parts; 0 when any part's length is unknown.
    pub duration_ms: u64,
    /// A part with a cover, for the book's picture.
    pub art: Option<usize>,
    /// The series it belongs to, when another book shares it; an episode's show.
    pub series: Option<Series>,
    /// A podcast episode.
    pub podcast: bool,
    /// The folder it stands in, for browsing by folder: the one that holds its file or its folder.
    pub place: std::path::PathBuf,
    /// When its newest part came to the player, for Recently Added; an episode's file date, which
    /// orders its show.
    pub added: (i64, i64),
}

/// A book's series (Y2Linux #144).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Series {
    /// Stable identity: the folded tag, or the source and the folder.
    pub key: String,
    pub name: String,
    /// The tagged place in thousandths (`2.5` is 2500); `None` untagged.
    pub part: Option<u64>,
}

/// A podcast episode's show: the first folder below Podcasts, else what its tags say.
fn show(track: &Track) -> Series {
    let folders: Vec<_> = track
        .path
        .parent()
        .map(|p| p.components().collect())
        .unwrap_or_default();
    let folder = named_folder(&track.path, &PODCAST_FOLDERS)
        .and_then(|at| folders.get(at + 1))
        .map(|c| c.as_os_str().to_string_lossy().into_owned());
    let tagged = [&track.album, &track.album_artist, &track.artist]
        .into_iter()
        .find(|t| !t.is_empty())
        .cloned();
    let name = folder.or(tagged).unwrap_or_else(|| "Other Episodes".into());
    Series {
        key: format!("show:{}", fold(&name)),
        name,
        part: None,
    }
}

/// A show's episodes: the newest file first; files copied together (one time for all) by name,
/// the highest number first.
pub fn episodes<'a>(books: &'a [Book], tracks: &[Track], key: &str) -> Vec<&'a Book> {
    let mut list: Vec<&Book> = books
        .iter()
        .filter(|b| b.podcast && b.series.as_ref().is_some_and(|s| s.key == key))
        .collect();
    newest_first(&mut list, tracks);
    list
}

/// Newest file first, then by file name from the highest number down.
pub fn newest_first(list: &mut [&Book], tracks: &[Track]) {
    let name = |b: &Book| b.parts.first().map_or("", |&i| tracks[i].filename.as_str());
    list.sort_by(|a, b| {
        b.added
            .cmp(&a.added)
            .then_with(|| natural(name(b), name(a)))
    });
}

/// The first number in a series-part tag ("3", "2.5", "3/10", "Book 4") in
/// thousandths.
fn part_of(tag: &str) -> Option<u64> {
    let start = tag.find(|c: char| c.is_ascii_digit())?;
    let rest = &tag[start..];
    let end = rest
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || (c == '.' || c == ',') && i > 0))
        .map_or(rest.len(), |(i, _)| i);
    let number: f64 = rest[..end]
        .trim_end_matches(['.', ','])
        .replace(',', ".")
        .parse()
        .ok()?;
    (number < 1e12).then(|| (number * 1000.).round() as u64)
}

/// A book's series candidate before the "two books" rule: the tag all parts
/// share, else the folder above the book.
fn candidate(tracks: &[Track], parts: &[usize], folder: Option<&Path>) -> Option<Series> {
    let all = || parts.iter().map(|&i| &tracks[i]);
    let part = shared(all().map(|t| t.series_part.as_str())).and_then(part_of);
    if let Some(name) = shared(all().map(|t| t.series.as_str())) {
        let (key, place) = series_key(name);
        return Some(Series {
            key: format!("tag:{key}"),
            name: name.to_owned(),
            part: part.or(place),
        });
    }
    let folder = folder?;
    Some(Series {
        key: format!("dir:{}|{}", tracks[parts[0]].source_id, folder.display()),
        name: folder.file_name()?.to_string_lossy().into_owned(),
        part,
    })
}

/// What the spellings of one series share, and the book's place if the name carries it: "The Hunger
/// Games", "Hunger Games Series" and "The Hunger Games, Book 5" are one (Y2Reborn #369).
fn series_key(name: &str) -> (String, Option<u64>) {
    let folded = fold(name);
    let mut words: Vec<&str> = folded.split(' ').collect();
    let mut place = None;
    if let [.., mark, number] = words[..] {
        let numbered = number.bytes().all(|b| b.is_ascii_digit());
        let marked = matches!(mark, "book" | "volume" | "vol" | "part" | "band" | "teil");
        let hash = name.trim_end().ends_with(&format!("#{number}"));
        if numbered && (marked || hash) && words.len() > 1 + usize::from(marked) {
            place = part_of(number);
            words.truncate(words.len() - 1 - usize::from(marked));
        }
    }
    if words.len() > 1 && matches!(words[0], "the" | "a" | "an") {
        words.remove(0);
    }
    let last = words.last().copied().unwrap_or_default();
    if words.len() > 1 && matches!(last, "series" | "saga" | "trilogy" | "novel" | "novels") {
        words.pop();
    }
    (words.join(" "), place)
}

/// Keeps a series only where two or more books share it, named as most of them spell it (of equals
/// the first A to Z).
fn keep_shared_series(books: &mut [Book]) {
    // A book without the tag in a folder named as a tagged series belongs to that series.
    let tagged: std::collections::HashSet<String> = books
        .iter()
        .filter_map(|b| b.series.as_ref())
        .filter(|s| s.key.starts_with("tag:"))
        .map(|s| s.key.clone())
        .collect();
    for s in books.iter_mut().filter_map(|b| b.series.as_mut()) {
        let key = format!("tag:{}", series_key(&s.name).0);
        if s.key.starts_with("dir:") && tagged.contains(&key) {
            s.key = key;
        }
    }
    let mut spellings: HashMap<String, Vec<(String, usize)>> = HashMap::new();
    for s in books.iter().filter_map(|b| b.series.as_ref()) {
        let names = spellings.entry(s.key.clone()).or_default();
        match names.iter_mut().find(|(name, _)| *name == s.name) {
            Some((_, n)) => *n += 1,
            None => names.push((s.name.clone(), 1)),
        }
    }
    let seen: HashMap<String, (usize, String)> = spellings
        .into_iter()
        .map(|(key, names)| {
            let count = names.iter().map(|(_, n)| n).sum();
            let most = names.iter().map(|(_, n)| *n).max().unwrap_or(0);
            let name = names.into_iter().find(|(_, n)| *n == most);
            (
                key,
                (count, name.map_or_else(String::new, |(name, _)| name)),
            )
        })
        .collect();
    for b in books {
        if b.podcast {
            continue;
        }
        match b.series.as_mut().map(|s| (&seen[&s.key], s)) {
            Some(((count, _), _)) if *count < 2 => b.series = None,
            Some(((_, name), s)) => s.name.clone_from(name),
            None => {}
        }
    }
}

/// The books of the series `key` in their order: the tagged place first
/// (untagged after), then the title with numbers compared as numbers.
pub fn series_books<'a>(books: &'a [Book], key: &str) -> Vec<&'a Book> {
    let mut list: Vec<&Book> = books
        .iter()
        .filter(|b| b.series.as_ref().is_some_and(|s| s.key == key))
        .collect();
    list.sort_by(|a, b| {
        let place = |x: &Book| x.series.as_ref().and_then(|s| s.part).unwrap_or(u64::MAX);
        place(a)
            .cmp(&place(b))
            .then_with(|| natural(&a.title, &b.title))
            .then_with(|| a.key.cmp(&b.key))
    });
    list
}

/// Of two books' covers the one to show for both (a series, an author): the first with a picture
/// in its file, else the first, whose folder may hold one.
pub fn better_cover(tracks: &[Track], a: Option<usize>, b: Option<usize>) -> Option<usize> {
    let inside = |i: &usize| tracks.get(*i).is_some_and(|t| t.artwork);
    a.filter(inside).or(b.filter(inside)).or(a).or(b)
}

/// The value every item shares, if there is one and it is not empty.
fn shared<'a>(mut values: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let first = values.next()?.trim();
    (!first.is_empty() && values.all(|v| v.trim() == first)).then_some(first)
}

fn folder_of(track: &Track) -> &std::ffi::OsStr {
    track.path.parent().unwrap_or(Path::new("")).as_os_str()
}

/// The parts of every online book by its key, with its folder and whether one file is the book.
fn by_book(tracks: &[Track]) -> HashMap<String, (std::path::PathBuf, bool, Vec<usize>)> {
    let mut keys: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<(std::path::PathBuf, bool, Vec<usize>)> = vec![];
    // The files of one folder are parts of one book, unless each is a book of its own. Working a
    // key out again for every file took the first look at a big library a second (Y2Linux #192).
    let mut folders: HashMap<(&str, &std::ffi::OsStr), usize> = HashMap::new();
    for (i, t) in tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| t.book && t.online)
    {
        let folder = folder_of(t);
        let of_folder = !t.podcast && !is_m4b(&t.path);
        let known = folders.get(&(t.source_id.as_str(), folder)).copied();
        let group = known.filter(|_| of_folder).unwrap_or_else(|| {
            let (key, dir, alone) = identity(t);
            let group = *keys.entry(key).or_insert_with(|| {
                groups.push((dir, alone, vec![]));
                groups.len() - 1
            });
            if of_folder && !alone {
                folders.insert((&t.source_id, folder), group);
            }
            group
        });
        groups[group].2.push(i);
    }
    keys.into_iter()
        .map(|(key, group)| (key, std::mem::take(&mut groups[group])))
        .collect()
}

/// Every book in `tracks` (only online books), A to Z by title.
pub fn books(tracks: &[Track]) -> Vec<Book> {
    let groups = by_book(tracks);
    // How many books each folder holds (several `.m4b` books share one).
    let mut per_dir: HashMap<(&str, &Path), usize> = HashMap::new();
    for (dir, _, parts) in groups.values() {
        *per_dir
            .entry((&tracks[parts[0]].source_id, dir))
            .or_default() += 1;
    }
    let shared_dir: HashMap<String, bool> = groups
        .iter()
        .map(|(key, (dir, _, parts))| {
            let source = tracks[parts[0]].source_id.as_str();
            (key.clone(), per_dir[&(source, dir.as_path())] > 1)
        })
        .collect();
    let mut books: Vec<Book> = groups
        .into_iter()
        .map(|(key, (dir, alone, mut parts))| {
            let folder = series_folder(&tracks[parts[0]], &dir, shared_dir[&key]);
            order(tracks, &mut parts);
            let all = || parts.iter().map(|&i| &tracks[i]);
            let title = shared(all().map(|t| t.album.as_str()))
                .map(str::to_owned)
                .or_else(|| alone.then(|| tracks[parts[0]].title.clone()))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| {
                    dir.file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default()
                });
            let author = shared(all().map(|t| t.album_artist.as_str()))
                .or_else(|| shared(all().map(|t| t.artist.as_str())))
                .map(str::to_owned)
                .unwrap_or_else(|| author_folder(&tracks[parts[0]].path, &dir));
            let duration_ms = if all().any(|t| t.duration_ms == 0) {
                0
            } else {
                all().map(|t| t.duration_ms).sum()
            };
            // Without a picture in its files the folder's cover.jpg may be the cover, which only
            // the picture loader finds (Y2Linux #215).
            let art = parts
                .iter()
                .copied()
                .find(|&i| tracks[i].artwork)
                .or_else(|| parts.first().copied());
            let podcast = tracks[parts[0]].podcast;
            let series = if podcast {
                Some(show(&tracks[parts[0]]))
            } else {
                candidate(tracks, &parts, folder.as_deref())
            };
            let place = if alone || is_m4b(&tracks[parts[0]].path) {
                dir
            } else {
                dir.parent().map_or_else(|| dir.clone(), Path::to_path_buf)
            };
            let added = all()
                .map(|t| if podcast { (t.mtime, 0) } else { t.arrival() })
                .max()
                .unwrap_or_default();
            // An episode is named by itself and its show, not by its album.
            let (title, author) = match &series {
                Some(show) if podcast => (episode_title(&tracks[parts[0]]), show.name.clone()),
                _ => (title, author),
            };
            Book {
                key,
                title,
                author,
                parts,
                duration_ms,
                art,
                series,
                podcast,
                place,
                added,
            }
        })
        .collect();
    books.sort_by_cached_key(|b| (fold(&b.title), fold(&b.author), b.key.clone()));
    keep_shared_series(&mut books);
    books
}

fn episode_title(track: &Track) -> String {
    if track.title.is_empty() {
        Path::new(&track.filename)
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        track.title.clone()
    }
}

/// `Audiobooks/<Author>/<Book>`: the folder between, when there is one.
fn author_folder(path: &Path, book: &Path) -> String {
    let Some(m) = marker(path) else {
        return String::new();
    };
    let names: Vec<_> = book.components().collect();
    if names.len() == m + 3 {
        names[m + 1].as_os_str().to_string_lossy().into_owned()
    } else {
        String::new()
    }
}

/// Play order: disc, folder, track number (only when every part has one),
/// then file name with numbers compared as numbers.
pub fn order(tracks: &[Track], parts: &mut [usize]) {
    let numbered = parts.iter().all(|&i| tracks[i].track > 0);
    parts.sort_by(|&a, &b| {
        let (x, y) = (&tracks[a], &tracks[b]);
        x.disc
            .cmp(&y.disc)
            .then_with(|| {
                let (a, b) = (folder_of(x), folder_of(y));
                if a == b {
                    return Ordering::Equal;
                }
                natural(&a.to_string_lossy(), &b.to_string_lossy())
            })
            .then_with(|| {
                if numbered {
                    x.track.cmp(&y.track)
                } else {
                    Ordering::Equal
                }
            })
            .then_with(|| natural(&x.filename, &y.filename))
            .then_with(|| x.id.cmp(&y.id))
    });
}

/// Compare with runs of digits as numbers ("2" before "10"), ignoring case.
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let take = |s: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut n = String::new();
                    while let Some(c) = s.peek().copied().filter(char::is_ascii_digit) {
                        n.push(c);
                        s.next();
                    }
                    n
                };
                let (n, m) = (take(&mut a), take(&mut b));
                let (n, m) = (n.trim_start_matches('0'), m.trim_start_matches('0'));
                let ord = n.len().cmp(&m.len()).then_with(|| n.cmp(m));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(x), Some(y)) => {
                let ord = x.to_lowercase().cmp(y.to_lowercase());
                if ord != Ordering::Equal {
                    return ord;
                }
                a.next();
                b.next();
            }
        }
    }
}

// ------------------------------------------------------------- listening

/// A chapter mark inside a file, as the media layer reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterMark {
    pub start_ms: u64,
    pub end_ms: u64,
    pub title: String,
}

/// One chapter of a book: which part (file) holds it and where in that part.
/// `end_ms` 0 means "to the part's end".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub part: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub title: String,
}

/// The chapters of a book: a part's own chapter marks when it has any, else
/// the part itself. `marks[i]` belongs to `parts[i]`.
pub fn spans(parts: &[&Track], marks: &[Vec<ChapterMark>]) -> Vec<Span> {
    let mut out = vec![];
    for (i, track) in parts.iter().enumerate() {
        let number = out.len();
        match marks.get(i).filter(|m| !m.is_empty()) {
            Some(marks) => out.extend(marks.iter().enumerate().map(|(n, m)| Span {
                part: i,
                start_ms: if n == 0 { 0 } else { m.start_ms },
                end_ms: if n + 1 == marks.len() { 0 } else { m.end_ms },
                title: if m.title.trim().is_empty() {
                    format!("Chapter {}", number + n + 1)
                } else {
                    m.title.trim().to_owned()
                },
            })),
            None => out.push(Span {
                part: i,
                start_ms: 0,
                end_ms: 0,
                title: track.title.clone(),
            }),
        }
    }
    out
}

/// Lowest audiobook playback speed, in percent (`0.5×`).
pub const MIN_SPEED_PERCENT: u16 = 50;
/// Highest audiobook playback speed, in percent (`2×`).
pub const MAX_SPEED_PERCENT: u16 = 200;
/// Step per wheel detent on the audiobook playback speed slider, in percent (`0.05×`).
pub const SPEED_STEP_PERCENT: u16 = 5;

/// Clamps a playback speed factor (e.g. `1.65`) to the valid percent range (`50..=200`).
pub fn speed_percent(speed: f32) -> u16 {
    let pct = (speed * 100.).round() as i32;
    pct.clamp(i32::from(MIN_SPEED_PERCENT), i32::from(MAX_SPEED_PERCENT)) as u16
}

/// Previous restarts the chapter after this long in it, else goes back one.
pub const RESTART_AFTER_MS: u64 = 5_000;
/// The farthest the Previous and Next buttons move a book (Y2Linux #103: a
/// bump in a pocket sent a one-chapter book back to 0:00). A chapter start
/// farther away is reached from the menu's Previous/Next Chapter or Chapters.
pub const BUTTON_REACH_MS: u64 = 10 * 60_000;
/// What a button press skips instead when the chapter start is out of reach.
pub const BUTTON_SKIP_MS: u64 = 30_000;

/// The book being listened to: its parts (by path, so songs added to the
/// queue never confuse it) and its chapters.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Listening {
    pub key: String,
    pub title: String,
    pub author: String,
    pub parts: Vec<std::path::PathBuf>,
    /// Lengths of the parts (0 unknown), for book time and percent.
    pub part_ms: Vec<u64>,
    pub chapters: Vec<Span>,
    /// Playback speed of this book (1.0 normal).
    #[serde(default = "normal_speed")]
    pub speed: f32,
}
fn normal_speed() -> f32 {
    1.0
}
impl Listening {
    pub fn new(book: &Book, tracks: &[Track], speed: f32) -> Self {
        let parts: Vec<&Track> = book.parts.iter().map(|&i| &tracks[i]).collect();
        Self {
            key: book.key.clone(),
            title: book.title.clone(),
            author: book.author.clone(),
            parts: parts.iter().map(|t| t.path.clone()).collect(),
            part_ms: parts.iter().map(|t| t.duration_ms).collect(),
            chapters: spans(&parts, &[]),
            speed,
        }
    }
    /// Which part `track` is, if it belongs to this book.
    pub fn part_of(&self, track: &Track) -> Option<usize> {
        // As bytes: comparing 1 600 paths part by part on every wheel step was felt (Y2Linux #192).
        let path = track.path.as_os_str();
        self.parts.iter().position(|p| p.as_os_str() == path)
    }
    fn end_of(&self, span: &Span) -> u64 {
        if span.end_ms > 0 {
            span.end_ms
        } else {
            self.part_ms.get(span.part).copied().unwrap_or(0)
        }
    }
    /// The chapter playing at `position_ms` of `part`.
    pub fn chapter_at(&self, part: usize, position_ms: u64) -> Option<usize> {
        self.chapters
            .iter()
            .rposition(|c| c.part == part && c.start_ms <= position_ms)
            .or_else(|| self.chapters.iter().position(|c| c.part == part))
    }
    /// Chapter `index`'s start, its length and how far `position_ms` is in it.
    pub fn chapter_span(&self, index: usize) -> Option<(u64, u64)> {
        let c = self.chapters.get(index)?;
        Some((c.start_ms, self.end_of(c).saturating_sub(c.start_ms)))
    }
    /// Where Next goes: the start of the following chapter, `None` at the end.
    pub fn next(&self, part: usize, position_ms: u64) -> Option<(usize, u64)> {
        let at = self.chapter_at(part, position_ms)?;
        self.chapters.get(at + 1).map(|c| (c.part, c.start_ms))
    }
    /// Where Previous goes: this chapter's start after `RESTART_AFTER_MS` in
    /// it (or in the first chapter), else the previous chapter's start.
    pub fn previous(&self, part: usize, position_ms: u64) -> Option<(usize, u64)> {
        let at = self.chapter_at(part, position_ms)?;
        let c = &self.chapters[at];
        if at == 0 || position_ms.saturating_sub(c.start_ms) > RESTART_AFTER_MS {
            return Some((c.part, c.start_ms));
        }
        let p = &self.chapters[at - 1];
        Some((p.part, p.start_ms))
    }
    /// The chapter the menu's Previous/Next Chapter goes to: the next one,
    /// this one's start after `RESTART_AFTER_MS` in it, else the one before.
    /// `None` after the last chapter.
    pub fn chapter_step(&self, part: usize, position_ms: u64, forward: bool) -> Option<usize> {
        let at = self.chapter_at(part, position_ms)?;
        let into = position_ms.saturating_sub(self.chapters[at].start_ms);
        match forward {
            true => Some(at + 1).filter(|&n| n < self.chapters.len()),
            false if at == 0 || into > RESTART_AFTER_MS => Some(at),
            false => Some(at - 1),
        }
    }
    /// Where the Previous or Next button goes (Y2Linux #103): the chapter
    /// step when it lands within `BUTTON_REACH_MS`, else `BUTTON_SKIP_MS` back
    /// or on inside this part. `None` only for Next with nothing left.
    pub fn button_step(
        &self,
        part: usize,
        position_ms: u64,
        forward: bool,
    ) -> Option<(usize, u64)> {
        let chapter = if forward {
            self.next(part, position_ms)
        } else {
            self.previous(part, position_ms)
        };
        if let Some(target) = chapter.filter(|&t| self.within_reach((part, position_ms), t)) {
            return Some(target);
        }
        if !forward {
            // At a part's start the skip goes on into the part before, so
            // Previous still reaches it.
            let before = part
                .checked_sub(1)
                .map(|p| (p, self.part_ms.get(p).copied().unwrap_or(0)));
            return Some(match before {
                Some((p, length)) if position_ms < BUTTON_SKIP_MS && length > 0 => {
                    (p, length.saturating_sub(BUTTON_SKIP_MS - position_ms))
                }
                _ => (part, position_ms.saturating_sub(BUTTON_SKIP_MS)),
            });
        }
        let end = self.part_ms.get(part).copied().unwrap_or(0);
        let on = position_ms + BUTTON_SKIP_MS;
        match chapter {
            _ if end > 0 && on < end => Some((part, on)),
            // The rest of this part is shorter than a skip: the next chapter.
            Some(target) => Some(target),
            None if end == 0 => Some((part, on)),
            None => None,
        }
    }
    /// Whether `to` is at most `BUTTON_REACH_MS` from `from`; a step into
    /// another part of unknown length counts as near (a file is a chapter).
    fn within_reach(&self, from: (usize, u64), to: (usize, u64)) -> bool {
        let distance = if from.0 == to.0 {
            Some(from.1.abs_diff(to.1))
        } else {
            self.progress(from.0, from.1)
                .zip(self.progress(to.0, to.1))
                .map(|((a, _), (b, _))| a.abs_diff(b))
        };
        distance.is_none_or(|d| d <= BUTTON_REACH_MS)
    }
    /// Milliseconds of the book before `part` plus `position_ms`; with the
    /// whole length, `None` when a part's length is unknown.
    pub fn progress(&self, part: usize, position_ms: u64) -> Option<(u64, u64)> {
        if self.part_ms.contains(&0) {
            return None;
        }
        let before: u64 = self.part_ms.iter().take(part).sum();
        Some((before + position_ms, self.part_ms.iter().sum()))
    }
}

// --------------------------------------------------------------- progress

/// Where a book was left. The part is kept by path and by name + size, so
/// a renamed or moved folder finds its place again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub part_path: std::path::PathBuf,
    pub part_name: String,
    pub part_size: u64,
    pub position_ms: u64,
    /// Unix seconds of the last listening.
    pub updated: i64,
    #[serde(default)]
    pub finished: bool,
    #[serde(default = "normal_speed")]
    pub speed: f32,
}

/// Every book's progress, by book key (`state/books.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shelf {
    #[serde(default)]
    pub books: std::collections::BTreeMap<String, Progress>,
    /// The books shown without their chapters, by key (Y2Reborn #322).
    #[serde(default)]
    pub whole: std::collections::BTreeSet<String>,
}

/// Rewind on resume: a little after a short pause, more after a long one.
pub fn rewind_ms(paused_seconds: i64) -> u64 {
    match paused_seconds {
        ..600 => 5_000,
        600..86_400 => 15_000,
        _ => 30_000,
    }
}

impl Shelf {
    /// This book's progress and the key it is stored under: its own key, or
    /// a record whose part is one of the book's files (by name and size).
    pub fn find<'a>(&'a self, book: &Book, tracks: &[Track]) -> Option<(&'a str, &'a Progress)> {
        if let Some((key, p)) = self.books.get_key_value(&book.key) {
            return Some((key.as_str(), p));
        }
        self.books.iter().find_map(|(key, p)| {
            book.parts
                .iter()
                .any(|&i| tracks[i].filename == p.part_name && tracks[i].size == p.part_size)
                .then_some((key.as_str(), p))
        })
    }
    /// Remember `book` at `part` (an index into its parts), `position_ms`.
    /// The first seconds of a book are not worth a place; a renamed book's
    /// old record moves to its new key.
    pub fn record(
        &mut self,
        book: &Book,
        tracks: &[Track],
        part: usize,
        position_ms: u64,
        speed: f32,
        now: i64,
    ) {
        let old = self.find(book, tracks).map(|(k, _)| k.to_owned());
        let started = part > 0 || position_ms >= 10_000;
        // Saving a place that did not move (a pause, a shutdown) keeps the
        // time it was last listened at: the rewind and the order follow it.
        let kept_time = old
            .as_ref()
            .and_then(|k| self.books.get(k))
            .filter(|p| {
                book.parts
                    .get(part)
                    .is_some_and(|&i| tracks[i].path == p.part_path)
                    && p.position_ms == position_ms
                    && (p.speed - speed).abs() < 0.001
            })
            .map(|p| p.updated);
        let finished = old
            .as_ref()
            .and_then(|k| self.books.get(k))
            .is_some_and(|p| p.finished && part == 0 && position_ms < 10_000);
        // A book's first seconds are no place yet; a started book keeps one,
        // also at 0:00 (Y2Linux #103: a jump there erased it). Only Clear
        // Progress (`forget`) and Mark Finished remove it.
        let had_place = old.is_some();
        if let Some(old) = old {
            self.books.remove(&old);
        }
        if !started && !finished && !had_place {
            return;
        }
        let Some(&index) = book.parts.get(part) else {
            return;
        };
        let t = &tracks[index];
        self.books.insert(
            book.key.clone(),
            Progress {
                part_path: t.path.clone(),
                part_name: t.filename.clone(),
                part_size: t.size,
                position_ms,
                updated: kept_time.unwrap_or(now),
                finished,
                speed,
            },
        );
    }
    /// Mark `book` finished (or not): finished books start over.
    pub fn set_finished(&mut self, book: &Book, tracks: &[Track], finished: bool, now: i64) {
        let speed = self.find(book, tracks).map_or(1.0, |(_, p)| p.speed);
        self.forget(book, tracks);
        if finished {
            let t = &tracks[book.parts[0]];
            self.books.insert(
                book.key.clone(),
                Progress {
                    part_path: t.path.clone(),
                    part_name: t.filename.clone(),
                    part_size: t.size,
                    position_ms: 0,
                    updated: now,
                    finished: true,
                    speed,
                },
            );
        }
    }
    pub fn forget(&mut self, book: &Book, tracks: &[Track]) {
        if let Some(key) = self.find(book, tracks).map(|(k, _)| k.to_owned()) {
            self.books.remove(&key);
        }
    }
    /// Where `book` continues: (part index, position) with the rewind, the
    /// start for a new or finished book. A place within 5 s of a part's end
    /// continues at the next part.
    pub fn resume(&self, book: &Book, tracks: &[Track], now: i64) -> (usize, u64) {
        let Some((_, p)) = self.find(book, tracks).filter(|(_, p)| !p.finished) else {
            return (0, 0);
        };
        let Some(part) = book.parts.iter().position(|&i| {
            tracks[i].path == p.part_path
                || (tracks[i].filename == p.part_name && tracks[i].size == p.part_size)
        }) else {
            return (0, 0);
        };
        let length = tracks[book.parts[part]].duration_ms;
        if length > 0 && p.position_ms + 5_000 >= length && part + 1 < book.parts.len() {
            return (part + 1, 0);
        }
        let back = rewind_ms(now - p.updated);
        (part, p.position_ms.saturating_sub(back))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> Track {
        let mut t = Track {
            id: path.len() as i64,
            source_id: "internal".into(),
            path: path.into(),
            filename: Path::new(path)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            title: Path::new(path)
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            duration_ms: 60_000,
            online: true,
            ..Default::default()
        };
        t.book = is_book(&t);
        t
    }
    #[test]
    fn every_name_that_marks_a_file_is_worth_folding() {
        let folders = FOLDERS.iter().chain(&PODCAST_FOLDERS);
        for name in folders.chain(&GENRES).chain(&PODCAST_GENRES) {
            assert!(worth_folding(name), "{name}");
            assert!(
                worth_folding(&format!("[{}]", name.to_uppercase())),
                "{name}"
            );
        }
        assert!(worth_folding("Äudiobooks") && worth_folding("ＰＯＤＣＡＳＴＳ"));
        assert!(!worth_folding("Music") && !worth_folding("") && !worth_folding("2024"));
    }

    #[test]
    fn podcasts_are_shows_of_single_episodes_apart_from_the_audiobooks() {
        let mut tracks: Vec<Track> = [
            "/m/Podcasts/Daily News/Episode 2.mp3",
            "/m/Podcasts/Daily News/Episode 10.mp3",
            "/sd/Podcasts/daily news/2026/Episode 11.mp3",
            "/m/Podcasts/Loose.mp3",
            "/m/Audiobooks/My Podcasts/Podcasts/1.mp3",
            "/m/Music/Talk.mp3",
        ]
        .into_iter()
        .map(file)
        .collect();
        tracks[5].genre = "Podcast".into();
        tracks[5].artist = "Someone".into();
        tracks[2].mtime = 5;
        for t in &mut tracks {
            super::mark(t);
        }
        let podcasts: Vec<bool> = tracks.iter().map(|t| t.podcast).collect();
        assert_eq!(podcasts, [true, true, true, true, false, true]);
        assert!(tracks.iter().all(|t| t.book && !t.is_music()));
        let all = books(&tracks);
        assert_eq!(all.len(), 6, "every episode by itself");
        let titles: Vec<&str> = episodes(&all, &tracks, "show:daily news")
            .iter()
            .map(|b| b.title.as_str())
            .collect();
        assert_eq!(titles, ["Episode 11", "Episode 10", "Episode 2"]);
        let show = |title: &str| {
            let b = all.iter().find(|b| b.title == title).unwrap();
            b.series.as_ref().unwrap().name.clone()
        };
        assert_eq!(show("Loose"), "Other Episodes");
        assert_eq!(show("Talk"), "Someone");
        // A film among the podcasts stays a film.
        let mut film = file("/m/Podcasts/Show/1.mp4");
        film.codec = "h264/aac".into();
        assert!(!is_podcast(&film));
    }
    fn keys(tracks: &[Track]) -> Vec<(String, Vec<String>)> {
        books(tracks)
            .into_iter()
            .map(|b| {
                (
                    b.title,
                    b.parts
                        .iter()
                        .map(|&i| tracks[i].filename.clone())
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn folders_m4b_and_genre_make_books_and_music_stays_music() {
        assert!(file("/m/Audiobooks/Dune/01.mp3").book);
        assert!(
            file("/m/Media/HÖRBÜCHER/Momo/01.mp3").book,
            "any case, umlauts"
        );
        assert!(file("/m/Hoerbuecher/Momo/01.mp3").book);
        assert!(file("/m/Music/Book.M4B").book);
        assert!(!file("/m/Music/Song.m4a").book);
        assert!(
            !file("/m/MyAudiobooks/x.mp3").book,
            "a word inside a name is not the folder"
        );
        assert!(
            !file("/m/Music/Audiobooks.mp3").book,
            "a file name is not the folder"
        );
        let mut tagged = file("/m/Music/Talk/01.mp3");
        tagged.genre = "Hörbuch".into();
        assert!(is_book(&tagged));
        let mut radio = Track::radio(&Default::default());
        radio.path = "/Audiobooks/stream".into();
        assert!(!is_book(&radio));
    }

    #[test]
    fn files_of_one_folder_are_grouped_as_each_file_alone_would_be() {
        // The folder's key is worked out once (Y2Linux #192); files that are books of their own in
        // the same folder must not be drawn in, whichever comes first.
        let paths = [
            "/media/sd/Audiobooks/One/CD 1/01.mp3",
            "/media/sd/Audiobooks/One/alone.m4b",
            "/media/sd/Audiobooks/One/CD 2/01.mp3",
            "/media/sd/Audiobooks/One/CD 1/02.mp3",
            "/media/sd/Audiobooks/single.mp3",
            "/media/sd/Audiobooks/other.mp3",
            "/media/sd/Podcasts/Show/1.mp3",
            "/media/sd/Podcasts/Show/2.mp3",
        ];
        let mut tracks: Vec<Track> = paths.iter().map(|p| file(p)).collect();
        tracks.iter_mut().for_each(super::mark);
        for _ in 0..tracks.len() {
            tracks.rotate_left(1);
            let mut alone: HashMap<String, Vec<usize>> = HashMap::new();
            for (i, t) in tracks.iter().enumerate() {
                alone.entry(identity(t).0).or_default().push(i);
            }
            let grouped: HashMap<_, _> = by_book(&tracks)
                .into_iter()
                .map(|(key, (_, _, parts))| (key, parts))
                .collect();
            assert_eq!(grouped, alone);
            assert_eq!(grouped.len(), 6);
        }
    }

    #[test]
    fn disc_folders_fold_into_the_book_and_author_folders_stay() {
        let tracks = [
            file("/m/Audiobooks/Frank Herbert/Dune/CD 2/01.mp3"),
            file("/m/Audiobooks/Frank Herbert/Dune/CD 1/02.mp3"),
            file("/m/Audiobooks/Frank Herbert/Dune/CD 1/01.mp3"),
            file("/m/Audiobooks/Frank Herbert/Dune/CD 10/01.mp3"),
            file("/m/Audiobooks/Part 1/a.mp3"),
            file("/m/Audiobooks/Loose.mp3"),
        ];
        let books = books(&tracks);
        let dune = books.iter().find(|b| b.title == "Dune").unwrap();
        assert_eq!(
            dune.author, "Frank Herbert",
            "the author folder names the author"
        );
        let order: Vec<_> = dune.parts.iter().map(|&i| tracks[i].path.clone()).collect();
        assert_eq!(
            order,
            [
                "/m/Audiobooks/Frank Herbert/Dune/CD 1/01.mp3",
                "/m/Audiobooks/Frank Herbert/Dune/CD 1/02.mp3",
                "/m/Audiobooks/Frank Herbert/Dune/CD 2/01.mp3",
                "/m/Audiobooks/Frank Herbert/Dune/CD 10/01.mp3",
            ]
            .map(std::path::PathBuf::from)
        );
        assert_eq!(dune.duration_ms, 4 * 60_000);
        assert!(
            books.iter().any(|b| b.title == "Part 1"),
            "a book named like a part"
        );
        assert!(
            books.iter().any(|b| b.title == "Loose"),
            "a loose file is a book"
        );
        assert_eq!(books.len(), 3);
    }

    #[test]
    fn m4b_files_are_whole_books_unless_they_share_an_album() {
        let mut tracks = vec![
            file("/m/Audiobooks/Tolkien/Hobbit.m4b"),
            file("/m/Audiobooks/Tolkien/Return of the King.m4b"),
            file("/m/Music/Book Part 2.m4b"),
            file("/m/Music/Book Part 1.m4b"),
        ];
        tracks[2].album = "The Book".into();
        tracks[3].album = "The Book".into();
        assert_eq!(
            keys(&tracks),
            [
                ("Hobbit".to_string(), vec!["Hobbit.m4b".to_string()]),
                (
                    "Return of the King".to_string(),
                    vec!["Return of the King.m4b".to_string()]
                ),
                (
                    "The Book".to_string(),
                    vec!["Book Part 1.m4b".to_string(), "Book Part 2.m4b".to_string()]
                ),
            ]
        );
    }

    #[test]
    fn tags_name_the_book_and_order_follows_disc_then_track_then_name() {
        let mut tracks = vec![
            file("/m/Audiobooks/x/b.mp3"),
            file("/m/Audiobooks/x/a.mp3"),
            file("/m/Audiobooks/x/c.mp3"),
        ];
        for (t, (n, d)) in tracks.iter_mut().zip([(1, 2), (2, 1), (1, 1)]) {
            t.album = "Momo".into();
            t.album_artist = "Michael Ende".into();
            t.track = n;
            t.disc = d;
        }
        let book = &books(&tracks)[0];
        assert_eq!(
            (book.title.as_str(), book.author.as_str()),
            ("Momo", "Michael Ende")
        );
        let names: Vec<_> = book
            .parts
            .iter()
            .map(|&i| tracks[i].filename.as_str())
            .collect();
        assert_eq!(names, ["c.mp3", "a.mp3", "b.mp3"]);
        // One part without a number: names decide, naturally.
        tracks[0].track = 0;
        tracks[0].disc = 0;
        tracks[1].disc = 0;
        tracks[2].disc = 0;
        let mut parts = vec![0, 1, 2];
        order(&tracks, &mut parts);
        assert_eq!(parts, [1, 0, 2]);
        // An unknown length leaves the book's length unknown.
        tracks[1].duration_ms = 0;
        assert_eq!(books(&tracks)[0].duration_ms, 0);
    }

    fn mark(start_ms: u64, end_ms: u64, title: &str) -> ChapterMark {
        ChapterMark {
            start_ms,
            end_ms,
            title: title.into(),
        }
    }

    #[test]
    fn chapters_come_from_marks_or_from_the_parts() {
        let a = file("/m/Audiobooks/B/1.mp3");
        let b = file("/m/Audiobooks/B/2.m4b");
        let spans = spans(
            &[&a, &b],
            &[
                vec![],
                vec![mark(0, 20_000, "Intro"), mark(20_000, 60_000, " ")],
            ],
        );
        let shown: Vec<_> = spans
            .iter()
            .map(|s| (s.part, s.start_ms, s.end_ms, s.title.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                (0, 0, 0, "1"),
                (1, 0, 20_000, "Intro"),
                (1, 20_000, 0, "Chapter 3")
            ],
            "a part without marks is one chapter; the last mark runs to the end"
        );
    }

    #[test]
    fn next_and_previous_move_by_chapter_and_previous_restarts_after_five_seconds() {
        let tracks = vec![file("/m/Audiobooks/B/1.mp3"), file("/m/Audiobooks/B/2.mp3")];
        let book = &books(&tracks)[0];
        let mut l = Listening::new(book, &tracks, 1.0);
        let parts: Vec<&Track> = book.parts.iter().map(|&i| &tracks[i]).collect();
        l.chapters = spans(
            &parts,
            &[
                vec![mark(0, 30_000, "One"), mark(30_000, 60_000, "Two")],
                vec![],
            ],
        );
        assert_eq!(l.chapter_at(0, 31_000), Some(1));
        assert_eq!(l.next(0, 1_000), Some((0, 30_000)), "same file: a seek");
        assert_eq!(l.next(0, 31_000), Some((1, 0)), "into the next file");
        assert_eq!(l.next(1, 5_000), None, "the end stays where it is");
        assert_eq!(
            l.previous(0, 40_000),
            Some((0, 30_000)),
            "restart after 5 s"
        );
        assert_eq!(
            l.previous(0, 33_000),
            Some((0, 0)),
            "early: the chapter before"
        );
        assert_eq!(
            l.previous(0, 2_000),
            Some((0, 0)),
            "the first chapter restarts"
        );
        assert_eq!(l.previous(1, 1_000), Some((0, 30_000)));
        assert_eq!(l.chapter_span(1), Some((30_000, 30_000)));
        assert_eq!(l.progress(1, 30_000), Some((90_000, 120_000)));
        // Near chapter starts the buttons step like the menu does.
        assert_eq!(l.button_step(0, 40_000, false), Some((0, 30_000)));
        assert_eq!(l.button_step(0, 31_000, true), Some((1, 0)));
        assert_eq!(l.button_step(1, 45_000, true), None, "nothing left to skip");
        // The menu's Previous/Next Chapter, by chapter number.
        assert_eq!(l.chapter_step(0, 40_000, true), Some(2));
        assert_eq!(
            l.chapter_step(0, 40_000, false),
            Some(1),
            "restart after 5 s"
        );
        assert_eq!(l.chapter_step(0, 31_000, false), Some(0));
        assert_eq!(l.chapter_step(1, 1_000, true), None, "the last chapter");
    }

    #[test]
    fn a_button_never_moves_a_long_chapter_far() {
        // Y2Linux #103: one 20-hour file, one chapter (no marks, or not read
        // yet). A bump of Previous sent it to 0:00.
        let mut tracks = vec![file("/m/Audiobooks/B/book.m4b")];
        tracks[0].duration_ms = 20 * 3_600_000;
        let book = &books(&tracks)[0];
        let l = Listening::new(book, &tracks, 1.0);
        let at = 5 * 3_600_000;
        assert_eq!(l.button_step(0, at, false), Some((0, at - BUTTON_SKIP_MS)));
        assert_eq!(l.button_step(0, at, true), Some((0, at + BUTTON_SKIP_MS)));
        assert_eq!(
            l.button_step(0, 10_000, false),
            Some((0, 0)),
            "near: the start"
        );
        let end = tracks[0].duration_ms;
        assert_eq!(l.button_step(0, end - 10_000, true), None);
        // Two long files: Previous at the second's start goes on into the first.
        let mut tracks = vec![file("/m/Audiobooks/B/1.mp3"), file("/m/Audiobooks/B/2.mp3")];
        for t in &mut tracks {
            t.duration_ms = 3_600_000;
        }
        let book = &books(&tracks)[0];
        let l = Listening::new(book, &tracks, 1.0);
        assert_eq!(l.button_step(1, 2_000, false), Some((0, 3_572_000)));
        assert_eq!(
            l.button_step(0, 3_590_000, true),
            Some((1, 0)),
            "near: the next file"
        );
    }

    #[test]
    fn a_started_book_keeps_its_place_at_its_start() {
        let mut tracks = vec![file("/m/Audiobooks/B/book.m4b")];
        tracks[0].duration_ms = 3_600_000;
        let book = books(&tracks).remove(0);
        let mut shelf = Shelf::default();
        shelf.record(&book, &tracks, 0, 1_800_000, 1.0, 1_000);
        // Previous to 0:00, then a checkpoint: the book stays started.
        shelf.record(&book, &tracks, 0, 0, 1.0, 1_010);
        assert_eq!(shelf.books[&book.key].position_ms, 0);
        shelf.forget(&book, &tracks);
        assert!(shelf.books.is_empty(), "Clear Progress still clears");
    }

    #[test]
    fn progress_is_kept_rewound_and_found_again_after_a_rename() {
        let mut tracks = vec![file("/m/Audiobooks/B/1.mp3"), file("/m/Audiobooks/B/2.mp3")];
        for (t, size) in tracks.iter_mut().zip([100, 200]) {
            t.size = size;
        }
        let book = books(&tracks).remove(0);
        let mut shelf = Shelf::default();
        shelf.record(&book, &tracks, 0, 4_000, 1.0, 1_000);
        assert!(shelf.books.is_empty(), "the first seconds are no place");
        shelf.record(&book, &tracks, 1, 40_000, 1.25, 1_000);
        // Saved again unmoved (a shutdown while paused): the time stays.
        shelf.record(&book, &tracks, 1, 40_000, 1.25, 1_900);
        assert_eq!(shelf.books[&book.key].updated, 1_000);
        assert_eq!(shelf.resume(&book, &tracks, 1_060), (1, 35_000), "5 s back");
        assert_eq!(shelf.resume(&book, &tracks, 1_000 + 3_600), (1, 25_000));
        assert_eq!(shelf.resume(&book, &tracks, 1_000 + 200_000), (1, 10_000));
        // A place at a part's very end continues with the next part.
        shelf.record(&book, &tracks, 0, 58_000, 1.0, 1_000);
        assert_eq!(shelf.resume(&book, &tracks, 1_001), (1, 0));
        // The folder is renamed: same files, new key and paths.
        let mut moved = tracks.clone();
        for t in &mut moved {
            t.path = std::path::PathBuf::from(
                t.path.to_string_lossy().replace("/B/", "/Book B/").as_ref() as &str,
            );
        }
        let renamed = books(&moved).remove(0);
        assert_ne!(renamed.key, book.key);
        assert_eq!(shelf.resume(&renamed, &moved, 1_001), (1, 0));
        shelf.record(&renamed, &moved, 1, 20_000, 1.0, 2_000);
        assert_eq!(shelf.books.len(), 1, "the record moved to the new key");
        assert!(shelf.books.contains_key(&renamed.key));
        // Finished books start over; a few seconds in, still finished.
        shelf.set_finished(&renamed, &moved, true, 3_000);
        assert_eq!(shelf.resume(&renamed, &moved, 3_001), (0, 0));
        shelf.record(&renamed, &moved, 0, 3_000, 1.0, 3_010);
        assert!(shelf.books[&renamed.key].finished);
        shelf.record(&renamed, &moved, 0, 30_000, 1.0, 3_100);
        assert!(
            !shelf.books[&renamed.key].finished,
            "listening again unfinishes it"
        );
        shelf.forget(&renamed, &moved);
        assert!(shelf.books.is_empty());
    }

    #[test]
    fn speed_percent_clamps_and_rounds_to_range() {
        assert_eq!(speed_percent(0.5), 50);
        assert_eq!(speed_percent(1.0), 100);
        assert_eq!(speed_percent(1.65), 165);
        assert_eq!(speed_percent(1.7), 170);
        assert_eq!(speed_percent(2.0), 200);
        assert_eq!(speed_percent(0.2), MIN_SPEED_PERCENT);
        assert_eq!(speed_percent(3.0), MAX_SPEED_PERCENT);
    }

    #[test]
    fn natural_order_reads_numbers_as_numbers() {
        assert_eq!(natural("Chapter 2", "chapter 10"), Ordering::Less);
        assert_eq!(natural("01", "1"), Ordering::Equal);
        assert_eq!(natural("b", "A"), Ordering::Greater);
        assert!(subdivision("CD1") && subdivision("Disc 02") && subdivision("Part 3"));
        assert!(subdivision("Side A") && subdivision("Teil 2"));
        assert!(!subdivision("Discovery") && !subdivision("Part of Me") && !subdivision("CD"));
    }

    fn series_of(books: &[Book], title: &str) -> Option<String> {
        let b = books.iter().find(|b| b.title == title).unwrap();
        b.series.as_ref().map(|s| s.name.clone())
    }

    #[test]
    fn horspiele_folders_and_genre_are_books() {
        assert!(file("/m/Hörspiele/Die drei ???/001/01.mp3").book);
        assert!(file("/m/Hoerspiele/Momo/01.mp3").book);
        let mut tagged = file("/m/Music/Drama/01.mp3");
        tagged.genre = "Hörspiel".into();
        assert!(is_book(&tagged));
    }

    #[test]
    fn a_folder_of_two_books_is_their_series_and_one_book_stays_alone() {
        let tracks = [
            file("/m/Audiobooks/Die drei ???/010 Der Fluch/01.mp3"),
            file("/m/Audiobooks/Die drei ???/002 Der Super-Papagei/01.mp3"),
            file("/m/Audiobooks/Die drei ???/001 Der Phantomsee/CD 1/01.mp3"),
            file("/m/Audiobooks/Discworld/02 The Light Fantastic.m4b"),
            file("/m/Audiobooks/Discworld/01 The Colour of Magic.m4b"),
            file("/m/Audiobooks/Die drei ???/011 Im Folder/011 Im Folder.m4b"),
            file("/m/Audiobooks/Frank Herbert/Dune/01.mp3"),
            file("/m/Audiobooks/Momo/01.mp3"),
            file("/m/Audiobooks/Loose.m4b"),
            file("/m/Music/A.m4b"),
            file("/m/Music/B.m4b"),
        ];
        let books = books(&tracks);
        assert_eq!(
            series_of(&books, "010 Der Fluch").as_deref(),
            Some("Die drei ???")
        );
        assert_eq!(
            series_of(&books, "01 The Colour of Magic").as_deref(),
            Some("Discworld"),
            "loose .m4b files in one folder"
        );
        assert_eq!(series_of(&books, "Dune"), None, "one book is no series");
        assert_eq!(series_of(&books, "Momo"), None, "directly below Audiobooks");
        assert_eq!(series_of(&books, "Loose"), None);
        assert_eq!(
            series_of(&books, "A"),
            None,
            "outside an Audiobooks folder: tags only"
        );
        let key = books.iter().find_map(|b| b.series.clone()).unwrap().key;
        let titles: Vec<_> = series_books(&books, &key)
            .iter()
            .map(|b| b.title.clone())
            .collect();
        assert_eq!(
            titles,
            [
                "001 Der Phantomsee",
                "002 Der Super-Papagei",
                "010 Der Fluch",
                "011 Im Folder"
            ],
            "numbers as numbers; an .m4b alone in its folder belongs to the folder above"
        );
    }

    #[test]
    fn series_tags_group_anywhere_and_order_by_their_part() {
        let mut tracks = vec![
            file("/m/Music/Pratchett/Mort.m4b"),
            file("/m/Music/Pratchett/Equal Rites.m4b"),
            file("/m/Music/Pratchett/Sourcery.m4b"),
            file("/m/Music/Other/Guards! Guards!.m4b"),
        ];
        for (t, part) in tracks.iter_mut().zip(["4", "3/41", "", "8"]) {
            t.series = "Discworld".into();
            t.series_part = part.into();
        }
        tracks[3].series = "DISCWORLD ".into();
        let books = books(&tracks);
        let key = books[0].series.clone().unwrap().key;
        assert!(books
            .iter()
            .all(|b| b.series.as_ref().unwrap().name == "Discworld"));
        let titles: Vec<_> = series_books(&books, &key)
            .iter()
            .map(|b| b.title.clone())
            .collect();
        assert_eq!(
            titles,
            ["Equal Rites", "Mort", "Guards! Guards!", "Sourcery"],
            "case and spaces fold; untagged last"
        );
        assert_eq!(part_of("2.5"), Some(2500));
        assert_eq!(part_of("Book 10"), Some(10_000));
        assert_eq!(part_of("1,5"), Some(1500));
        assert_eq!(part_of("x"), None);
    }

    #[test]
    fn a_series_spelled_or_tagged_differently_stays_one() {
        // Y2Reborn #369: four of five books stood in the series.
        let mut tracks = vec![
            file("/m/Audiobooks/The Hunger Games.m4b"),
            file("/m/Audiobooks/Catching Fire.m4b"),
            file("/m/Audiobooks/Mockingjay.m4b"),
            file("/m/Audiobooks/Ballad.m4b"),
            file("/m/Audiobooks/Hunger Games/Sunrise on the Reaping/01.mp3"),
        ];
        for (t, name) in tracks.iter_mut().zip([
            "The Hunger Games",
            "Hunger Games Series",
            "The Hunger Games",
            "The Hunger Games, Book 4",
        ]) {
            t.series = name.into();
        }
        let books = books(&tracks);
        for b in &books {
            let name = series_of(&books, &b.title);
            assert_eq!(name.as_deref(), Some("The Hunger Games"), "{}", b.title);
        }
        assert_eq!(series_key("The Expanse #3"), ("expanse".into(), Some(3000)));
        // A number or a word that is the name itself stays.
        assert_eq!(series_key("Area 51").0, "area 51");
        assert_eq!(series_key("The Saga").0, "saga");
        assert_eq!(series_key("Book 5").0, "book 5");
        assert_ne!(series_key("Mistborn").0, series_key("Mistborn Era 2").0);
    }

    #[test]
    fn a_book_with_only_a_picture_in_its_folder_has_a_cover_to_look_for() {
        // Y2Linux #215.
        let mut tracks = vec![
            file("/m/Audiobooks/Momo/01.mp3"),
            file("/m/Audiobooks/Momo/02.mp3"),
        ];
        assert_eq!(books(&tracks)[0].art, Some(0));
        tracks[1].artwork = true;
        assert_eq!(books(&tracks)[0].art, Some(1), "a picture in a file first");
        assert_eq!(better_cover(&tracks, Some(0), Some(1)), Some(1));
        assert_eq!(better_cover(&tracks, Some(0), None), Some(0));
        assert_eq!(better_cover(&tracks, None, Some(0)), Some(0));
    }
}
