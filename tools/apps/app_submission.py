"""An app submitted with the GitHub form, from the issue to a pull request (.github/workflows/app.yml).

Two jobs, because the code comes from strangers. `examine` fetches and builds it in a job whose token can read this
repository and nothing else. `propose` has the right to write, builds and runs nothing, and takes only the source,
whose every file it checks again. The pull request holds that source, no program: what players get is built and
signed later by the maintainer (app_store.py).
"""
import io
import json
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

import app_source as source
from app_source import Problem

ROOT = source.ROOT
sys.path.insert(0, str(ROOT / "tools/skins"))
import submission as shared  # noqa: E402
from submission import comment, field, plain, run  # noqa: E402

COMMUNITY = ROOT / "community-apps"
REPOSITORY = re.compile(r"https://(?:github\.com|gitlab\.com|codeberg\.org)/[A-Za-z0-9_.-]{1,80}/[A-Za-z0-9_.-]{1,100}?(?:\.git)?/?")
REFERENCE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._/-]{0,99}")
FOLDER = re.compile(r"[A-Za-z0-9_][A-Za-z0-9 ._-]*(?:/[A-Za-z0-9_][A-Za-z0-9 ._-]*)*")
LICENSES = {"MIT": "MIT", "Apache 2.0": "Apache-2.0", "BSD 3-Clause": "BSD-3-Clause", "MPL 2.0": "MPL-2.0",
            "GPL 2.0 or later": "GPL-2.0-or-later", "GPL 3.0 or later": "GPL-3.0-or-later", "0BSD": "0BSD"}
TREE_MAX = 64 << 20
STEPS = ("The form", "Getting your source", "The files and `manifest.json`", "Building it and taking its pictures")

NEXT = ("**It is not accepted yet.** Next, a person reads the code. If something has to change, they write it here in this issue. You have "
        "nothing to do until then. To change something yourself, push it and write a comment with `/check` here.")


def wishes(event: dict) -> dict:
    """What the form says, each part checked before it is used anywhere."""
    body = event["issue"]["body"] or ""
    repository, reference, folder = (field(body, name) for name in ("Repository", "Commit or tag", "Folder"))
    folder = folder.strip("/")
    if not REPOSITORY.fullmatch(repository):
        raise Problem("**Repository** has to be the address of a public repository on GitHub, GitLab or Codeberg, such as "
                      "`https://github.com/ann/chess`.")
    if reference and (not REFERENCE.fullmatch(reference) or ".." in reference):
        raise Problem("**Commit or tag** has to be a commit's number or a tag, or empty for the newest.")
    if folder and (not FOLDER.fullmatch(folder) or ".." in folder):
        raise Problem("**Folder** has to be the app's folder in the repository, or empty.")
    if not (license_name := LICENSES.get(field(body, "Licence"))):
        raise Problem("Please choose a licence in the form.")
    if "- [x]" not in field(body, "Before you submit").lower():
        raise Problem("Please tick the box in the form that you may share everything in the app.")
    return {"repository": repository.rstrip("/").removesuffix(".git"), "reference": reference, "folder": folder,
            "license": license_name, "about": plain(field(body, "What does it do, and why does it need its permissions?"), 1500)}


def read_tar(data: bytes) -> dict[str, bytes]:
    """The plain files of `git archive`; nothing is written anywhere."""
    files = {}
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        for entry in archive:
            if (entry.issym() or entry.islnk()) and source.belongs(entry.name):
                raise Problem(f"`{plain(entry.name, 80)}` is a link; please put the file itself there.")
            if entry.isreg() and source.belongs(entry.name):
                if len(files) > source.FILES_MAX or entry.size > source.BYTES_MAX:
                    raise Problem(f"The app has more than {source.FILES_MAX} files or a file above 16 MB.")
                files[entry.name] = archive.extractfile(entry).read()
    return files


def not_there(repository: str, reference: str, named: str | None) -> str:
    """Why the source can't be fetched. `named`: what `git ls-remote` lists, None when the repository can't be opened."""
    if named is None:
        return (f"I can't open the repository {repository}. Please check that the address is right and that the repository is public "
                "(on GitHub: Settings, at the very bottom, Change visibility).")
    if not reference:
        return f"The repository {repository} is there, but it is empty. Please push your app first."
    if re.fullmatch(r"[0-9a-f]{4,39}", reference):
        return (f"The repository is there, but I can't look up the short commit number `{reference}`. Please write the whole number "
                "(40 characters), or a tag.")
    tags = [name for name in re.findall(r"\trefs/tags/(\S+)$", named, re.M) if REFERENCE.fullmatch(name)]
    there = "Its tags are: " + ", ".join(f"`{name}`" for name in tags[-8:]) if tags else "It has no tags yet"
    return (f"The repository is there, but it has no tag or commit `{reference}`. {there}. Capital letters count, and the title of a "
            "release or the version in `manifest.json` is not a tag by itself. Create the tag, or leave **Commit or tag** empty for "
            "the newest.")


