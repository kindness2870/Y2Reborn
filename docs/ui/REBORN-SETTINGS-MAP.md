# Reborn settings map

> Where every setting lives (since 1.0 Beta 10; the plan is
> [REBORN-APPS-SKINS-SETTINGS-PLAN.md](REBORN-APPS-SKINS-SETTINGS-PLAN.md), Settings v2 before it
> [REBORN-SETTINGS-V2-PLAN.md](REBORN-SETTINGS-V2-PLAN.md)) and the rules for adding one. Code:
> `crates/reborn-ui/src/pages.rs` (`PLACES`, `settings`, `place`, `system_menu`, `library`, Sound, Display & Battery,
> Bluetooth's Sound Quality), `crates/reborn-ui/src/customize.rs` (Buttons & Wheel, Home & Lists, pickers),
> `crates/reborn-ui/src/views_places.rs` (the first page and its panel),
> `crates/reborn-ui/src/skin/halves.rs` (the same pages in every skin, made from its list),
> `crates/reborn-ui/src/settings_help.rs` (what every setting does: the line, the longer text, the default).

See also the [English UI writing guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/UI-WRITING.md).

## Before you add a setting

**First find the right place, then add the setting.** A new setting never goes "somewhere for now". Ask:

1. **Is it needed at all?** Prefer a good default to a setting (the project keeps Reborn free of feature
   creep; requests that only some people want belong to plugins later).
2. **Which question does it answer?** Pick the place below whose question it answers. If two seem to fit,
   take the one a listener would open first when looking for it.
3. **Does the page still fit one screen?** At most five rows on a page (Bluetooth's Sound Quality, which
   depends on the headphones, up to six; the root holds nine and scrolls by two). If a page
   would get a sixth, group related rows into a sub-page of their own with a name that says what is
   inside, rather than letting the page scroll.
4. **Name it by what it does, show its value.** The row's label says what changes ("Hold Time", not
   "Timing"); its value on the right says what it is now ("Normal", "2 buttons changed", not "On").
5. **Use the matching control.** On/off: a switch. Two named choices: Select steps them, the value shows
   which. Three or more: a picker page with a check mark on the current choice. A level or a time: a picker
   or a slider in the panel.
6. **Explain it.** Every settings row has an entry in `settings_help::HELP`: the line under its page
   (two lines at most, one on the root) and, where there is more to say, the longer text that holding Select
   on the row shows, with "Default" and Restore Default for a setting with a default
   (`settings_help::default_label`, `restore`). Pickers say what each choice means. The test
   `every_settings_row_is_explained` walks every page with every row in focus.
7. **Update this map** and the previews (`app/reborn/src/bin/reborn-preview.rs`) in the same change.

A session is saved with its screen: a new page is a sub-page (an existing screen plus a navigation filter,
as `Screen::Customize` with "browsing") unless older versions can read a new `Screen` value, so that
Restore Previous System does not throw the session away.

## The places

| Place | The question it answers |
| --- | --- |
| Bluetooth | Which headphones or speakers play, and how is music sent to them? |
| Wi-Fi | Which network is the player on? |
| Sound | How does the music sound, and where does it go? |
| Skins | How does everything look? |
| Home & Lists | What does Home show, and how are the lists sorted? |
| Music & Storage | Where is my music, how much room is left, where does my listening go? |
| Display & Battery | How bright is the screen, when does it turn off, and how do I make the battery last? |
| Buttons & Wheel | What do the buttons and the wheel do, and how do they feel? |
| System | The player itself: updates, the clock, reports, resets, about. |

What is opened often stands first; the last two are reached by scrolling. Apps are not a setting: everything
about them is in the app drawer (below).

## The tree

