#!/usr/bin/env python3
"""Make skin-pictures/: what the shipped skins and Reborn's own two looks look like, for the
player's Skins page without Wi-Fi. A shipped skin's picture is its published Now Playing; Reborn's
are rendered. `<id>.webp` is the whole screen, `<id>-small.webp` the same squeezed into the square
of a thumbnail (the player draws it back in the screen's shape)."""
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
STORE = ROOT / "site/skins/store"
OUT = ROOT / "skin-pictures"
SIDE = 128
STATE = "14-now-playing"


def published(skin: str) -> Path:
    """The newest published Now Playing (`<revision>-now-playing-<hash>.webp`)."""
    found = (STORE / skin).glob("*-now-playing-*.webp")
    return max(found, key=lambda file: int(file.name.split("-", 1)[0]))


def rendered(light: bool, folder: Path) -> Path:
    extra = ["--light"] if light else []
    preview = ROOT / "target/debug/reborn-preview"
    subprocess.run([preview, *extra, "--only", STATE, folder], check=True, cwd=ROOT)
    render = ROOT / "tools/preview/render_previews.py"
    subprocess.run([sys.executable, render, folder, "--output", folder], check=True, stdout=subprocess.DEVNULL)
    return folder / f"{STATE}.png"


def keep(source: Path, name: str) -> None:
    picture = Image.open(source).convert("RGB")
    if source.suffix == ".webp":
        (OUT / f"{name}.webp").write_bytes(source.read_bytes())
    else:
        picture.save(OUT / f"{name}.webp", quality=82, method=6)
    small = picture.resize((SIDE, SIDE), Image.Resampling.LANCZOS)
    small.save(OUT / f"{name}-small.webp", quality=80, method=6)


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for skin in sorted(path.name for path in (ROOT / "skins").iterdir() if path.is_dir()):
        keep(published(skin), skin)
    for name, light in (("reborn", False), ("reborn-light", True)):
        with tempfile.TemporaryDirectory() as folder:
            keep(rendered(light, Path(folder)), name)


if __name__ == "__main__":
    main()
