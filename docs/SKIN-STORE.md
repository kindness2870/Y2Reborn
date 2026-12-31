# The skin store

Apps have [a store of their own](APP-STORE.md).

People find skins under **Settings → Skins → Get Skins** on the player and in the
[gallery](https://schulzcode.github.io/Y2Reborn/skins/) on the website, and share their own with
[Submit a skin](https://schulzcode.github.io/Y2Reborn/skins/submit.html). Everything lies in this repository and on
its GitHub Pages: there is no server, no account but GitHub's, and no secret on GitHub.

## From a maker to a player

1. **The website** checks the folder or zip in the browser, packs it and opens GitHub's
   [form](../.github/ISSUE_TEMPLATE/10-skin.yml) filled in. The maker drags the zip in. Nothing leaves their
   computer before that.
2. **[`skin.yml`](../.github/workflows/skin.yml)** checks the zip and opens a pull request with the skin in
   `community-skins/<id>/`, or answers in the issue what to fix. A new zip in a comment by the same person is a
   new version of the same pull request.
3. **The maintainer** looks at the screenshots and the origin of the pictures and fonts. Merging accepts the
   skin; closing declines it. Merging alone puts nothing in the store.
4. **`python3 tools/skins/skins.py publish`**, on the maintainer's computer, cleans, packs, pictures and signs every
   new or changed skin into `site/skins/store/`. With the push of `main` it is in the gallery and on the players.

The store offers three folders: `skins/` (also part of every Reborn), `store-skins/` (Reborn's own, only in the store;
made by `tools/assets/store_skins/build.py`, as are four shipped ones; fonts from its `fonts.sh`) and `community-skins/`. A skin whose folder is
gone is no longer offered at the next `publish`; players that have it keep it.

## What protects the player

A skin is data: a text file, pictures and fonts. Nothing in it is ever run, and the storage it lies on can't run
programs. On top of that:

| Where | What |
| --- | --- |
| Submission | Only `skin.json`, PNG, JPEG, WebP, TTF, OTF and TXT with plain names; no links, no paths out of the folder, limits on number and size (`files.py`). Every picture is decoded and written anew, every font rebuilt from its tables, so nothing hidden travels along (`clean.py`). Reborn's own skin engine must take it (`render.py`). |
| GitHub | The job that opens a stranger's files can only read this public repository. The job that may write opens none of them and takes only plain files with allowed names. Neither runs code from a submission, and text of an issue never reaches a shell line. |
| Publishing | `catalog.signed` names each file with its size and SHA-256 and is signed with an Ed25519 key that is only on the maintainer's computer. Whoever takes over the GitHub account or the website still can't put a skin on a player. |
| Player | `reborn-store` reads the list only when the signature holds and refuses one older than the newest it has seen; checks size and SHA-256; unpacks plain files of the allowed kinds only; lets the skin engine load the skin; and renames it into place in one step, so a power cut leaves the old skin or the new one. |
| Use | A skin that ends Reborn within 20 seconds of two starts in a row is not used again until it is chosen by hand (`skin_guard.rs`). |

The checks can't see whether a picture is someone else's work or offensive. That is what the look before the merge
is for.

## On the player

- Skins are ordinary folders in `Skins` on Internal Storage (an update goes to where the skin lies, also on the SD
  card). Copying them from a computer works as before. `store.json` in a folder holds its revision and the hashes
  of its files: an update asks before it replaces files that were changed.
- Hold Select on a skin in the picker for its page, with Update and Remove.
- A skin of the store stands for the shipped one of the same id unless the shipped one is newer. The shipped skin in
  use is copied to `Skins` once, so that it stays when Reborn stops shipping it. A changed shipped skin therefore needs a
  higher `revision` in its `listing.json` before the build, or that copy hides the change (a test checks it).
- Get Skins is the same gallery of pictures as Skins: updates first, then the skins to get, then those already on the
  player. The order stands while the page is open, so nothing moves when a download arrives.
- The list is asked for when Get Skins opens, at most every ten minutes. Of the pictures, the one in the middle is
  fetched first, then the two on each side of it, one at a time (about 10 KB each); nothing is fetched while the store
  is closed. The list and up to 160 pictures are kept in the cache (Clear Cache removes them).

## The maintainer's commands

```
tools/skins/skins.py check FOLDER|ZIP [--shots DIR]    would it be accepted? its warnings and pictures
tools/skins/skins.py publish                           new and changed skins into the store, signed
tools/skins/skins.py withdraw ID "reason"              take a skin back; players that have it show the reason
tools/skins/skins.py verify                            the store as a player checks it
```

`publish` needs `cargo build --bin reborn-preview`, bubblewrap, Pillow, fontTools and `cryptography`. A withdrawn skin
returns once its files change. `listing.json` beside a `skin.json` holds what is not the skin's own: licence, tags,
`needs` (the oldest Reborn it runs on, such as `1.0.0-beta.9.3.80`; raise it when a skin uses something new) and the
revision, which `publish` counts.

## Keys

`~/.local/share/y2reborn/signing/` holds `skins-2026-a.json` (in use) and `skins-2026-b.json` (spare). Reborn
knows both public keys (`catalog.rs`). They belong in no repository. Keep a copy of the first and move the second to a
place that is not this computer. If the first is lost or stolen, sign with the spare and replace the first with a new
one in the next Reborn. Without either, players can't be given new skins until they have a Reborn with a new key.

## Once on GitHub

Settings → Actions → General → **Allow GitHub Actions to create and approve pull requests**, and a label `skin`.

## Tests

`cargo test`, `python3 -m unittest tools/skins/tests/test_skins.py`, `node --test tools/skins/tests/*.mjs`, and
`python3 tools/skins/tests/e2e.py`: the real program against a local copy of the store.