```
Settings                     (beside the places: what stands on the one in focus, with its values)
├ Bluetooth                  the switch, devices, Search for Devices · Sound Quality › · This Player's Name
│  └ Sound Quality           Codec Preference · each codec's Quality and Auto Rate the headphones offer
├ Wi-Fi                      networks, Other Network…
├ Sound                      Equalizer › · Normalize Volume · Balance › · Playback › · Output ›
│  ├ Playback                Gapless Playback · Crossfade › · Keep Playing
│  └ Output                  Headphone Jack / Bluetooth devices · Speaker · Headphone Level › · DAC Filter ›
├ Skins                      a gallery: Get Skins › · the skin in use · Reborn · Reborn Light · every other skin
├ Home & Lists               Home Menu › · Cover Flow · Sorting › · Play and Shuffle All · Artists List
│  ├ Home Menu               the places on Home and their order, Now Playing last (a switch, no place to move to)
│  └ Sorting                 Sort Albums · Artist's Albums › · Sort Genres · Ignore “The” and “A” · Audiobook Series
├ Music & Storage            Scan for Music · Storage › · Wi-Fi Share › · Find Lyrics Online · Last.fm › ·
│  │                         Listening History ›
│  ├ Listening History         Learn from What I Play · Suggest New Music · Import from Last.fm (signed in) ·
│  │                           Clear Listening History…
│  └ Unreadable Files          the files a scan could not read (under Scan for Music, only while there are any)
├ Display & Battery          Brightness · Screen Off After › · Battery Saver ›
├ Buttons & Wheel            Buttons › · Hold Time › · Scrolling › · Wheel Click · Haptics ›
│  ├ Buttons                 Layout › · In Menus › · On Now Playing › · Screen Off › · Save/Discard
│  │                         (or Delete This Layout) (each layer: the player drawn, a button's page,
│  │                         its command picker)
│  └ Scrolling               Letters › · Lists Wrap Around › · Smooth Scrolling
│     └ Letters              Letters Start · Letters Stay · Letters in Album Views
└ System                     Software Update › · Date & Time › · Error Reports › · Reset & Maintenance › · About ›
   (This Player's Name on About and, while it is on, on Bluetooth: typed on the keyboard, #217; shown only
   when the platform tells it)
   (Date & Time: Time Zone › first, then the date and the time)
   (Error Reports ›: Send Error Reports · What Is Sent · Send Report Now › what went wrong · Save Report › ·
   Weekly Summary and Install ID while reports are on)
   (About › Version, tapped seven times: the service menu — Sleep, Storage, Diagnostics, Restart, Power Off)
```

**The first page** (`views_places`): the places as a list with 45 px rows, and beside it a panel with the rows of
the place in focus and how they are set (`pages::place`, the same rows the page itself shows, so the panel can't
say something else), and what the place is for. Skins shows a picture of the skin in use. A skin that draws
Settings itself shows each place's value in its row instead.

The list has no scroll bar: with more rows below, the last one fades into the screen's edge, as on Home.

**The pages under it** stand in the same two halves (`views_places::halves`, for the pages `in_halves` names): the
settings with their values, switches or checks on the left; on the right the one in focus, large, with its slider
(Brightness, Letters Start, Letters Stay), what it does, and how it came while it is set otherwise. A row that opens
another page of settings shows what stands there (`pages::inside`), a choice says what it means. A new setting needs
nothing for this but its entry in `settings_help::HELP`.

Rows that are no plain setting have their panel in `place_details`: a network its signal and password, a device its
codec, a sound preset its curve, a country the time there, an update what is waiting. A list longer than twelve rows
shows how far down it is. A radio that is off keeps its page: the switch, and the message beside it.

Whole pages are left to pictures and messages: a code to scan, a download's or report's progress, Storage's bars, the
drawn buttons, Unreadable Files, About's texts, and a page with nothing to choose. A new page with rows belongs in
two halves (`views_places::in_halves`).

**Skins** (`Screen::Theme`, `views_store::gallery`) is drawn by Reborn in every skin's colours. The skin that was in
use when it opened comes first after Get Skins and keeps that place while others are tried (`Ui::gallery_lead`).
Pictures: the ones that came with Reborn (`skin-pictures/`, made by `tools/skins/pictures.py`, installed in
`/usr/share/reborn/skin-pictures`), else the store's, else the skin's two colours.

**The app drawer** (`crates/reborn-ui/src/app_drawer.rs`, `Screen::SettingsSystem` with "apps:drawer") is the one
place for apps, outside the music player's own menus. Holding Back on Home opens it (elsewhere that goes Home), so
does leaving an app the same way, and so does the button command **App Drawer**; a first start says so once. Pages
of eight tiles, the wheel going along the top row, the bottom row and on to the next page: Reborn, the installed
apps in the listener's order, apps on a storage that are not installed yet (dimmed), **Get Apps** (with how many
updates there are) and **Manage**. Holding Select on an app: Open, Update, Move, About This App, Remove. Manage:
Update All, Start Screen, and the folders in Apps that couldn't be used. All its pages are drawn by Reborn in every
skin's colours (`views_apps`); no skin layout replaces them.

Pages keep their `Screen` and filter from before (Buttons & Wheel is `Screen::Customize` without a filter,
Buttons its "buttons" filter, Home & Lists "browsing", Scrolling "scrolling", Battery Saver `Screen::SettingsDisplay` with
"battery_saver", Sound Quality `Screen::Bluetooth` with "codecs"), so a session saved on any of them reads in
older versions after Restore Previous System.

