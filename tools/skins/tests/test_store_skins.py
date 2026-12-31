"""Reborn's own store skins (store-skins/, and the shipped ones reworked) are complete, and none is another one in new colours."""
import json
import sys
import unittest
from itertools import combinations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import store  # noqa: E402

OWN = store.ROOT / "store-skins"
REWORKED = ("neon", "walkman", "winamp", "zune")
SCREENS = {"now_playing", "home", "list", "page", "cover_flow", "sheet", "toast", "volume", "scrub", "keyboard"}
COMPARED = ("now_playing", "home", "list", "cover_flow")
ALIKE = 0.3     # recolours measure 1.0, the old shared layouts 0.5 to 0.8


def drawn(elements, parts, x=0, y=0, depth=0):
    """What a layout draws and where, on a grid of 6 pixels; colours, fonts and pictures don't count."""
    found = set()
    for e in elements if depth < 9 else []:
        left, top = x + (e.get("x") or 0), y + (e.get("y") or 0)
        kind = e["type"]
        if kind in ("group", "part"):
            inner = e["elements"] if kind == "group" else parts.get(e["name"], [])
            found |= drawn(inner, parts, left, top, depth + 1)
            continue
        what = e.get("text") or e.get("icon") or e.get("value") or ""
        found.add((kind, round(left / 6), round(top / 6), round((e.get("w") or e.get("size") or 0) / 6), what))
        for row in ("row", "focused") if kind == "list" else ():
            found |= {(row, *item) for item in drawn(e.get(row) or [], parts, 0, 0, depth + 1)}
    return found


def layout(skin):
    return {(name, *item) for name in COMPARED
            for item in drawn(skin["screens"].get(name) or [], skin.get("parts", {}))}


def likeness(a, b):
    return len(a & b) / max(1, len(a | b))


class StoreSkins(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.skins = {skin_id: json.loads((folder / "skin.json").read_text())
                     for skin_id, folder in store.sources().items()}
        cls.own = sorted([p.name for p in OWN.iterdir() if p.is_dir()] + [*REWORKED])

    def test_they_describe_every_kind_of_screen(self):
        self.assertTrue(self.own)
        for name in self.own:
            text = json.dumps(self.skins[name])
            with self.subTest(name):
                self.assertLessEqual(SCREENS, set(self.skins[name]["screens"]))
                for needed in ("{clock}", "{sleep}", "{track_number}", "{empty_title}", "live", "indicators"):
                    self.assertIn(needed, text)

    def test_none_looks_like_another_skin_of_the_store(self):
        layouts = {name: layout(skin) for name, skin in self.skins.items()}
        for a, b in combinations(sorted(layouts), 2):
            if a in self.own or b in self.own:
                with self.subTest(f"{a} and {b}"):
                    self.assertLess(likeness(layouts[a], layouts[b]), ALIKE)


if __name__ == "__main__":
    unittest.main()
