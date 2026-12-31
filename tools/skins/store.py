"""The published store: `site/skins/store/`, its book (`published.json`) and the signed catalogue."""
import hashlib
import io
import json
import re
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import date
from pathlib import Path

import check
import files as rules
import render
import signing
from files import Problem

ROOT = check.ROOT
STORE = ROOT / "site/skins/store"
SOURCES = (ROOT / "skins", ROOT / "store-skins", ROOT / "community-skins")
KEYS_IN = ROOT / "crates/reborn-store/src/catalog.rs"
# Raised when clean.py makes other bytes from the same skin on purpose: everything is published again.
RECIPE = 1


def sources() -> dict[str, Path]:
    found = {}
    for parent in SOURCES:
        for folder in sorted(p for p in parent.glob("*") if (p / "skin.json").is_file()):
            if folder.name in found or not rules.ID.fullmatch(folder.name):
                raise SystemExit(f"{folder}: the name is taken or no store id")
            found[folder.name] = folder
    return found


def listing(folder: Path) -> dict:
    path = folder / rules.LISTING
    if not path.exists():
        raise Problem(f"{folder} has no {rules.LISTING}")
    return json.loads(path.read_text())


def book() -> dict:
    path = STORE / "published.json"
    return json.loads(path.read_text()) if path.exists() else {"serial": 0, "skins": {}, "withdrawn": []}


def public_keys() -> dict[str, str]:
    """The keys built into Reborn: what is signed here must be readable there."""
    return dict(re.findall(r'"(skins-[0-9a-z-]+)",\s*"([0-9a-f]{64})"', KEYS_IN.read_text()))


def colours(manifest: dict) -> list[str]:
    palette = manifest.get("palette") or {}
    plain = [str(palette.get(name, "")) for name in ("bg", "accent")]
    fallback = ("#06070A", "#6EA0FF")
    return [c[:7] if re.fullmatch(r"#[0-9A-Fa-f]{6}([0-9A-Fa-f]{2})?", c) else f for c, f in zip(plain, fallback)]


def write_skin(skin_id: str, folder: Path, old: dict | None, source: str, today: str) -> dict:
    """Clean, load and picture one skin and put its files into the store; its entry in the book."""
    from PIL import Image
    with tempfile.TemporaryDirectory() as work:
        checked = check.check(rules.read_folder(folder), Path(work))
        revision = (old or {}).get("revision", 0) + 1
        target = STORE / skin_id
        target.mkdir(parents=True, exist_ok=True)

        def put(name: str, data: bytes) -> str:
            stem, ending = name.split(".", 1)
            path = f"{skin_id}/{revision}-{stem}-{hashlib.sha256(data).hexdigest()[:8]}.{ending}"
            (STORE / path).write_bytes(data)
            return path

        package = rules.tar_gz(checked.files)
        pictures = []
        for _, name, label in render.SCREENS:
            out = io.BytesIO()
            Image.open(checked.pictures[name]).save(out, "WEBP", quality=88, method=6)
            data = out.getvalue()
            pictures.append({"path": put(f"{name}.webp", data), "sha256": hashlib.sha256(data).hexdigest(),
                             "label": label})
        return {"revision": revision, "source": source, "recipe": RECIPE,
                "added": (old or {}).get("added", today), "updated": today,
                "package": put("skin.tar.gz", package), "sha256": hashlib.sha256(package).hexdigest(),
                "size": len(package), "unpacked": sum(map(len, checked.files.values())),
                "zip": put("skin.zip", rules.zip_for_computers(skin_id, checked.files)),
                "pictures": pictures, "warnings": checked.warnings}


def words(manifest: dict, about: dict) -> dict:
    """What can change without a new package."""
    return {"name": manifest["name"].strip()[:40], "author": str(manifest.get("author", "")).strip()[:60],
            "description": str(manifest.get("description", "")).strip()[:300],
            "version": str(manifest.get("version", "")).strip()[:20], "license": about["license"],
            "needs": about.get("needs", ""), "tags": about.get("tags", []), "swatch": colours(manifest)}