**Where you are.** Below a place the status bar names the page it was opened from and its own
("Sound › Playback", `screens::screen_title`); where both do not fit beside the status icons it shows the
page's own (`components::status_bar`). Back returns to the row you came from.

**More about a setting.** Holding Select on a settings row opens a page with what it does, how it came
("Default: On.") and, while it differs, **Restore Default** beside Back (`settings_help::open_more`,
`Ui::more_about`, `Screen::ValueDetail`). Rows with nothing to add to their line (the places, links to a
page) keep what holding Select did before.
Two rows use the same page for something else: holding Select on Error Reports' **Install ID** shows the ID
alone in large type (Y2Linux #153, `settings_help::open_install_id`), and selecting a skin that can't be used
shows the whole reason (Y2Linux #161; its row says "Unavailable · Press Select for details").

Software Update ends with **Update Notifications** (a toggle, off by default, Y2Reborn #97): when it is on, Reborn
looks at the platform every two minutes while Wi-Fi is up, and when the platform's daily check has found a newer
version the status bar says "Software update available" once for that version (not on Software Update itself, which
shows it). The toggle is under every Software Update page that has a choice, not while a check or install runs.
Under it, **What's New** (Y2Linux #128) opens this version's release notes: the part of the GitHub release written
for the player (before `<!-- github-only -->`), fetched once over Wi-Fi and kept in `state/whats-new.json`, read
with the wheel (`Screen::WhatsNew`). **Show What's New After Updates** (off by default) opens them once on the first
start of a new version, on Home or Now Playing; anywhere else a toast says where they are.

**Letters** (Fast Scrolling until Beta 10; Buttons & Wheel › Scrolling, Y2Reborn #256 and #171; `Screen::Customize` with "fast_scrolling",
`crates/reborn-ui/src/fast_scrolling.rs`) has two sliders drawn as Brightness's
(`views_places::halves`): Select on one lets the wheel move it and the setting follows at once, Select or
Back ends. **Letters Start** (Easiest, -5 … -1, Normal, +1 … +5, Hardest: thirteen levels) sets the spin the
wheel driver needs before it suggests letters (`FastScroll::gate`, `InputManager::set_letter_gate`; Normal = six
detents at a spin speed of 54 ms or less, the mean of the middle three of the last five gaps; levels from spins
replayed on a player, `docs/ui/REBORN-WHEEL-CADENCE.md`). In letter mode a letter
follows the last one the same way after 150 ms at the earliest (`LETTER_PACE`). **Letters Stay** (0.5–2.0 s in 0.1 s, 0.7 s as it came) is how long the letter stays
after the last detent. **Letters in Album Views** (on): off, Albums and Cover Flow never step by letter and a
spin moves two albums at most. Scrolling's row says Normal while all three are as they came, else Changed.

Sorting's **Audiobook Series** (a switch, on by default, Y2Linux #144) shows a series on Audiobooks as one row
that opens its books in series order (`books::series_books`); off, every book stands on its own.

Home & Lists' **Play and Shuffle All** (a switch, on by default, Y2Reborn #251 and #252): off, lists start with their
music and Play/Pause plays the row in focus (`list_actions::play_chosen`); on what plays already it pauses.

**Sorting** (`Screen::Customize` with "sorting"): **Sort Genres** by name or by how many songs they hold (Y2Reborn
#285), and **Ignore “The” and “A”** (Y2Reborn #320), which off files every name as it is written.

**Unreadable Files** (`Screen::SettingsLibrary` with "unread_files", `state/unread-files.json`, Y2Reborn #304) lists the
files the last scans could not open. Holding Select on one offers Delete….

**FM Radio** is not a row of Settings: holding Select on FM Radio in Radio offers **Hide FM Radio**, and while it is
hidden Radio's last row is **Show FM Radio** (`Settings::fm_radio`). With FM,
Radio opens as a choice of **FM Radio** and **Internet Radio** (the internet stations' menu is `Screen::Radio`
with the filter "Internet Radio"); without it, or on a player with no tuner, Radio is the internet stations'
menu itself. The first Y2 revision has the tuner but receives nothing: the page of a search that found no
station offers **Hide FM Radio** too.

Music & Storage's **Wi-Fi Share** is a page of `Screen::SettingsLibrary` (filter "share"): the address of the player's
file browser as a QR code and in letters, and the six-digit code it asks for. Sharing runs exactly while that
page is on screen; **Stop Sharing** is Back ([plan](REBORN-WIFI-SHARE.md)).

Music & Storage's **Storage** page ends with **Use SD card as a USB drive** (a switch, off by default; only when the platform
reports `sd_disk`): a connected computer then gets the SD card as a USB drive instead of a second Music Transfer
storage, and Storage says "Eject the card on your computer" while it has it (Y2Linux
`docs/planning/SD-DISK-MODE-PLAN.md`). It runs `y2-platform usb-sd-disk on|off`.

Music & Storage's hint line names the audio the last scan left out because Reborn cannot play its type ("43 files can't
be played here (WMA, DSD), so they aren't in your library.", Y2Reborn #104); without such files the line explains the row in focus.

**Reborn Light** (Y2Linux #112) is Reborn's own look in light colours, not a skin folder: the theme id
`reborn-light` keeps the native drawing and `reborn_ui::light` recolours each finished frame (tokens to light
counterparts, glass to black, greys turned around, bright colours darkened to 4.5:1; covers untouched). Type on an
accent fill uses `color::ON_ACCENT`, which stays white there.

**Get Skins** ([the skin store](../SKIN-STORE.md)) and each skin's own page (hold Select on it in Skins)
are pages of `Screen::Theme` with the filters `skins:store`, `skins:id:<id>`, `skins:pictures:<id>`,
`skins:remove:<id>` and `skins:replace:<id>` (`reborn_ui::skin_store`, drawn by `views_store`, in every skin in
Reborn's own look). It stands first in Skins, one turn back from the skin in use, and is the same gallery
(`views_store::gallery`): a check on what is on the player, an arrow on an update, a bar while one downloads.

**Battery Saver** (power plan 2026-11; on Display & Battery; a picker: Off, **At 15 %** by default, On) caps the screen at
30 % brightness and 15 s without a button press and stops Reborn's animation (`Ui::ui_motion`); the music and the
listener's own Brightness and Screen Off After stay as set. At 15 % turns it on while the battery is at or below
15 % with no cable, says so once in a toast, and the row then reads "On now"
(`reborn_core::saver`, `runtime/saver.rs`). The picker is `Screen::SettingsDisplay` with the filter
`battery_saver`.

Sound's **Equalizer** belongs to the output playing (Y2Reborn #222): the speaker, the headphone jack and each
Bluetooth device keep their own preset, Custom bands and headphone profile, and the title names the one it
changes ("Equalizer · AirPods Pro"). An output heard for the first time starts with the equalizer that was
playing. It needs no switch and no row: it is still set once, once per output (`reborn_core::output_eq`).

Shuffle and Repeat are on Now Playing's menu, the sleep timer on Now Playing too: things you change while
listening stay where you listen.

## The Quick Menu (hold Power)

Since 1.0 Beta 9.3.15 (Y2Linux #85), holding Power on any screen opens the Quick Menu; releasing keeps it
open, Back or a short press of Power closes it. It holds what people change on the go, without walking into
Settings, and nothing else:

```
┌ Quick Menu ─────────────────────────── Battery 72 % ┐   a centred panel; it grows in over the
│ [ Wi-Fi        network ] [ Bluetooth     device ] │   dimmed screen, the tiles one after another
│ [ ☀ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━○──────  60 % ] │
│ [ ☾ Sleep Timer ]  [ ↻ Restart ]  [ ⏻ Power Off ] │
└────────────────────────────────────────────────────┘
```

The wheel goes Wi-Fi → Bluetooth → Brightness → Sleep Timer → Restart → Power Off; the menu opens on
Brightness. Wi-Fi and Bluetooth: Select switches them, the icon fills with the accent while on (the tile stays plain, Y2Reborn #218). Brightness:
Select, turn the wheel, Select (the Display card's adjustment). Holding Select on Wi-Fi, Bluetooth or
Brightness opens Settings' Wi-Fi, Bluetooth or Display & Battery page instead, to choose a network or a device
(Y2Reborn #101); the menu closes and Back returns to the screen it was opened on. Sleep Timer opens the
timer's picker. Restart
and Power Off act at once and wait while the platform works (an update). Keep holding Power with the menu
open: after 3 s a ring fills around the Power Off tile ("Hold to Turn Off") and turns the player off 1.2 s
later, as a hold always did; the hardware resets the player after 10 s. Over the keyboard, a pairing
question or a message the full-screen ring starts at once. Skins get the same panel in their palette. Each
control is also where it always was in Settings; anything added here must be a quick control that already
has its place in the tree (six tiles fill the panel).
Code: `crates/reborn-ui/src/quick_menu.rs` (rows, actions), `views_quick.rs` (the panel).