def fetch(repository: str, reference: str, folder: str) -> tuple[str, dict[str, bytes]]:
    """The commit, and the app's files in it."""
    with tempfile.TemporaryDirectory() as work:
        def git(*command: str) -> bytes:
            return subprocess.run(["git", "-c", "protocol.allow=never", "-c", "protocol.https.allow=always",
                                   "-c", "protocol.file.allow=" + ("always" if repository.startswith("/") else "never"),
                                   "-c", "credential.helper=", *command], cwd=work, check=True, capture_output=True, timeout=180,
                                  env={"PATH": "/usr/bin:/bin", "HOME": work, "GIT_TERMINAL_PROMPT": "0",
                                       "GIT_CONFIG_NOSYSTEM": "1"}).stdout
        try:
            git("init", "-q", "--bare")
            git("fetch", "-q", "--depth", "1", "--no-tags", "--", repository, reference or "HEAD")
            commit = git("rev-parse", "FETCH_HEAD^{commit}").decode().strip()
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
            try:
                named = git("ls-remote", "--heads", "--tags", "--", repository).decode("utf-8", "replace")
            except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
                named = None
            raise Problem(not_there(repository, reference, named)) from None
        try:
            tree = git("archive", "--format=tar", f"{commit}:{folder}" if folder else commit)
        except subprocess.CalledProcessError:
            raise Problem(f"The repository has no folder `{folder}`.") from None
        if len(tree) > TREE_MAX:
            raise Problem("The repository's folder is too large: put the app into a folder of its own.")
        return commit, read_tar(tree)


def examine(event: dict, out: Path) -> None:
    """The first job: OUT/report.json, and the source and pictures of the app when it builds."""
    out.mkdir(parents=True)
    report = {"problem": "", "commit": "", "size": 0, "hints": [], "step": 0}
    try:
        wish = wishes(event)
        report["step"] = 1
        report["commit"], files = fetch(wish["repository"], wish["reference"], wish["folder"])
        report["step"] = 2
        files = source.checked(files)
        report["hints"] = source.sdk().app_standard.hints(source.manifest(files), files)
        report["step"] = 3
        built = source.build(files)
        report["size"] = sum(map(len, built.files.values()))
        source.write_folder(out / "source", files)
        source.write_folder(out / "shots", {f"{name}.png": data for name, data in built.pictures.items()})
    except Problem as problem:
        report["problem"] = str(problem)
    (out / "report.json").write_text(json.dumps(report))


def place(about: dict, login: str) -> tuple[Path, dict | None]:
    """The app's folder, and its listing when this is a new version of the submitter's own app."""
    import app_store
    for other, folder in app_store.folders().items():
        name = json.loads((folder / "manifest.json").read_text())["name"]
        if other != about["id"] and name.strip().lower() != about["name"].strip().lower():
            continue
        listed = app_store.listing(folder)
        if other == about["id"] and listed.get("submitter") == login:
            return folder, listed
        raise Problem(f"There is already an app with the id `{other}` and the name {plain(name, 40)}. Please choose "
                      "others in `manifest.json`.")
    if any(w["id"] == about["id"] for w in app_store.book()["withdrawn"]):
        raise Problem("An app with this id was taken back from the store. Please write in this issue what changed, and wait "
                      "for a person.")
    return COMMUNITY / about["id"], None


def hint_lines(report: dict) -> str:
    """The hints of the app standard as a list, or "". They quote a stranger's names: only plain characters stay."""
    found = report.get("hints")
    said = [re.sub(r"//|www\.|[^A-Za-z0-9 .,:;()\"'?_/-]", " ", str(hint))[:500] for hint in found[:12]] if isinstance(found, list) else []
    return "\n".join(f"- {hint}" for hint in said)


def progress(report: dict) -> str:
    """Which checks passed and which one stopped it, or "" when that isn't what stopped it."""
    step = report.get("step")
    if not report["problem"] or not isinstance(step, int) or not 0 <= step < len(STEPS):
        return ""
    return "\n".join(f"- {'✅' if at < step else '❌' if at == step else '⬜'} {name}{'' if at <= step else ' (not checked yet)'}"
                     for at, name in enumerate(STEPS)) + "\n\n"


def advice(report: dict) -> str:
    """The same for the maker, to follow a comment."""
    lines = hint_lines(report)
    return ("\n\n**To look at again**, from [What makes a good app](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/"
            f"APP-STANDARD.md). These are automatic hints and may be wrong; if one doesn't fit, just say why:\n\n{lines}") if lines else ""


