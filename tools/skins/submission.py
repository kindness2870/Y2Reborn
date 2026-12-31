"""A skin submitted with the GitHub form, from the issue to a pull request (.github/workflows/skin.yml).

Two jobs, because the files come from strangers. `examine` opens them in a job whose token can read this
repository and nothing else. `propose` has the right to write, never opens a picture or font, and takes only
plain files with allowed names from the first job; everything else it works out again by itself.
"""
import json
import os
import re
import shutil
import subprocess
import tempfile
import urllib.request
from pathlib import Path

import files as rules
from files import Problem

ROOT = Path(__file__).resolve().parents[2]
COMMUNITY = ROOT / "community-skins"
ATTACHED = re.compile(r"https://github\.com/(?:user-attachments|SchulzCode/Y2Reborn)/files/\d+/[^\s()<>\"'/\\?#%]+\.zip",
                      re.I)
LICENSES = {
    "CC BY 4.0": "CC-BY-4.0",
    "CC BY-SA 4.0": "CC-BY-SA-4.0",
    "CC0 1.0": "CC0-1.0",
    "MIT": "MIT",
}
PREVIEWS = "skin-previews"
RAW = "https://raw.githubusercontent.com/SchulzCode/Y2Reborn"


def plain(text: str, limit: int) -> str:
    """A stranger's words inside our comment: no mentions, links, HTML or formatting."""
    return re.sub(r"\s+", " ", re.sub(r"[`@<>\[\]|*_#\\]|https?://", " ", str(text))).strip()[:limit]


def field(body: str, title: str) -> str:
    """What stands under a heading of the form."""
    match = re.search(rf"^### {re.escape(title)}\s*\n(.*?)(?=^### |\Z)", body.replace("\r\n", "\n"), re.M | re.S)
    text = match.group(1).strip() if match else ""
    return "" if text == "_No response_" else text


def attached_zip(event: dict) -> str:
    """The zip to look at: the new comment's, else the form's."""
    comment = event.get("comment")
    text = (comment["body"] if comment else field(event["issue"]["body"] or "", "The skin")) or ""
    found = ATTACHED.findall(text)
    if not found:
        raise Problem("I can't find the zip. Please drag it into the box **The skin** of the form (edit the "
                      "issue), or into a comment here, and wait until its name appears as a link.")
    return found[-1]


def download(url: str) -> bytes:
    with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "Y2Reborn"}), timeout=60) as answer:
        data = answer.read(rules.ZIP_MAX + 1)
    if len(data) > rules.ZIP_MAX:
        raise Problem("The zip is larger than 8 MB.")
    return data


def terms(event: dict) -> tuple[str, str]:
    """The licence and the origin of the pictures and fonts, from the form."""
    body = event["issue"]["body"] or ""
    license_name = LICENSES.get(field(body, "Licence"))
    if not license_name:
        raise Problem("Please choose a licence in the form.")
    origin = field(body, "Where do the pictures and fonts come from?")
    if len(origin) < 3:
        raise Problem("Please say in the form where the pictures and fonts come from (\"I drew them\" is fine).")
    if "- [x]" not in field(body, "Before you submit").lower():
        raise Problem("Please tick the box in the form that you may share everything in the skin.")
    return license_name, plain(origin, 1000)


def examine(event: dict, out: Path) -> None:
    """The first job: OUT/report.json, and the clean skin and its pictures when it passes."""
    import check
    out.mkdir(parents=True)
    report = {"problem": "", "warnings": []}
    try:
        terms(event)
        with tempfile.TemporaryDirectory() as work:
            checked = check.check(rules.read_zip(download(attached_zip(event))), Path(work))
            report["warnings"] = checked.warnings
            rules.write_folder(out / "skin", checked.files)
            (out / "shots").mkdir()
            for name, path in checked.pictures.items():
                shutil.copyfile(path, out / "shots" / f"{name}.png")
    except Problem as problem:
        report["problem"] = str(problem)
    except OSError:
        report["problem"] = "The zip couldn't be downloaded from GitHub. Please attach it again."
    (out / "report.json").write_text(json.dumps(report))


def place(name: str, login: str) -> tuple[Path, bool]:
    """The skin's folder, and whether this is a new version of the submitter's own skin."""
    import store
    skin_id = rules.make_id(name)
    if not skin_id:
        raise Problem("The skin's name needs at least two letters or digits from A to Z.")
    for other, folder in store.sources().items():
        same_name = rules.manifest({"skin.json": (folder / "skin.json").read_bytes()})["name"].lower() == name.lower()
        if other != skin_id and not same_name:
            continue
        if folder.parent == COMMUNITY and store.listing(folder).get("submitter") == login:
            return folder, True
        raise Problem(f"There is already a skin called {plain(name, 40)}. Please choose another name "
                      "(`name` in `skin.json`).")
    return COMMUNITY / skin_id, False


def run(*command: str, cwd: Path = ROOT, **extra) -> str:
    return subprocess.run(command, cwd=cwd, check=True, text=True, stdout=subprocess.PIPE, **extra).stdout.strip()


def comment(number: int, text: str) -> None:
    run("gh", "issue", "comment", str(number), "--body-file", "-", input=text)


def skin_pictures(shots: Path) -> list[str]:
    import render
    return [name for _, name, _ in render.SCREENS if (shots / f"{name}.png").is_file()]