def write_catalogue(state: dict) -> None:
    state["serial"] = max(int(time.time()), state["serial"] + 1)
    private = ("source", "recipe", "warnings")
    skins = [{"id": skin_id, **{k: v for k, v in entry.items() if k not in private}}
             for skin_id, entry in sorted(state["skins"].items())]
    body = json.dumps({"schema": 1, "serial": state["serial"], "skins": skins,
                       "withdrawn": state["withdrawn"]}, ensure_ascii=False, indent=1).encode()
    signed = signing.sign(body)
    signing.read(signed, public_keys())
    STORE.mkdir(parents=True, exist_ok=True)
    (STORE / "catalog.signed").write_bytes(signed)
    (STORE / "published.json").write_text(json.dumps(state, ensure_ascii=False, indent=1) + "\n")


def tidy(state: dict) -> None:
    """Only the files the catalogue names stay."""
    named = {"catalog.signed", "published.json"}
    for entry in state["skins"].values():
        named |= {entry["package"], entry["zip"], *(p["path"] for p in entry["pictures"])}
    for path in sorted(STORE.rglob("*"), reverse=True):
        if path.is_file() and path.relative_to(STORE).as_posix() not in named:
            path.unlink()
        elif path.is_dir() and not any(path.iterdir()):
            path.rmdir()


def publish() -> list[str]:
    state, today, told = book(), date.today().isoformat(), []
    blocked = {w["id"]: w["revision"] for w in state["withdrawn"]}
    found = sources()
    names: dict[str, str] = {}
    work = {}
    for skin_id, folder in found.items():
        about, content = listing(folder), rules.read_folder(folder)
        manifest = rules.manifest(content)
        text = words(manifest, about)
        if (other := names.setdefault(text["name"].lower(), skin_id)) != skin_id:
            raise Problem(f"{skin_id} and {other} have the same name")
        old, source = state["skins"].get(skin_id), rules.digest(content)
        # A withdrawn skin returns only when it was changed, above the revision taken back.
        past = old or ({"revision": blocked[skin_id]} if skin_id in blocked else None)
        if skin_id in blocked and not old and source == next(
                w.get("source") for w in state["withdrawn"] if w["id"] == skin_id):
            told.append(f"{skin_id}: withdrawn, left out")
            continue
        fresh = not old or old["source"] != source or old["recipe"] != RECIPE
        work[skin_id] = (folder, text, past, source, fresh)
    with ThreadPoolExecutor(6) as pool:
        made = {skin_id: pool.submit(write_skin, skin_id, folder, past, source, today)
                for skin_id, (folder, _, past, source, fresh) in work.items() if fresh}
        done = {skin_id: job.result() for skin_id, job in made.items()}
    for skin_id, (folder, text, _, _, fresh) in work.items():
        entry = done[skin_id] if fresh else state["skins"][skin_id]
        if fresh:
            told.append(f"{skin_id}: revision {entry['revision']}" + "".join(f"\n  {w}" for w in entry["warnings"]))
            about = listing(folder) | {"revision": entry["revision"]}
            (folder / rules.LISTING).write_text(json.dumps(about, ensure_ascii=False, indent=1) + "\n")
        state["skins"][skin_id] = {**entry, **text}
    for skin_id in set(state["skins"]) - set(work):
        del state["skins"][skin_id]
        told.append(f"{skin_id}: no longer offered")
    write_catalogue(state)
    tidy(state)
    return told


def withdraw(skin_id: str, reason: str) -> None:
    """Take a published skin back: it leaves the store, and players that have it say why."""
    state = book()
    entry = state["skins"].pop(skin_id, None)
    if not entry:
        raise SystemExit(f"{skin_id} is not in the store")
    state["withdrawn"] = [w for w in state["withdrawn"] if w["id"] != skin_id]
    state["withdrawn"].append({"id": skin_id, "revision": entry["revision"], "reason": reason,
                               "source": entry["source"]})
    write_catalogue(state)
    tidy(state)


def verify() -> dict:
    """The store as a player would check it; raises when anything doesn't fit."""
    catalogue = signing.read((STORE / "catalog.signed").read_bytes(), public_keys())
    for skin in catalogue["skins"]:
        for path, wanted in [(skin["package"], skin["sha256"]), *((p["path"], p["sha256"]) for p in skin["pictures"])]:
            if hashlib.sha256((STORE / path).read_bytes()).hexdigest() != wanted:
                raise ValueError(f"{path} is not the signed file")
        if not (STORE / skin["zip"]).is_file():
            raise ValueError(f"{skin['zip']} is missing")
    return catalogue


