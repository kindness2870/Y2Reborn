"""python3 -m unittest discover tools/skins/tests: the store's tools (reborn-preview must be built)."""
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools/skins"))
import check  # noqa: E402
import files  # noqa: E402
import signing  # noqa: E402
import store  # noqa: E402
import submission  # noqa: E402

EMBER = ROOT / "docs/skin-example/Ember"


def pack(entries: dict[str, bytes], link: str = "") -> bytes:
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, data in entries.items():
            info = zipfile.ZipInfo(name)
            info.compress_type = zipfile.ZIP_DEFLATED
            if name == link:
                info.external_attr = 0o120777 << 16
            archive.writestr(info, data)
    return out.getvalue()


def ember(**changes: bytes) -> bytes:
    found = {f"Ember/{p.relative_to(EMBER).as_posix()}": p.read_bytes() for p in EMBER.rglob("*") if p.is_file()}
    return pack(found | {f"Ember/{k}": v for k, v in changes.items()})


class Zips(unittest.TestCase):
    def test_the_folder_with_the_skin_is_found_and_litter_ignored(self):
        got = files.read_zip(pack({"My Skins/Neon/skin.json": b"{}", "My Skins/Neon/images/a.png": b"x",
                                   "__MACOSX/Neon/._skin.json": b"x", "My Skins/Neon/.DS_Store": b"x",
                                   "My Skins/readme.html": b"x", "My Skins/Neon/listing.json": b"x"}))
        self.assertEqual(sorted(got), ["images/a.png", "skin.json"])

    def test_what_is_no_skin_is_refused_with_words(self):
        skin = {"skin.json": b"{}"}
        for name, data, part in [
            ("script", pack(skin | {"run.sh": b""}), "can't be part"),
            ("escape", pack(skin | {"../../evil.png": b""}), "can't be part"),
            ("absolute", pack(skin | {"/etc/evil.png": b""}), "can't be part"),
            ("link", pack(skin | {"a.png": b"/etc/passwd"}, link="a.png"), "link"),
            ("two skins", pack({"a/skin.json": b"{}", "b/skin.json": b"{}"}), "more than one"),
            ("none", pack({"a.png": b""}), "no `skin.json`"),
            ("bomb", pack(skin | {"a.png": bytes(files.UNPACKED_MAX + 1)}), "too large"),
            ("case", pack(skin | {"a.png": b"", "A.png": b""}), "letter case"),
            ("junk", b"PK\x03\x04 nonsense", "can't be read"),
        ]:
            with self.subTest(name), self.assertRaisesRegex(files.Problem, part):
                files.read_zip(data)

    def test_packages_come_out_the_same_every_time(self):
        content = {"skin.json": b"{}", "b.png": b"b", "a.png": b"a"}
        self.assertEqual(files.tar_gz(content), files.tar_gz(dict(reversed(content.items()))))


class Checks(unittest.TestCase):
    def problem(self, data: bytes) -> str:
        with tempfile.TemporaryDirectory() as work, self.assertRaises(files.Problem) as caught:
            check.check(files.read_zip(data), Path(work))
        return str(caught.exception)

    def test_pictures_are_made_anew(self):
        from PIL import Image
        from PIL.PngImagePlugin import PngInfo
        out, info = io.BytesIO(), PngInfo()
        info.add_text("Comment", "HIDDEN-PAYLOAD")
        Image.new("RGBA", (8, 8), (1, 2, 3, 128)).save(out, "PNG", pnginfo=info)
        with tempfile.TemporaryDirectory() as work:
            done = check.check(files.read_zip(ember(**{"images/x.png": out.getvalue() + b"TRAILING"})), Path(work))
        clean = done.files["images/x.png"]
        self.assertNotIn(b"HIDDEN", clean)
        self.assertNotIn(b"TRAILING", clean)
        self.assertEqual(Image.open(io.BytesIO(clean)).getpixel((0, 0)), (1, 2, 3, 128))
        self.assertEqual(len(done.pictures), 5)

    def test_broken_files_say_which(self):
        self.assertIn("`images/x.png` can't be read", self.problem(ember(**{"images/x.png": b"no picture"})))
        self.assertIn("`fonts/x.ttf` can't be read", self.problem(ember(**{"fonts/x.ttf": b"no font"})))
        self.assertIn("can't be read", self.problem(ember(**{"skin.json": b"{\"name\": "})))

    def test_the_engine_has_the_last_word(self):
        skin = json.dumps({"format": 1, "name": "Grey", "palette": {"bg": "#777777", "text": "#787878"}}).encode()
        self.assertIn("contrast", self.problem(pack({"skin.json": skin})))


