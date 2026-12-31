"""An app's source: what may be in it, and building it where it can reach nothing.

The rules for the manifest and the program are the SDK's own (`y2app` in Y2Linux, beside this repository).
"""
import hashlib
import importlib.machinery
import importlib.util
import json
import os
import re
import resource
import shutil
import subprocess
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SDK = Path(os.environ.get("Y2_SDK", ROOT.parent / "Y2Linux/sdk")).resolve()
LISTING = "listing.json"
CODE = {"c", "h", "cpp", "cc", "hpp"}
ASSETS = {"png", "jpg", "jpeg", "bmp", "txt", "json", "csv", "tsv", "wav", "raw", "bin", "dat", "ttf", "otf"}
FILES_MAX = 400
BYTES_MAX = 16 << 20
CODE_MAX = 1 << 20
PACKAGE_MAX = 8 << 20
PICTURES = 6
BUILD_SECONDS = 180
ID = re.compile(r"[a-z0-9](?:[a-z0-9-]{0,38}[a-z0-9])")
PART = re.compile(r"[A-Za-z0-9_][A-Za-z0-9 ._-]*(?<![. ])")
SHOT = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,39}")
# Characters that make code look different from what the compiler reads.
HIDDEN = re.compile("[\u202a-\u202e\u2066-\u2069\u200b-\u200f\u2060\ufeff]")


class Problem(Exception):
    """Something the app's maker can fix, in words for them."""


def sdk():
    """`y2app` as a module."""
    path = SDK / "y2app"
    if not path.is_file():
        raise SystemExit(f"no SDK at {SDK}: check out Y2Linux beside this repository, or set Y2_SDK")
    loader = importlib.machinery.SourceFileLoader("y2app", str(path))
    module = importlib.util.module_from_spec(importlib.util.spec_from_loader("y2app", loader))
    loader.exec_module(module)
    return module


def kind(name: str) -> str:
    return name.rsplit(".", 1)[-1].lower() if "." in name.split("/")[-1] else ""


def belongs(name: str) -> bool:
    """Whether a file of a repository is part of the app; the rest of it (readme, tests) is left out."""
    parts = name.split("/")
    if any(part.startswith(".") for part in parts) or parts[0] in ("build", "tests", "test"):
        return False
    return (parts[0] == "assets" or kind(name) in CODE or name in ("manifest.json", "screenshots.txt", "icon.png")
            or (len(parts) == 1 and name.startswith(("LICENSE", "COPYING"))))


def checked(files: dict[str, bytes]) -> dict[str, bytes]:
    """The app's own files, once each is one it may have; `Problem` names all that are not."""
    own, said = {name: data for name, data in files.items() if belongs(name)}, []
    if "manifest.json" not in own:
        raise Problem("There is no `manifest.json` in the app's folder.")
    if len(own) > FILES_MAX or sum(map(len, own.values())) > BYTES_MAX:
        raise Problem(f"The app has more than {FILES_MAX} files or {BYTES_MAX >> 20} MB.")
    for name, data in own.items():
        shown = re.sub(r"[^A-Za-z0-9 ._/-]", "?", name)[:80]
        parts = name.split("/")
        if len(name) > 120 or len(parts) > 5 or not all(PART.fullmatch(part) for part in parts):
            said.append(f"`{shown}`: use letters, digits, - and _ in names")
        elif parts[0] == "assets":
            if kind(name) not in ASSETS or data[:4] == b"\x7fELF" or data[:2] == b"#!" or data[:8] == b"!<arch>\n":
                said.append(f"`{shown}`: `assets` may hold {', '.join(sorted(ASSETS))}, and no programs")
        elif name == "icon.png":
            said += (problem.replace("icon.png", "`icon.png`") for problem in sdk().icon_problems(data))
        else:
            try:
                text = data.decode("utf-8")
            except UnicodeDecodeError:
                said.append(f"`{shown}` is not plain UTF-8 text")
                continue
            if "\0" in text or HIDDEN.search(text.removeprefix("\ufeff")):
                said.append(f"`{shown}` has invisible characters that hide what the code does")
            if len(data) > CODE_MAX:
                said.append(f"`{shown}` is larger than 1 MB; data belongs into `assets`")
    if len({name.lower() for name in own}) != len(own):
        said.append("Two files have the same name in different letter case.")
    if said:
        raise Problem("\n".join(said[:20]))
    return own


def manifest(files: dict[str, bytes]) -> dict:
    """The manifest, by the player's rules and the store's."""
    try:
        about = json.loads(files["manifest.json"])
    except (ValueError, RecursionError) as error:
        raise Problem(f"`manifest.json` can't be read: {error}") from None
    said = sdk().manifest_problems(about)
    if not said:
        if not ID.fullmatch(about["id"]):
            said.append('"id" may have small letters, digits and - in the store, 2 to 40 of them')
        if about["role"] != "app":
            said.append('The store takes apps, no start screens ("role": "home")')
        if about["api"] < 2:
            said.append('"api" has to be 2 or newer')
        if "full_access" in about.get("permissions", []):
            said.append("The store takes no app with full access")
        if not about.get("description"):
            said.append('"description" is missing: a sentence for the store')
    if said:
        raise Problem("\n".join(said))
    return about


def read_folder(folder: Path) -> dict[str, bytes]:
    files = {}
    for path in sorted(folder.rglob("*")):
        name = path.relative_to(folder).as_posix()
        if path.is_symlink():
            if belongs(name):
                raise Problem(f"`{name}` is a link.")
        elif path.is_file() and belongs(name):
            files[name] = path.read_bytes()
    return checked(files)


