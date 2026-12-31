# Reborn: the app drawer on its own, Skins up front, Settings with room

> **In releases since Beta 10.** Owner request, 2026-12-29, approved the same day with every recommendation; section "As built" at the
> end says where the result differs. Read at Reborn `abeb5a44` (Beta 9.3.82), with today's screens drawn by `reborn-preview`. The pictures here
> are mockups at the player's 480 × 360, not renders of real code.

![All six mockups](previews/apps-skins-settings/overview.png)

## 1. The short version

- **App drawer:** the wheel goes along the top row, then the bottom row, then to the next page. Installing, updating,
  moving and removing apps all happen in the drawer. Apps leaves Home and Settings › Library › Home Menu.
- **Skins** becomes a place of its own in Settings, opening as a gallery of pictures instead of a list of names.
- **Settings:** taller rows on the left, and on the right what the place in focus holds and how it is set now. The
  places are cut again so that every page fits without scrolling, and Browsing, a whole level, goes away.
- No setting is removed. Seven move; section 4 lists each one.

## 2. The app drawer

### Today

- Tiles are numbered down, then across (`app_drawer::place`), so each wheel step jumps between the rows.
- Apps are managed in three places: the drawer, the All Apps list and the Apps row on Home. The list and the app
  pages look like Settings pages.
- Start screens (apps that replace Reborn) and apps lying on the SD card are not in the drawer, only in All Apps.

### Proposal

**Order.** Pages of eight, four across and two down. The wheel goes 1 to 4 along the top, 5 to 8 along the bottom, then
the next page slides in. Dots show the pages once there is more than one. (Running along the *whole* top row first
would fly back to the start with more than eight tiles; pages avoid that.)

**Tiles.** Reborn first, then the apps, then Get Apps and Manage.

| Tile | Shows | Select | Hold Select |
| --- | --- | --- | --- |
| An app | icon, name, a mark when an update is there | opens it | its menu: Open, Update, Move, About This App, Remove |
| An app on a storage, not installed | dimmed, "On SD Card" | its page with what it may use, and Install | the same page |
| Get Apps | number of updates | the store | nothing |
| Manage | | the page below | nothing |

**Manage** replaces All Apps and holds only what belongs to no single app: **Update All**, **Start Screen ›** (Reborn or
an app that replaces it) and **Couldn't Be Used ›** (rejected folders and why, only while there are any).

**Its own look.** The store, an app's page and Manage get the drawer's design (icon, name, big buttons) and no longer use
the settings list or a skin's list layout. They keep the skin's colours, so the change from Home is not a jolt.

**The way in.** Holding Back on Home, as today. With the row on Home gone it is the only way in, so three things come
with it:

1. A message, once, on Home: "Your apps: hold Back." Only on a platform that has apps.
2. **App Drawer** as a command in Buttons, so it can go on any button.
3. Holding Back can be given another command today. If a layout leaves no way to the drawer, saving it says so.

## 3. Skins

- **Settings › Skins**, fourth, right after Sound. In focus, the panel shows a picture of the skin in use.
- The page is a gallery: one large picture, its neighbours at the sides, the wheel turns, Select uses it.
- Order: **Get Skins**, the skin in use, then the others A to Z. It opens on the skin in use, so the store is one step
  back and the other skins are one step on.
- Hold Select stays: the skin's page, its pictures, Remove.
- Pictures: a skin from the store keeps its first picture when it is downloaded. Shipped skins need a small picture in
  the image; **its size has to be measured first**. A skin copied by hand shows its colours, as now.
- A skin that can't be used stays in the gallery with its reason.

## 4. Settings

### Why it feels cramped

1. The first page squeezes eight places into 36 px rows with values in 11 px type. A ninth place would make it worse.
2. The map allows six rows on a page, but five fit above the explaining line. Library, Browsing and Buttons & Wheel
   therefore scroll and hide their last row (Last.fm, FM Radio, Lists Wrap Around).
3. A place shows one value. Everything else can only be found by going in.
4. Library mixes three questions: what Home shows, how lists look, and where the files are. Home Menu, which people ask
   for often, is hidden in it, and the list settings are one level deeper in Browsing.
5. Battery is a place with a single setting.

### The new first page

Rows of 44 px on the left, seven in view, the last two by scrolling. On the right the place in focus, with its rows and
values. It is for reading only: Select goes in, as always. Home already has this shape, so it is nothing new to learn.

Every skin has the same two halves, made from its `list` layout (`skin/halves.rs`; decided 2026-12-30, before that skins
showed Settings as a plain list without the panel).

### The new tree

At most **five** rows on a page.

