"""python3 -m unittest tools/apps/tests/test_apps.py: the app store's tools (needs Y2Linux beside this repository)."""
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools/apps"))
import app_source as source  # noqa: E402
import app_store as store  # noqa: E402
import app_submission as submission  # noqa: E402
import signing  # noqa: E402
from app_source import Problem  # noqa: E402

METRONOME = source.SDK / "metronome"
LISTED = {"author": "Ann", "submitter": "ann", "license": "MIT", "repository": "", "commit": ""}
FORM = """### Repository

{repository}

### Commit or tag

{reference}

### Folder

{folder}

### Licence

MIT

### What does it do, and why does it need its permissions?

It ticks. @everyone <b>

### Before you submit

- [x] I made this app
"""


def has_compiler() -> bool:
    try:
        return bool(source.sdk().arm_compiler())
    except source.sdk().Problem:
        return False


def files(**changes) -> dict[str, bytes]:
    return {**source.read_folder(METRONOME), **{name.replace("__", "/"): data for name, data in changes.items()}}


def about(**changes) -> bytes:
    return json.dumps({**json.loads((METRONOME / "manifest.json").read_text()), **changes}).encode()


def event(login="ann", **form) -> dict:
    body = FORM.format(**{"repository": "https://github.com/ann/chess", "reference": "_No response_", "folder": "_No response_", **form})
    return {"issue": {"number": 7, "body": body, "user": {"login": login}}}


class Rules(unittest.TestCase):
    def test_what_is_no_part_of_an_app_is_left_out(self):
        kept = source.checked({**files(), "readme.md": b"x", ".github/workflows/a.yml": b"x", "Makefile": b"x", "build/a.c": b"x", "tests/a.c": b"x"})
        self.assertEqual(sorted(kept), ["icon.png", "manifest.json", "metronome.c", "screenshots.txt"])

    def test_what_a_reader_could_miss_is_refused(self):
        for name, data, word in [("a.c", "int a; /* \u202e */".encode(), "invisible"), ("b.c", b"\x7fELF\0\0", "invisible"), ("c.c", b"\xff\xfe", "UTF-8"),
                                 ("assets/run", b"x", "assets"), ("assets/a.bin", b"\x7fELF..", "no programs"), ("assets/a.dat", b"#!/bin/sh", "no programs"),
                                 ("icon.png", b"GIF89a", "not a PNG"), ("a b?.c", b"", "names"), ("METRONOME.C", b"", "letter case"), ("big.h", b" " * (source.CODE_MAX + 1), "1 MB")]:
            with self.subTest(name), self.assertRaisesRegex(Problem, word):
                source.checked({**files(), name: data})

    def test_the_store_takes_no_home_and_no_full_access(self):
        for changes, word in [({"role": "home", "permissions": ["full_access"]}, "start screens"), ({"permissions": ["full_access"]}, "full access"),
                              ({"api": 1, "permissions": []}, "api"), ({"id": "a.b"}, "id"), ({"description": ""}, "description"), ({"power": "program"}, "unknown")]:
            with self.subTest(changes), self.assertRaisesRegex(Problem, word):
                source.manifest(files(**{"manifest.json": about(**changes)}))


