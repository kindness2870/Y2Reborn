"""What the store's own skins share: elements, the states a row can have, and writing the folder.

Layouts are deliberately not shared: every skin places its screens itself, so that none looks like another
(the older skins came from one set of layouts, tools/assets/build_skins.py, and looked it).
"""
from __future__ import annotations

import json
import shutil
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
SCALE = 4  # pictures are drawn four times as large and scaled down
CHARACTERS = ("U+0020-007E,U+00A0-017F,U+0370-03FF,U+0400-045F,U+0490-0491,U+2009,U+2013,U+2014,U+2018,U+2019,"
              "U+201C,U+201D,U+2022,U+2026,U+20AC,U+2122,U+2190,U+2192,U+25B6,U+FFFD")


# ------------------------------------------------------------------ elements

def when(cond, element):
    both = f"{cond} & {element['if']}" if "if" in element else cond
    return {**element, "if": both}


def text(x, y, w, h, value, font, color="text", align="left", **more):
    return {"type": "text", "x": x, "y": y, "w": w, "h": h, "text": value, "font": font, "color": color,
            "align": align, **more}


def rect(x, y, w, h, color, **more):
    return {"type": "rect", "x": x, "y": y, "w": w, "h": h, "color": color, **more}


def image(x, y, w, h, name, **more):
    return {"type": "image", "x": x, "y": y, "w": w, "h": h, "image": name, **more}


def art(x, y, size, source="current", **more):
    return {"type": "art", "x": x, "y": y, "size": size, "source": source, **more}


def icon(x, y, size, name, color="text", **more):
    return {"type": "icon", "x": x, "y": y, "size": size, "icon": name, "color": color, **more}


def bar(x, y, w, h, value, **more):
    return {"type": "bar", "x": x, "y": y, "w": w, "h": h, "value": value, **more}


def part(name, **more):
    return {"type": "part", "name": name, **more}


def group(cond, *elements, **more):
    out = {"type": "group", "elements": list(elements), **more}
    return {**out, "if": cond} if cond else out


def indicators(x, y, size=14, color="text", charge="success", gap=5):
    return {"type": "indicators", "x": x, "y": y, "size": size, "gap": gap, "color": color, "charge": charge}


def native(name="screen", **more):
    return {"type": "native", "part": name, **more}


def rows(x, y, w, count, height, name, source="rows", scrollbar=None, **more):
    """A list drawn from the parts `name` and `name_focused`."""
    out = {"type": "list", "x": x, "y": y, "w": w, "rows": count, "row_height": height, "source": source,
           "row": [part(name)], "focused": [part(f"{name}_focused")], **more}
    if scrollbar:
        out["scrollbar"] = scrollbar
    return out


def facts(x, y, w, count, height, font, label="muted", value="text", line=None):
    """A page's label and value pairs."""
    row = [text(0, 0, w * 0.44, height, "{label}", font, label),
           text(w * 0.44, 0, w * 0.56, height, "{detail}", font, value, "right")]
    if line:
        row.append(rect(0, height - 1, w, 1, line))
    return {"type": "list", "x": x, "y": y, "w": w, "rows": count, "row_height": height, "source": "facts", "row": row}


def menu(x, y, w, height, name, count, count_status, status, scrollbar=None):
    """The screen's rows; fewer of them where the page has a status line (`status`: its text element)."""
    return [rows(x, y, w, count, height, name, scrollbar=scrollbar, **{"if": "!empty & !has_status"}),
            rows(x, y, w, count_status, height, name, scrollbar=scrollbar, **{"if": "!empty & has_status"}),
            when("has_status", status)]


def nothing_here(x, y, w, title, body, align="center", color="text", muted="muted", action="accent"):
    """What an empty list says."""
    return group("empty", text(x, y, w, 36, "{empty_title}", title, color, align),
                 text(x, y + 42, w, 0, "{empty_body}", body, muted, align, lines=3, line_height=20),
                 text(x, y + 112, w, 28, "{empty_action}", title, action, align, **{"if": "has_action"}))


def output(x, y, w, h, font, color="muted", align="left", **more):
    """Where the sound goes, and the sleep timer while one runs."""
    more = {"scroll": True, **more}
    return [text(x, y, w, h, "{output}", font, color, align, **more, **{"if": "!sleep"}),
            text(x, y, w, h, "{output} · {sleep}", font, color, align, **more, **{"if": "sleep"})]


