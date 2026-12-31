#!/usr/bin/env python3
"""render.py SKIN OUT: does Reborn's own skin engine take the skin, and what do its screens look like?

Writes OUT/<screen>.png and prints {"error": …, "warnings": […]}. Runs in the sandbox, as clean.py.
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "tools/preview")]
PREVIEW = ROOT / "target/debug/reborn-preview"
# (reborn-preview's state, the file's name, what it is called in the gallery and on the player)
SCREENS = (
    ("14-now-playing", "now-playing", "Now Playing"),
    ("04-home-playing", "home", "Home"),
    ("10-songs", "songs", "Songs"),
    ("08-albums", "cover-flow", "Cover Flow"),
    ("20-settings", "settings", "Settings"),
)


def render(skin: Path, out: Path) -> dict:
    import render_previews
    with tempfile.TemporaryDirectory() as work:
        states = ",".join(state for state, _, _ in SCREENS)
        run = subprocess.run([PREVIEW, work, "--skin", skin, "--only", states], cwd=ROOT, text=True,
                             stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=120)
        lines = run.stderr.splitlines()
        warnings = [line.removeprefix("skin warning: ") for line in lines if line.startswith("skin warning: ")]
        if run.returncode:
            reason = next((line for line in lines if line.startswith("Error: ")), "")
            reason = reason.removeprefix("Error: ").strip('"').replace(f"skin {skin}: ", "")
            return {"error": reason or "Reborn stopped while it drew this skin.", "warnings": warnings}
        raster = render_previews.Rasterizer(ROOT)
        raster.load_skin(Path(work))
        raster.load_glyphs(Path(work))
        out.mkdir(parents=True, exist_ok=True)
        for state, name, _ in SCREENS:
            quads = json.loads(Path(work, f"{state}.json").read_text())["quads"]
            raster.render(quads).save(out / f"{name}.png")
    return {"error": "", "warnings": warnings}


if __name__ == "__main__":
    print(json.dumps(render(Path(sys.argv[1]).resolve(), Path(sys.argv[2]))))