@unittest.skipUnless(has_compiler() and shutil.which("bwrap"), "needs an ARM compiler (Y2_CC) and bubblewrap")
class Building(unittest.TestCase):
    def test_the_same_source_makes_the_same_package(self):
        packages = {source.sdk().tar_gz(source.build(files(), pictures=False).files) for _ in range(2)}
        self.assertEqual(len(packages), 1)

    def test_a_build_reaches_no_file_of_this_computer(self):
        with tempfile.NamedTemporaryFile("w", dir=Path.home(), prefix=".y2-secret-", suffix=".h") as secret:
            secret.write("int secret;\n")
            secret.flush()
            for line in (f'#include "{secret.name}"', f'__asm__(".incbin \\"{secret.name}\\"");'):
                with self.assertRaisesRegex(Problem, "No such file|not found|incbin"):
                    source.build(files(**{"x.c": line.encode()}), pictures=False)

    def test_an_app_that_looks_around_finds_nothing(self):
        look = rb'''#include "y2program.h"
#include <arpa/inet.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <unistd.h>
int main(void) {
    struct sockaddr_in to = {.sin_family = AF_INET, .sin_port = htons(53)};
    inet_pton(AF_INET, "1.1.1.1", &to.sin_addr);
    if (!connect(socket(AF_INET, SOCK_STREAM, 0), (struct sockaddr *)&to, sizeof(to))) return 7;
    if (!access("/home", F_OK) && !access("/etc/passwd", F_OK)) return 8;
    if (getenv("GITHUB_TOKEN") || getenv("Y2_LOOKED_FOR")) return 9;
    return 3;
}
'''
        with mock.patch.dict(os.environ, {"Y2_LOOKED_FOR": "x"}), self.assertRaisesRegex(Problem, r"error \(3\)"):
            source.build(files(**{"metronome.c": look}))

    def test_an_app_that_never_ends_or_floods_is_told(self):
        endless = b'#include <stdio.h>\nint main(void) { for (;;) puts("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"); }\n'
        greedy = b'#include <stdlib.h>\n#include <string.h>\nint main(void) { for (int i = 0; i < 192; i++) memset(malloc(1 << 24), 1, 1 << 24); }\n'
        # 3 GB and no more, should the limit fail; without the address checker's own limit, which an app can switch off.
        unchecked = b'const char *__asan_default_options(void) { return "hard_rss_limit_mb=0"; }\n' + greedy
        for code in (endless, greedy, *(() if os.environ.get("GITHUB_ACTIONS") else (unchecked,))):
            with mock.patch.object(source, "BUILD_SECONDS", 12), self.assertRaisesRegex(Problem, "sim"):
                source.build(files(**{"metronome.c": code}))

    def test_publish_withdraw_and_return(self):
        with tempfile.TemporaryDirectory() as folder, OwnStore(Path(folder)) as work:
            shutil.copytree(METRONOME, work / "apps/metronome")
            (work / "apps/metronome/listing.json").write_text(json.dumps(LISTED))
            self.assertIn("revision 1", store.publish()[0])
            self.assertEqual(store.publish(), [], "nothing changed")
            app = store.verify()["apps"][0]
            self.assertEqual((app["id"], app["permissions"], app["api"]), ("metronome", ["sound"], 2))
            with tarfile.open(work / "store" / app["package"]) as package:
                self.assertEqual(package.getnames(), ["icon.png", "manifest.json", "metronome"])
            store.withdraw("metronome", "Too loud")
            self.assertEqual(store.verify()["apps"], [])
            self.assertIn("left out", store.publish()[0])
            code = work / "apps/metronome/metronome.c"
            code.write_text(code.read_text().replace("12000", "9000"))
            self.assertIn("revision 2", store.publish()[0])
            listed = store.verify()
            self.assertEqual(listed["withdrawn"], [{"id": "metronome", "revision": 1, "reason": "Too loud"}])
            package = work / "store" / listed["apps"][0]["package"]
            package.write_bytes(package.read_bytes()[:-1] + b"x")
            self.assertRaisesRegex(ValueError, "not the signed file", store.verify)

    def test_a_submission_from_a_repository_to_a_pull_request(self):
        with tempfile.TemporaryDirectory() as folder, OwnStore(Path(folder)) as work:
            repository = work / "chess"
            shutil.copytree(METRONOME, repository / "app")
            (repository / "app/Makefile").write_text("all:\n\ttouch /tmp/never\n")
            commit = commit_all(repository)
            with mock.patch.object(submission, "REPOSITORY", submission.re.compile(".*")):
                sent = event(repository=str(repository), folder="app")
                submission.examine(sent, work / "result")
                report = json.loads((work / "result/report.json").read_text())
                self.assertEqual((report["problem"], report["commit"]), ("", commit))
                self.assertEqual(sorted(p.name for p in (work / "result/source").iterdir()), ["icon.png", "manifest.json", "metronome.c", "screenshots.txt"])
                done = proposed(sent, work / "result")
                listed = json.loads((work / "apps/metronome/listing.json").read_text())
                self.assertEqual((listed["submitter"], listed["commit"]), ("ann", commit))
                text = done["body"]
                self.assertIn("play sound", text)
                self.assertNotIn("@everyone", text)
                self.assertNotIn("<b>", text)
                # Nobody else gets its place, and a new permission is pointed at.
                self.assertRaisesRegex(Problem, "already an app", submission.place, source.manifest(files()), "eve")
                about_it = work / "result/source/manifest.json"
                about_it.write_bytes(about(permissions=["sound", "network"], version="2"))
                self.assertIn("use the internet (**new**)", proposed(sent, work / "result")["body"])
                # What the first job hands over is checked again.
                (work / "result/source/assets").mkdir()
                (work / "result/source/assets/a.bin").write_bytes(b"\x7fELF")
                self.assertIn("no programs", proposed(sent, work / "result")["comment"])

    def test_what_does_not_build_is_told(self):
        with self.assertRaisesRegex(Problem, "nothing_like_that"):
            source.build(files(**{"x.c": b"int main2(void) { return nothing_like_that; }"}))


