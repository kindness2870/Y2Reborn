"""What a skin folder may hold, reading submitted zips, and packages that come out the same every time.

The names follow crates/reborn-store/src/package.rs (`valid_name`): what passes here installs there.
"""
import gzip
import hashlib
import io
import json
import re
import tarfile
import zipfile
from pathlib import Path

KINDS = {"png", "jpg", "jpeg", "webp", "ttf", "otf", "txt"}
PICTURES = {"png", "jpg", "jpeg", "webp"}
FONTS = {"ttf", "otf"}
FILES_MAX = 100
ZIP_MAX = 8 * 1024 * 1024
UNPACKED_MAX = 24 * 1024 * 1024
MANIFEST_MAX = 256 * 1024
TEXT_MAX = 64 * 1024
LISTING = "listing.json"
ID = re.compile(r"[a-z0-9](?:[a-z0-9-]{0,38}[a-z0-9])")
PART = re.compile(r"(?![. ])[A-Za-z0-9 ._-]+(?<![. ])")
# What computers put into folders by themselves.
LITTER = re.compile(r"(^|/)(__MACOSX(/|$)|\.DS_Store$|\._|Thumbs\.db$|desktop\.ini$)", re.I)


class Problem(Exception):
    """Something the skin's maker can fix, in words for them."""


def kind(name: str) -> str:
    return name.rsplit(".", 1)[-1].lower() if "." in name else ""


def valid_name(name: str) -> bool:
    if name == "skin.json":
        return True
    parts = name.split("/")
    return (len(name) <= 120 and len(parts) <= 3 and all(PART.fullmatch(p) for p in parts)
            and kind(name) in KINDS)


def make_id(name: str) -> str:
    """A folder name from a skin's name: "Neon Night!" -> "neon-night"."""
    text = re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")[:40].strip("-")
    return text if ID.fullmatch(text) else ""


def check_files(files: dict[str, bytes]) -> dict[str, bytes]:
    """The same files, once every name and size is one a skin may have."""
    if "skin.json" not in files:
        raise Problem("There is no `skin.json` in the skin's folder.")
    wrong = [name for name in files if not valid_name(name)]
    if wrong:
        raise Problem("These files can't be part of a skin (only `skin.json`, PNG, JPEG and WebP pictures, "
                      "TTF and OTF fonts and TXT files, with plain letters in their names): "
                      + ", ".join(f"`{re.sub('[^A-Za-z0-9 ._/-]', '?', name)[:80]}`" for name in wrong[:8]))
    if len(files) > FILES_MAX:
        raise Problem(f"The skin has {len(files)} files; at most {FILES_MAX} are allowed.")
    if len({name.lower() for name in files}) != len(files):
        raise Problem("Two files have the same name in different letter case.")
    if sum(map(len, files.values())) > UNPACKED_MAX:
        raise Problem("The skin is too large (at most 24 MB).")
    if len(files["skin.json"]) > MANIFEST_MAX:
        raise Problem("`skin.json` is larger than 256 KB.")
    return files


def read_zip(data: bytes) -> dict[str, bytes]:
    """The skin's files in a submitted zip: the folder that holds `skin.json`, as names inside it."""
    if len(data) > ZIP_MAX:
        raise Problem("The zip is larger than 8 MB.")
    try:
        archive = zipfile.ZipFile(io.BytesIO(data))
        infos = [i for i in archive.infolist() if not i.is_dir() and not LITTER.search(i.filename)]
        if len(infos) > 4 * FILES_MAX:
            raise Problem(f"The zip has more than {FILES_MAX} files.")
        roots = {i.filename[:-len("skin.json")] for i in infos if i.filename.split("/")[-1] == "skin.json"}
        if not roots:
            raise Problem("There is no `skin.json` in the zip.")
        if len(roots) > 1:
            raise Problem("The zip has more than one skin. Please submit each skin by itself.")
        root = roots.pop()
        files, total = {}, 0
        for info in infos:
            if not info.filename.startswith(root):
                continue
            if (info.external_attr >> 16) & 0o170000 == 0o120000:
                raise Problem("The zip has a link in it; please put the file itself there.")
            with archive.open(info) as source:
                content = source.read(UNPACKED_MAX - total + 1)
            total += len(content)
            if total > UNPACKED_MAX:
                raise Problem("The skin is too large (at most 24 MB unpacked).")
            name = info.filename[len(root):]
            if name in files:
                raise Problem("The zip has a file twice.")
            files[name] = content
    except (zipfile.BadZipFile, NotImplementedError, RuntimeError, EOFError, OSError, ValueError) as error:
        raise Problem("The zip can't be read. Please make it again.") from error
    # The page that made the zip, or another tool, may have left these; they are written on our side.
    for ours in (LISTING, "store.json"):
        files.pop(ours, None)
    return check_files(files)


def read_folder(folder: Path) -> dict[str, bytes]:
    files = {}
    for path in sorted(folder.rglob("*")):
        name = path.relative_to(folder).as_posix()
        if path.is_symlink():
            raise Problem(f"`{name}` is a link.")
        if path.is_file() and name not in (LISTING, "store.json") and not LITTER.search(name):
            files[name] = path.read_bytes()
    return check_files(files)


def write_folder(folder: Path, files: dict[str, bytes]) -> None:
    for name, data in files.items():
        if not valid_name(name):
            raise ValueError(name)
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def manifest(files: dict[str, bytes]) -> dict:
    try:
        skin = json.loads(files["skin.json"].decode("utf-8-sig"))
    except (UnicodeDecodeError, ValueError, RecursionError) as error:
        raise Problem(f"`skin.json` can't be read: {error}") from None
    if not isinstance(skin, dict):
        raise Problem("`skin.json` must start with `{`.")
    return skin


def digest(files: dict[str, bytes]) -> str:
    """One hash for a folder's content."""
    total = hashlib.sha256()
    for name in sorted(files):
        total.update(f"{name}\0{hashlib.sha256(files[name]).hexdigest()}\n".encode())
    return total.hexdigest()


def tar_gz(files: dict[str, bytes]) -> bytes:
    """The package the player installs: plain ustar entries, no dates or owners."""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as archive:
        for name in sorted(files):
            info = tarfile.TarInfo(name)
            info.size, info.mode = len(files[name]), 0o644
            archive.addfile(info, io.BytesIO(files[name]))
    return gzip.compress(raw.getvalue(), 9, mtime=0)


def zip_for_computers(folder: str, files: dict[str, bytes]) -> bytes:
    """The same skin as a zip to copy into Skins by hand."""
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name in sorted(files):
            info = zipfile.ZipInfo(f"{folder}/{name}", (2026, 1, 1, 0, 0, 0))
            info.compress_type, info.external_attr = zipfile.ZIP_DEFLATED, 0o644 << 16
            archive.writestr(info, files[name])
    return out.getvalue()
