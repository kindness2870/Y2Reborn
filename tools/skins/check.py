"""One skin from "files of a stranger" to "clean files, warnings and pictures", in a sandbox."""
import json
import os
import shutil
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

import files as rules
from files import Problem

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


@dataclass
class Checked:
    files: dict[str, bytes]
    manifest: dict
    warnings: list[str] = field(default_factory=list)
    pictures: dict[str, Path] = field(default_factory=dict)


def sandboxed(script: str, source: Path, target: Path) -> str:
    """Run one of our scripts on `source`, writing only `target`: no network, no home, no other process.

    A GitHub job that holds no rights is a sandbox of its own (REBORN_SKINS_IN_CI).
    """
    command = [sys.executable, "-I", str(HERE / script), str(source), str(target)]
    if not os.environ.get("REBORN_SKINS_IN_CI"):
        if not shutil.which("bwrap"):
            raise SystemExit("bubblewrap (bwrap) is needed to open skins safely")
        command = ["bwrap", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv",
                   "--setenv", "PATH", "/usr/bin", "--setenv", "LANG", "C.UTF-8",
                   "--ro-bind", "/usr", "/usr", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib", "/lib64",
                   "--symlink", "usr/bin", "/bin", "--ro-bind-try", "/etc/ld.so.cache", "/etc/ld.so.cache",
                   "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp",
                   "--ro-bind", str(ROOT), str(ROOT), "--ro-bind", str(source), str(source),
                   "--bind", str(target), str(target), "--chdir", str(ROOT), *command]
    run = subprocess.run(command, capture_output=True, text=True, timeout=300)
    if run.returncode:
        print(run.stderr[-2000:], file=sys.stderr)
        raise Problem("The skin couldn't be checked: a file in it breaks the tools that read it.")
    return run.stdout


def check(files: dict[str, bytes], work: Path) -> Checked:
    """Raises `Problem` with everything the maker has to fix."""
    raw, clean, shots = (work / name for name in ("raw", "clean", "shots"))
    for folder in (raw, clean, shots):
        folder.mkdir(parents=True)
    skin = rules.manifest(files)
    if not isinstance(skin.get("name"), str) or not skin["name"].strip():
        raise Problem("`skin.json` has no `name`.")
    rules.write_folder(raw, files)
    problems = json.loads(sandboxed("clean.py", raw, clean))
    if problems:
        raise Problem("\n".join(problems))
    done = rules.read_folder(clean)
    result = json.loads(sandboxed("render.py", clean, shots))
    if result["error"]:
        raise Problem(f"Reborn can't use this skin: {result['error']}")
    return Checked(done, skin, result["warnings"], {p.stem: p for p in sorted(shots.glob("*.png"))})