class Submissions(unittest.TestCase):
    def test_the_form_is_checked_before_it_is_used(self):
        good = submission.wishes(event(folder="apps/chess", reference="v1.2"))
        self.assertEqual((good["repository"], good["folder"], good["reference"]), ("https://github.com/ann/chess", "apps/chess", "v1.2"))
        for form in [{"repository": "https://evil.example/ann/chess"}, {"repository": "ext::sh -c id"}, {"repository": "https://github.com/ann/chess --upload-pack=x"},
                     {"repository": "/etc"}, {"reference": "--upload-pack=x"}, {"reference": "a..b"}, {"folder": "../.."}, {"folder": "-x"}, {"folder": "a:b"}]:
            with self.subTest(form), self.assertRaises(Problem):
                submission.wishes(event(**form))

    def test_a_source_that_cannot_be_fetched_says_why(self):
        with tempfile.TemporaryDirectory() as work:
            repository = Path(work) / "app"
            repository.mkdir()
            git = ["git", "-C", str(repository), "-c", "user.name=t", "-c", "user.email=t@example.org"]
            subprocess.run([*git, "init", "-q"], check=True)

            def said(where, reference: str) -> str:
                with self.assertRaises(source.Problem) as problem:
                    submission.fetch(str(where), reference, "")
                return str(problem.exception)
            self.assertIn("is empty", said(repository, ""))
            subprocess.run([*git, "commit", "-q", "--allow-empty", "-m", "a"], check=True)
            self.assertIn("no tags yet", said(repository, "V1.3"))
            subprocess.run([*git, "tag", "v1.3"], check=True)
            self.assertIn("no tag or commit `V1.3`. Its tags are: `v1.3`", said(repository, "V1.3"))
            self.assertIn("40 characters", said(repository, "d2871339"))
            self.assertIn("can't open the repository", said(repository.parent / "none", ""))

    def test_the_maker_sees_which_check_stopped_it(self):
        text = submission.progress({"problem": "x", "step": 1})
        self.assertEqual([line[2] for line in text.strip().splitlines()], ["✅", "❌", "⬜", "⬜"])
        for report in ({"problem": "", "step": 3}, {"problem": "x"}, {"problem": "x", "step": "1"}, {"problem": "x", "step": 9}):
            self.assertEqual(submission.progress(report), "")

    def test_a_link_in_the_repository_is_no_way_out(self):
        with tempfile.TemporaryDirectory() as folder:
            repository = Path(folder, "chess")
            shutil.copytree(METRONOME, repository)
            (repository / "passwd.c").symlink_to("/etc/passwd")
            commit_all(repository)
            with self.assertRaisesRegex(Problem, "is a link"):
                submission.fetch(str(repository), "", "")
            with self.assertRaisesRegex(Problem, "no folder"):
                submission.fetch(str(repository), "", "nothing")


