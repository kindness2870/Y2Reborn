#!/usr/bin/env python3
"""The app store's tool (docs/APP-STORE.md). It needs Y2Linux beside this repository, for the SDK.

  apps.py check FOLDER [--shots DIR]   would this app be accepted? builds it and takes its pictures
  apps.py publish                      build every new or changed app, put it into site/apps/store and sign it
  apps.py withdraw ID REASON           take a published app back (players that have it show the reason and don't open it)
  apps.py verify                       check the store in site/apps/store as a player does
  apps.py examine OUT | propose OUT    the two jobs of a submission on GitHub (app_submission.py)

Nothing here uploads anything but `propose`; a published store goes online with the push of main.
"""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import app_source  # noqa: E402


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
    import app_store
    import app_submission
    try:
        if args.command == "check":
            built = app_source.build(app_source.read_folder(args.source))
            print(f"{built.manifest['name']}: fine, {sum(map(len, built.files.values())) // 1024} KB, {len(built.pictures)} pictures")
            if args.shots:
                args.shots.mkdir(parents=True, exist_ok=True)
                for name, data in built.pictures.items():
                    (args.shots / f"{name}.png").write_bytes(data)
        elif args.command == "publish":
            print("\n".join(app_store.publish()) or "Nothing new.")
            print(f"{len(app_store.verify()['apps'])} apps signed. Commit and push main to put them online.")
        elif args.command == "withdraw":
            app_store.withdraw(args.id, args.reason)
            print(f"{args.id} is withdrawn. Commit and push main to tell the players.")
        elif args.command == "verify":
            print(f"{len(app_store.verify()['apps'])} apps, everything fits.")
        elif args.command == "examine":
            app_submission.examine(app_submission.shared.event_from_github(), args.out)
        else:
            app_submission.propose(app_submission.shared.event_from_github(), args.out)
    except app_source.Problem as problem:
        print(problem, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
