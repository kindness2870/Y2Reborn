# Reborn Settings v2: places that say what they hold, and every setting explained

> **In releases since Beta 9.3.46; Beta 10 changed the pages again.** The owner's request of 2026-11-30 ("a better navigation within the settings menu that
> makes sense while using it, and explain each setting more"), the decisions taken and what was built. The
> resulting tree and the rules for adding a setting are in [REBORN-SETTINGS-MAP.md](REBORN-SETTINGS-MAP.md).

## What was wrong

1. **Names that did not say what was inside.** Customize ("how Reborn behaves") held Home's order, list
   behaviour, the buttons, the wheel click, haptics, FM Radio and audiobook series. People look for the click
   under Sound or the buzz under Buttons, not under Customize.
2. **Things apart that belong together.** Skin was a place while Smooth Scrolling sat in Customize › Browsing;
   Battery Saver was on Display while the battery itself was only in the hidden service menu; the Bluetooth
   codecs were only in the service menu; Time Zone and Date & Time were two rows; the player's Name hid in
   About.
3. **Only Customize explained itself.** About fifteen rows had a line (`customize::hint`); Sound, Display,
   Library and System had none.
4. **No sense of where you are.** Pages showed their own title only, three levels deep.

## Decisions (owner, 2026-11-30: "no settings search for now, do everything as you recommend")

| Question | Decision |
| --- | --- |
| Skin a place of its own, or with the screen? | With the screen: **Display & Skin**. The freed root row is **Battery**. |
| Codec choices for everyone? | Yes, as Bluetooth › **Sound Quality** (Auto stays the default). |
| How to reach the longer explanation? | **Hold Select** on the row (it opened nothing on settings rows). |
| Browsing had seven rows with FM Radio | Smooth Scrolling went to Display & Skin and Lists Wrap Around to Buttons & Wheel, so FM Radio stays in Browsing (Home Menu's hold is already "move", so FM Radio could not go there). |
| Settings search | Not now. |

## What was built (Reborn, for 1.0 Beta 9.3.46)

- **The tree** (see the map): Bluetooth, Wi-Fi, Sound, Display & Skin, Buttons & Wheel, Library, Battery,
  System. Buttons & Wheel is `Screen::Customize` without a filter (Buttons, Hold Time, Wheel Click, Haptics,
  Lists Wrap Around); Buttons lost Hold Time, Wheel Click and Haptics to it. Library starts with Home Menu and
  Browsing. System holds Name and Date & Time (with Time Zone as its first row). Battery shows the charge and
  Battery Saver. The service menu lost the codec rows and Battery. No `Screen` value is new.
- **Sound** is a plain page: the Output card became a row ("AirPods Pro · AAC") to leave room for the line.
- **The line under every settings page** (`settings_help::hint`, filled in by `pages::page` where a page has
  nothing of its own to say there): one line under the root's places, up to two elsewhere. Root, Display &
  Skin and Output make room for it; skins get it as `{status}` as before.
- **More about a setting**: hold Select → a page with the longer text, "Out of the box: …" and Restore
  Default while the setting differs (`Ui::more_about`, not saved). Restore Default goes back to the row and
  says "Back to how it came."
- **Where you are**: the status bar title is "Place › Page" below a place, the page alone when both do not
  fit beside the status icons. The "more about" page is titled with its page.
- **Tests**: `settings_has_eight_places_and_each_setting_has_one_home`, `every_settings_row_is_explained`
  (every page, every focus, fits), `every_longer_text_fits_its_page`,
  `holding_select_explains_a_setting_and_restores_its_default`; the tests that used old routes follow the new
  places. Previews 20, 20b, 27, 30, 33c/d, 51c, 51f, 51i–51n.

## Owed

- A tour on the player: the line under each page, the path in the title with the status icons of a real day,
  hold Select on a few settings and Restore Default, Bluetooth › Sound Quality with real headphones.
- Proofreading of the texts on the player by the owner.