```
Settings
├ Bluetooth          the switch, devices, Search for Devices · Sound Quality › · Name
├ Wi-Fi              as now
├ Sound              Equalizer › · Normalize Volume · Balance › · Playback › · Output ›          (as now)
├ Skins              the gallery, Get Skins                                                      (new place)
├ Home & Lists       Home Menu › · Cover Flow · Sorting › · Play and Shuffle All · Artists List
│  └ Sorting         the four of today · Audiobook Series
├ Music & Storage    Scan for Music · Storage › · Wi-Fi Share › · Last.fm ›
├ Display & Battery  Brightness · Screen Off After › · Battery Saver ›     (the charge in the panel and on top)
├ Buttons & Wheel    Buttons › · Hold Time › · Scrolling › · Wheel Click · Haptics ›
│  └ Scrolling       Letters › (today's Fast Scrolling) · Lists Wrap Around › · Smooth Scrolling
└ System             Software Update › · Date & Time › · Error Reports › · Reset & Maintenance › · About ›
```

| Setting | From | To | Why |
| --- | --- | --- | --- |
| Skin | Display & Skin | its own place | your request; it is what people change for fun |
| Battery Saver | Battery | Display & Battery | it dims the screen and turns it off sooner |
| Smooth Scrolling | Display & Skin | Buttons & Wheel › Scrolling | all three scrolling settings together |
| Lists Wrap Around | Buttons & Wheel | Buttons & Wheel › Scrolling | the same |
| Audiobook Series | Library › Browsing | Home & Lists › Sorting | how books are grouped |
| Name | System | Bluetooth | it is the name other devices see over Bluetooth |
| FM Radio | Library › Browsing | the Radio page | hold Select on FM Radio to hide it; Internet Radio ends with Show FM Radio |

Cover Flow, Sorting, Play and Shuffle All, Artists List and Home Menu keep their names and move up with their page.

### What stays

Hold Select for the longer explanation and Restore Default, the line under each page, the path in the title, the Quick
Menu, every default and every value people have set.

## 5. How it would be built

Each step can be released alone, in this order.

| Step | What | Mainly touches |
| --- | --- | --- |
| 1 | Drawer: order and pages | `app_drawer.rs` and its tests |
| 2 | Drawer: the hold menu, Move, Manage, the look of its pages, the store | `app_drawer.rs`, `apps_page.rs`, `reorder.rs`, one new saved setting for the order |
| 3 | The way in, then Apps off Home and Home Menu | `home.rs`, `pages.rs`, `buttons.rs`, `actions.rs` |
| 4 | The new tree | `pages.rs`, `customize.rs`, `settings_help.rs`, the settings map |
| 5 | The first page with its panel | `views_settings.rs` |
| 6 | The Skins gallery | `views_store.rs`, `skin_store.rs` |

- **Restore Previous System:** no new `Screen` value; pages stay sub-pages with a filter. The app order and the new
  button command must be checked against the version before: it has to start and keep the other settings.
- **Rules to change first:** Y2Linux `FEATURE-BASELINE.md` freezes the eight Settings places and Home's places until
  1.0, and the settings map says six rows. Both need your yes, which this plan asks for.
- **Skins:** all shipped and store skins are drawn with the new pages before a release, as lists get other rows.
- **Texts:** guides, the website and the app guide name the old places (Settings → Display & Skin → Skin, Home → Apps).
- **On a player:** the wheel in the drawer, holding Back, the speed of the panel and the gallery with a large library.
  Settings was slow once because it counted songs on every frame (Y2Reborn #85).

## 6. Questions for the owner

1. **Pages in the drawer** (top row, bottom row, next page)? *Recommended: yes.*
2. **Nine places, with the last two by scrolling?** Otherwise two have to be merged, or the rows stay small.
   *Recommended: nine with larger rows.*
3. **Battery together with Display?** *Recommended: yes, the charge is always at the top of the screen anyway.*
4. **The drawer's colours:** those of the skin, or always Reborn's own? *Recommended: the skin's.*

## As built (2026-12-29)

Approved by the owner on 2026-12-29 with all four recommendations. Differences from the plan above:

- The hold menu of an app is a panel of its own with the app's icon, not the sheet of a song.
- **Update All** leaves out an update that asks for more permissions than were granted; it has a row of its own.
- The player's Bluetooth name is **This Player's Name** on Bluetooth.
- Pictures of the shipped skins come with Reborn (`skin-pictures/`, 280 kB), so Skins works without Wi-Fi. A skin
  copied by hand has no picture and shows its two colours.
- The way back for a hidden FM Radio is Radio's last row.