class Signing(unittest.TestCase):
    def test_only_the_untouched_catalogue_reads(self):
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(signing, "FOLDER", Path(folder)):
            public = {"skins-2026-a": signing.make_key("skins-2026-a")}
            signed = signing.sign(b'{"serial": 1}')
            self.assertEqual(signing.read(signed, public), {"serial": 1})
            with self.assertRaises(ValueError):
                signing.read(signed.replace(b"1}", b"2}"), public)

    def test_the_published_store_fits_its_signature(self):
        self.assertGreaterEqual(len(store.verify()["skins"]), 1)


def issue(body_zip: str = "[ember.zip](https://github.com/user-attachments/files/1/ember.zip)", login="maker") -> dict:
    body = (f"### The skin\n\n{body_zip}\n\n### Licence\n\nMIT\n\n### Where do the pictures and fonts come from?\n\n"
            "I drew them, @SchulzCode <b>\n\n### Before you submit\n\n- [X] I made this skin\n")
    return {"issue": {"number": 7, "user": {"login": login}, "body": body}}


class Addresses(unittest.TestCase):
    def test_only_a_file_attached_on_github_is_downloaded(self):
        good = "https://github.com/user-attachments/files/123/my.skin-2.zip"
        self.assertEqual(submission.attached_zip(issue(f"[a.zip]({good})")), good)
        for bad in ("https://evil.example/user-attachments/files/1/a.zip", "https://github.com/x/y/files/1/a.zip",
                    "https://github.com.evil.example/user-attachments/files/1/a.zip",
                    "https://github.com/user-attachments/files/1/../../../x/y/a.zip",
                    "https://github.com/user-attachments/files/1/%2e%2e/a.zip", "file:///tmp/a.zip"):
            with self.subTest(bad), self.assertRaises(files.Problem):
                submission.attached_zip(issue(f"[a.zip]({bad})"))