def request_text(about: dict, wish: dict, report: dict, login: str, number: int, old: list[str] | None, urls: list[str]) -> str:
    """The pull request: what a person has to look at before this may go to players."""
    meaning = source.sdk().PERMISSIONS
    wanted = sorted(about.get("permissions", []))
    new = [p for p in wanted if old is not None and p not in old]
    commit = str(report["commit"])
    return (f"**{plain(about['name'], 40)}** {plain(about['version'], 32)} by {login}{' (new version)' if old is not None else ''}\n\n"
            f"{plain(about['description'], 200)}\n\n" + "\n".join(f'<img src="{url}" width="360">' for url in urls)
            + "\n\n**It may:** " + (", ".join(meaning[p] + (" (**new**)" if p in new else "") for p in wanted) or "use the screen and the buttons only")
            + f"\n\n| | |\n| --- | --- |\n| Submitted by | {login} in #{number} |\n| Source | {wish['repository']} at `{commit}`"
            + (f", folder `{wish['folder']}`" if wish["folder"] else "") + f" |\n| Licence | {wish['license']} |\n"
            f"| Size | {int(report['size']) // 1024} KB |\n\n**In the maker's words:** {wish['about'] or '(nothing)'}\n\n"
            "This pull request holds the source, no program. It builds and runs in the simulator.\n\n"
            + (f"**Hints from the app standard** (automatic, may be wrong):\n{lines}\n\n" if (lines := hint_lines(report)) else "") +
            "**For you to check:**\n"
            "- [ ] The code does what the description says, and nothing else\n"
            "- [ ] It works for everybody and is easy to set up: no address, account or key of the maker, a general id, and what belongs "
            "to one service in one file (Y2Linux `docs/developer/APP-STANDARD.md`)\n"
            "- [ ] Each permission is needed; with `network`: where it connects to, and what it sends there\n"
            + ("- [ ] It syncs with anybody's server or account, asks where to save, and asks before it deletes "
               "(Y2Linux `docs/developer/SYNC-APPS.md`)\n" if "music" in wanted else "") +
            "- [ ] No code that is hard to read on purpose, and no copied logos, pictures or music\n\n"
            "Merging accepts the app. `tools/apps/apps.py publish` builds it from this source, signs it and puts it into the "
            f"store. Something has to change first? Write it in #{number}: the maker reads it there.\n\nCloses #{number}\n")


def propose(event: dict, result: Path) -> None:
    """The second job: a pull request with the source, or a comment saying what to fix."""
    number, login = int(event["issue"]["number"]), event["issue"]["user"]["login"]
    report = json.loads((result / "report.json").read_text())
    try:
        if report["problem"]:
            # It may quote the source: nobody is mentioned, no HTML.
            raise Problem(str(report["problem"])[:4000].replace("@", "(at)").replace("<", "(").replace("[", "("))
        if not re.fullmatch(r"[0-9a-f]{40}", str(report["commit"])):
            raise Problem("The checks didn't finish. Please try again.")
        wish = wishes(event)
        files = source.read_folder(result / "source")
        about = source.manifest(files)
        folder, listed = place(about, login)
    except Problem as problem:
        comment(number, f"Thanks for your app! Something needs fixing before it can go on:\n\n{progress(report)}**What to fix:** {problem}\n\n"
                "When it's fixed and pushed, edit the issue (a new commit or tag), or write a comment with `/check`. It is "
                "looked at again by itself. `y2app check` and `y2app sim --shots pictures` do the same on your computer; the "
                "[guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/APP-GUIDE.md) explains the rest." + advice(report))
        return
    old = sorted(json.loads((folder / "manifest.json").read_text()).get("permissions", [])) if listed else None
    listed = {**(listed or {}), "submitter": login, "issue": number, "license": wish["license"],
              "repository": wish["repository"], "commit": report["commit"], "folder": wish["folder"]}
    names = sorted(p.stem for p in (result / "shots").glob("*.png") if source.SHOT.fullmatch(p.stem))[:source.PICTURES]
    text = request_text(about, wish, report, login, number, old, shared.show_pictures(number, result / "shots", names))
    branch = f"app/issue-{number}"
    run("git", "checkout", "-q", "-B", branch)
    shutil.rmtree(folder, ignore_errors=True)
    source.write_folder(folder, files)
    (folder / source.LISTING).write_text(json.dumps(listed, ensure_ascii=False, indent=1) + "\n")
    run("git", "add", "-A", "-f", str(folder))
    if run("git", "status", "--porcelain", "--", str(folder)):
        run("git", "commit", "-q", "-m", f"apps: {plain(about['name'], 40)}, submitted by {login} (#{number})")
    run("git", "push", "-q", "--force", "origin", f"HEAD:refs/heads/{branch}")
    title = f"App: {plain(about['name'], 40)}"
    open_one = run("gh", "pr", "list", "--head", branch, "--state", "open", "--json", "number", "--jq", ".[0].number")
    if open_one:
        run("gh", "pr", "edit", open_one, "--title", title, "--body-file", "-", input=text)
        comment(number, f"Your new version builds and starts. It is in the same pull request: #{open_one}.\n\n{NEXT}" + advice(report))
    else:
        url = run("gh", "pr", "create", "--head", branch, "--base", "main", "--title", title, "--body-file", "-", input=text)
        comment(number, f"Your app builds and starts: {url}\n\n{NEXT}" + advice(report))
