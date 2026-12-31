# Y2Reborn

Reborn is the music player that opens when you turn on an Innioasis Y2 running
[Y2Linux](https://github.com/SchulzCode/Y2Linux). Turn the click wheel slowly to pick a song, spin it to jump
between letters, or flip through album covers in Cover Flow.

<p align="center">
  <img src="docs/images/reborn-hero.png" alt="Reborn’s Home screen, Now Playing and Cover Flow" width="100%">
</p>

**[Try the interactive preview](https://schulzcode.github.io/Y2Reborn/)** ·
**[Browse skins](https://schulzcode.github.io/Y2Reborn/skins/)** ·
**[Browse apps](https://schulzcode.github.io/Y2Reborn/apps/)** ·
**[Download Y2Linux](https://github.com/SchulzCode/Y2Linux/releases/latest)**

## Reborn and Y2Linux

**Reborn comes with Y2Linux.** One download installs both, and they share a version number. Y2Linux replaces
the Y2’s stock Android system and handles the hardware, storage, wireless connections and updates. This
repository contains the player, the [website](site) and the two community stores.

- **First install** — Back up Internal Storage, check [supported hardware](https://github.com/SchulzCode/Y2Linux#supported-hardware)
  and read the [installation guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/INSTALL.md).
  Keep a copy of the Innioasis Y2 firmware package (v3.2.0 or v3.2.8). You’ll need its `system.img` for Wi-Fi, Bluetooth and FM.
- **Already running Y2Linux?** Connect to Wi-Fi and open **Settings → System → Software Update**.
- **Still deciding?** This is a public beta. Check the [known issues](https://github.com/SchulzCode/Y2Linux#known-issues)
  and [current state of Reborn](docs/CURRENT_REBORN_STATE.md) before you install.

## What it does

### Find an album and queue up the next one

Copy your music to Internal Storage or an SD card over USB. For a few new albums, you can also open
**Settings → Music & Storage → Wi-Fi Share** and transfer files from a browser on the same trusted network.
The connection is unencrypted. [How Wi-Fi Share works](https://github.com/SchulzCode/Y2Linux/blob/main/docs/WIFI-SHARE.md)

<p align="center">
  <img src="docs/images/reborn-browse.png" alt="The Music menu, an album’s track list and live search results" width="100%">
</p>

- Browse by artist, album, song or genre, or open **Folders** to see how you organised your files.
  Cover Flow and the album grid use embedded art or images such as `cover.jpg` and `folder.jpg`.
- **Search** updates as you type. Choose **See All** to expand the results for artists, albums, songs,
  playlists, podcasts or videos.
- Choose **Play Next** to hear a selection after the current song, or **Add to Queue** to put it at the end.
  Both work with songs, albums, artists, genres and folders. In **Up Next** you can reorder or remove tracks
  and look back at what you’ve played.
- Mark favourites with the heart, create playlists on the player or copy over `.m3u` and `.m3u8` files.
  Reborn saves edits back to the playlist file. **Delete…** asks for confirmation before removing a media file.

### Mixes from your own music

Open **Music → For You**. Reborn learns from what you play, finish and skip, and makes daily mixes, a list of
songs you haven't heard in a while and one of songs you never played. Hold **Select** on a song, album, artist or
genre and choose **Start Mix** for more that goes with it. What it learns stays on the player.
**[How For You works](https://github.com/SchulzCode/Y2Linux/blob/main/docs/FOR-YOU.md)**.

### Listen to an album all the way through

Use gapless playback for a live recording, or set a crossfade of up to 12 seconds. **Shuffle Albums** picks
the next album at random and keeps its tracks in order. You can also shuffle individual songs, repeat a
selection or set the sleep timer to fade out at the end of the queue.

- **Sound** — The five-band equalizer remembers separate settings for the headphone jack, speaker and each
  Bluetooth device. Choose from 48 AutoEq profiles or import a `ParametricEQ.txt` file. You can also adjust
  balance, headphone level and the DAC filter, or turn on **Normalize Volume** (ReplayGain).
- **Formats and output** — Reborn reads FLAC, ALAC, MP3, AAC, Opus, Vorbis, WAV, AIFF, APE and WavPack.
  For wired playback, Reborn converts other sample rates to 44.1 kHz. Bluetooth supports SBC, AAC and LDAC, with automatic
  selection and a codec preference under **Settings → Bluetooth → Sound Quality**.
- **[Lyrics](docs/lyrics.md)** — Hold **Select** on Now Playing and choose **Lyrics**. Pair `Song.flac` with
  `Song.lrc` in the same folder, or use embedded lyrics. Timed lines follow the music; turn the wheel to
  a line and press **Select** to play from it.
- **[Last.fm](https://github.com/SchulzCode/Y2Linux/blob/main/docs/LASTFM.md)** — Scan the QR code to sign in.
  Reborn queues plays offline and submits them when you reconnect.

### Radio, books, podcasts and video

<p align="center">
  <img src="docs/images/reborn-listen.png" alt="Internet radio, audiobook chapters and the Up Next queue" width="100%">
</p>

| To listen or watch | Where to start |
| --- | --- |
| Internet radio | Search radio-browser.info by country or genre, save favourite stations or bring your own `.m3u` or `.pls` station list. Reborn shows logos and track titles when available. |
| [FM radio](https://github.com/SchulzCode/Y2Linux/blob/main/docs/FM-RADIO.md) | Plug in wired headphones as an antenna and scan for stations. Reception depends on the Y2 revision. First-generation units pick up only noise. |
| [Audiobooks](https://github.com/SchulzCode/Y2Linux/blob/main/docs/AUDIOBOOKS.md) | Copy over an `.m4b` file or put each book in its own folder under `Audiobooks/`. Reborn remembers your chapter, position and speed (0.5× to 2×) for each book. |
| Podcasts | Put episodes in `Podcasts/` or set the genre to `Podcast`. Open **Continue** to pick up where you left off. |
| [Videos](https://github.com/SchulzCode/Y2Linux/blob/main/docs/VIDEO.md) | Try a 640×360 MP4 with H.264 video and AAC audio. Add a matching `.srt` file for subtitles. Video playback is experimental. |

### Set up the wheel and Home screen

<p align="center">
  <img src="docs/images/reborn-settings.png" alt="Settings with a help panel, Sound and the Skins gallery" width="100%">
</p>

In **Settings**, highlight a setting to see what it does. Hold **Select** for more detail and **Restore Default**
where available. [All settings](docs/ui/REBORN-SETTINGS-MAP.md)

- **Home & Lists** lets you choose which shortcuts appear on Home, change their order, sort lists and switch Cover Flow on or off.
- **Buttons & Wheel** controls scrolling, clicks and haptics. Assign different actions to presses, holds and
  wheel turns in menus, on Now Playing and with the screen off. Save a layout or switch back to **Reborn Default**.

## Skins and the skin store

<p align="center">
  <img src="docs/images/reborn-skins.png" alt="Eight versions of Now Playing with different skins" width="100%">
</p>

Open **Settings → Skins** to preview the 14 bundled skins. **Get Skins** opens the
[community gallery](https://schulzcode.github.io/Y2Reborn/skins/). A skin changes how Reborn looks.
You can start with a name and five colours in `skin.json`, then add images, fonts or custom layouts.

1. Copy one of the [three examples](docs/skins.md) and try it in the player’s `Skins` folder. If Reborn
   greys it out, look for the reason beside its name.
2. Drop the folder or ZIP on [Submit a skin](https://schulzcode.github.io/Y2Reborn/skins/submit.html).
   Your browser checks the files locally. Save the ZIP it creates and attach it to the prefilled GitHub issue.
3. Automated checks render screenshots. A maintainer reviews the result and the sources of the artwork and fonts.
   Once published, the signed skin appears online and in **Get Skins**. [Skin store details](docs/SKIN-STORE.md)

## Apps and the app store

<p align="center">
  <img src="docs/images/reborn-apps.png" alt="The app drawer, Get Apps and Pinwork" width="100%">
</p>

Hold **Back** on Home and choose **Get Apps**. Try **Pinwork**, a music box game, or **Cartridge**, a Game Boy
emulator for games you supply. Review the permissions before installing. Press **Select** to launch an app
and hold **Back** to return. Only one program runs at a time, so music stops while you’re in an app.
Reborn keeps your queue and playback position.

### Can I sync my music from a server?

Beta 10.1 adds support for sync apps. There’s no sync app in **Get Apps** yet.
[Music Sync](https://github.com/SchulzCode/Y2Linux/tree/main/sdk/music-sync) is an example for developers
that copies playlists and starred tracks from a Subsonic server such as Navidrome.

With your permission, a sync app can add, replace and delete files in its own folder under `App Music/`
on Internal Storage or your SD card. Leave the app open while it syncs. The screen can turn off.
When you return to Reborn, your library updates. The music stays if you uninstall the app.

**Exit the app before removing the SD card.** Card removal during a sync hasn’t been tested on hardware.
[Beta 10.1 test results](https://github.com/SchulzCode/Y2Linux/blob/main/docs/validation/Y2-LINUX-1.0-BETA-10.1.md)

### Build an app

Apps run directly on Y2Linux. Its software development kit (SDK) handles tasks like reading the click wheel,
drawing menus and playing sounds. You can use those features without changing Reborn.

1. Follow the [Y2Linux SDK guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/APP-GUIDE.md)
   to build a C or C++ app and try it in the desktop simulator.
2. Publish the source on GitHub, GitLab or Codeberg and [submit your app](https://schulzcode.github.io/Y2Reborn/apps/submit.html).
3. Automated checks build and run the app. A maintainer reviews the source before the store rebuilds, signs
   and publishes it. [App store rules and permissions](docs/APP-STORE.md)

*The Reborn screenshots use sample music rendered by `reborn-preview`. The app screenshots come from a Y2.*

## Take part

- [Report a player bug](https://github.com/SchulzCode/Y2Reborn/issues/new/choose) with your version and the
  steps to reproduce it. You can send a report from **Settings → System → Error Reports**.
- For hardware, system updates or the SDK, [open a Y2Linux issue](https://github.com/SchulzCode/Y2Linux/issues/new/choose).
- To change Reborn, read [CONTRIBUTING.md](CONTRIBUTING.md). Until 1.0, the focus is on fixes and improvements
  to existing features. Get approval in an issue before submitting a pull request.

## How scrobbling stays safe

With QR sign-in, you enter your password on Last.fm’s website. The fallback sign-in sends it once over HTTPS.
Reborn never saves or logs the password. You can revoke access under **Settings → Applications** on Last.fm.

<details>
<summary>Session storage, requests and builds</summary>

Reborn keeps the session key in a root-only file under `/data/reborn/state`, outside USB storage, logs,
diagnostics and update images. The key lets Reborn scrobble without access to your password or email settings.
Requests use HTTPS with certificate checks and Last.fm signatures. The client passes the request body to
curl on standard input to keep credentials off the command line.

Y2Linux release builds install the app credentials in `/usr/share/reborn/lastfm-api.json`. Builds without
that file omit Last.fm. Register your own key for a fork.

See `crates/reborn-core/src/scrobble.rs` for play counting, `crates/reborn-platform/src/scrobble.rs` for
the offline queue, log and clock, and `crates/reborn-platform/src/lastfm.rs` for API requests. The player
integration lives in `app/reborn/src/scrobbling.rs` and QR rendering in `crates/reborn-ui/src/qr.rs`.

</details>

## Development

Clone [Y2Linux](https://github.com/SchulzCode/Y2Linux) alongside this repository before running the checks.
Reborn is written in Rust. It decodes media with FFmpeg, stores the library in SQLite and draws the interface
with OpenGL ES on the Y2’s GPU.

`rust-toolchain.toml` pins Rust **1.99.0** and the `armv7-unknown-linux-gnueabihf` target. Cargo dependencies
are vendored for offline builds. Host builds use `pkg-config` to find FFmpeg (`libavformat`, `libavcodec`,
`libavutil`, `libavfilter`, `libswresample`, `libswscale`), ALSA, D-Bus, SQLite, libdrm, GBM, EGL and GLES v2.
See the [coding standard](https://github.com/SchulzCode/Y2Linux/blob/main/docs/CODING-STANDARD.md).

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
../Y2Linux/tools/development/platform-gate.sh
```

With Python 3 and Pillow installed, render the Classic skin with sample data on your computer.

```sh
cargo run --release --bin reborn-preview -- OUT --skin skins/classic
python3 tools/preview/render_previews.py OUT --output PNG_DIR
```

For device builds, the Y2Linux Buildroot recipe
calls `tools/build/cross.sh` with the ARM toolchain, sysroot and libraries. Test display, audio and power
behaviour on a real Y2.

| Path | Contents |
| --- | --- |
| `app/reborn` | Player, `rebornctl`, `reborn-bench` and `reborn-preview` |
| `crates/` | Core state, UI, graphics, audio, media decoding, library, platform integration, control, store and diagnostics |
| `skins/` and `assets/` | Bundled skins, fonts, artwork and media test fixtures |
| `tools/` | Cross-compilation, preview rendering, asset generation and validation |
| `vendor/` | Cargo dependencies and checksums |
| [`docs/`](docs/README.md) | Player documentation |

On the Y2, Reborn keeps state in `/data/reborn` and reads media from `/media/internal/music` and `/media/sd`.

## Licence

Reborn uses the [MIT licence](LICENSE). Open Sans glyph data uses the [SIL Open Font Licence](assets/fonts/OpenSans-OFL.txt).
Keep firmware, keys, Bluetooth pairings and private device data out of this repository.
