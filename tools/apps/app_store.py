"""The published app store: `site/apps/store/`, its book (`published.json`) and the signed catalogue.

What is signed is built here, from the source in `community-apps/`, never a program that came from elsewhere.
"""
import hashlib
import io
import json
import re
import sys
import time
from datetime import date
from pathlib import Path

import app_source as source
from app_source import LISTING, Problem

ROOT = source.ROOT
sys.path.insert(0, str(ROOT / "tools/skins"))
import signing  # noqa: E402

STORE = ROOT / "site/apps/store"
COMMUNITY = ROOT / "community-apps"
KEYS_IN = ROOT / "crates/reborn-store/src/apps.rs"
MAGIC = b"y2reborn-apps/1"
KEY_IDS = ("apps-2026-a", "apps-2026-b")
# Raised when the same source should be built again, with a newer SDK or compiler: every app gets a new revision.
RECIPE = 1
PRIVATE = ("source_hash", "recipe")


def folders() -> dict[str, Path]:
    found = {}
    for folder in sorted(p for p in COMMUNITY.glob("*") if p.is_dir()):
        if not source.ID.fullmatch(folder.name):
            raise SystemExit(f"{folder}: no store id")
        found[folder.name] = folder
    return found


def listing(folder: Path) -> dict:
    path = folder / LISTING
    if not path.is_file():
        raise Problem(f"{folder} has no {LISTING}")
    return json.loads(path.read_text())


def book() -> dict:
    path = STORE / "published.json"
    return json.loads(path.read_text()) if path.exists() else {"serial": 0, "apps": {}, "withdrawn": []}


def public_keys() -> dict[str, str]:
    """The keys built into Reborn: what is signed here must be readable there."""
    return dict(re.findall(r'"(apps-[0-9a-z-]+)",\s*"([0-9a-f]{64})"', KEYS_IN.read_text()))


def write_app(app_id: str, files: dict[str, bytes], past: dict | None, today: str) -> dict:
    """Build one app and put its files into the store; its entry in the book."""
    from PIL import Image
    built = source.build(files)
    y2app = source.sdk()
    revision = (past or {}).get("revision", 0) + 1
    (STORE / app_id).mkdir(parents=True, exist_ok=True)

    def put(stem: str, ending: str, data: bytes) -> str:
        path = f"{app_id}/{revision}-{stem.lower().replace('_', '-')}-{hashlib.sha256(data).hexdigest()[:8]}.{ending}"
        (STORE / path).write_bytes(data)
        return path

    package, pictures = y2app.tar_gz(built.files), []
    for name, data in built.pictures.items():
        out = io.BytesIO()
        Image.open(io.BytesIO(data), formats=["PNG"]).convert("RGB").save(out, "WEBP", quality=90, method=6)
        pictures.append(put(name, "webp", out.getvalue()))
    return {"revision": revision, "source_hash": source.digest(files), "recipe": RECIPE,
            "added": (past or {}).get("added", today), "updated": today,
            "package": put("app", "tar.gz", package), "sha256": hashlib.sha256(package).hexdigest(),
            "size": len(package), "unpacked": sum(map(len, built.files.values())),
            "zip": put("app", "zip", y2app.make_zip(app_id, built.files)), "pictures": pictures}


def words(about: dict, listed: dict) -> dict:
    return {"name": about["name"].strip(), "author": str(listed.get("author") or listed["submitter"])[:60],
            "description": about["description"].strip(), "version": about["version"].strip(),
            "license": listed["license"], "api": about["api"], "permissions": sorted(about.get("permissions", [])),
            "repository": listed.get("repository", ""), "commit": listed.get("commit", "")}


def write_catalogue(state: dict) -> None:
    state["serial"] = max(int(time.time()), state["serial"] + 1)
    apps = [{"id": app_id, **{k: v for k, v in entry.items() if k not in PRIVATE}}
            for app_id, entry in sorted(state["apps"].items())]
    withdrawn = [{k: w[k] for k in ("id", "revision", "reason")} for w in state["withdrawn"]]
    body = json.dumps({"schema": 1, "serial": state["serial"], "apps": apps, "withdrawn": withdrawn},
                      ensure_ascii=False, indent=1).encode()
    signed = signing.sign(body, KEY_IDS[0], MAGIC)
    signing.read(signed, public_keys(), MAGIC)
    STORE.mkdir(parents=True, exist_ok=True)
    (STORE / "catalog.signed").write_bytes(signed)
    (STORE / "published.json").write_text(json.dumps(state, ensure_ascii=False, indent=1) + "\n")


def tidy(state: dict) -> None:
    """Only the files the catalogue names stay."""
    named = {"catalog.signed", "published.json"}
    for entry in state["apps"].values():
        named |= {entry["package"], entry["zip"], *entry["pictures"]}
    for path in sorted(STORE.rglob("*"), reverse=True):
        if path.is_file() and path.relative_to(STORE).as_posix() not in named:
            path.unlink()
        elif path.is_dir() and not any(path.iterdir()):
            path.rmdir()


def publish() -> list[str]:
    state, today, told = book(), date.today().isoformat(), []
    taken = {w["id"]: w for w in state["withdrawn"]}
    names: dict[str, str] = {}
    apps = {}
    for app_id, folder in folders().items():
        files, listed = source.read_folder(folder), listing(folder)
        about = source.manifest(files)
        if about["id"] != app_id:
            raise Problem(f"{folder} holds the app {about['id']}")
        if (other := names.setdefault(about["name"].strip().lower(), app_id)) != app_id:
            raise Problem(f"{app_id} and {other} have the same name")
        old, mark = state["apps"].get(app_id), source.digest(files)
        # A withdrawn app returns only when its source changed, above the revision taken back.
        if app_id in taken and not old and taken[app_id]["source_hash"] == mark:
            told.append(f"{app_id}: withdrawn, left out")
            continue
        if old and old["source_hash"] == mark and old["recipe"] == RECIPE:
            apps[app_id] = {**old, **words(about, listed)}
            continue
        entry = write_app(app_id, files, old or taken.get(app_id), today)
        apps[app_id] = {**entry, **words(about, listed)}
        may = ", ".join(apps[app_id]["permissions"]) or "nothing special"
        told.append(f"{app_id}: revision {entry['revision']}, {entry['size'] // 1024} KB, may use: {may}")
    told += [f"{app_id}: no longer offered" for app_id in state["apps"] if app_id not in apps]
    state["apps"] = apps
    write_catalogue(state)
    tidy(state)
    return told


def withdraw(app_id: str, reason: str) -> None:
    """Take a published app back: it leaves the store, and players that have it say why and don't open it."""
    state = book()
    entry = state["apps"].pop(app_id, None)
    if not entry:
        raise SystemExit(f"{app_id} is not in the store")
    state["withdrawn"] = [w for w in state["withdrawn"] if w["id"] != app_id]
    state["withdrawn"].append({"id": app_id, "revision": entry["revision"], "reason": reason,
                               "source_hash": entry["source_hash"], "added": entry["added"]})
    write_catalogue(state)
    tidy(state)


def verify() -> dict:
    """The store as a player would check it; raises when anything doesn't fit."""
    catalogue = signing.read((STORE / "catalog.signed").read_bytes(), public_keys(), MAGIC)
    for app in catalogue["apps"]:
        if hashlib.sha256((STORE / app["package"]).read_bytes()).hexdigest() != app["sha256"]:
            raise ValueError(f"{app['package']} is not the signed file")
        for path in (app["zip"], *app["pictures"]):
            if not (STORE / path).is_file():
                raise ValueError(f"{path} is missing")
    return catalogue