@dataclass
class Row:
    """The look of one kind of row. What a row can be (cover, value, switch, tick, playing, greyed out) is
    handled here once; where everything stands and what is drawn around it is the skin's."""
    w: int
    h: int
    x: int = 14
    right: int = 34                 # the space right of the value, for the marks
    font: str = "row"
    detail: str = "detail"
    small: str = "small"            # the second line beside a cover
    fg: str = "text"
    muted: str = "muted"
    ffg: str = "text"
    fmuted: str = "muted"
    fnumber: str = ""               # the focused track number, if not as the value
    dim: str = "dim"
    mark: str = "accent"
    fmark: str = "text"
    art: int = 0                    # the cover's size, 0 for none
    art_x: int = 10
    art_look: dict = field(default_factory=dict)
    detail_w: int = 130
    marks: int = 14                 # the marks' size
    text: dict = field(default_factory=dict)        # more fields of the label
    focused_text: dict = field(default_factory=dict)
    detail_text: dict = field(default_factory=dict)
    stacked: bool = False           # rows with a cover have two lines, but the cover is drawn elsewhere
    label_only: bool = False        # Home: no value, no marks
    shift: int = 0                  # the focused label moves right by this
    cover_shift: int | None = None  # the same for rows with a cover or a track number
    detail_scroll: bool = False     # a focused value too long for its place moves
    durations: bool = True          # a song's length on album pages
    behind: list = field(default_factory=list)
    focused_behind: list = field(default_factory=list)
    over: list = field(default_factory=list)
    focused_over: list = field(default_factory=list)

    def label(self, x, y, w, h, font, focused, cond, shift=None):
        shift = self.shift if shift is None else shift
        more = {**self.text, **(self.focused_text if focused else {})}
        if focused:
            more.setdefault("scroll", True)
            lit = text(x + shift, y, w - shift, h, "{label}", font, self.ffg, **more)
            return [when(cond, lit) if cond else lit]
        also = f"{cond} & " if cond else ""
        return [text(x, y, w, h, "{label}", font, self.fg, **more, **{"if": f"{also}!disabled"}),
                text(x, y, w, h, "{label}", font, self.dim, **more, **{"if": f"{also}disabled"})]

    def with_cover(self, focused):
        x = self.art_x + self.art + 10 if self.art else self.x
        w = self.w - x - self.right
        top = round(self.h * 0.08)
        half = round(self.h * 0.46)
        cover = [art(self.art_x, (self.h - self.art) // 2, self.art, "row", **self.art_look)] if self.art else []
        return group("row_art & !numbered", *cover,
                     *self.label(x, 0, w, self.h, self.font, focused, "!has_detail", self.cover_shift),
                     *self.label(x, top, w, half, self.font, focused, "has_detail", self.cover_shift),
                     text(x, top + half, w, self.h - 2 * top - half, "{detail}", self.small,
                          self.fmuted if focused else self.muted, **self.detail_text, **{"if": "has_detail"}))

    def plain(self, focused):
        muted = self.fmuted if focused else self.muted
        end = self.w - self.right
        value = {"align": "right", **self.detail_text}
        moves = {"scroll": True} if self.detail_scroll and focused else {}
        return group("!row_art | numbered" if self.art or self.stacked else "",
                     text(self.x, 0, 28, self.h, "{track_number}", self.detail,
                          self.fnumber or self.fmuted if focused else self.muted, **{"if": "numbered"}),
                     *self.label(self.x, 0, end - self.x - self.detail_w - 8, self.h, self.font, focused,
                                 "has_detail & !numbered"),
                     *self.label(self.x, 0, end - self.x, self.h, self.font, focused,
                                 "!has_detail & !numbered & !toggle"),
                     *self.label(self.x, 0, end - self.x - 44, self.h, self.font, focused,
                                 "!has_detail & !numbered & toggle"),
                     *self.label(self.x + 32, 0, end - self.x - 32 - (62 if self.durations else 0), self.h, self.font,
                                 focused, "numbered", self.cover_shift),
                     text(end - self.detail_w, 0, self.detail_w, self.h, "{detail}", self.detail, muted,
                          **value, **moves, **{"if": "!numbered"}),
                     *([text(end - 56, 0, 56, self.h, "{row_duration}", self.detail, muted, **value,
                             **{"if": "numbered"})] if self.durations else []),
                     text(end - 44, 0, 44, self.h, "On", self.detail, self.ffg if focused else self.mark, **value,
                          **{"if": "toggle & on & !has_detail"}),
                     text(end - 44, 0, 44, self.h, "Off", self.detail, muted, **value,
                          **{"if": "toggle & !on & !has_detail"}))

    def state(self, focused):
        size, color = self.marks, self.fmark if focused else self.mark
        x, y = self.w - self.right + (self.right - size) // 2, (self.h - size) // 2
        return [icon(x, y, size, "check", color, **{"if": "checked"}),
                icon(x, y, size, "chevron", color if focused else self.dim, **{"if": "chevron & !checked & !current"}),
                icon(x, y, size, "speaker", color, **{"if": "current & !checked"})]

    def draw(self, focused):
        out = [*(self.focused_behind if focused else self.behind)]
        if self.label_only:
            w = self.w - self.x - self.right
            out += self.label(self.x, 0, w, self.h, self.font, focused, "")
            return out + (self.focused_over if focused else self.over)
        if self.art or self.stacked:
            out.append(self.with_cover(focused))
        out += [self.plain(focused), *self.state(focused)]
        return out + (self.focused_over if focused else self.over)


# ------------------------------------------------------------------ pictures

def rgba(value, alpha=None):
    value = value.lstrip("#")
    r, g, b = (int(value[i:i + 2], 16) for i in (0, 2, 4))
    a = int(value[6:8], 16) if len(value) == 8 else 255
    return (r, g, b, a if alpha is None else round(alpha))


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(rgba(a), rgba(b)))


def draw(w, h, paint, background=(0, 0, 0, 0)):
    """A picture painted at SCALE times its size with `paint(ImageDraw, SCALE)`, scaled down smoothly."""
    large = Image.new("RGBA", (w * SCALE, h * SCALE), background)
    paint(ImageDraw.Draw(large), SCALE)
    return small(large, w, h)


def small(large, w, h):
    # Premultiplied, so that no dark fringe is left around what is transparent.
    return large.convert("RGBa").resize((w, h), Image.Resampling.LANCZOS).convert("RGBA")


def sheet(frames):
    w, h = frames[0].size
    out = Image.new("RGBA", (w * len(frames), h))
    for i, frame in enumerate(frames):
        out.paste(frame, (i * w, 0))
    return out


# ------------------------------------------------------------------ the folder

@dataclass
class Skin:
    id: str
    name: str
    description: str
    tags: list
    palette: dict
    fonts: dict                     # role: (source font, size[, "ascii"])
    colors: dict = field(default_factory=dict)
    images: dict = field(default_factory=dict)
    icons: dict = field(default_factory=dict)
    parts: dict = field(default_factory=dict)
    screens: dict = field(default_factory=dict)
    cover_shape: str = "square"
    version: str = "1.0"
    shipped: bool = False           # part of every Reborn, not only in the store

    @property
    def folder(self) -> Path:
        return ROOT / ("skins" if self.shipped else "store-skins") / self.id

    def rows(self, name, look: Row):
        self.parts[name], self.parts[f"{name}_focused"] = look.draw(False), look.draw(True)

    def write(self, fonts: Path):
        folder = self.folder
        kept = folder / "listing.json"
        about = json.loads(kept.read_text()) if kept.exists() else {}
        shutil.rmtree(folder, ignore_errors=True)
        (folder / "fonts").mkdir(parents=True)
        for name, picture in sorted(self.images.items()):
            (folder / "images").mkdir(exist_ok=True)
            picture.save(folder / f"images/{name}.png", optimize=True)
        used = {role: spec[0] for role, spec in self.fonts.items()}
        for source in sorted(set(used.values())):
            write_font(fonts, source, folder / "fonts")
        document = {
            "format": 1, "name": self.name, "author": "Reborn", "version": self.version, "description": self.description,
            "cover_shape": self.cover_shape, "palette": self.palette, "colors": self.colors,
            "fonts": {role: {"file": f"fonts/{spec[0]}.ttf", "size": spec[1]}
                      | ({"charset": spec[2]} if len(spec) > 2 else {}) for role, spec in self.fonts.items()},
            "images": {name: f"images/{name}.png" for name in sorted(self.images)},
            "icons": self.icons, "parts": self.parts, "screens": self.screens}
        (folder / "skin.json").write_text(json.dumps(document, indent=1, ensure_ascii=False) + "\n")
        about = {"license": "MIT, fonts OFL-1.1", "needs": "1.0.0-beta.9.3.65", "tags": self.tags,
                 "revision": about.get("revision", 0)}
        kept.write_text(json.dumps(about, indent=1, ensure_ascii=False) + "\n")


# Name in the skin: (file in Google Fonts, licence folder, axes). Commit: see fonts.sh.
FONTS = {
    "Righteous": ("Righteous-Regular.ttf", "righteous", None),
    "Jost": ("Jost[wght].ttf", "jost", {"wght": 500}),
    "B612Mono": ("B612Mono-Regular.ttf", "b612mono", None),
    "B612MonoBold": ("B612Mono-Bold.ttf", "b612mono", None),
    "Bangers": ("Bangers-Regular.ttf", "bangers", None),
    "ComicNeue": ("ComicNeue-Bold.ttf", "comicneue", None),
    "Cormorant": ("CormorantGaramond-Italic[wght].ttf", "cormorantgaramond", {"wght": 600}),
    "Fredoka": ("Fredoka[wdth,wght].ttf", "fredoka", {"wdth": 100, "wght": 500}),
    "BarlowCondensed": ("BarlowCondensed-Medium.ttf", "barlowcondensed", None),
    "BarlowCondensedSemi": ("BarlowCondensed-SemiBold.ttf", "barlowcondensed", None),
    "ArchivoBlack": ("Archivo[wdth,wght].ttf", "archivo", {"wdth": 88, "wght": 860}),
    "Archivo": ("Archivo[wdth,wght].ttf", "archivo", {"wdth": 100, "wght": 600}),
    "SpaceGrotesk": ("SpaceGrotesk[wght].ttf", "spacegrotesk", {"wght": 500}),
    "SpaceGroteskLight": ("SpaceGrotesk[wght].ttf", "spacegrotesk", {"wght": 300}),
    "ShareTechMono": ("ShareTechMono-Regular.ttf", "sharetechmono", None),
    "ArchitectsDaughter": ("ArchitectsDaughter-Regular.ttf", "architectsdaughter", None),
    "UnifrakturCook": ("UnifrakturCook-Bold.ttf", "unifrakturcook", None),
    "Playfair": ("PlayfairDisplay[wght].ttf", "playfairdisplay", {"wght": 850}),
    "OldStandard": ("OldStandard-Regular.ttf", "oldstandardtt", None),
    "TiltNeon": ("TiltNeon[XROT,YROT].ttf", "tiltneon", {"XROT": 0, "YROT": 0}),
    "JostLight": ("Jost[wght].ttf", "jost", {"wght": 300}),
    "Doto": ("Doto[ROND,wght].ttf", "doto", {"ROND": 100, "wght": 900}),
    "Lilita": ("LilitaOne-Regular.ttf", "lilitaone", None),
    "Nunito": ("Nunito[wght].ttf", "nunito", {"wght": 800}),
    "Jersey": ("Jersey20-Regular.ttf", "jersey20", None),
    "Silkscreen": ("Silkscreen-Regular.ttf", "silkscreen", None),
    "DotGothic": ("DotGothic16-Regular.ttf", "dotgothic16", None),
    "Martian": ("MartianMono[wdth,wght].ttf", "martianmono", {"wdth": 75, "wght": 700}),
    "OldStandardItalic": ("OldStandard-Italic.ttf", "oldstandardtt", None),
}


def write_font(fonts: Path, name: str, target: Path):
    """The characters a skin carries, under a neutral name: changed copies of fonts whose names are reserved
    may not keep them (OFL 1.1, 3)."""
    file, family, axes = FONTS[name]
    font = TTFont(fonts / family / file, recalcTimestamp=False)  # the same input, the same file
    if axes:
        font = instancer.instantiateVariableFont(font, axes)
    for record in list(font["name"].names):
        if record.nameID in (1, 3, 4, 6, 16, 18, 21):
            font["name"].setName("Y2SkinFont" if record.nameID == 6 else "Y2 Skin Font",
                                 record.nameID, record.platformID, record.platEncID, record.langID)
        elif record.nameID in (17, 22, 25):
            font["name"].removeNames(nameID=record.nameID)
    whole = target / f"{name}.full"
    font.save(whole)
    subprocess.run(["pyftsubset", whole, f"--unicodes={CHARACTERS}", f"--output-file={target / f'{name}.ttf'}",
                    "--layout-features=kern", "--name-IDs=*", "--name-legacy", "--notdef-outline"], check=True)
    whole.unlink()
    shutil.copy(fonts / family / "OFL.txt", target / f"{family}-OFL.txt")
