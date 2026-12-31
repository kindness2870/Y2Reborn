# The app store

People find apps under **Get Apps** in the app drawer (hold Back on Home) on the player and on the
[website](https://schulzcode.github.io/Y2Reborn/apps/), and share their own with
[Submit an app](https://schulzcode.github.io/Y2Reborn/apps/submit.html); [Make](https://schulzcode.github.io/Y2Reborn/make/#app) explains every step before that. It works like the
[skin store](SKIN-STORE.md): everything lies in this repository and on its GitHub Pages, with no server and no secret on
GitHub. The store opened with Beta 9.3.80; its first apps are [Pinwork](../community-apps/pinwork) and [Cartridge](../community-apps/cartridge), which plays the games people own themselves and comes without any. How to make an app: [the guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/APP-GUIDE.md).

A skin is data. **An app is a program**, so three things are different: it runs locked in, only its source is accepted, and
a person reads that source.

## What an app has to be

The rules in short. [What makes a good app](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/APP-STANDARD.md) explains them
and has a list to go through.

- Something Reborn doesn't do already. **No music players:** playing the library is Reborn's own job, and an app ends when
  it is left and can't use Bluetooth headphones.
- Made with the SDK, in C or C++, and built by `y2app build` alone. A `Makefile` or a finished program in it is ignored or
  refused; libraries you use go in as source. Libraries found on the player, such as its FFmpeg, are not part of the SDK
  and can change with any update: an app may not load them.
- `"api": 2` (3 for `music`), `"role": "app"`, a `description`, and no `full_access`.
- Source in a public repository on GitHub, GitLab or Codeberg, under one of the form's licences.
- Only the permissions it needs. With `network`, the form says which servers it talks to and what it sends there.
- At most 8 MB packed. `assets` may hold pictures, sounds, texts, fonts and data.
- `screenshots.txt` with at least one `shot`: those are its pictures in the store.
- An app that syncs music (`music`) serves everybody who has such a server or service: no fixed address, account or key in
  it, set up on the player with a login that is tried at once, the owner chooses the storage, and nothing is deleted
  without asking. [The guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/SYNC-APPS.md) has the list and
  an example to build on.
- Nothing that hides what it does, copies someone's work, collects what people do, or needs a paid key in its code.

`y2app check` finds the first two and gives hints from the standard (`sdk/app_standard.py` in Y2Linux; the store writes the same
hints into the issue and the pull request, and none refuses an app), and `y2app sim --shots pictures` shows the pictures.

## From a maker to a player

1. **The [form](https://github.com/SchulzCode/Y2Reborn/issues/new?template=11-app.yml).** Repository, commit or tag, folder, licence, and what the app does.
2. **[`app.yml`](../.github/workflows/app.yml)** fetches the source, builds it and runs it in the simulator, then opens a pull
   request with the source in `community-apps/<id>/` and the pictures, or answers in the issue what to fix. After a fix the
   maker edits the issue or writes `/check`.
3. **The maintainer** reads every line, so a short app with one job per file is through sooner. Questions come in the issue or the pull request.
   An app that doesn't fit is declined with the reason; you can still share it yourself with `y2app pack`. The pull request lists the permissions, marks new ones, and has the list of what to
   check. Merging accepts the app; closing declines it. Merging alone puts nothing in the store.
4. **`python3 tools/apps/apps.py publish`** on the maintainer's computer builds every new or changed app from
   `community-apps/`, signs it, and puts it into `site/apps/store/`. With the push of `main` it is on the players.

A new version goes the same way: the form again, or the same issue while it is open. Only the person who submitted an app can
send a new version of it.

## What protects the player

| Where | What |
| --- | --- |
| Submission | Only source, texts and assets with plain names; no links and no finished programs. Code with characters that make it look different from what it does is refused (`app_source.py`). |
| GitHub | The job that builds a stranger's code can only read this public repository. The job that may write builds and runs nothing, and checks every file of the source again. Neither runs a script from a submission, and text of an issue never reaches a shell line. |
| Review | A person reads the source. This is the only part that can tell whether an app is honest. |
| Publishing | The program is built from the merged source, in a sandbox without network, home or other processes, with 2 GB of memory at most. **No program that anybody sent, and none that GitHub built, is ever signed.** `catalog.signed` names each file with its size and SHA-256 and is signed with an Ed25519 key that signs apps alone and is only on the maintainer's computer. |
| Player, installing | `reborn-store` reads the list only when the signature holds and refuses one older than the newest it has seen; checks size and SHA-256; takes plain files only; and refuses an app that asks for anything the page didn't show. The platform copies it and renames it into place, so a power cut leaves the old app or the new one. |
| Player, running | The app is a user of its own with no rights, behind a system call filter, and gets the devices and files of its permissions only (Y2Linux [PROGRAMS.md](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/PROGRAMS.md)). It can't write to the storages, the settings or the system, can't grab the buttons, and can't keep Back or Power from working. A player that can't do this opens no app. |
| Taking back | `withdraw` removes an app; players that have it show why, and don't open it any more, from the next time they see the list. |

With `music` an app can add, list and remove songs in `App Music/<id>` on each storage, nowhere else, and the player
writes the files for it. They stay when the app is removed.

What stays possible: an app with `network` **and** `files` could send files away. Reading the code is what finds that, and
the player shows both permissions before it installs. A hole in the Linux kernel could let an app out.

## On the player

- What an app may use stands on its page before Install. An update that wants more says "New in this version".
- The list is asked for when Get Apps opens, and when Apps opens with an app from the store on the player, at most every ten
  minutes. Nothing is fetched in the background. The last list is kept, so an app that was taken back stays closed offline.
- An app copied by hand into `Apps` isn't from the store and says so. One with full access asks first.
- `store.json` in an installed app holds its revision; `y2-platform app list` tells it as `store_revision`.

## The maintainer's commands

```
tools/apps/apps.py check FOLDER [--shots DIR]     would it be accepted? builds it and takes its pictures
tools/apps/apps.py publish                        new and changed apps into the store, built and signed
tools/apps/apps.py withdraw ID "reason"           take an app back
tools/apps/apps.py verify                         the store as a player checks it
```

They need Y2Linux beside this repository (or `Y2_SDK=…/sdk`), an ARM compiler (that of a Y2Linux build is found by itself, or
`Y2_CC`), gcc, bubblewrap, a systemd user session, Pillow and `cryptography`. After a change to the SDK that every app should get, raise `RECIPE` in
`app_store.py`. A withdrawn app returns once its source changes.

## Keys

`~/.local/share/y2reborn/signing/` holds `apps-2026-a.json` (in use) and `apps-2026-b.json` (spare), beside the skins' keys and
under the [same rules](SKIN-STORE.md#keys): in no repository, a copy of the first, the second away from this computer.
Reborn knows both public keys (`crates/reborn-store/src/apps.rs`).

## Once on GitHub

A label `app`. The setting for pull requests is the skins' one.

## Tests

`cargo test`, `python3 -m unittest tools/apps/tests/test_apps.py`, `node --test tools/apps/tests/*.mjs`.