def write_folder(folder: Path, files: dict[str, bytes]) -> None:
    for name, data in files.items():
        if not all(PART.fullmatch(part) for part in name.split("/")):
            raise ValueError(name)
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def digest(files: dict[str, bytes]) -> str:
    """One hash for a folder's content."""
    total = hashlib.sha256()
    for name in sorted(files):
        total.update(f"{name}\0{hashlib.sha256(files[name]).hexdigest()}\n".encode())
    return total.hexdigest()


# ---- Building ----

@dataclass
class Built:
    manifest: dict
    files: dict[str, bytes]
    pictures: dict[str, bytes] = field(default_factory=dict)


def bounded() -> None:
    """In the child: no file or output above 64 MB, and no core file."""
    resource.setrlimit(resource.RLIMIT_FSIZE, (64 << 20, 64 << 20))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


def capped() -> list[str]:
    """What keeps a build from taking all memory or starting programs without end, whatever its code does.
    GitHub's machines have no user session for it; they are thrown away after the job.
    """
    if os.environ.get("GITHUB_ACTIONS"):
        return []
    cap = ["systemd-run", "--user", "--scope", "--quiet", "--collect", "-p", "MemoryMax=2G", "-p", "MemorySwapMax=0",
           "-p", "TasksMax=256", "--"]
    if not shutil.which(cap[0]) or subprocess.run([*cap, "true"], capture_output=True).returncode:
        raise SystemExit("apps are built inside a memory limit, which needs a systemd user session here")
    return cap


def sandboxed(command: list[str], work: Path, compiler: Path) -> tuple[int, str]:
    """Run the SDK's tool on a stranger's source: it sees the system's programs, the SDK and `work`, and has no
    network, no home and no other process. Its exit code and the end of what it said.
    """
    environment = {"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8", "HOME": str(work), "TMPDIR": "/tmp", "Y2_CC": str(compiler)}
    if not shutil.which("bwrap"):
        raise SystemExit("bubblewrap (bwrap) is needed to build apps safely")
    seen = [Path("/usr"), SDK]
    if not compiler.is_relative_to("/usr"):
        seen.append(compiler.parents[1])
    # Arch has one /usr/lib for all; Debian has /usr/lib64 with the loader in it.
    lib64 = "usr/lib64" if Path("/usr/lib64").is_dir() else "usr/lib"
    command = [*capped(), "bwrap", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv",
               *(part for name, value in environment.items() for part in ("--setenv", name, value)),
               "--symlink", "usr/lib", "/lib", "--symlink", lib64, "/lib64", "--symlink", "usr/bin", "/bin",
               "--ro-bind-try", "/etc/ld.so.cache", "/etc/ld.so.cache", "--ro-bind-try", "/etc/alternatives", "/etc/alternatives",
               "--proc", "/proc", "--dev", "/dev",
               "--tmpfs", "/tmp", *(part for path in seen for part in ("--ro-bind", str(path), str(path))),
               "--bind", str(work), str(work), "--chdir", str(work), *command]
    with tempfile.TemporaryFile() as said:
        try:
            code = subprocess.run(command, cwd=work, stdin=subprocess.DEVNULL, stdout=said,
                                  stderr=subprocess.STDOUT, preexec_fn=bounded, timeout=BUILD_SECONDS).returncode
        except subprocess.TimeoutExpired:
            return 1, f"It wasn't done after {BUILD_SECONDS} seconds."
        said.seek(max(0, said.seek(0, os.SEEK_END) - 8000))
        return code, said.read().decode("utf-8", "replace")


def build(files: dict[str, bytes], pictures: bool = True) -> Built:
    """The package's files and the pictures of the app, from its checked source."""
    y2app = sdk()
    about = manifest(files)
    with tempfile.TemporaryDirectory(prefix="y2-app-") as folder:
        work = Path(folder).resolve()
        app = work / "app"
        write_folder(app, files)
        try:
            compiler = Path(y2app.arm_compiler()).absolute()
        except y2app.Problem as problem:
            raise SystemExit(problem) from None

        def tool(*command: str) -> None:
            code, said = sandboxed(["/usr/bin/python3", "-I", str(SDK / "y2app"), *command], work, compiler)
            if code:
                said = said.replace(str(work), "").replace("`", "'").strip()
                raise Problem(f"`y2app {command[0]}` failed. It said:\n\n```\n{said[-2500:]}\n```")

        tool("build", str(app))
        out = app / "build" / about["id"]
        try:
            built, content = y2app.check_built(out)
        except y2app.Problem as problem:
            raise Problem(str(problem)) from None
        if built != about:
            raise Problem("The built app has another manifest than the source.")
        if len(y2app.tar_gz(content)) > PACKAGE_MAX:
            raise Problem("The app is too large: at most 8 MB packed.")
        done = Built(about, content)
        if pictures:
            shots = work / "shots"
            tool("sim", str(app), "--shots", str(shots))
            for path in sorted(shots.glob("*.png"))[:PICTURES] if shots.is_dir() and not shots.is_symlink() else ():
                if SHOT.fullmatch(path.stem) and path.is_file() and not path.is_symlink() and path.stat().st_size < 1_000_000:
                    done.pictures[path.stem] = path.read_bytes()
            if not done.pictures:
                raise Problem("There is no picture of the app: `screenshots.txt` has to take one (`shot start`).")
        return done