def show_pictures(number: int, shots: Path, names: list[str]) -> list[str]:
    """Put the screenshots on a branch of their own; their addresses."""
    with tempfile.TemporaryDirectory() as work:
        tree = Path(work, "tree")
        if run("git", "ls-remote", "--heads", "origin", PREVIEWS):
            run("git", "fetch", "-q", "--depth", "1", "origin", PREVIEWS)
            run("git", "worktree", "add", "-q", "--detach", str(tree), "FETCH_HEAD")
        else:
            run("git", "worktree", "add", "-q", "--detach", str(tree))
            run("git", "checkout", "-q", "--orphan", PREVIEWS, cwd=tree)
            run("git", "rm", "-rfq", ".", cwd=tree)
        folder = tree / f"issue-{number}"
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir()
        for name in names:
            data = (shots / f"{name}.png").read_bytes()
            if data.startswith(b"\x89PNG\r\n\x1a\n") and len(data) < 1_000_000:
                (folder / f"{name}.png").write_bytes(data)
        run("git", "add", "-A", cwd=tree)
        if run("git", "status", "--porcelain", cwd=tree):
            run("git", "commit", "-q", "-m", f"Pictures of #{number}", cwd=tree)
            run("git", "push", "-q", "origin", f"HEAD:refs/heads/{PREVIEWS}", cwd=tree)
        commit = run("git", "rev-parse", "HEAD", cwd=tree)
        run("git", "worktree", "remove", "--force", str(tree))
    return [f"{RAW}/{commit}/issue-{number}/{name}.png" for name in names]


def propose(event: dict, result: Path) -> None:
    """The second job: a pull request with the skin, or a comment saying what to fix."""
    number, login = int(event["issue"]["number"]), event["issue"]["user"]["login"]
    report = json.loads((result / "report.json").read_text())
    try:
        if report["problem"]:
            # It may quote names out of the skin: nobody is mentioned, no HTML.
            raise Problem(str(report["problem"])[:3000].replace("@", "(at)").replace("<", "(").replace("[", "("))
        license_name, origin = terms(event)
        files = rules.read_folder(result / "skin")
        manifest = rules.manifest(files)
        name = str(manifest["name"]).strip()[:40]
        folder, update = place(name, login)
    except Problem as problem:
        comment(number, "Thanks for your skin! Something needs fixing before it can go on:\n\n"
                + "\n".join(f"- {line}" for line in str(problem).splitlines())
                + "\n\nWhen it's fixed, drag the new zip into a comment here. It is checked again by itself. "
                "The [skin guide](https://github.com/SchulzCode/Y2Reborn/blob/main/docs/skins.md) explains "
                "the messages.")
        return
    import store
    about = store.listing(folder) if update else {}
    background = store.colours(manifest)[0]
    red, green, blue = (int(background[i:i + 2], 16) for i in (1, 3, 5))
    shade = "light" if red * 3 + green * 6 + blue > 1280 else "dark"
    about |= {"license": license_name, "needs": about.get("needs", ""), "submitter": login, "issue": number,
              "credits": origin, "tags": [t for t in about.get("tags", []) if t not in ("light", "dark")] + [shade]}
    pictures = show_pictures(number, result / "shots", skin_pictures(result / "shots"))
    branch = f"skin/issue-{number}"
    run("git", "checkout", "-q", "-B", branch)
    shutil.rmtree(folder, ignore_errors=True)
    rules.write_folder(folder, files)
    (folder / rules.LISTING).write_text(json.dumps(about, ensure_ascii=False, indent=1) + "\n")
    run("git", "add", "-A", str(folder))
    if run("git", "status", "--porcelain", "--", str(folder)):
        run("git", "commit", "-q", "-m", f"skins: {plain(name, 40)}, submitted by {login} (#{number})")
    run("git", "push", "-q", "--force", "origin", f"HEAD:refs/heads/{branch}")
    warnings = "".join(f"\n- {plain(w, 300)}" for w in report["warnings"][:20])
    text = (f"**{plain(name, 40)}** by {plain(manifest.get('author', ''), 60) or login}"
            f"{' (new version)' if update else ''}\n\n{plain(manifest.get('description', ''), 300)}\n\n"
            + "\n".join(f'<img src="{url}" width="360">' for url in pictures)
            + f"\n\n| | |\n| --- | --- |\n| Submitted by | {login} in #{number} |\n| Licence | {license_name} |\n"
            f"| Pictures and fonts | {origin} |\n| Folder | `{folder.relative_to(ROOT)}` |\n"
            + (f"\nThe skin engine's warnings:{warnings}\n" if warnings else "")
            + "\nChecked by the tools: file kinds and sizes, every picture and font made anew, loads in Reborn. "
            "**For you to check:** copied logos or pictures, fonts that may not be shared, anything offensive.\n\n"
            "Merging accepts the skin. It reaches the store with the next `tools/skins/skins.py publish`.\n\n"
            f"Closes #{number}\n")
    title = f"Skin: {plain(name, 40)}"
    open_one = run("gh", "pr", "list", "--head", branch, "--state", "open", "--json", "number", "--jq", ".[0].number")
    if open_one:
        run("gh", "pr", "edit", open_one, "--title", title, "--body-file", "-", input=text)
        said = f"Your new version passed the checks and is in the same pull request: #{open_one}."
    else:
        url = run("gh", "pr", "create", "--head", branch, "--base", "main", "--title", title,
                  "--body-file", "-", input=text)
        said = f"Your skin passed the checks! It now waits for a person to look at it: {url}"
    comment(number, said + "\n\nTo change something, drag a new zip into a comment here."
            + (f"\n\nReborn noticed (it still works):{warnings}" if warnings else ""))


def event_from_github() -> dict:
    return json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())