class Submissions(unittest.TestCase):
    """The two jobs on a copy of the repository, with a bare one as GitHub and a `gh` that writes down its calls."""

    def setUp(self):
        self.work = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.work)
        repo, remote, tools = (self.work / n for n in ("repo", "remote.git", "bin"))
        (repo / "skins").mkdir(parents=True)
        shutil.copytree(ROOT / "skins/neon", repo / "skins/neon")
        tools.mkdir()
        (tools / "gh").write_text(f"""#!{sys.executable}
import json, pathlib, sys
log, pr = pathlib.Path({str(self.work / 'gh.log')!r}), pathlib.Path({str(self.work / 'pr')!r})
text = sys.stdin.read() if '--body-file' in sys.argv else ''
with log.open('a') as out: out.write(json.dumps([sys.argv[1:], text]) + '\\n')
if sys.argv[1:3] == ['pr', 'list']: print('12' if pr.exists() else '')
if sys.argv[1:3] == ['pr', 'create']: pr.touch(); print('https://github.com/x/pull/12')
""")
        (tools / "gh").chmod(0o755)

        def git(*args):
            subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True)
        subprocess.run(["git", "init", "-q", "--bare", str(remote)], check=True)
        environment = {"PATH": f"{tools}:{os.environ['PATH']}", "GIT_CONFIG_GLOBAL": "/dev/null",
                       **{f"GIT_{who}_{what}": value for who in ("AUTHOR", "COMMITTER")
                          for what, value in (("NAME", "test"), ("EMAIL", "test@example.invalid"))}}
        for patch in (mock.patch.dict(os.environ, environment), mock.patch.object(submission, "ROOT", repo),
                      mock.patch.object(submission, "COMMUNITY", repo / "community-skins"),
                      mock.patch.object(submission.run, "__kwdefaults__", {"cwd": repo}),
                      mock.patch.object(store, "SOURCES", (repo / "skins", repo / "community-skins"))):
            patch.start()
            self.addCleanup(patch.stop)
        git("init", "-q", "-b", "main")
        git("add", "-A")
        git("commit", "-q", "-m", "start")
        git("remote", "add", "origin", str(remote))
        git("push", "-q", "origin", "main")
        self.repo, self.remote, self.git, self.count = repo, remote, git, 0

    def submit(self, data: bytes, event: dict) -> list:
        self.count += 1
        out = self.work / f"result{self.count}"
        (self.work / "gh.log").write_text("")
        with mock.patch.object(submission, "download", return_value=data):
            submission.examine(event, out)
        self.git("checkout", "-q", "main")
        submission.propose(event, out)
        return [json.loads(line) for line in (self.work / "gh.log").read_text().splitlines()]

    def remote_files(self, branch: str) -> list[str]:
        return subprocess.run(["git", "ls-tree", "-r", "--name-only", branch], cwd=self.remote, check=True,
                              capture_output=True, text=True).stdout.splitlines()

    def test_a_good_skin_becomes_one_pull_request_also_after_a_change(self):
        calls = self.submit(ember(), issue())
        self.assertEqual([c[0][:2] for c in calls], [["pr", "list"], ["pr", "create"], ["issue", "comment"]])
        text = calls[1][1]
        self.assertIn("Closes #7", text)
        self.assertNotIn("@SchulzCode", text)
        self.assertNotIn("<b>", text)
        self.assertEqual(text.count("<img "), 5)
        branch = self.remote_files("skin/issue-7")
        self.assertIn("community-skins/ember/skin.json", branch)
        self.assertEqual(len([n for n in self.remote_files("skin-previews") if n.startswith("issue-7/")]), 5)
        listing = json.loads((self.repo / "community-skins/ember/listing.json").read_text())
        self.assertEqual((listing["submitter"], listing["license"], listing["tags"]), ("maker", "MIT", ["dark"]))
        calls = self.submit(ember(**{"notes.txt": b"second"}), issue())
        self.assertEqual([c[0][:2] for c in calls], [["pr", "list"], ["pr", "edit"], ["issue", "comment"]])
        self.assertIn("community-skins/ember/notes.txt", self.remote_files("skin/issue-7"))
        # Accepted: a new version is the submitter's alone.
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "skin/issue-7")
        self.git("push", "-q", "origin", "main")
        self.assertIn("already a skin", self.submit(ember(), issue(login="other"))[0][1])
        self.assertIn("(new version)", self.submit(ember(), issue())[1][1])

    def test_a_skin_with_a_problem_is_answered_and_nothing_is_pushed(self):
        for data, event, part in [
            (ember(**{"run.sh": b""}), issue(), "can't be part of a skin"),
            (ember(), issue("no file"), "can't find the zip"),
            ((ROOT / "skins/neon/skin.json").read_bytes(), issue(), "can't be read"),
            (pack({"skin.json": b'{"format": 1, "name": "Neon Night", "palette": {"bg": "#000000"}}'}), issue(),
             "already a skin called Neon Night"),
        ]:
            with self.subTest(part):
                calls = self.submit(data, event)
                self.assertEqual([c[0][:2] for c in calls], [["issue", "comment"]])
                self.assertIn(part, calls[0][1])
        self.assertNotIn("issue-7", subprocess.run(["git", "branch"], cwd=self.remote, capture_output=True,
                                                   text=True).stdout)

    def test_the_writing_job_takes_only_plain_skin_files(self):
        out = self.work / "forged"
        (out / "skin/.github").mkdir(parents=True)
        (out / "shots").mkdir()
        (out / "report.json").write_text('{"problem": "", "warnings": []}')
        (out / "skin/skin.json").write_text('{"format": 1, "name": "Evil"}')
        (out / "skin/.github/x.yml").write_text("on: push")
        submission.propose(issue(), out)
        log = [json.loads(line) for line in (self.work / "gh.log").read_text().splitlines()]
        self.assertIn("can't be part of a skin", log[0][1])


class ShippedSkins(unittest.TestCase):
    def test_a_changed_one_is_newer_than_the_copy_players_have(self):
        """Reborn copies the shipped skin in use to Skins, and the copy stands for it unless the shipped one's
        revision is higher (Y2Linux #223: a repaired skin never showed)."""
        published = store.book()["skins"]
        for folder in sorted((store.ROOT / "skins").iterdir()):
            old = published.get(folder.name)
            if old and old["source"] != store.rules.digest(store.rules.read_folder(folder)):
                self.assertGreater(store.listing(folder)["revision"], old["revision"],
                                   f"raise the revision in {folder / 'listing.json'}")


if __name__ == "__main__":
    unittest.main()
