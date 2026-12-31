//! What For You asks Last.fm: which artists and songs are alike, an artist's best known songs and
//! albums, and the listener's own older plays. No account is needed but for the last.
use super::{Client, Error, INVALID_PARAMETERS};
use reborn_core::{
    listening::Song,
    recommend::outside::{Answer, Ask, Named},
};
use serde_json::Value;

/// Similar artists and songs asked for, and best known ones.
const ALIKE: u32 = 40;
const BEST: u32 = 12;
/// Plays in one page of the listener's history.
pub const PAGE: u32 = 200;

impl Client {
    pub fn ask(&self, ask: &Ask) -> Result<Answer, Error> {
        let artist = |name: &String| ("artist".to_owned(), name.clone());
        let (method, mut params, limit) = match ask {
            Ask::SimilarArtists(a) => ("artist.getSimilar", vec![artist(a)], ALIKE),
            Ask::TopSongs(a) => ("artist.getTopTracks", vec![artist(a)], BEST),
            Ask::TopAlbums(a) => ("artist.getTopAlbums", vec![artist(a)], BEST),
            Ask::SimilarSongs { artist: a, title } => (
                "track.getSimilar",
                vec![artist(a), ("track".to_owned(), title.clone())],
                ALIKE,
            ),
        };
        params.push(("autocorrect".into(), "1".into()));
        params.push(("limit".into(), limit.to_string()));
        match self.call(method, params) {
            Ok(reply) => Ok(answer(ask, &reply)),
            // A name Last.fm does not know: that is an answer too, and not asked again soon.
            Err(Error::Refused(INVALID_PARAMETERS, _)) => Ok(Answer::default()),
            Err(e) => Err(e),
        }
    }

    /// One page of `user`'s plays up to `until`, newest first, and how many pages there are.
    pub fn recent(
        &self,
        user: &str,
        page: u32,
        until: Option<i64>,
    ) -> Result<(Vec<(Song, i64)>, u32), Error> {
        let mut params = vec![
            ("user".into(), user.to_owned()),
            ("limit".into(), PAGE.to_string()),
            ("page".into(), page.to_string()),
        ];
        if let Some(until) = until {
            params.push(("to".into(), until.to_string()));
        }
        let reply = self.call("user.getRecentTracks", params)?;
        let recent = reply.get("recenttracks");
        let pages = recent
            .and_then(|r| r.get("@attr")?.get("totalPages"))
            .and_then(number)
            .unwrap_or(0.) as u32;
        let plays = recent.and_then(|r| r.get("track")).map(list);
        Ok((
            plays.unwrap_or(&[]).iter().filter_map(play).collect(),
            pages,
        ))
    }
}

/// Last.fm gives a list of one as the thing itself.
fn list(value: &Value) -> &[Value] {
    match value {
        Value::Array(list) => list,
        Value::Object(_) => std::slice::from_ref(value),
        _ => &[],
    }
}
/// Numbers come as numbers or as text.
fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_str()?.parse().ok())
}
fn text<'a>(value: &'a Value, name: &str) -> Option<&'a str> {
    value.get(name)?.as_str().filter(|t| !t.is_empty())
}

fn answer(ask: &Ask, reply: &Value) -> Answer {
    let (outer, inner) = match ask {
        Ask::SimilarArtists(_) => ("similarartists", "artist"),
        Ask::TopSongs(_) => ("toptracks", "track"),
        Ask::TopAlbums(_) => ("topalbums", "album"),
        Ask::SimilarSongs { .. } => ("similartracks", "track"),
    };
    let entries = reply.get(outer).and_then(|o| o.get(inner)).map(list);
    let names = entries
        .unwrap_or(&[])
        .iter()
        .enumerate()
        .filter_map(|(place, entry)| {
            let name = text(entry, "name")?.to_owned();
            let score = match entry.get("match").and_then(number) {
                Some(score) => score as f32,
                None => 1. / (1. + 0.15 * place as f32),
            };
            let (artist, name) = match entry.get("artist") {
                Some(artist) => (text(artist, "name")?.to_owned(), name),
                None => (name, String::new()),
            };
            Some(Named {
                artist,
                name,
                score: score.clamp(0., 1.),
                url: text(entry, "url")
                    .filter(|url| url.starts_with("https://www.last.fm/"))
                    .unwrap_or("")
                    .to_owned(),
            })
        })
        .collect();
    Answer { names }
}

/// A play; the song playing right now has no date and is none yet.
fn play(entry: &Value) -> Option<(Song, i64)> {
    let at = entry.get("date")?.get("uts").and_then(number)? as i64;
    let named = |key: &str| {
        let value = entry.get(key)?;
        text(value, "#text").or_else(|| text(value, "name"))
    };
    let song = Song {
        artist: named("artist")?.to_owned(),
        title: text(entry, "name")?.to_owned(),
        album: named("album").unwrap_or("").to_owned(),
        ..Song::default()
    };
    (at > 0).then_some((song, at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn answers_are_read_with_their_scores() {
        let alike = json!({"similarartists": {"artist": [
            {"name": "Limp Bizkit", "match": "0.8", "url": "https://www.last.fm/music/Limp+Bizkit"},
            {"name": "", "match": "1"},
            {"name": "Korn", "match": 0.5, "url": "http://elsewhere.example/"}
        ]}});
        let ask = Ask::SimilarArtists("Linkin Park".into());
        let names = answer(&ask, &alike).names;
        assert_eq!(names.len(), 2);
        assert_eq!(
            (names[0].artist.as_str(), names[0].score),
            ("Limp Bizkit", 0.8)
        );
        assert!(names[0].url.ends_with("Limp+Bizkit") && names[1].url.is_empty());
        // One entry comes without a list.
        let best = json!({"toptracks": {"track":
            {"name": "Numb", "artist": {"name": "Linkin Park"}, "playcount": "5"}}});
        let names = answer(&Ask::TopSongs("Linkin Park".into()), &best).names;
        assert_eq!((names[0].name.as_str(), names[0].score), ("Numb", 1.));
        assert!(answer(&ask, &json!({"surprise": 1})).names.is_empty());
    }

    #[test]
    fn plays_need_a_date_a_song_and_an_artist() {
        let entry = json!({"artist": {"#text": "A"}, "album": {"#text": ""}, "name": "T",
            "date": {"uts": "1700000000"}});
        let (song, at) = play(&entry).unwrap();
        assert_eq!(
            (song.artist.as_str(), song.title.as_str(), at),
            ("A", "T", 1_700_000_000)
        );
        let now = json!({"artist": {"#text": "A"}, "name": "T", "@attr": {"nowplaying": "true"}});
        assert!(play(&now).is_none());
    }
}
