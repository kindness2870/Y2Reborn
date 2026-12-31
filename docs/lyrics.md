# Synchronized lyrics

On Now Playing press Select and choose **Lyrics**, or give a button the **Lyrics** command
([Button Mapper](ui/REBORN-BUTTON-MAPPER.md)). The page is Now Playing's reading side: the cover's colour, the line being
sung in white, and the song's time below. Reborn shows the lyrics of
the song playing: from a `.lrc` file beside it, or, without one, from the song's own tags. While
lyrics are shown and the music plays, the screen stays on, as it does for a film; paused, it turns
off after the usual time.

Place a UTF-8 `.lrc` file beside the local song, with the same base name:

```text
Music/Homeward.mp3
Music/Homeward.lrc
```

The reader checks `.lrc`, then `.LRC`, in that directory on Internal Storage or an available
SD-card source. Without a `.lrc` file it reads the lyrics stored in the song's tags (MP3 USLT, FLAC
and Ogg `LYRICS` or `UNSYNCEDLYRICS`, M4A lyrics). Tag lyrics with LRC timestamps follow the music
like a `.lrc` file; plain tag lyrics show as text you scroll with the wheel. Only with **Find
Lyrics Online** on does it look further ([below](#lyrics-from-online)). Radio retains its existing menu. This example uses original demonstration lyrics:

```lrc
[ar:Reborn original examples]
[ti:Homeward]
[offset:+250]
[00:02.00]A quiet street begins to glow
[00:05.000]The harbour wakes below
[00:08.00][00:29.50]We bring the long way home
[00:20.00]
```

Positive offsets advance all entries: `+250` makes the first line appear at 1.750 seconds.
Negative offsets delay them. The final valid offset applies to the entire file; adjusted times
below zero clamp to zero. Multiple timestamps repeat a line. Valid entries are sorted by time,
preserving file order for equal times; simultaneous lines share the accent. Before the first
timestamp no line is highlighted. The final line remains until the track changes. Empty timed
lines, and lines of only `♪`, are breaks: three dots fill until the words return.

The parser accepts integer minutes, two-digit seconds from 00–59, and optional one-, two- or
three-digit fractional seconds. UTF-8 BOM, LF/CRLF and Unicode text are supported. Metadata such
as `[ar:]`, `[ti:]` and `[al:]` is ignored; the header uses the playing song's title. Malformed
timestamps and untimed lines are ignored; a file without any timestamp shows as plain text. Invalid encoding or limits produce a readable error
without changing playback. Enhanced word timing and translation selection
are outside this implementation. Missing glyphs use the existing font fallback.

## Controls

| Input in Lyrics | Action |
| --- | --- |
| Wheel | Pick a line; the music plays on. Lyrics without times scroll |
| Centre | Play from the picked line (paused, the song moves there and stays paused). On an empty page with the button: turn on Find Lyrics Online |
| Centre held | **Wrong Lyrics**, for lyrics found online |
| Back | Let the picked line go; otherwise leave Lyrics |
| Play/Pause, Previous/Next, held seeks, volume | Existing global playback actions |

While a line is picked, the time line shows its time and a knob where Centre would jump to. After five
seconds without input the page returns to the line being sung. Track changes and seeking return the viewer to the audio
position. Paused lyrics remain at the paused position. Reduced UI motion skips scroll easing.
Close and reopen Lyrics to reload a sidecar edited while it was open.

Without lyrics the page says **No lyrics found** and what would help; with Find Lyrics Online off, a button turns it on
(for songs that can be asked about).

## Lyrics from online

**Settings → Music & Storage → Find Lyrics Online** (off at first): when you open Lyrics for a song that
brings none, the player asks [LRCLIB](https://lrclib.net), a free service without accounts. The song's
own `.lrc` file or tags always come first, and your music files are never changed.

- **What is sent:** the artist, title, album and length of that one song, and the name and version of
  Reborn. LRCLIB sees the internet address, as every website does.
- **When:** only while Lyrics is open and Wi-Fi is connected; never for audiobooks, podcasts, radio or
  songs without an artist and title. If the names as tagged are unknown, it asks once more without the
  album, then with the first artist only and the title without “(feat. …)”.
- **What is kept:** the answer, in `cache/lyrics` below Reborn's data folder, so it shows without Wi-Fi
  next time. A song LRCLIB doesn't know is asked about again after two weeks. **Clear Cache** removes
  all of it.
- **Wrong words:** hold **Select** in Lyrics → **Wrong Lyrics**. They don't come back until the cache is
  cleared.

LRCLIB allows about 90 questions a minute for one internet address; the player asks one to three times for a
song. When LRCLIB asks for a pause, the player keeps it (`crates/reborn-platform/src/lrclib.rs`).
The rights to lyrics stay with their owners; Reborn hosts none.

## Architecture and resource bounds

`reborn-core::lyrics` parses bytes and finds the active entry by binary search. A lazy application
worker uses the existing descriptor-based storage guard to open only regular sibling files.
It reads, parses and prepares wrapped rows in the background. One replaceable pending job and
one result bound the queue. Revision tokens reject results after navigation, track changes,
source replacement or cancellation.

The UI receives an immutable prepared document. Drawing performs no filesystem access, parsing
or paragraph layout. It selects visible rows by binary search and uses `AppModel.position_ms`,
the existing playback position, as the only lyric clock. Existing motion helpers animate the
presentation without advancing lyric timing. Changed lines, input, results and unsettled motion
request redraws. Normal playback never starts the reader until Lyrics is opened.

The cache covers only the displayed track and is cleared when Lyrics closes or its track/source
revision changes. Storage removal clears stale content. Sleep preparation cancels pending work
and waits for the active reader to release storage. FFmpeg and audio playback are unchanged.

Limits are 256 KiB of file bytes, 8,192 input lines, 4,096 bytes per input line, 4,096 timed
entries, 32 timestamps per input line and 256 KiB of expanded lyric text. Repeated timestamps
share parsed strings. Rows and entry centers are bounded by these limits; only visible rows are
drawn. These are resource bounds, not on-device memory or latency qualification.

Rows fade at both edges. While music plays the page is drawn once a second for its time line, which is flat for that
reason: Now Playing's wave would redraw all the time. The screen uses existing native fonts and skin colors, without
the cover's glow in a skin. It does not add
`{lyrics}`, change the skin compiler, or edit any of the shipped skins. Custom skins
use the ordinary native fallback in their existing colors.

## Verification and previews

```sh
cargo fmt --all -- --check
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
../Y2Linux/tools/development/platform-gate.sh
cargo run --bin reborn-lyrics-preview --locked --offline -- /tmp/lyrics-preview skins/classic
python3 tools/preview/render_previews.py /tmp/lyrics-preview
```

The [original fixture](../assets/fixtures/lyrics-original.lrc) supplies the production UI previews.
The contribution's host validation is in [PR #126](https://github.com/SchulzCode/Y2Reborn/pull/126).
