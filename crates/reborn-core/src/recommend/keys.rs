//! When two names mean the same thing: a tag, a scrobble and Last.fm rarely spell a song alike.
//! A key that wrongly joins two versions only hides a suggestion; one that wrongly parts them
//! suggests a song the listener has. So versions are joined.
use crate::{sort::fold, split_artists};

/// Words in a bracket, or after " - ", that name a version and not the song.
const VERSION: [&str; 26] = [
    "remaster",
    "remastered",
    "live",
    "version",
    "edit",
    "mix",
    "remix",
    "feat",
    "ft",
    "featuring",
    "with",
    "explicit",
    "clean",
    "deluxe",
    "anniversary",
    "bonus",
    "mono",
    "stereo",
    "expanded",
    "edition",
    "demo",
    "acoustic",
    "instrumental",
    "single",
    "ep",
    "soundtrack",
];

fn names_a_version(part: &str) -> bool {
    fold(part).split(' ').any(|word| VERSION.contains(&word))
}

/// `name` without what only says which version it is: "Numb (Live)", "Faint - 2023 Remaster",
/// "In the End [feat. X]". A bracket that belongs to the name stays.
fn plain(name: &str) -> &str {
    let mut name = name.trim();
    loop {
        let open = match name.chars().last() {
            Some(')') => name.rfind('('),
            Some(']') => name.rfind('['),
            _ => None,
        };
        let cut = open
            .filter(|&at| at > 0 && names_a_version(&name[at..]))
            .or_else(|| {
                name.rfind(" - ")
                    .filter(|&at| at > 0 && names_a_version(&name[at..]))
            })
            .or_else(|| guest(name));
        match cut {
            Some(at) if !name[..at].trim().is_empty() => name = name[..at].trim_end(),
            _ => return name,
        }
    }
}

/// Where " feat. X" without brackets begins.
fn guest(name: &str) -> Option<usize> {
    [" feat. ", " ft. ", " featuring "].iter().find_map(|mark| {
        name.as_bytes()
            .windows(mark.len())
            .position(|w| w.eq_ignore_ascii_case(mark.as_bytes()))
    })
}

fn joined(name: &str) -> String {
    let folded: Vec<String> = fold(name)
        .split(' ')
        .filter(|w| *w != "and" && !w.is_empty())
        .map(str::to_owned)
        .collect();
    if folded.is_empty() {
        // "!!!", "÷": nothing is left of it folded.
        name.trim().to_lowercase()
    } else {
        folded.concat()
    }
}

/// One artist's name (not a tag of several).
pub fn artist(name: &str) -> String {
    let key = joined(name);
    let folded = fold(name);
    match folded.strip_prefix("the ") {
        Some(rest) if !rest.is_empty() => joined(rest),
        _ => key,
    }
}
/// The first artist of a tag.
pub fn lead(tag: &str) -> &str {
    split_artists(tag).first().copied().unwrap_or("")
}
pub fn title(name: &str) -> String {
    joined(plain(name))
}
pub fn album(name: &str) -> String {
    joined(plain(name))
}

/// FNV-1a: the same on every build, as it is kept on disk.
pub fn hash(parts: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for byte in part.bytes().chain([0x1f]) {
            h = (h ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}
/// A song whatever its file, album or version: its first artist and its title.
pub fn work(artist_tag: &str, name: &str) -> u64 {
    hash(&[&artist(lead(artist_tag)), &title(name)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_spellings_are_one_song() {
        for other in [
            "Numb (Live)",
            "Numb - 2023 Remaster",
            "NUMB",
            "Numb [feat. Someone]",
            "Numb (Live) [Remastered 2011]",
            "Numb feat. Someone",
        ] {
            assert_eq!(title("Numb"), title(other), "{other}");
        }
        assert_ne!(title("Numb"), title("Numb (Encore)"));
        // A bracket, or a word, that is the name.
        assert_ne!(
            title("(I Can't Get No) Satisfaction"),
            title("Satisfaction")
        );
        assert_eq!(title("Live"), "live");
        assert_eq!(title("(Live)"), "live");
        assert_eq!(album("Meteora (Deluxe Edition)"), album("Meteora"));
        assert!(!album("Meteora 20th Anniversary Edition").is_empty());
    }

    #[test]
    fn artists_with_and_without_an_article_or_an_ampersand() {
        assert_eq!(artist("The Beatles"), artist("Beatles"));
        assert_eq!(artist("Simon & Garfunkel"), artist("Simon and Garfunkel"));
        assert_eq!(artist("Beyoncé"), artist("BEYONCE"));
        assert_ne!(artist("The The"), "");
        assert_ne!(artist("!!!"), artist("???"));
        assert_ne!(artist("米津玄師"), artist("宇多田ヒカル"));
        assert_eq!(
            work("Linkin Park;JAY-Z", "Numb"),
            work("linkin park", "NUMB (Live)")
        );
    }
}
