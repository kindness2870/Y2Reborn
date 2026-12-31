#!/usr/bin/env python3
"""The skin store's tool (docs/SKIN-STORE.md).

  skins.py check FOLDER|ZIP [--shots DIR]   would this skin be accepted? its warnings and pictures
  skins.py publish                          put every new or changed skin into site/skins/store and sign it
  skins.py withdraw ID REASON               take a published skin back (players that have it show the reason)
  skins.py verify                           check the store in site/skins/store as a player does
  skins.py examine OUT | propose OUT        the two jobs of a submission on GitHub (submission.py)

Nothing here uploads anything but `propose`; a published store goes online with the push of main.
"""
import argparse
import shutil
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check  # noqa: E402
import files  # noqa: E402
import store  # noqa: E402
import submission  # noqa: E402


def check_one(source: Path, shots: Path | None) -> None:
    content = files.read_folder(source) if source.is_dir() else files.read_zip(source.read_bytes())
    with tempfile.TemporaryDirectory() as work:
        done = check.check(content, Path(work))
        print(f"{done.manifest['name']}: fine, {len(done.files)} files, {len(files.tar_gz(done.files)) // 1024} KB")
        for warning in done.warnings:
            print("  warning:", warning)
        if shots:
            shots.mkdir(parents=True, exist_ok=True)
            for path in done.pictures.values():
                shutil.copy(path, shots)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    one = commands.add_parser("check")
    one.add_argument("source", type=Path)
    one.add_argument("--shots", type=Path)
    commands.add_parser("publish")
    commands.add_parser("verify")
    back = commands.add_parser("withdraw")
    back.add_argument("id")
    back.add_argument("reason")
    for name in ("examine", "propose"):
        commands.add_parser(name).add_argument("out", type=Path)
    args = parser.parse_args()
    try:
        if args.command == "check":
            check_one(args.source, args.shots)
        elif args.command == "publish":
            print("\n".join(store.publish()) or "Nothing new.")
            print(f"{len(store.verify()['skins'])} skins signed. Commit and push main to put them online.")
        elif args.command == "withdraw":
            store.withdraw(args.id, args.reason)
            print(f"{args.id} is withdrawn. Commit and push main to tell the players.")
        elif args.command == "verify":
            print(f"{len(store.verify()['skins'])} skins, everything fits.")
        elif args.command == "examine":
            submission.examine(submission.event_from_github(), args.out)
        else:
            submission.propose(submission.event_from_github(), args.out)
    except files.Problem as problem:
        print(problem, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
