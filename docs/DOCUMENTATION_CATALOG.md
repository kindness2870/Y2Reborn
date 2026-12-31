# Documentation catalog

Every page of this repository, checked by Y2Linux's `tools/development/check-docs.py`. For a guided start see the
[index](README.md). Removed pages are at the tag
[`docs-archive-2026-12`](https://github.com/SchulzCode/Y2Reborn/tree/docs-archive-2026-12/docs).

## Entry

| Page | What it holds |
| --- | --- |
| [Y2Reborn](../readme.md) | The front page |
| [Reborn documentation](README.md) | Start here |
| [Current Reborn state](CURRENT_REBORN_STATE.md) | What works, known problems, what is untried |
| [Y2Reborn complete document catalog](DOCUMENTATION_CATALOG.md) | This list |
| [Y2Reborn working rules](../AGENTS.md) | Rules for agents working in this repository |

## Skins, apps and lyrics

| Page | What it holds |
| --- | --- |
| [Making skins for Reborn](skins.md) | The skin format, every key |
| [The skin store](SKIN-STORE.md) | How skins are sent in, checked and published |
| [The app store](APP-STORE.md) | How apps are sent in, checked and published |
| [Synchronized lyrics](lyrics.md) | Where lyrics come from and which files are read |

## How it is built

| Page | What it holds |
| --- | --- |
| [Reborn ↔ Y2Linux platform API boundary](architecture/platform-api-boundary.md) | What belongs to the player and what to the platform |
| [How the newer features work](architecture/features.md) | Notes on the newer features, by feature |
| [Logging: what Reborn writes down](architecture/logging.md) | Subsystems, incidents and the rules |
| [Audio: one path through FFmpeg](architecture/audio.md) | Decoding, filters, gapless and crossfade |
| [Live user volume](architecture/live-volume.md) | Volume changes without a gap |
| [Input: from the wheel to an action](architecture/input.md) | Wheel and buttons, from the kernel to an action |
| [Boot progress and display hand-off](architecture/boot-handoff.md) | Boot screen, first frame, shutdown screens |

## Design

| Page | What it holds |
| --- | --- |
| [Reborn Product UI v4 — one strict system](ui/REBORN-PRODUCT-UI-V4.md) | The rules for every screen |
| [Reborn settings map](ui/REBORN-SETTINGS-MAP.md) | The settings tree and where a new setting goes |
| [Reborn Settings v2: places that say what they hold, and every setting explained](ui/REBORN-SETTINGS-V2-PLAN.md) | Why settings are explained the way they are |
| [Reborn: the app drawer on its own, Skins up front, Settings with room](ui/REBORN-APPS-SKINS-SETTINGS-PLAN.md) | App drawer, skin gallery, settings pages |
| [Reborn: one way to browse every kind of media](ui/REBORN-UNIFIED-BROWSING-PLAN.md) | One way of browsing music, videos, audiobooks, podcasts |
| [For You: recommendations from what you listen to](ui/REBORN-FOR-YOU-PLAN.md) | What is recorded, how mixes are made, what Y2Wrapped can use |
| [Reborn Audiobooks](ui/REBORN-AUDIOBOOKS.md) | Audiobooks: places, chapters, series |
| [Button Mapper](ui/REBORN-BUTTON-MAPPER.md) | Button layouts and why nobody gets locked out |
| [Wheel cadence: how fast a spin is (Y2Linux #64, Y2Reborn #256)](ui/REBORN-WHEEL-CADENCE.md) | Wheel speed, measured on a player |
| [Wi-Fi Share](ui/REBORN-WIFI-SHARE.md) | Wi-Fi Share: routes and decisions |

## Beside the files they describe

| Page | What it holds |
| --- | --- |
| [Shipped headphone profiles](../assets/eq/SOURCES.md) | Where the headphone profiles come from |
| [Reborn audio fixtures](../assets/fixtures/README.md) | The test media |
| [Reborn UI v3 type and shapes](../assets/fonts/README.md) | Fonts and their licences |
| [Pixelify Sans (skin font)](../assets/fonts/pixelify/README.md) | The pixel font |
| [Reborn UI v3 shapes and icons](../assets/icons/README.md) | Icons |
