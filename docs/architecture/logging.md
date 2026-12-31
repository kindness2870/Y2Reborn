# Logging: what Reborn writes down

The rules are the same as the platform's ([Y2Linux docs/LOGGING.md](https://github.com/SchulzCode/Y2Linux/blob/main/docs/LOGGING.md)).
Reborn logs through `reborn-observability`: `emit` for an event, `add`/`gauge` for a counter, `health_set` for a
part's state, `incident` for something the owner heard or saw. A name that is not in `SUBSYSTEMS` or `METRICS` is
thrown away, so `crates/reborn-observability/tests/names.rs` reads the code and fails on an unknown name, on a
subsystem that never logs, and on one without a line in the table below.

- An event over 4 KiB loses its largest fields, not all of them; `truncated` names what went.
- Equal events are written ten times in ten seconds; the next one says how many were `suppressed`.
- FFmpeg's messages are written once a file; `library_log_repeated` counts the repeats.
- `Runtime::fail` is for Reborn's own failures, `Runtime::refused` for something the owner asked for that did not
  work. Both add the screen and the last action by name.
- Never a title, file name, network, headset name or address. An error text with a path loses the path.

| Subsystem | What it answers |
| --- | --- |
| `core` | A panic, what the last session left behind |
| `startup` | When the first frame showed and input was open |
| `ui` | An action that failed, a skin that was refused or held back |
| `graphics` | Presentation failures; `slow_screen`: a screen with ten slow frames or more |
| `input` | Lost input devices |
| `media` | A file that does not open or decode |
| `ffmpeg` | The library's own messages, once a file |
| `playback` | Start, stop, a track that failed |
| `sleep_timer` | When it was set and what it did |
| `audio` | The output opened, changed or failed |
| `alsa` | Breaks (`xrun`) and recoveries with the buffer |
| `bluetooth` | Requests, links and lost headsets |
| `avrcp` | A headset's button that could not be carried out |
| `update` | Checks, downloads and results |
| `wifi` | Requests and what the network answered |
| `library` | What the catalogue could not do |
| `scanner` | A scan's result, refused folders |
| `database` | Failed operations; `slow_query` over one second, by the kind of command |
| `storage` | Cards and Internal Storage coming and going |
| `power` | Screen, sleep and wake |
| `control` | The local control socket |
| `diagnostics` | `incident`, `marked_by_owner`, health with what is not well |
| `radio` | Stations started, reconnecting, failed with the server's answer |
| `clock` | Time set or corrected |
| `platform` | Platform tasks that failed, by name |
| `lastfm` | The account's requests |
| `scrobble` | Songs handed in or kept, never which |
| `books` | Marks and positions that could not be kept |
| `video` | Refused films, decoder, drift |
| `apps` | Installs, and why one failed |
| `skins` | Downloads and removals, and why one failed |
| `lyrics` | Why a song's lyrics could not be read |
| `playlists` | A playlist that could not be read or written |
| `files` | A file that could not be deleted (the errno) |

Covers have counters instead (`artwork_missing`, `artwork_uploads`): most files without a cover simply have none.

**Three breaks in a minute** are an incident: codec, output, signal, buffer, load, memory pressure and the last 30
seconds of events go to `incident-last.json`, and the platform sends one report about it a release
(`audio_dropout`).
