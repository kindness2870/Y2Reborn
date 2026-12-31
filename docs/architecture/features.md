# How the newer features work

Notes for developers: which code owns a feature, and the decisions that are easy to miss. "Host only" and "tried on a
player" are from the time a part was built. What the player offers its owner is in the [readme](../../readme.md); every
setting is in the [settings map](../ui/REBORN-SETTINGS-MAP.md).

## Apps, Skins and Settings redesign (Beta 10)

- **Drawer**: pages of eight (top row, bottom row, next page), the listener's order (`Settings::app_order`, Move), a
  menu on hold, updates marked, apps on a storage dimmed, Manage (`apps_page::manage`: Update All, Start Screen,
  Couldn't Be Used). Apps is no longer on Home (`home::HOME_PLACES`); an older Reborn shows it again. The command
  App Drawer opens it from any button; Home says once where the apps are (`Settings::knows_drawer`). `views_apps`
  draws the store, an app's page and Manage in every skin's colours.
- **Update All** (`runtime/app_store.rs`): one after another; an update that asks for more than was granted is left out
  and has its own row.
- **Settings**: nine places (`pages::PLACES`) with a panel beside them (`views_places`); pages of at most five rows.
  The settings pages under them stand in the same two halves (`views_places::halves`). Skins and Home & Lists are places; Battery is part of Display & Battery. Keys and filters are unchanged.
- **Skins**: a gallery with pictures (`views_store::gallery`, `Ui::skin_pictures`, `skin-pictures/`).

## Apps: drawer, store, opening and coming back (Beta 9.3.80; the drawer and Manage changed since, above)

- **Drawer** (`crates/reborn-ui/src/app_drawer.rs`): filter "apps:drawer" on `Screen::SettingsSystem`, two rows gliding
  sideways: Reborn, the installed apps, Get Apps, All Apps. Holding Back on Home opens it; Back or holding Back leaves;
  holding Select shows an app's page. Icons are thumbnails (`Art::Logo { icon: true }`, `art::round_icon`); without one, a
  colour and the first letter. All colours come from the skin.
- **Opening** (`Ui::start_launch`): the tile grows into the app's page for 420 ms, then `launched()` stops drawing and the
  session's `y2-curtain` keeps the last picture until the app has drawn.
- **Coming back** (`runtime/apps.rs`, `main_loop.rs`): `Y2_SESSION_APPS` opens the drawer on the app that was left; no
  fade from a boot screen; for 10 s a cable that shows up is not news (`cable_known_until`).
- **Store** (`crates/reborn-store/src/apps.rs`, [APP-STORE.md](../APP-STORE.md)): signed list, permissions before Install,
  apps taken back are not opened. Opened empty; the example apps are in Y2Linux's `sdk/`.
- Tried on the developer's player in Reborn's own look; the skins as previews only (`46g-drawer` … `46j-drawer-new`).

## Settings v2: eight places that say what they hold, every setting explained

- **Tree** ([map](../ui/REBORN-SETTINGS-MAP.md), [plan](../ui/REBORN-SETTINGS-V2-PLAN.md)): Bluetooth (› Sound Quality =
  `Screen::Bluetooth` + `pages::BT_CODECS`, the codec rows out of the service menu), Wi-Fi, Sound (a plain
  `group_page`; Output a row with the codec), Display & Skin (Brightness, Screen Off After, Skin, Smooth Scrolling),
  Buttons & Wheel (`Screen::Customize` without a filter: Buttons, Hold Time, Wheel Click, Haptics, Lists Wrap
  Around), Library (Home Menu and Browsing first; Browsing without Smooth Scrolling and Wrap Around), Battery
  (`Screen::Battery`: facts + Battery Saver, whose picker keeps `SettingsDisplay` + "battery_saver"), System (Name
  out of About, Date & Time with Time Zone as its first row). No new `Screen` value.
- **Words** (`settings_help.rs`): `HELP` (key, a `*` suffix for prefixes; hint; longer text), `explained(m)` (the
  screens whose focused row's hint `pages::page` puts in `status` when the page has none), `more` (longer text or
  hint + "Out of the box: …"; `None` for places and links), `restore` (the default's effect while it differs).
  `customize::hint` is gone (`customize::default_name` names a picker's default).
- **Hold Select** (`open_context` → `Ui::open_more`): `Screen::ValueDetail` "label\x1ftext" with `Ui::more_about`
  (not saved); `rows.rs` adds `more_restore` while `restorable`; `views_system::value_detail` draws the buttons
  in a row; `selects` "more_restore" restores, goes back and flashes.
- **Path title**: `screens::screen_title` = "Parent › Title" when the last history frame and the screen are both
  `in_settings` (not the root); `status_bar` drops the parent where `text::width` exceeds the room; the
  ValueDetail page takes its page's title. Root, Display & Skin and Output draw the hint (`ROOT_HINT` one line).
- Host only (previews 20–51n, Classic skin checked): nothing tried on a player.

## Skin engine: turning, sprite sheets, bar fills, screen and volume conditions, icons, gliding lists

- **Turning** (#186): `angle` + `origin` on any element but `list`/`native` (`skin::Turn` on `Node`); `draw::turn`
  rewrites the element's quads as `Warp`s (the renderer's perspective quad, Cover Flow's), so text, pictures, covers
  and bars turn. `art` with `radius` above 32 rounds with the largest inverse corner scaled (`Canvas::round_off_any`):
  half the size is a circle. Radial lists were not built (a layout engine of their own).
- **Sprite sheets** (#141): `image` `frames` (2–64) and `fps` (0.5–15); `El::Picture::frames`, the frame from a clock
  since the first draw. A frame that drew one sets `Canvas::animated` → `Ui::skin_animated` → `animating()` (calm
  rate, as the wave), cleared on the next frame without one.
- **Bar fills** (#140): `fill_mode` `stretch` | `reveal` (source cropped with the value) | `tile` (repeated at the
  picture's shape scaled to the bar's thickness, last one cut); `draw::fill_picture`. `slice` is then the track's only.
- **Conditions** (#143): `screen_<layout>` (`Flag::Screen`, any of `layout_keys` of the screen under the drawing,
  overlays included: `Scene::keys`), `volume_wheel` / `volume_buttons` (`Ui::volume_wheel`, set in `Ui::action` for
  each `AdjustVolume`).
- **Icons** (#164): manifest `icons` (icon name → picture) used by `icon` and `indicators`, tinted like the icon;
  picture `no_cover` for `art` `current` without a cover. Cover Flow's tiles and Reborn's own drawing keep theirs.
- **Gliding lists** (#114): a skin list draws one row more on each side and marks `Moving::Rows` (strict clipping
  while moving) and the whole focused row as `Moving::Focus` layer 2 (3 in sheets), which `motion::apply` never eases:
  it lands at once and only keeps still while the rows scroll (9.3.45: in 9.3.44 the highlight alone glided ≈125 ms,
  so the row left looked still selected and the new row's light text sat on the plain background);
  `skinned` runs `motion::apply` with only those marks (a `native` part's marks are dropped). Setting
  `smooth_scrolling` (Display & Skin › Smooth Scrolling, default on) turns every list and highlight glide off,
  Reborn's own too. Previews: `16b-volume-wheel-home`; examples Ember (turn), Poster (`screen_now_playing`), Console
  (sprite, tile, reveal, volume by input, icon, no_cover). Host only: nothing tried on a player.
- **Shipped skins** use them where they fit (`tools/assets/build_skins.py`, Classic by hand): iPod family volume in the
  progress bar's place on Now Playing (`ipod_volume`), Winamp no volume line on Now Playing, Cassette reels /
  Terminal cursor / Pixel Quest arrow / Bunny Bow sparkles / Gilded Grove fireflies as sprite sheets while playing,
  Terminal `tile` and Neon `reveal` bars, pixel `icons` in Pixel Quest and Bunny Bow.

## The player's name (#217)

System › About › **Name** shows the name cars, phones and headphones list the player by and opens the keyboard
(`Purpose::DeviceName`, up to 32 bytes, `keyboard::DEVICE_NAME_MAX_BYTES` = `radiod::NAME_MAX_BYTES`). Save sends
`Effect::BluetoothName` → `bluetooth::Command::Name` → the radio daemon's `DeviceName`, which sets BlueZ's adapter
Alias (kept by BlueZ across restarts and updates); an empty name puts back Y2Linux. The row shows the daemon's
`State.bluetooth.name`, so a platform without renaming shows no row. A search's hint names the player.

## Equalizer per output (#222)

The speaker, the headphone jack and each Bluetooth device (by address) keep their own equalizer: preset, Custom
bands and headphone profile. `reborn_core::output_eq`: the four `eq_*` fields of `Settings` stay the equalizer that
plays and now belong to `Settings::eq_output` (`EqOutput::{Speaker, Jack, Bluetooth { address, name }}`, the
name in memory only: it is often personal); the others wait in `Settings::output_eqs` (`OutputEq`, most recently used first, at most `MAX_OUTPUT_EQS` = 32, the bound
proposed for per-device codecs). `Settings::follow_output_eq` swaps them: the one playing goes into the list, the
new output's comes out; an output heard for the first time keeps what was playing, so an update changes no sound
(an older session has no `eq_output`; its first output takes the equalizer it had). Everything that reads or
changes the equalizer (the DSP in `load`, the Equalizer pages and curve, Sound's row, the Now Playing icon, the skin
flag, the EQ effects) is unchanged.

The runtime works out the output (`Runtime::eq_output`: Bluetooth, else the speaker while `speaker_route`, else the
jack; the name from `Runtime::bt_name`) and calls `Runtime::follow_output_eq` wherever it can change: `load` (so
what plays always matches; a louder equalizer fades in through `dsp_rise_fades`), `switch` (paused: the held
stream is released when the equalizer changed, as `reload_dsp` does), `jack_changed`, `bluetooth_peer_lost`,
`on_set_speaker`, the start and Reset Settings (which forgets every output's equalizer). Event
`eq_follows_output`. The Equalizer's title names the output ("Equalizer · AirPods Pro", `screen_title`, so skins
get it too). `Settings::sanitize_eq` checks every stored equalizer at `restore` and in `recover_settings` (≤ 8
bands, profiles as `eq::sanitize_stored`, each output once); recovery keeps or drops `output_eqs` as one key. No
switch and no row (settings map: still set once, once per output). Preview 28d-equalizer-bluetooth. Host only:
nothing was tried on a player, Bluetooth switching not at all.

## Playing a group of songs, in one place; Recently Added, Recently Played, Most Played (#163, #109, #158)

`play_options` (reborn-ui) owns every way a group of songs is played: the header rows (`header_rows`: Play All and
Shuffle All on an album, Songs and its lists, a genre's songs; Play All on an artist's page; Shuffle All on a folder
and a genre's albums), the hold-Select menu for a group's row, an album's or artist's page and a playlist (`menu`,
keys `group_*`, `collection_*`, `pl_*`), and what each choice starts (`Ui::play_choice`, `Ui::play_page`). Before,
those rows, menus and `PlayCollection` effects were built separately in seven files. Songs gains Play All and
Shuffle All (#163); the rows have no letter, so fast scrolling steps over them.

Music lists **Recently Added** (the last to come first, `play_stats::recently_added`, by `Track::arrival`: the scan that
first found the file, `reborn-library/src/arrival.rs`; the file's date among those that came together or before that was kept), **Recently Played** and
**Most Played** (100 songs each) as Songs with a filter (`recent:added`, `recent:played`, `most:played`). A play
counts by the scrobbling rule (`scrobble::Tracker`, half the song or 4 minutes heard), now with or without Last.fm and
for untagged songs too (`Counted::play` is `None` for those, so they are not scrobbled). `play_stats::PlayStats`
keeps each song's play count and last play as a sequence number by path (a rescan keeps it, at most 5 000 songs),
saved to `state/play-stats.json` at each counted play; the catalog's stamp carries its generation.

## Emoji and symbols in titles and names (#213)

Text lookup is exact face → fallback page → the runtime fallback fonts → U+FFFD. The fonts
(`reborn_graphics::FallbackFont`, each memory-mapped on first need, each optional) are Noto Sans CJK, Noto Emoji
(monochrome, with its sequence ligatures), Noto Sans Symbols and Noto Sans Symbols 2, from the Y2Linux packages
`y2-font-noto-{cjk,emoji,symbols,symbols2}` (`REBORN_{CJK,EMOJI,SYMBOLS,SYMBOLS2}_FONT` override the paths). A
character shown as text asks CJK, Symbols, Symbols 2, then Emoji; an emoji presentation (Emoji_Presentation, U+FE0F,
a ZWJ sequence, skin tone, flag or keycap) asks Emoji first.

Text is measured, cut, wrapped and drawn by display cluster (`reborn-ui/src/clusters.rs`, extended grapheme
clusters; Latin, Greek, Cyrillic, kana, Han and Hangul syllables keep a per-character fast path): `text::fit` and
`wrap` never cut inside an emoji sequence, and the keyboard's Delete removes a whole cluster. A cluster of several
characters is composed (NFC: macOS's "e" + U+0301 is the pages' "é") and otherwise shaped with rustybuzz by the first
font that has all its characters (`glyph_cache::shape`, cached per cluster), so the font's own ligatures draw ZWJ
families, flags, keycaps and skin tones as one glyph. Format characters (ZWJ, selectors, soft hyphen, bidi marks)
draw nothing. Runtime glyphs are cached by font and glyph id. Preview states `77m`–`77p`.

## Lyrics (PR #126 by Lord-Funion, merged 2026-11-17; embedded lyrics added)

Now Playing → Lyrics (second row, songs only; also a button command): a `.lrc` file beside the song,
else the lyrics in the song's tags (`reborn_media::embedded_lyrics`, C `rb_media_lyrics_file`: ID3
USLT, Vorbis/FLAC LYRICS or UNSYNCEDLYRICS, MP4 ©lyr; header only). Timed lyrics follow the audio
position, and the wheel picks a line that Select plays from (`Effect::SeekTo`); untimed tag lyrics
(`Lyrics::synced == false`) are plain text the wheel scrolls. The page wears the cover's colour, as Now Playing does. See
the [guide](../lyrics.md).