class Hints(unittest.TestCase):
    def test_hints_reach_the_maker_and_the_reader_as_plain_words(self):
        report = {"commit": "a" * 40, "size": 2048, "hints": ["Long files: a.c (900 lines).", "see https://x.dev @ann <b> [a](b) `c` | *d*"]}
        wish = submission.wishes(event())
        text = submission.request_text(json.loads(about()), wish, report, "ann", 7, None, [])
        for said in (text, submission.advice(report)):
            self.assertIn("- Long files: a.c (900 lines).", said)
            self.assertNotRegex(said, r"@ann|<b>|\[a\]|https://x")
        self.assertNotIn("Hints from the app standard", submission.request_text(json.loads(about()), wish, {**report, "hints": []}, "ann", 7, None, []))

    def test_no_or_odd_hints_say_nothing(self):
        for hints in ([], None, "text", {"a": 1}):
            self.assertEqual(submission.advice({"hints": hints}), "")
        self.assertEqual(submission.advice({}), "")

    def test_a_hint_never_refuses_an_app(self):
        found = {**files(), "extra.c": b'const char *server = "https://api.ann.dev";'}
        with tempfile.TemporaryDirectory() as work, mock.patch.object(submission, "fetch", return_value=("a" * 40, found)), \
                mock.patch.object(source, "build", return_value=source.Built(json.loads(about()), {})):
            submission.examine(event(), Path(work) / "out")
            report = json.loads((Path(work) / "out/report.json").read_text())
        self.assertEqual(report["problem"], "")
        self.assertIn("api.ann.dev", " ".join(report["hints"]))


class Published(unittest.TestCase):
    def test_the_published_store_is_whole_and_from_the_source_beside_it(self):
        state = store.book()
        self.assertEqual({a["id"] for a in store.verify()["apps"]}, set(state["apps"]))
        for app_id, entry in state["apps"].items():
            self.assertEqual(source.digest(source.read_folder(store.COMMUNITY / app_id)), entry["source_hash"], app_id)


class OwnStore:
    """The store's places in a folder of the test, signed with a key of its own."""

    def __init__(self, work: Path):
        self.work = work.resolve()

    def __enter__(self) -> Path:
        (self.work / "apps").mkdir()
        keys = {"public": None}
        self.patches = [mock.patch.object(store, "STORE", self.work / "store"), mock.patch.object(store, "COMMUNITY", self.work / "apps"),
                        mock.patch.object(submission, "COMMUNITY", self.work / "apps"), mock.patch.object(signing, "FOLDER", self.work / "keys"),
                        mock.patch.object(store, "public_keys", lambda: {"apps-2026-a": keys["public"]})]
        for patch in self.patches:
            patch.start()
        keys["public"] = signing.make_key("apps-2026-a")
        return self.work

    def __exit__(self, *_):
        for patch in self.patches:
            patch.stop()


def commit_all(repository: Path) -> str:
    who = {"GIT_AUTHOR_NAME": "a", "GIT_AUTHOR_EMAIL": "a@example.com", "GIT_COMMITTER_NAME": "a", "GIT_COMMITTER_EMAIL": "a@example.com"}
    for command in (["init", "-q"], ["add", "-A", "-f"], ["commit", "-q", "-m", "x"]):
        subprocess.run(["git", *command], cwd=repository, check=True, env={**os.environ, **who})
    return subprocess.run(["git", "rev-parse", "HEAD"], cwd=repository, check=True, capture_output=True, text=True).stdout.strip()


def proposed(sent: dict, result: Path) -> dict:
    """What the second job would send: the pull request's text, or the comment."""
    said = {"body": "", "comment": ""}

    def run(*command, **extra):
        if command[:3] in (("gh", "pr", "create"), ("gh", "pr", "edit")):
            said["body"] = extra["input"]
        return ""

    def comment(_, text):
        said["comment"] = text
    with mock.patch.object(submission, "run", run), mock.patch.object(submission, "comment", comment), \
            mock.patch.object(submission.shared, "show_pictures", lambda *_: []):
        submission.propose(sent, result)
    return said


if __name__ == "__main__":
    unittest.main()
