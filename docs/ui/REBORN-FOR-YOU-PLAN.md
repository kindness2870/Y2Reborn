# For You: recommendations from what you listen to

Approved by the owner on 2026-12-30 and built the same day (request: [#229](https://github.com/SchulzCode/Y2Reborn/issues/229)).
For listeners: [For You](https://github.com/SchulzCode/Y2Linux/blob/main/docs/FOR-YOU.md). This page says what is recorded, how lists are made, and what is ready for
Y2Wrapped.

## Decisions

1. Music on the player first; music that is not on it is a page of its own.
2. In the player before 1.0, marked **Early** in the feature baseline.
3. Learning is on from the start. It stays on the player and has a switch.
4. Suggestions from Last.fm are off until the listener turns them on. **They wait for a source**, see below.
5. Y2Wrapped comes later. What it needs is recorded from now on, because it can't be recorded afterwards.

## What is recorded

One row for each song that stops playing, **skipped ones too**, in `state/listening.db`. Facts only: what they mean is
decided when lists are made, so the rules can improve without losing the past.

| Recorded | What it is for |
| --- | --- |
| Song: file, artist, title, album, album artist, genre, year, length | Finding it again after it was moved; counting it after it was deleted |
| When it began (UTC) and the time zone | Old or recent taste; "your year", the busiest hour in local time |
| Where it began and stopped, how long it was heard, its length | Finished, left late or left at once |
| How it came up: in order, shuffle, picked, first of a collection, queued, again, resumed, imported | A picked song says more than one that came up |
| How it ended: finished, Next, Previous, another chosen, stopped | Only Next and "another chosen" are an opinion |
| Where it was played from, and that place's name | Shows whether mixes work; "your playlist of the year" |
| Sitting (a new one after 30 minutes) | Songs heard together belong together; the longest sitting |
| Seconds since the last press | A player nobody touches for hours says little about taste |
| Screen dark, Bluetooth, speaker, repeat one, sought back or forward, turned up, lyrics open | Small signs of attention; facts for Y2Wrapped |

Beside the plays: the heart set or removed, added to a playlist, Less Like This, and what was said about a suggestion.

**Not recorded:** places, names of headphones, search text, radio, podcasts, audiobooks, films.

At most 300,000 plays are kept. The file is separate from `library.db`, which can be made again; this one can't. A damaged
file is put aside, never deleted. An older Reborn ignores it. It is never part of an error report or an image
(`tools/production/privacy.py`), and it is not reachable over USB.

## How a list is made

1. **How much a song is liked.** Every play gives a value: a picked song that was finished counts most, an early skip counts
   against it. A run of three or more skips is a search and counts little. The same song many times in a day counts less each
   time, and so do songs after hours without a press. A heart adds, Less Like This takes away.
2. **Now and always.** Each value fades twice: half after 14 days (what you are into) and half after a year (what you love).
3. **Artists** get the average of their songs, held near neutral while there are few plays.
4. **What belongs together.** Artists heard in the same sitting or kept in the same playlist, the same genre (a rare genre
   says more), near years, and Last.fm's similar artists when suggestions are on.
5. **The list.** Drawn by weighted chance, the same all day. Four songs between two by one artist, at most three from an
   album, about 30 % rarely or never played.

| List | Rule |
| --- | --- |
| Daily Mix 1–4 | One for each group of artists heard together; from ten liked songs on |
| On Repeat | What was played most these weeks, 30 songs |
| Rediscover | Liked, not heard for 90 days |
| Not Played Yet | Never played, by artists and genres that are liked |
| Start Mix | 50 songs that go with a song, album, artist or genre |
| Keep Playing | Goes on with similar songs at the end of the queue (off at first) |

A list with fewer than five songs is not shown. Songs under 30 seconds (intros, skits) are in no list.

## Music that is not on the player

**Built, and hidden in Beta 10.4.** Since 1 December 2026 Last.fm answers questions only for API keys whose owner has Last.fm
Pro (error 33, "Pro Required"); sending plays stays free. Reborn's key has no Pro. The first real request on a player showed
it on 2026-12-30: thirteen reading methods tried, all refused. Two ways on, for the owner to choose:

- **Last.fm Pro** on the account that owns the key: add `"reads": true` to the key file of the build
  (`tools/production/build.py`), and the page, the switch and the import appear.
- **ListenBrainz** instead: free, open data, no key for similar artists. It answered from a computer the same day. It needs
  a new client and names looked up in MusicBrainz first, and it can't import Last.fm plays.

How it works once there is a source:

Last.fm is asked for artists, albums and songs similar to the 15 most liked artists and songs. What the library already
has is taken out by name, whatever its spelling, edition or guests. The page of a suggestion says **why** it is there, that
it **is not on this player**, and shows a code that opens it on Last.fm, where it can be heard or bought. **Add to
Wishlist** keeps it, and the wishlist marks what has since arrived.

- Asked only while the switch is on and Wi-Fi is connected: at most every three days, one question a second. Answers are kept
  for 30 days. Wi-Fi is never turned on or kept on for it.
- Sent: names of artists, albums and songs. Never the history.
- Last.fm's terms: not for commercial use, and "Powered by AudioScrobbler" stands on the page. Without the app key or without
  Last.fm, everything else works the same.

**Import from Last.fm** reads up to 20,000 scrobbles from before the first play recorded here, so a new player starts with
a taste. They count for less, since Last.fm does not know skips.

## Ready for Y2Wrapped

| Page of a year | From |
| --- | --- |
| Minutes, plays, different songs | `heard_ms`, rows, `songs` |
| Top songs, artists, albums, genres, decades | `songs` through `plays` |
| Busiest day and hour, longest streak of days | `at` and `zone_min` |
| Longest sitting | `session` |
| Most played in one day, most repeated | `at`, `began` |
| First song of the year, new artists | the first play of each |
| Most skipped, always finished | `ended`, `heard_ms`, `duration_ms` |
| Favorite playlist, how much came from mixes | `origin`, `origin_name` |
| Headphones, Bluetooth or speaker; day or night | `flags`, `at` |

Imported plays carry only artist, title, album and time, so minutes must be counted without them or named as an estimate.
A play from a time when the clock was unknown is dated once the clock is right, or keeps no date and can't be counted in a
year. Still open: the pages, a picture to share, and where the export is saved.

## Where it is in the code

| Part | File |
| --- | --- |
| What a play is | `crates/reborn-core/src/listening.rs` |
| Taste, mixes, suggestions (no files, no network) | `crates/reborn-core/src/recommend/` |
| The database | `crates/reborn-library/src/history.rs` |
| Questions to Last.fm | `crates/reborn-platform/src/lastfm/listen.rs` |
| Recording, the worker, asking | `app/reborn/src/for_you/` |
| Pages | `crates/reborn-ui/src/for_you.rs` |

A play is written by a worker when the song ends, and the worker finishes before sleep. Lists are made when For You opens
on a new day or with a changed library; until there are 200 plays, after every new play too.

## What still has to be learned

- Every value above is a starting value. Compare how often songs are skipped early in mixes and in Shuffle after some weeks
  of real listening.
- Libraries with poor tags depend on sittings and playlists. Reading tempo and timbre from the sound would help them, but
  costs battery; it waits until the mixes have been used.
