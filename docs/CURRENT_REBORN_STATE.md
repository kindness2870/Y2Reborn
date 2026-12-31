# Current Reborn state

**1.0 Beta 10.4.5**, 31 December 2026 (`baseline-372`, Y2Reborn `52df1b66`). Reborn ships with Y2Linux under one version
number. This page is rewritten at every release. Older versions: [changelog](https://github.com/SchulzCode/Y2Linux/blob/main/docs/CHANGELOG.md). The system underneath:
[current platform state](https://github.com/SchulzCode/Y2Linux/blob/main/docs/CURRENT_PLATFORM_STATE.md).

## What is there

| Area | State |
| --- | --- |
| Library | Music from Internal Storage and the SD card, quick scan at every start, up to 120,000 songs. Artists, albums, songs, genres, folders, search, playlists, Favorites, Recently Added, Recently Played, Most Played |
| Playback | FLAC, ALAC, MP3, AAC, Opus, Vorbis, WAV, AIFF, APE, WavPack through FFmpeg 9.0.3. Gapless, crossfade, Up Next, sleep timer. Lyrics from files, tags and, when turned on, LRCLIB; play from a line ([how](lyrics.md)) |
| Sound | Equalizer and headphone profile for each output, ReplayGain, balance, three headphone levels, safe-volume warning. Output is 16-bit at 44.1 kHz |
| Shelves | Videos, audiobooks and podcasts from storage, each with a start page, folders and places ([how](ui/REBORN-UNIFIED-BROWSING-PLAN.md)) |
| For You | Mixes from the listener's own plays, Start Mix, Keep Playing; suggestions for music that is not there are built and wait for a source ([how](ui/REBORN-FOR-YOU-PLAN.md)) |
| Radio | Internet radio, FM on units that receive it |
| Services | Last.fm with an offline queue, Wi-Fi Share, error reports, update notices |
| Home | Thirteen places the owner can hide and order; Now Playing last |
| Apps | A drawer on holding Back on Home, Get Apps, Manage ([store](APP-STORE.md)) |
| Looks | Reborn, Reborn Light and 14 shipped skins; more through Get Skins ([store](SKIN-STORE.md), [format](skins.md)) |
| Settings | Nine places, each with a panel beside it ([map](ui/REBORN-SETTINGS-MAP.md)) |
| Controls | Button layouts for menus, Now Playing and the dark screen ([design](ui/REBORN-BUTTON-MAPPER.md)); wheel speed ([measurements](ui/REBORN-WHEEL-CADENCE.md)) |

What 1.0 contains and what waits: [feature baseline](https://github.com/SchulzCode/Y2Linux/blob/main/docs/FEATURE-BASELINE.md).

## Known problems

- Full release dates are not used for sorting ([#255](https://github.com/SchulzCode/Y2Reborn/issues/255)).
- HLS-only stations don't play ([Y2Linux #137](https://github.com/SchulzCode/Y2Linux/issues/137)).
- A film's sound track and subtitles can't be chosen ([#313](https://github.com/SchulzCode/Y2Reborn/issues/313)).
- Hebrew and other right-to-left text is not supported ([#293](https://github.com/SchulzCode/Y2Reborn/issues/293)).
- AirPods Pro can drop the connection for a moment after a pause of about 20 seconds.

## Not tried on a player

- The new Lyrics page with the wheel turned by hand, with lyrics without times, from a button and in other skins.
- For You with weeks of real listening, and with a large library that has poor tags.
- Suggestions for music that is not on the player: Last.fm refuses the key ([plan](ui/REBORN-FOR-YOU-PLAN.md)).
- Update and Update All in the app drawer with a real update; more than one page of apps.
- Holding the real Back button on Home for the drawer was not part of the release check.
- The skin engine's newer parts (turning, sprite sheets, bar fills) were checked in previews when they were built.
