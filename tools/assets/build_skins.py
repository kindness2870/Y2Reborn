#!/usr/bin/env python3
"""Build the shipped example skins in skins/ (one folder per skin; Classic has its own script).

Each skin is written as skin.json, small generated pictures and Latin, Greek and Cyrillic subsets
of open-licence fonts (Open Sans / Noto / Pixelify Sans, SIL OFL 1.1). The skins share one set
of layout builders and differ in palette, fonts, pictures and a few screens.
Deterministic: rerun after editing a style. Needs Pillow and fontTools
(pyftsubset), the Noto/Open Sans TTFs of the build host and assets/fonts/pixelify.
"""

from __future__ import annotations

import json
import math
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "skins"
FONTS = {
    "OpenSans-Bold": "/usr/share/fonts/TTF/OpenSans-Bold.ttf",
    "OpenSans-SemiBold": "/usr/share/fonts/TTF/OpenSans-SemiBold.ttf",
    "OpenSans-Regular": "/usr/share/fonts/TTF/OpenSans-Regular.ttf",
    "NotoSans-Regular": "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "NotoSans-Medium": "/usr/share/fonts/noto/NotoSans-Medium.ttf",
    "NotoSans-Bold": "/usr/share/fonts/noto/NotoSans-Bold.ttf",
    "NotoSans-Black": "/usr/share/fonts/noto/NotoSans-Black.ttf",
    "NotoSans-Light": "/usr/share/fonts/noto/NotoSans-Light.ttf",
    "NotoSansMono-Regular": "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
    "NotoSansMono-Bold": "/usr/share/fonts/noto/NotoSansMono-Bold.ttf",
    "NotoSerif-Regular": "/usr/share/fonts/noto/NotoSerif-Regular.ttf",
    "NotoSerif-Bold": "/usr/share/fonts/noto/NotoSerif-Bold.ttf",
    "NotoSerif-Italic": "/usr/share/fonts/noto/NotoSerif-Italic.ttf",
    "NotoSerifDisplay-Regular": "/usr/share/fonts/noto/NotoSerifDisplay-Regular.ttf",
    "NotoSerifDisplay-Medium": "/usr/share/fonts/noto/NotoSerifDisplay-Medium.ttf",
    **{f"PixelifySans-{w}": str(ROOT / f"assets/fonts/pixelify/PixelifySans-{w}.ttf")
       for w in ("Regular", "Medium", "SemiBold", "Bold")},
}
LICENCES = {
    "OpenSans": ROOT / "assets/fonts/OpenSans-OFL.txt",
    "Noto": Path("/usr/share/licenses/noto-fonts/LICENSE"),
    "PixelifySans": ROOT / "assets/fonts/pixelify/PixelifySans-OFL.txt",
}
# The characters a skin font carries (reborn-ui skin::atlas::charset).
# Latin with accents, Greek and Cyrillic as most languages write it (Y2Reborn #221: names in
# Cyrillic were drawn in Reborn's font next to the skin's).
UNICODES = "U+0020-007E,U+00A0-017F,U+0370-03FF,U+0400-045F,U+0490-0491,U+2009,U+2013,U+2014,U+2018,U+2019,U+201C,U+201D,U+2022,U+2026,U+20AC,U+2122,U+2190,U+2192,U+25B6,U+FFFD"


# ------------------------------------------------------------------ pictures

def rgba(h: str) -> tuple[int, int, int, int]:
    h = h.lstrip("#")
    a = int(h[6:8], 16) if len(h) == 8 else 255
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def vgrad(w, h, stops):
    """Vertical gradient through [(t, colour), …]."""
    im = Image.new("RGBA", (w, h))
    px = im.load()
    stops = [(t, rgba(c)) for t, c in stops]
    for y in range(h):
        t = y / max(1, h - 1)
        for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
            if t0 <= t <= t1:
                c = mix(c0, c1, (t - t0) / max(1e-6, t1 - t0))
                break
        for x in range(w):
            px[x, y] = c
    return im


def hgrad(w, h, left, right):
    im = Image.new("RGBA", (w, h))
    a, b = rgba(left), rgba(right)
    for x in range(w):
        c = mix(a, b, x / max(1, w - 1))
        for y in range(h):
            im.putpixel((x, y), c)
    return im


def rounded(im, r):
    """Round the corners of `im` (alpha), supersampled."""
    w, h = im.size
    s = 4
    m = Image.new("L", (w * s, h * s), 0)
    ImageDraw.Draw(m).rounded_rectangle([0, 0, w * s - 1, h * s - 1], r * s, fill=255)
    m = m.resize((w, h), Image.Resampling.LANCZOS)
    out = im.copy()
    alpha = Image.eval(im.getchannel("A"), lambda v: v)
    out.putalpha(Image.composite(alpha, Image.new("L", (w, h), 0), m))
    return out


def line(im, y, colour):
    for x in range(im.size[0]):
        im.putpixel((x, y), rgba(colour))
    return im


def frame(im, colour, width=1):
    w, h = im.size
    d = ImageDraw.Draw(im)
    for i in range(width):
        d.rectangle([i, i, w - 1 - i, h - 1 - i], outline=rgba(colour))
    return im


def bevel(w, h, face, light, dark, inset=False):
    im = Image.new("RGBA", (w, h), rgba(face))
    d = ImageDraw.Draw(im)
    a, b = (dark, light) if inset else (light, dark)
    d.line([(0, 0), (w - 1, 0)], fill=rgba(a))
    d.line([(0, 0), (0, h - 1)], fill=rgba(a))
    d.line([(0, h - 1), (w - 1, h - 1)], fill=rgba(b))
    d.line([(w - 1, 0), (w - 1, h - 1)], fill=rgba(b))
    return im


def glow(size, colour, strength=1.0):
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    c = rgba(colour)
    px = im.load()
    r = size / 2
    for y in range(size):
        for x in range(size):
            d = math.hypot(x + 0.5 - r, y + 0.5 - r) / r
            a = max(0.0, 1 - d) ** 2 * 255 * strength
            px[x, y] = (c[0], c[1], c[2], min(255, round(a)))
    return im


def battery_pictures(outline):
    b = Image.new("RGBA", (28, 14), (0, 0, 0, 0))
    d = ImageDraw.Draw(b)
    d.rectangle([0, 0, 24, 13], outline=rgba(outline))
    d.rectangle([25, 4, 27, 9], fill=rgba(outline))
    return b


# ------------------------------------------------------------------ elements

def T(x, y, w, h, text, font, color="text", align="left", **kw):
    e = {"type": "text", "x": x, "y": y, "w": w, "h": h, "text": text, "font": font, "color": color}
    if align != "left":
        e["align"] = align
    e.update(kw)
    return e


def R(x, y, w, h, color, **kw):
    e = {"type": "rect", "x": x, "y": y, "w": w, "h": h, "color": color}
    e.update(kw)
    return e


def I(x, y, w, h, image, **kw):
    e = {"type": "image", "x": x, "y": y, "w": w, "h": h, "image": image}
    e.update(kw)
    return e


def P(name, **kw):
    e = {"type": "part", "name": name}
    e.update(kw)
    return e


def when(cond, e):
    e = dict(e)
    e["if"] = f"{cond} & {e['if']}" if "if" in e else cond
    return e


class Style:
    """Everything the shared builders need; skins override what differs."""

    def __init__(self, **kw):
        # Fonts by role; each skin maps them in `fonts`.
        self.case = None          # "upper"/"lower" for labels
        self.prefix = ""          # text before a focused label
        self.row_h = 34
        self.top = 32             # where the content starts under the bar
        self.pad = 14
        self.fg = "text"
        self.muted = "muted"
        self.dim = "dim"
        self.ffg = "text"         # focused label colour
        self.fmuted = "muted"     # focused detail colour
        self.icon_fg = "dim"
        self.icon_ffg = "text"
        self.highlight = lambda w, h: [R(0, 0, w, h, "accent")]
        self.scroll = {"x": -7, "w": 4, "track": "glass/10", "thumb": "muted"}
        self.sheet_bg = "sheet"
        self.sheet_frame = "dim"
        self.sheet_radius = 10
        self.scrim = "#00000080"
        self.toast_bg = "#2B2E33EB"
        self.toast_fg = "#FFFFFF"
        self.toast_error = "#B3261EEB"
        self.track = "track"
        self.fill = "accent"
        self.bar_radius = 3
        self.bar_track_image = None
        self.bar_fill_image = None
        self.bar_slice = None
        self.__dict__.update(kw)


def label(st, x, y, w, h, font, color, focused=False):
    text = (st.prefix if focused else "") + "{label}"
    e = T(x, y, w, h, text, font, color)
    if st.case:
        e["case"] = st.case
    return e


def row_elements(st, w, focused):
    """One list row of width `w` at height st.row_h."""
    h = st.row_h
    fg, muted = (st.ffg, st.fmuted) if focused else (st.fg, st.muted)
    icon = st.icon_ffg if focused else st.icon_fg
    a = h - 8
    out = list(st.highlight(w, h)) if focused else []
    two = h >= 30
    out.append({"type": "group", "if": "row_art", "elements": [
        {"type": "art", "x": 6, "y": 4, "size": a, "source": "row"},
        when("!has_detail", label(st, a + 14, 0, w - a - 50, h, "menu", fg, focused)),
        when("has_detail", label(st, a + 14, round(h * 0.04), w - a - 50, round(h * 0.52), "title2", fg, focused)),
        when("has_detail", T(a + 14, round(h * 0.5), w - a - 50, round(h * 0.44), "{detail}", "small", muted)),
    ] if two else [
        {"type": "art", "x": 6, "y": 4, "size": a, "source": "row"},
        label(st, a + 14, 0, w - a - 50, h, "menu", fg, focused)]})
    dw = 170 if w >= 400 else 56
    plain = []
    for cond, lw in (("has_detail", w - st.pad - dw - 40), ("!has_detail", w - st.pad - 40)):
        if focused:
            plain.append(when(cond, label(st, st.pad, 0, lw, h, "menu", fg, True)))
        else:
            plain.append(when(f"{cond} & !disabled", label(st, st.pad, 0, lw, h, "menu", fg)))
            plain.append(when(f"{cond} & disabled", label(st, st.pad, 0, lw, h, "menu", st.dim)))
    plain += [
        T(w - dw - 34, 0, dw, h, "{detail}", "detail", muted, "right"),
        T(w - 134, 0, 100, h, "On", "detail", muted, "right", **{"if": "toggle & on & !has_detail"}),
        T(w - 134, 0, 100, h, "Off", "detail", muted, "right", **{"if": "toggle & !on & !has_detail"}),
    ]
    out.append({"type": "group", "if": "!row_art", "elements": plain})
    s = 16 if h < 40 else 22
    out += [
        {"type": "icon", "if": "checked", "x": w - 30, "y": (h - s) // 2, "size": s, "icon": "check", "color": icon if focused else "accent"},
        {"type": "icon", "if": "chevron & !checked", "x": w - 26, "y": (h - 12) // 2, "size": 12, "icon": "chevron", "color": icon},
        {"type": "icon", "if": "current", "x": w - 30, "y": (h - s) // 2, "size": s, "icon": "speaker", "color": icon if focused else "accent"},
    ]
    return out


def rows_list(st, y, rows, w=480, x=0, cond=None, source="rows"):
    e = {"type": "list", "x": x, "y": y, "w": w, "rows": rows, "row_height": st.row_h,
         "row": [P("row" if w == 480 else f"row{w}")], "focused": [P("row_focused" if w == 480 else f"row{w}_focused")]}
    if source != "rows":
        e["source"] = source
    if st.scroll and source == "rows":
        sc = dict(st.scroll)
        sc["x"] = w + sc["x"]
        e["scrollbar"] = sc
    if cond:
        e["if"] = cond
    return e


def bar(st, x, y, w, h, value):
    e = {"type": "bar", "x": x, "y": y, "w": w, "h": h, "value": value}
    if st.bar_track_image:
        e["track_image"] = st.bar_track_image
        e["fill_image"] = st.bar_fill_image
        if st.bar_slice:
            e["slice"] = st.bar_slice
    else:
        e.update(track=st.track, fill=st.fill, radius=st.bar_radius)
    return e


def list_layout(st):
    top = st.top
    rows = (360 - top) // st.row_h
    status_rows = (360 - top - 34) // st.row_h
    return [
        P("titlebar"), P("title"),
        rows_list(st, top, rows, cond="!has_status & !empty"),
        rows_list(st, top, status_rows, cond="has_status & !empty"),
        R(0, 325, 480, 1, "glass/20", **{"if": "has_status"}),
        T(14, 326, 452, 34, "{status}", "small", "muted", lines=2, line_height=15, **{"if": "has_status"}),
        T(40, 120, 400, 32, "{empty_title}", "big", "text", "center", **{"if": "empty"}),
        T(60, 158, 360, 60, "{empty_body}", "body", "muted", "center", lines=3, line_height=20, **{"if": "empty"}),
        R(150, 250, 180, 34, "accent", radius=17, **{"if": "empty & has_action"}),
        T(150, 250, 180, 34, "{empty_action}", "title2", "accent_text", "center", **{"if": "empty & has_action"}),
    ]


def page_layout(st):
    top = st.top
    def rows_from(y):
        return max(1, (360 - y - 34) // st.row_h)
    return [
        P("titlebar"), P("title"),
        T(16, top + 4, 448, 30, "{page_title}", "big"),
        T(16, top + 34, 448, 0, "{page_body}", "body", "muted", lines=3, line_height=19, **{"if": "has_body"}),
        {"type": "list", "x": 0, "y": top + 94, "w": 480, "rows": 4, "row_height": 24, "source": "facts",
         "row": [R(16, 0, 448, 1, "glass/15", **{"if": "!first"}),
                 T(16, 0, 190, 24, "{label}", "small", "muted"),
                 T(206, 0, 258, 24, "{detail}", "small", "text", "right")]},
        rows_list(st, top + 196, rows_from(top + 196), cond="has_facts"),
        rows_list(st, top + 96, rows_from(top + 96), cond="!has_facts & has_body"),
        rows_list(st, top + 38, rows_from(top + 38), cond="!has_facts & !has_body"),
        R(0, 325, 480, 1, "glass/20", **{"if": "has_status"}),
        T(14, 326, 452, 34, "{status}", "small", "muted", lines=2, line_height=15, **{"if": "has_status"}),
    ]


def home_split(st, title="Reborn", panel=None):
    w = 240
    rows = (360 - st.top) // st.row_h
    return (panel or [
        R(240, st.top, 240, 360 - st.top, "panel"),
        {"type": "art", "if": "has_art", "x": 280, "y": st.top + 24, "size": 160},
        {"type": "icon", "if": "!has_art", "x": 320, "y": st.top + 64, "size": 80, "icon": "note", "color": "dim"},
        T(250, st.top + 196, 220, 22, "{title}", "title2", "text", "center", **{"if": "has_track"}),
        T(250, st.top + 218, 220, 20, "{artist}", "body", "muted", "center", **{"if": "has_track"}),
        bar(st, 280, st.top + 250, 160, 8, "progress") | {"if": "has_track"},
        T(250, st.top + 196, 220, 22, "Nothing playing", "title2", "muted", "center", **{"if": "!has_track"}),
    ]) + [rows_list(st, st.top, rows, w=w), P("titlebar"), T(60, 0, 360, st.top, title, "bartitle", "bar_text", "center")]


def sheet_layout(st):
    rh = st.row_h
    rows = max(3, min(5, 170 // rh))
    return [
        R(0, 0, 480, 360, st.scrim),
        R(60, 40, 360, 280, st.sheet_bg, radius=st.sheet_radius),
        R(60, 40, 360, 280, st.sheet_frame, radius=st.sheet_radius, stroke=1),
        T(76, 48, 328, 30, "{sheet_title}", "big", "text", "center", **{"if": "!danger"}),
        T(76, 48, 328, 30, "{sheet_title}", "big", "danger", "center", **{"if": "danger"}),
        T(76, 80, 328, 38, "{sheet_body}", "body", "muted", "center", lines=2, line_height=19),
        {"type": "list", "x": 70, "y": 124, "w": 340, "rows": rows, "row_height": rh, "source": "sheet",
         "row": [P("row340")], "focused": [P("row340_focused")]},
    ]


def toast_layout(st):
    return [
        R(80, 292, 320, 48, st.toast_bg, radius=10, **{"if": "!error"}),
        R(80, 292, 320, 48, st.toast_error, radius=10, **{"if": "error"}),
        T(94, 296, 292, 40, "{message}", "title2", st.toast_fg, "center", lines=2, line_height=20),
    ]


def volume_layout(st):
    return [
        R(40, 294, 400, 46, st.sheet_bg, radius=10),
        R(40, 294, 400, 46, st.sheet_frame, radius=10, stroke=1),
        {"type": "icon", "x": 54, "y": 306, "size": 22, "icon": "speaker", "color": "text"},
        bar(st, 88, 312, 300, 10, "volume"),
        T(392, 294, 40, 46, "{volume}", "small", "muted", "right"),
    ]


def ipod_volume(st, y, x=24, w=432):
    """The volume as an iPod shows it: on Now Playing in the progress bar's place (y: its top),
    small and large speaker either side; elsewhere the usual box (Y2Reborn #143)."""
    np = [R(0, y - 10, 480, 48, "bg"),
          {"type": "icon", "x": x, "y": y - 1, "size": 13, "icon": "speaker", "color": "muted"},
          bar(st, x + 22, y, w - 50, 12, "volume"),
          {"type": "icon", "x": x + w - 20, "y": y - 4, "size": 20, "icon": "speaker", "color": "muted"},
          T(x, y + 16, w, 20, "{volume}", "small", "muted", "center")]
    return ([when("!screen_now_playing", e) for e in volume_layout(st)]
            + [when("screen_now_playing", e) for e in np])


def sheet_frames(frames):
    """A sprite sheet: the pictures side by side (an image element's `frames`, Y2Reborn #141)."""
    w, h = frames[0].size
    sheet = Image.new("RGBA", (w * len(frames), h), (0, 0, 0, 0))
    for i, im in enumerate(frames):
        sheet.paste(im, (i * w, 0))
    return sheet


# 8 x 8 pixel icons for the title bar's indicators of the pixel-art skins, doubled to 16 x 16 and
# tinted like Reborn's icons (`icons`, Y2Reborn #164).
PIXEL_ICONS = {
    "bluetooth": ["...w....", "...ww...", ".w.w.w..", "..www...", "..www...", ".w.w.w..", "...ww...", "...w...."],
    "wifi": ["........", ".wwwwww.", "w......w", "..wwww..", ".w....w.", "...ww...", "........", "...ww..."],
    "usb": ["wwwwwwww", "w......w", "w......w", "w......w", "wwwwwwww", "...ww...", "..wwww..", "........"],
    "bolt": ["....ww..", "...ww...", "..ww....", ".wwwwww.", "....ww..", "...ww...", "..ww....", ".w......"],
}


def pixel_icons(skin):
    for name, rows in PIXEL_ICONS.items():
        skin.images[f"px_{name}"] = doubled(sprite(rows, {"w": "#FFFFFF"}))
    skin.icons = {name: f"px_{name}" for name in PIXEL_ICONS}


def battery_part(x, y, outline_image="battery", fill_image="battery_fill", low_image="battery_low"):
    return [
        {"type": "bar", "if": "!battery_low", "x": x + 2, "y": y + 2, "w": 22, "h": 10, "value": "battery", "fill_image": fill_image},
        {"type": "bar", "if": "battery_low", "x": x + 2, "y": y + 2, "w": 22, "h": 10, "value": "battery", "fill_image": low_image},
        I(x, y, 28, 14, outline_image),
    ]


# ------------------------------------------------------------------ writing

class Skin:
    def __init__(self, sid, name, description):
        self.id = sid
        self.dir = OUT / sid
        self.name = name
        self.description = description
        self.images: dict[str, Image.Image] = {}
        self.fonts: dict[str, tuple[str, int, str | None]] = {}
        self.palette: dict = {}
        self.colors: dict = {}
        self.parts: dict = {}
        self.screens: dict = {}
        self.icons: dict = {}
        # Last changes to the finished manifest (after the shared finishing steps).
        self.finish: list = []

    def write(self):
        if self.dir.exists():
            shutil.rmtree(self.dir)
        (self.dir / "images").mkdir(parents=True)
        (self.dir / "fonts").mkdir()
        images = {}
        for name, im in sorted(self.images.items()):
            path = f"images/{name}.png"
            im.save(self.dir / path, optimize=True)
            images[name] = path
        families = set()
        fonts = {}
        for role, (src, size, charset) in sorted(self.fonts.items()):
            path = f"fonts/{src}.ttf"
            if not (self.dir / path).exists():
                subprocess.run(["pyftsubset", FONTS[src], f"--unicodes={UNICODES}",
                                f"--output-file={self.dir / path}", "--layout-features=kern",
                                "--name-IDs=*", "--name-legacy", "--notdef-outline"], check=True)
            families.add(next(f for f in ("OpenSans", "PixelifySans", "Noto") if src.startswith(f) or f == "Noto"))
            fonts[role] = {"file": path, "size": size} | ({"charset": charset} if charset else {})
        for fam in sorted(families):
            shutil.copy(LICENCES[fam], self.dir / f"fonts/{fam}-OFL.txt")
        doc = {"format": 1, "name": self.name, "author": "Reborn", "version": "1.0",
               "description": self.description, "palette": self.palette, "colors": self.colors,
               "fonts": fonts, "images": images, "parts": self.parts, "screens": self.screens}
        if self.icons:
            doc["icons"] = self.icons
        # Independent copies: the finishing steps change elements in place.
        doc = json.loads(json.dumps(doc))
        if self.id in CLOCKS:
            add_clock(self.id, doc)
            add_live(self.id, doc)
            add_keyboard(self.id, doc)
            add_heart(self.id, doc)
        add_sleep(self.id, doc)
        add_status(self.id, doc)
        add_numbers(doc)
        add_cover_flow(self.id, doc)
        for step in self.finish:
            step(doc)
        (self.dir / "skin.json").write_text(json.dumps(doc, indent=1, ensure_ascii=False) + "\n")


def standard(skin: Skin, st: Style, now_playing, home=None):
    """Rows, list, page, sheet, toast and volume from `st`, plus the skin's own screens."""
    skin.parts["row"] = row_elements(st, 480, False)
    skin.parts["row_focused"] = row_elements(st, 480, True)
    skin.parts["row240"] = row_elements(st, 240, False)
    skin.parts["row240_focused"] = row_elements(st, 240, True)
    skin.parts["row340"] = row_elements(st, 340, False)
    skin.parts["row340_focused"] = row_elements(st, 340, True)
    skin.screens["list"] = list_layout(st)
    skin.screens["page"] = page_layout(st)
    skin.screens["sheet"] = sheet_layout(st)
    skin.screens["toast"] = toast_layout(st)
    skin.screens["volume"] = volume_layout(st)
    skin.screens["now_playing"] = now_playing
    skin.screens["home"] = home if home is not None else home_split(st)
    prune(skin)


def prune(skin: Skin):
    """Drop parts no screen reaches (Reborn warns about unused parts)."""
    used: set[str] = set()
    todo = [json.dumps(skin.screens)]
    while todo:
        text = todo.pop()
        for name, body in skin.parts.items():
            if name not in used and f'"name": "{name}"' in text:
                used.add(name)
                todo.append(json.dumps(body))
    for name in list(skin.parts):
        if name not in used:
            del skin.parts[name]


# ------------------------------------------------------------------ finishing steps
# Screens added after the first skins (clock, radio, keyboard, Favorites),
# applied to every finished skin in each skin's own style.

def split(elements, match, **changes):
    """The element `match` finds stays as it is without a clock; with one, changed."""
    for i, e in enumerate(elements):
        if match(e):
            a, b = json.loads(json.dumps(e)), json.loads(json.dumps(e))
            a["if"] = f"{e['if']} & !has_clock" if "if" in e else "!has_clock"
            b["if"] = f"{e['if']} & has_clock" if "if" in e else "has_clock"
            b.update(changes)
            elements[i:i + 1] = [a, b]
            return
    raise SystemExit("split: no element matched")


def is_title(e):
    return "{screen}" in e.get("text", "")


def clock(**kw):
    return {"type": "text", "if": "has_clock", **kw}


IPOD = {"x": 32, "y": 0, "w": 60, "h": 30, "text": "{clock}", "font": "bartitle", "color": "bar_text"}
# The time in each title bar, in the skin's idiom; `title` narrows the title beside it.
CLOCKS = {
    "mono": ({**IPOD, "y": 0, "h": 32}, {"x": 100, "w": 280}),
    "cassette": ({"x": 32, "y": 0, "w": 64, "h": 32, "text": "{clock}", "font": "bartitle",
                  "color": "bar_text", "tracking": 1}, {"x": 104, "w": 272}),
    "paper": ({"x": 36, "y": 0, "w": 60, "h": 34, "text": "{clock}", "font": "small", "color": "muted"}, None),
    "terminal": (None, {"w": 280}),
    "big-type": (None, {"w": 224}),
}


def add_clock(sid, doc):
    parts = doc["parts"]
    bar, title = CLOCKS[sid]
    if bar:
        parts["titlebar"].append(clock(**bar))
    if title:
        split(parts["title"], is_title, **title)
    if sid == "terminal":
        # A prompt-style [09:41] before [72%].
        split(parts["titlebar"], lambda e: e.get("text") == "[{battery}%]",
              x=290, w=182, text="[{clock}] [{battery}%]")
    if sid == "big-type":
        # Large time before the battery; the bolt moves left of it.
        split(parts["titlebar"], lambda e: e.get("text") == "{battery}%", x=376, w=90)
        parts["titlebar"].append(clock(x=268, y=0, w=98, h=42, text="{clock}", font="bartitle",
                                       color="text", align="right"))
        split(parts["titlebar"], lambda e: e.get("icon") == "bolt", x=240)


def status(x, y, size, gap, on, dim, charge="success", cond=None):
    e = {"type": "indicators", "x": x, "y": y, "size": size, "gap": gap, "color": on, "dim": dim,
         "charge": charge}
    return {**e, "if": cond} if cond else e


IPOD_STATUS = {"bar": [status(436, 7, 16, 4, "bar_text", "bar_text/45")],
               "clock": {"w": 72}, "title": {None: {"x": 120, "w": 240}}}
# The status icons Reborn's bar shows left of the battery (charging, a computer, Bluetooth and
# Wi-Fi: Y2Linux #70, #73) in each title bar's idiom, and what moves aside for them: titles keep
# clear of four icons, clocks get room for "12:55 PM" (Y2Linux #72). Keys of "title": the title's
# "if" (None: every title).
STATUS = {
    "mono": IPOD_STATUS,
    "classic": {"bar": [status(436, 7, 16, 4, "text", "text/40")],
                "clock": {"w": 72}, "title": {None: {"x": 120, "w": 240}}},
    "cassette": {"bar": [status(436, 9, 14, 4, "bar_text", "bar_text/45")],
                 "clock": {"w": 80}, "title": {None: {"x": 112, "w": 256}}},
    "bunny-bow": {"bar": [status(398, 10, 16, 4, "text", "muted")],
                  "clock": {"w": 76}, "title": {None: {"x": 162, "w": 156}}},
    "big-type": {"bar": [status(262, 10, 22, 6, "text", "text/45", "yellow", "has_clock"),
                         status(410, 10, 22, 6, "text", "text/45", "yellow", "!has_clock")],
                 "clock": {"x": 266, "w": 100},
                 "title": {"has_clock": {"w": 140}, "!has_clock": {"w": 286}}},
    "paper": {"bar": [status(426, 10, 14, 4, "text", "muted")],
              "title": {None: {"x": 122, "w": 236}}},
    "terminal": {"bar": [status(344, 7, 14, 4, "text", "text/45", cond="has_clock"),
                         status(424, 7, 14, 4, "text", "text/45", cond="!has_clock")],
                 "title": {"has_clock": {"w": 258}, "!has_clock": {"w": 340}}},
    "pixel-quest": {"bar": [status(434, 9, 16, 4, "text", "dim")]},
    "gilded-grove": {"bar": [status(434, 9, 16, 4, "gold", "golddark")]},
}


def add_status(sid, doc):
    spec = STATUS[sid]
    bar = doc["parts"]["titlebar"]
    # The indicators draw charging and Bluetooth themselves.
    bar[:] = [e for e in bar if e.get("icon") not in ("bolt", "bluetooth")]
    for e in bar:
        if "{clock}" in e.get("text", ""):
            e.update(spec.get("clock", {}))
    for e in doc["parts"]["title"]:
        for cond, changes in spec.get("title", {}).items():
            if is_title(e) and (cond is None or e.get("if") == cond):
                e.update(changes)
    if sid == "bunny-bow":
        # The percentage stays while charging; the bolt is among the indicators now.
        for e in bar:
            if e.get("text") == "{battery}%":
                e.pop("if", None)
    bar.extend(spec["bar"])


def add_numbers(doc):
    """Album songs show their track number where the row's cover would be, in the row label's font and
    colour, as Reborn's own album page does (Y2Linux #75): every song of an album has the same cover."""
    def walk(elements):
        for i in range(len(elements) - 1, -1, -1):
            e = elements[i]
            if "elements" in e:
                walk(e["elements"])
            if e.get("type") != "art" or e.get("source") != "row":
                continue
            label = next((s for s in elements if "{label}" in s.get("text", "")), {})
            number = {"type": "text", "if": "numbered", "x": e.get("x", 0), "y": e.get("y", 0),
                      "w": e["size"], "h": e["size"], "text": "{track_number}", "align": "center"}
            number.update({k: label[k] for k in ("font", "color") if k in label})
            e["if"] = f"{e['if']} & !numbered" if "if" in e else "!numbered"
            elements.insert(i + 1, number)
    for body in doc["parts"].values():
        walk(body)
    for body in doc["screens"].values():
        walk(body)

# A station has no queue position: the station (title bars) or On Air instead.
LIVE_TEXT = {
    "Song {queue_index} of {queue_length}": "On Air",
    "Side A · {queue_index}/{queue_length}": "{station}",
    "{queue_index} of {queue_length}": "{station}",
    "Track {queue_index} of {queue_length}": "On Air",
    "QUEUE  : {queue_index}/{queue_length}": "STATION: {station}",
    "{queue_index} / {queue_length}": "On Air",
    "{queue_index}. {artist} - {title}": "{artist} - {title}",
    "-{duration}": "LIVE",
}
ON_AIR_BODY = ("paper", "big-type")


def add_live(sid, doc):
    def walk(elements):
        i = 0
        while i < len(elements):
            e = elements[i]
            text = e.get("text")
            if text in LIVE_TEXT:
                a, b = json.loads(json.dumps(e)), json.loads(json.dumps(e))
                a["if"] = f"{e['if']} & !live" if "if" in e else "!live"
                b["if"] = f"{e['if']} & live" if "if" in e else "live"
                live = LIVE_TEXT[text]
                # Paper's "1 of 6" shares its text with the title-bar skins.
                b["text"] = "On Air" if live == "{station}" and sid in ON_AIR_BODY else live
                elements[i:i + 1] = [a, b]
                i += 2
                continue
            if "elements" in e:
                walk(e["elements"])
            i += 1
    walk(doc["screens"]["now_playing"])


def add_keyboard(sid, doc):
    """The skin's title bar and the keyboard's purpose over Reborn's keys."""
    native = {"type": "native", "part": "screen", "recolor": False}
    if sid == "big-type":
        native["y"] = 4  # under the 44-pixel bar
    layout = [native, {"type": "part", "name": "titlebar"}]
    for e in doc["parts"]["title"]:
        e = json.loads(json.dumps(e))
        if "text" in e:
            e["text"] = e["text"].replace("{screen}", "{sheet_title}")
        layout.append(e)
    doc["screens"]["keyboard"] = layout


def add_cover_flow(sid, doc):
    """Cover Flow in the skin's look (Y2Reborn #100): its title bar over Reborn's header, "Albums ·
    6 of 8" as the title, the captions in the skin's fonts and colours, and the covers' corners
    as the skin's own Now Playing picture has them (square where it is square)."""
    native = {"type": "native", "part": "screen", "captions": False}
    # Reborn's header (about 30 pixels) hidden where the skin's bar is lower.
    layout = [native, {"type": "rect", "x": 0, "y": 0, "w": 480, "h": 34, "color": "bg"},
              {"type": "part", "name": "titlebar"}]
    for e in doc["parts"]["title"]:
        e = json.loads(json.dumps(e))
        # Big Type's large title has no room for the position.
        if "text" in e and sid != "big-type":
            e["text"] = e["text"].replace("{screen}", "{screen} · {position}")
        layout.append(e)
    for y, h, var, font, colour in [(255, 30, "title", "big", "text"), (286, 24, "artist", "body", "muted"),
                                    (313, 22, "detail", "small", "dim")]:
        layout.append({"type": "text", "x": 20, "y": y, "w": 440, "h": h, "text": f"{{flow_{var}}}",
                       "font": font, "color": colour, "align": "center"})
    doc["screens"]["cover_flow"] = layout

    def radii(elements):
        for e in elements:
            if e.get("type") == "art":
                yield e.get("radius", 0)
            yield from radii(e.get("elements", []))
    shown = list(radii(doc["screens"].get("now_playing", [])))
    doc["cover_shape"] = "square" if shown and not any(shown) else "rounded"


def add_sleep(sid, doc):
    """A running sleep timer joins the output line (#29): "Headphone Jack ·
    Sleeps in 23 min", as Reborn's own Now Playing says it."""
    def walk(elements):
        i = 0
        while i < len(elements):
            e = elements[i]
            text = e.get("text", "")
            if e.get("type") == "text" and "{output}" in text and "sleep" not in e.get("if", ""):
                a, b = json.loads(json.dumps(e)), json.loads(json.dumps(e))
                a["if"] = f"{e['if']} & !sleep" if "if" in e else "!sleep"
                b["if"] = f"{e['if']} & sleep" if "if" in e else "sleep"
                b["text"] = text.replace("{output}", "{output} · {sleep}")
                elements[i:i + 1] = [a, b]
                i += 2
                continue
            if "elements" in e:
                walk(e["elements"])
            i += 1
    walk(doc["screens"]["now_playing"])


HEART = "#FF5A7A"
# Where each skin marks a Favorites song: the end of its quality line.
HEARTS = {
    "mono": {"x": 376, "y": 50, "size": 16, "color": "text"},
    "cassette": {"x": 428, "y": 156, "size": 16, "color": HEART},
    "paper": {"x": 446, "y": 170, "size": 16, "color": "text"},
    "terminal": {"x": 298, "y": 119, "size": 16, "color": "text"},
    "big-type": {"x": 438, "y": 302, "size": 24, "color": "yellow"},
}


def add_heart(sid, doc):
    doc["screens"]["now_playing"].append({"type": "icon", "if": "favorite", "icon": "heart", **HEARTS[sid]})


# ------------------------------------------------------------------ the skins

def terminal():
    s = Skin("terminal", "Terminal", "Green phosphor on black, in a monospace font.")
    s.palette = {"bg": "#050805", "text": "#3DFF6E", "muted": "#2BC456", "dim": "#21A045", "accent": "#3DFF6E",
                 "glass": "#3DFF6E", "scrim": "#000000", "sheet": "#050805", "track": "#123A1C",
                 "danger": "#FF5050", "success": "#3DFF6E", "warning": "#FFD23D"}
    s.colors = {"bar_text": "#3DFF6E", "panel": "#071007", "accent_text": "#050805", "ink": "#050805"}
    s.fonts = {"menu": ("NotoSansMono-Regular", 16, None), "title2": ("NotoSansMono-Bold", 14, None),
               "bartitle": ("NotoSansMono-Bold", 14, None), "big": ("NotoSansMono-Bold", 18, None),
               "detail": ("NotoSansMono-Regular", 14, None), "body": ("NotoSansMono-Regular", 13, None),
               "small": ("NotoSansMono-Regular", 12, None)}
    green = rgba("#3DFF6E")
    seg = Image.new("RGBA", (6, 10), (0, 0, 0, 0))
    ImageDraw.Draw(seg).rectangle([0, 0, 3, 9], fill=green)
    cursor = Image.new("RGBA", (8, 14), green)
    s.images = {"scan": Image.new("RGBA", (2, 2), (0, 0, 0, 0)),
                # The progress bar in blocks (fill_mode tile, Y2Reborn #140); the prompt's cursor
                # blinks while music plays (a sprite sheet: on, off; Y2Reborn #141).
                "segment": seg, "cursor": sheet_frames([cursor, Image.new("RGBA", (8, 14), (0, 0, 0, 0))])}
    px = s.images["scan"]
    px.putpixel((0, 1), (0, 0, 0, 70))
    px.putpixel((1, 1), (0, 0, 0, 70))
    st = Style(row_h=30, top=32, prefix="> ", ffg="ink", fmuted="ink", icon_ffg="ink",
               highlight=lambda w, h: [R(0, 0, w, h, "text")],
               scroll={"x": -6, "w": 4, "track": "#0F2A15", "thumb": "text"}, bar_radius=0,
               toast_bg="#050805F0", toast_fg="#3DFF6E", toast_error="#3A0000F0", sheet_frame="text", sheet_radius=0,
               scrim="#000000B0", fill="text", track="#123A1C")
    s.parts["titlebar"] = [R(0, 29, 480, 1, "text"),
                           T(380, 0, 92, 29, "[{battery}%]", "small", "text", "right")]
    s.parts["title"] = [T(10, 0, 360, 29, "reborn:~/{screen} $", "bartitle", "bar_text")]
    prompt = ImageFont.truetype(FONTS["NotoSansMono-Bold"], 14).getlength("reborn:~/now_playing $ ")
    np = [P("titlebar"), T(10, 0, 360, 29, "reborn:~/now_playing $", "bartitle", "bar_text"),
          I(10 + round(prompt), 8, 8, 14, "cursor", frames=2, fps=2, **{"if": "playing"}),
          T(16, 44, 300, 22, "TITLE  : {title}", "detail"), T(16, 68, 300, 22, "ARTIST : {artist}", "detail"),
          T(16, 92, 300, 22, "ALBUM  : {album}", "detail"), T(16, 116, 300, 22, "FORMAT : {quality}", "detail", "muted"),
          T(16, 140, 300, 22, "QUEUE  : {queue_index}/{queue_length}", "detail", "muted"),
          T(16, 164, 300, 22, "STATE  : {playback}", "detail", "muted", case="upper"),
          T(16, 188, 300, 22, "MODE   : shuffle", "detail", "muted", **{"if": "shuffle"}),
          {"type": "art", "x": 330, "y": 44, "size": 134},
          R(328, 42, 138, 138, "text", stroke=1),
          T(16, 236, 448, 20, "PROGRESS", "small", "muted"),
          R(16, 258, 448, 16, "text", stroke=1),
          {"type": "bar", "x": 19, "y": 261, "w": 442, "h": 10, "value": "progress", "fill_image": "segment", "fill_mode": "tile"},
          T(16, 280, 448, 22, "[{elapsed} / {duration}]", "detail"),
          T(16, 318, 448, 24, "out: {output}_", "small", "dim"),
          I(0, 0, 480, 360, "scan")]
    standard(s, st, np, home=[rows_list(st, 32, 10),
                              P("titlebar"), T(10, 0, 360, 29, "reborn:~ $", "bartitle", "bar_text"),
                              T(250, 300, 214, 24, "> {title}", "small", "dim", "right", **{"if": "has_track"}),
                              I(0, 0, 480, 360, "scan")])
    for k in ("list", "page"):
        s.screens[k] = s.screens[k] + [I(0, 0, 480, 360, "scan")]
    return s


def paper():
    s = Skin("paper", "Paper", "Black ink on warm paper with a book typeface, like an e-reader.")
    s.palette = {"bg": "#F3EFE6", "text": "#161513", "muted": "#47443E", "dim": "#625E56", "accent": "#161513",
                 "glass": "#161513", "scrim": "#F3EFE6", "sheet": "#F3EFE6", "track": "#D2CCBF",
                 "danger": "#9E1B12", "success": "#2E6B2E", "warning": "#7A4A00"}
    s.colors = {"bar_text": "#161513", "panel": "#ECE7DC", "accent_text": "#F3EFE6", "paper": "#F3EFE6", "rule": "#CFC8B9"}
    s.fonts = {"menu": ("NotoSerif-Regular", 18, None), "title2": ("NotoSerif-Bold", 15, None),
               "bartitle": ("NotoSerif-Bold", 15, None), "big": ("NotoSerif-Bold", 21, None),
               "detail": ("NotoSerif-Italic", 15, None), "body": ("NotoSerif-Regular", 14, None),
               "small": ("NotoSerif-Regular", 12, None)}
    st = Style(row_h=38, top=36, pad=18, ffg="paper", fmuted="paper", icon_ffg="paper", icon_fg="muted",
               highlight=lambda w, h: [R(6, 2, w - 12, h - 4, "text")],
               scroll={"x": -5, "w": 2, "track": "rule", "thumb": "text"}, bar_radius=0, fill="text", track="rule",
               sheet_frame="text", sheet_radius=0, scrim="#F3EFE6C0", toast_bg="#161513F0", toast_fg="#F3EFE6")
    s.parts["titlebar"] = [R(18, 34, 444, 1, "text"), T(380, 0, 82, 34, "{battery} %", "small", "muted", "right"),
                           {"type": "icon", "if": "playing", "x": 18, "y": 11, "size": 12, "icon": "play", "color": "muted"},
                           {"type": "icon", "if": "paused", "x": 18, "y": 11, "size": 12, "icon": "pause", "color": "muted"}]
    s.parts["title"] = [T(80, 0, 320, 34, "{screen}", "bartitle", "bar_text", "center")]
    s.parts["rule"] = []
    np = [P("titlebar"), T(80, 0, 320, 34, "Now Playing", "bartitle", "bar_text", "center"),
          {"type": "art", "x": 24, "y": 52, "size": 170}, R(23, 51, 172, 172, "text", stroke=1),
          T(214, 54, 248, 56, "{title}", "big", lines=2, line_height=28),
          T(214, 114, 248, 24, "{artist}", "detail"), T(214, 138, 248, 22, "{album}", "body", "muted"),
          T(214, 168, 248, 20, "{quality}", "small", "dim"),
          T(214, 192, 248, 20, "Track {queue_index} of {queue_length}", "small", "dim"),
          {"type": "bar", "x": 24, "y": 258, "w": 432, "h": 3, "value": "progress", "track": "rule", "fill": "text"},
          T(24, 266, 100, 22, "{elapsed}", "small"), T(356, 266, 100, 22, "{remaining}", "small", "text", "right"),
          R(18, 306, 444, 1, "rule"), T(24, 312, 432, 36, "{output}", "small", "muted", "center")]
    home = [P("titlebar"), T(80, 0, 320, 34, "Reborn", "bartitle", "bar_text", "center"),
            rows_list(st, 38, 7, w=480),
            R(18, 308, 444, 1, "rule", **{"if": "has_track"}),
            T(18, 310, 444, 28, "{title} · {artist}", "detail", "text", "center", **{"if": "has_track"}),
            {"type": "bar", "if": "has_track", "x": 140, "y": 344, "w": 200, "h": 2, "value": "progress", "track": "rule", "fill": "text"}]
    standard(s, st, np, home)
    return s


def big_type():
    s = Skin("big-type", "Big Type", "Five large rows, yellow on black, for reading at a glance.")
    s.palette = {"bg": "#000000", "text": "#FFFFFF", "muted": "#E6E6E6", "dim": "#C4C4C4", "accent": "#FFD600",
                 "glass": "#FFFFFF", "sheet": "#111111", "track": "#3A3A3A"}
    s.colors = {"bar_text": "#FFD600", "panel": "#111111", "accent_text": "#000000", "ink": "#000000", "yellow": "#FFD600"}
    s.fonts = {"menu": ("NotoSans-Black", 30, None), "title2": ("NotoSans-Bold", 22, None),
               "bartitle": ("NotoSans-Bold", 22, None), "big": ("NotoSans-Black", 28, None),
               "detail": ("NotoSans-Bold", 20, None), "body": ("NotoSans-Bold", 18, None),
               "small": ("NotoSans-Bold", 16, None)}
    st = Style(row_h=63, top=44, pad=16, ffg="ink", fmuted="ink", icon_ffg="ink", icon_fg="yellow",
               highlight=lambda w, h: [R(4, 3, w - 8, h - 6, "yellow", radius=8)],
               scroll={"x": -6, "w": 5, "track": "#262626", "thumb": "yellow"}, bar_radius=6, fill="yellow",
               sheet_frame="yellow", toast_bg="#FFD600F5", toast_fg="#000000", scrim="#000000C8")
    s.parts["titlebar"] = [R(0, 42, 480, 2, "yellow"), T(330, 0, 136, 42, "{battery}%", "bartitle", "text", "right"),
                           {"type": "icon", "if": "charging", "x": 330, "y": 10, "size": 22, "icon": "bolt", "color": "yellow"}]
    s.parts["title"] = [T(14, 0, 320, 42, "{screen}", "bartitle", "bar_text")]
    np = [P("titlebar"), T(14, 0, 320, 42, "Playing", "bartitle", "bar_text", **{"if": "playing"}),
          T(14, 0, 320, 42, "Paused", "bartitle", "bar_text", **{"if": "!playing"}),
          T(16, 54, 448, 80, "{title}", "big", lines=2, line_height=38),
          T(16, 140, 448, 30, "{artist}", "detail", "yellow"),
          T(16, 172, 448, 28, "{album}", "body", "muted"),
          {"type": "bar", "x": 16, "y": 226, "w": 448, "h": 22, "value": "progress", "track": "#3A3A3A", "fill": "yellow", "radius": 11},
          T(16, 254, 200, 34, "{elapsed}", "title2"), T(264, 254, 200, 34, "{remaining}", "title2", "text", "right"),
          T(16, 300, 448, 30, "Song {queue_index} of {queue_length}", "body", "muted"),
          T(16, 328, 448, 28, "{output}", "small", "dim")]
    home = [P("titlebar"), T(14, 0, 320, 42, "Reborn", "bartitle", "bar_text"), rows_list(st, 44, 5)]
    standard(s, st, np, home)
    return s


def cassette_reels(frames=6):
    """One reel of the tape's window (cream disc, dark hub, six holes on a ring) turning through
    the 60 degrees after which it looks the same, `frames` steps side by side."""
    out = []
    for i in range(frames):
        k, n = 4, 44
        big = Image.new("RGBA", (n * k, n * k), (0, 0, 0, 0))
        d = ImageDraw.Draw(big)
        c = n * k / 2
        d.ellipse([0, 0, n * k - 1, n * k - 1], fill=rgba("#E9DFC9"))
        d.ellipse([c - 9 * k, c - 9 * k, c + 9 * k, c + 9 * k], fill=rgba("#1E1610"))
        for a in range(0, 360, 60):
            r = math.radians(a + i * 60 / frames)
            x, y = c + 7 * k * math.cos(r), c + 7 * k * math.sin(r)
            d.ellipse([x - 2 * k, y - 2 * k, x + 2 * k, y + 2 * k], fill=rgba("#E9DFC9"))
        out.append(big.resize((n, n), Image.Resampling.LANCZOS))
    return sheet_frames(out)


def cassette():
    s = Skin("cassette", "Cassette", "Warm beige and brown with a tape for Now Playing.")
    s.palette = {"bg": "#E9DFC9", "text": "#2B1D12", "muted": "#5A4431", "dim": "#6C5743", "accent": "#B8471F",
                 "glass": "#2B1D12", "scrim": "#E9DFC9", "sheet": "#F3EBDA", "track": "#CDBFA3",
                 "danger": "#9E1B12", "success": "#3D6B2E", "warning": "#7A4A00"}
    s.colors = {"bar_text": "#F3EBDA", "panel": "#DCCFB3", "accent_text": "#F3EBDA", "cream": "#F3EBDA", "rust": "#B8471F"}
    s.fonts = {"menu": ("NotoSansMono-Bold", 17, None), "title2": ("NotoSansMono-Bold", 14, None),
               "bartitle": ("NotoSansMono-Bold", 14, None), "big": ("NotoSansMono-Bold", 18, None),
               "detail": ("NotoSansMono-Regular", 14, None), "body": ("NotoSans-Regular", 14, None),
               "small": ("NotoSansMono-Regular", 12, None)}
    # The tape: brown shell, cream label with ruled lines, a window with two reels.
    tape = Image.new("RGBA", (448, 230), (0, 0, 0, 0))
    d = ImageDraw.Draw(tape)
    d.rounded_rectangle([0, 0, 447, 229], 18, fill=rgba("#3B2A1E"))
    d.rounded_rectangle([14, 12, 433, 150], 8, fill=rgba("#F3EBDA"))
    # The stripe runs along the label's top, above the title (Y2Reborn #82: it crossed the title).
    d.rectangle([14, 20, 433, 24], fill=rgba("#B8471F"))
    for y in (82, 108, 134):
        d.line([(126, y), (420, y)], fill=rgba("#CDBFA3"), width=1)
    d.rounded_rectangle([110, 160, 337, 214], 24, fill=rgba("#1E1610"))
    for cx in (150, 297):
        d.ellipse([cx - 22, 165, cx + 22, 209], fill=rgba("#E9DFC9"))
        d.ellipse([cx - 9, 178, cx + 9, 196], fill=rgba("#1E1610"))
        for a in range(0, 360, 60):
            x, y = cx + 7 * math.cos(math.radians(a)), 187 + 7 * math.sin(math.radians(a))
            d.ellipse([x - 2, y - 2, x + 2, y + 2], fill=rgba("#E9DFC9"))
    d.rectangle([180, 182, 267, 192], fill=rgba("#5A3E28"))
    for x, y in ((24, 196), (414, 196), (24, 22), (414, 22)):
        d.ellipse([x - 5, y - 5, x + 5, y + 5], fill=rgba("#6C5743"))
    s.images = {"tape": tape, "reels": cassette_reels(),
                "label": rounded(vgrad(40, 30, [(0, "#C9572B"), (1, "#A23C17")]), 6),
                "strip": vgrad(4, 32, [(0, "#4A3426"), (1, "#3B2A1E")]),
                "battery": battery_pictures("#F3EBDA"), "battery_fill": vgrad(4, 10, [(0, "#E9DFC9"), (1, "#CDBFA3")]),
                "battery_low": vgrad(4, 10, [(0, "#FF9C8A"), (1, "#D93025")])}
    st = Style(row_h=34, top=32, pad=16, ffg="cream", fmuted="cream", icon_ffg="cream",
               highlight=lambda w, h: [I(4, 2, w - 8, h - 4, "label", slice=[8, 8, 8, 8])],
               scroll={"x": -6, "w": 4, "track": "#D8CCB2", "thumb": "#5A4431"}, fill="rust", track="#CDBFA3",
               sheet_frame="#5A4431", toast_bg="#3B2A1EF0", toast_fg="#F3EBDA", scrim="#2B1D1260")
    s.parts["titlebar"] = [I(0, 0, 480, 32, "strip"), *battery_part(440, 9),
                           {"type": "icon", "if": "playing", "x": 12, "y": 9, "size": 14, "icon": "play", "color": "cream"},
                           {"type": "icon", "if": "paused", "x": 12, "y": 9, "size": 14, "icon": "pause", "color": "cream"}]
    s.parts["title"] = [T(60, 0, 360, 32, "{screen}", "bartitle", "bar_text", "center", case="upper", tracking=2)]
    np = [P("titlebar"), T(60, 0, 360, 32, "Side A · {queue_index}/{queue_length}", "bartitle", "bar_text", "center", tracking=1),
          I(16, 44, 448, 230, "tape"),
          {"type": "art", "x": 34, "y": 78, "size": 96},
          # The reels turn while the tape plays (Y2Reborn #141).
          I(144, 209, 44, 44, "reels", frames=6, fps=8, **{"if": "playing"}),
          I(291, 209, 44, 44, "reels", frames=6, fps=8, **{"if": "playing"}),
          T(144, 70, 300, 26, "{title}", "big", "text"),
          T(144, 100, 300, 24, "{artist}", "detail", "muted"),
          T(144, 126, 300, 24, "{album}", "detail", "muted"),
          T(144, 152, 300, 24, "{quality}", "small", "dim", case="upper"),
          {"type": "bar", "x": 199, "y": 228, "w": 80, "h": 6, "value": "progress", "track": "#5A3E28", "fill": "#E9DFC9"},
          {"type": "bar", "x": 24, "y": 292, "w": 432, "h": 8, "value": "progress", "track": "track", "fill": "rust", "radius": 4},
          T(24, 304, 100, 22, "{elapsed}", "small"), T(356, 304, 100, 22, "{remaining}", "small", "text", "right"),
          T(24, 328, 432, 28, "{output}", "small", "dim", "center")]
    home = home_split(st, panel=[
        R(240, 32, 240, 328, "panel"), R(240, 32, 2, 328, "#CDBFA3"),
        {"type": "art", "if": "has_art", "x": 280, "y": 56, "size": 160},
        R(278, 54, 164, 164, "#3B2A1E", stroke=2, **{"if": "has_art"}),
        {"type": "icon", "if": "!has_art", "x": 320, "y": 96, "size": 80, "icon": "note", "color": "dim"},
        T(250, 232, 220, 22, "{title}", "title2", "text", "center", **{"if": "has_track"}),
        T(250, 254, 220, 20, "{artist}", "small", "muted", "center", **{"if": "has_track"}),
        {"type": "bar", "if": "has_track", "x": 280, "y": 286, "w": 160, "h": 6, "value": "progress", "track": "track", "fill": "rust", "radius": 3},
        T(250, 232, 220, 22, "No tape inserted", "title2", "muted", "center", **{"if": "!has_track"})])
    standard(s, st, np, home)
    return s


# ------------------------------------------------------------------ Bunny Bow
# Pixel art on a half-size grid, doubled without smoothing so every art pixel
# is 2 × 2 on the screen. Inspired by the cute pixel themes of Rockbox; all of
# it is drawn here.

INK = "#6B2450"
BUNNY_COLOURS = {
    "k": INK, "w": "#FFFFFF", "p": "#FFB3CC", "c": "#FF8DB5", "r": "#E8364F", "R": "#B0243F",
    "d": "#FF8FB8", "D": "#E8689A", "y": "#FFD85C", "s": "#F6B9D0", "l": "#FFE0EC",
}


def sprite(rows, colours=BUNNY_COLOURS):
    """A picture from rows of letters ('.' is clear)."""
    im = Image.new("RGBA", (len(rows[0]), len(rows)), (0, 0, 0, 0))
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != ".":
                im.putpixel((x, y), rgba(colours[ch]))
    return im


def doubled(im, k=2):
    return im.resize((im.width * k, im.height * k), Image.Resampling.NEAREST)


def blob(d, box, fill, ink=INK):
    """A pixel oval with a one-pixel outline."""
    x0, y0, x1, y1 = box
    d.ellipse(box, fill=rgba(ink))
    d.ellipse((x0 + 1, y0 + 1, x1 - 1, y1 - 1), fill=rgba(fill))


SPARKLE_PX = ["..k..", "..k..", "kk.kk", "..k..", "..k.."]
HEART_PX = [".kk.kk.", "kccwcck", "kccccck", ".kccck.", "..kck..", "...k..."]
FLOWER_PX = [".k.k.", "kpkpk", ".kyk.", "kpkpk", ".k.k."]


def stamp(im, rows, x, y):
    im.alpha_composite(sprite(rows), (x, y))


def bunny():
    """A round bunny with a red bow, a pink dress and a little music player."""
    im = Image.new("RGBA", (72, 84), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    # Dithered shadow under the feet.
    for y in range(76, 83):
        for x in range(14, 58):
            if ((x - 36) / 22) ** 2 + ((y - 79.5) / 3.6) ** 2 <= 1 and (x + y) % 2 == 0:
                im.putpixel((x, y), rgba("#F2A7C4"))
    # Ears, the right one a little lower, pink inside.
    blob(d, (21, 1, 32, 34), "#FFFFFF")
    blob(d, (37, 4, 48, 37), "#FFFFFF")
    d.ellipse((24, 7, 29, 29), fill=rgba("#FFB3CC"))
    d.ellipse((40, 10, 45, 32), fill=rgba("#FFB3CC"))
    # Body in a pink dress, arms, feet.
    blob(d, (23, 55, 49, 79), "#FF8FB8")
    blob(d, (17, 58, 26, 67), "#FFFFFF")
    blob(d, (24, 74, 34, 82), "#FFFFFF")
    blob(d, (38, 74, 48, 82), "#FFFFFF")
    # Head.
    blob(d, (10, 22, 61, 60), "#FFFFFF")
    # Eyes with a shine, nose, mouth, cheeks.
    for ex in (25, 44):
        d.rectangle((ex, 38, ex + 2, 42), fill=rgba(INK))
        im.putpixel((ex + 1, 39), rgba("#FFFFFF"))
    d.rectangle((35, 45, 36, 45), fill=rgba("#FF8DB5"))
    for x, y in ((33, 47), (34, 48), (35, 48), (36, 48), (37, 48), (38, 47)):
        im.putpixel((x, y), rgba(INK))
    d.ellipse((16, 45, 21, 48), fill=rgba("#FF8DB5"))
    d.ellipse((50, 45, 55, 48), fill=rgba("#FF8DB5"))
    # The bow on the left ear: two loops, wide at their ends, and a knot.
    for side in (-1, 1):
        def at(points, side=side):
            return [(25 + side * dx, y) for dx, y in points]
        d.polygon(at([(1, 17), (11, 12), (14, 14), (14, 26), (11, 28), (1, 24)]), fill=rgba(INK))
        d.polygon(at([(2, 18), (11, 14), (12, 15), (12, 25), (11, 26), (2, 23)]), fill=rgba("#E8364F"))
        d.line(at([(4, 20), (10, 17)]), fill=rgba("#B0243F"))
        d.line(at([(4, 22), (10, 24)]), fill=rgba("#B0243F"))
        im.putpixel((25 + side * 11, 15), rgba("#FFFFFF"))
    d.rounded_rectangle((22, 16, 28, 25), 2, fill=rgba(INK))
    d.rectangle((23, 17, 27, 24), fill=rgba("#B0243F"))
    im.putpixel((24, 18), rgba("#E8364F"))
    # A heart on the dress.
    stamp(im, [".w.w.", "wwwww", ".www.", "..w.."], 33, 63)
    # The music player in the right hand: screen and click wheel.
    d.rectangle((48, 55, 59, 71), fill=rgba(INK))
    d.rectangle((49, 56, 58, 70), fill=rgba("#FFFFFF"))
    d.rectangle((50, 57, 57, 61), fill=rgba("#FFB3CC"))
    blob(d, (50, 63, 57, 70), "#FFFFFF")
    im.putpixel((53, 66), rgba(INK))
    im.putpixel((54, 66), rgba(INK))
    blob(d, (46, 60, 52, 67), "#FFFFFF")  # the hand over the player
    # Sparkles, hearts and flowers around.
    stamp(im, SPARKLE_PX, 2, 30)
    stamp(im, HEART_PX, 60, 20)
    stamp(im, FLOWER_PX, 4, 64)
    stamp(im, SPARKLE_PX, 63, 56)
    return doubled(im)


def cloud(width=78):
    """A puffy cloud with a dithered underside and sparkles."""
    h = 34
    im = Image.new("RGBA", (width, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    puffs = [(4, 14, 26, 32), (14, 5, 40, 32), (32, 1, 58, 32), (48, 7, 72, 32), (60, 14, width - 2, 32)]
    for box in puffs:
        d.ellipse(box, fill=rgba(INK))
    d.rectangle((8, 22, width - 6, 32), fill=rgba(INK))
    for x0, y0, x1, y1 in puffs:
        d.ellipse((x0 + 1, y0 + 1, x1 - 1, y1 - 1), fill=rgba("#FFFFFF"))
    d.rectangle((9, 23, width - 7, 31), fill=rgba("#FFFFFF"))
    for y in range(26, 32):
        for x in range(9, width - 6):
            if (x + y) % 2 == 0 and im.getpixel((x, y))[:3] == (255, 255, 255):
                im.putpixel((x, y), rgba("#F6B9D0"))
    return doubled(im)


def pixel_round(w, h, r, fill, ink=INK, shine=None):
    """A rounded box with a one-pixel outline, for nine-slicing."""
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((0, 0, w - 1, h - 1), r, fill=rgba(ink))
    d.rounded_rectangle((1, 1, w - 2, h - 2), max(0, r - 1), fill=rgba(fill))
    if shine:
        d.line((r, 2, w - 1 - r, 2), fill=rgba(shine))
    return doubled(im)


def decor(rows_at, size):
    """Small stamps (sparkles, hearts, flowers) on a clear picture."""
    im = Image.new("RGBA", size, (0, 0, 0, 0))
    for rows, x, y in rows_at:
        stamp(im, rows, x, y)
    return doubled(im)


def bunny_bow():
    s = Skin("bunny-bow", "Bunny Bow",
             "Pastel pink pixel art: a bunny with a bow, clouds, sparkles and hearts.")
    s.palette = {"bg": "#FFE4EF", "text": INK, "muted": "#8E3D6B", "dim": "#A2557F", "accent": "#FF5C9A",
                 "glass": INK, "scrim": "#FFE4EF", "sheet": "#FFF7FA", "track": "#FFFFFF",
                 "danger": "#C81E45", "success": "#1E7F4C", "warning": "#9A5A00"}
    s.colors = {"bar_text": INK, "panel": "#FFF7FA", "accent_text": INK, "white": "#FFFFFF",
                "cream": "#FFF7FA", "bow": "#E8364F", "pinkfill": "#FFB8D2"}
    s.fonts = {"menu": ("PixelifySans-Medium", 20, None), "title2": ("PixelifySans-SemiBold", 17, None),
               "bartitle": ("PixelifySans-SemiBold", 18, None), "big": ("PixelifySans-Bold", 22, None),
               "detail": ("PixelifySans-Regular", 16, None), "body": ("PixelifySans-Regular", 16, None),
               "small": ("PixelifySans-Medium", 14, None), "clock": ("PixelifySans-Bold", 30, None)}
    s.images = {
        "bunny": bunny(),
        "cloud": cloud(),
        "frame": pixel_round(12, 12, 4, "#FFF7FA"),
        "highlight": pixel_round(12, 17, 6, "#FFB8D2", shine="#FFFFFF"),
        "track": pixel_round(10, 7, 3, "#FFFFFF"),
        "fill": pixel_round(10, 7, 3, "#FF8FB8", shine="#FFD3E2"),
        "battery": doubled(sprite([
            "kkkkkkkkkkkk..", "k..........k..", "k..........kk.", "k..........kk.",
            "k..........kk.", "k..........k..", "kkkkkkkkkkkk.."])),
        "battery_fill": vgrad(4, 10, [(0, "#FFA3C4"), (1, "#FF6FA0")]),
        "battery_low": vgrad(4, 10, [(0, "#FF8A8A"), (1, "#D7264B")]),
        "sparkles": decor([(SPARKLE_PX, 0, 6), (HEART_PX, 9, 0), (SPARKLE_PX, 20, 9), (FLOWER_PX, 30, 2)], (36, 16)),
        "hearts": decor([(HEART_PX, 0, 0), (SPARKLE_PX, 10, 1), (HEART_PX, 18, 0)], (25, 7)),
    }
    st = Style(row_h=34, top=40, pad=30, ffg="text", fmuted="muted", icon_ffg="text", icon_fg="dim",
               highlight=lambda w, h: [I(4, 1, w - 8, h - 2, "highlight", slice=[10, 10, 10, 10]),
                                       {"type": "icon", "if": "!row_art", "x": 11, "y": (h - 12) // 2,
                                        "size": 12, "icon": "heart", "color": "bow"}],
               scroll={"x": -8, "w": 4, "track": "#F6C6D8", "thumb": "accent"},
               bar_track_image="track", bar_fill_image="fill", bar_slice=[6, 6, 6, 6],
               sheet_bg="cream", sheet_frame=INK, sheet_radius=12, scrim="#FFE4EFB0",
               toast_bg=INK + "F0", toast_fg="#FFF7FA", toast_error="#C81E45F0")
    s.parts["titlebar"] = [
        {"type": "icon", "if": "playing", "x": 12, "y": 10, "size": 16, "icon": "play", "color": "text"},
        {"type": "icon", "if": "paused", "x": 12, "y": 10, "size": 16, "icon": "pause", "color": "text"},
        T(34, 0, 64, 36, "{clock}", "bartitle", "text", **{"if": "has_clock"}),
        {"type": "icon", "if": "charging", "x": 412, "y": 10, "size": 16, "icon": "bolt", "color": "bow"},
        T(352, 0, 82, 36, "{battery}%", "small", "muted", "right", **{"if": "!charging"}),
        *battery_part(440, 11),
        R(8, 36, 464, 2, "text"),
        I(212, 30, 50, 14, "hearts"),
    ]
    s.parts["title"] = [T(100, 0, 280, 32, "{screen}", "bartitle", "text", "center")]
    np = [P("titlebar"), T(100, 0, 280, 32, "Now Playing", "bartitle", "text", "center"),
          I(2, 40, 156, 68, "cloud"),
          I(84, 198, 72, 32, "sparkles", **{"if": "!playing"}),
          I(84, 198, 72, 32, "twinkle", frames=2, fps=2, **{"if": "playing"}),
          I(4, 192, 144, 168, "bunny"),
          I(150, 46, 322, 266, "frame", slice=[8, 8, 8, 8]),
          {"type": "art", "x": 162, "y": 60, "size": 118, "radius": 6},
          R(161, 59, 120, 120, INK, radius=6, stroke=2),
          T(292, 58, 168, 52, "{title}", "big", lines=2, line_height=26),
          T(292, 112, 168, 22, "{artist}", "detail", "muted"),
          T(292, 134, 168, 22, "{album}", "detail", "dim"),
          T(292, 158, 140, 18, "{quality}", "small", "dim"),
          {"type": "icon", "if": "favorite", "x": 440, "y": 159, "size": 16, "icon": "heart", "color": "bow"},
          {"type": "icon", "if": "shuffle", "x": 162, "y": 190, "size": 18, "icon": "shuffle", "color": "text"},
          {"type": "icon", "if": "repeat", "x": 188, "y": 190, "size": 18, "icon": "repeat_mode", "color": "text"},
          T(292, 186, 168, 24, "{queue_index} of {queue_length}", "small", "muted", "right", **{"if": "!live"}),
          T(292, 186, 168, 24, "On Air", "small", "bow", "right", **{"if": "live"}),
          bar(st, 162, 228, 298, 14, "progress"),
          T(162, 250, 120, 22, "{elapsed}", "small"),
          T(340, 250, 120, 22, "{remaining}", "small", "text", "right"),
          T(162, 278, 298, 26, "{output}", "small", "muted", "center"),
          {"type": "icon", "if": "playing", "x": 302, "y": 318, "size": 20, "icon": "play", "color": "text"},
          {"type": "icon", "if": "paused", "x": 302, "y": 318, "size": 20, "icon": "pause", "color": "text"}]
    rows = (360 - st.top - 44) // st.row_h
    home = [I(318, 44, 156, 68, "cloud"),
            T(318, 66, 156, 40, "{clock}", "clock", "text", "center", **{"if": "has_clock"}),
            I(330, 118, 72, 32, "sparkles"),
            I(330, 192, 144, 168, "bunny"),
            rows_list(st, st.top + 2, rows, w=310),
            R(8, 318, 310, 2, "text"),
            {"type": "art", "if": "has_track", "x": 12, "y": 325, "size": 28, "radius": 4},
            T(48, 322, 270, 18, "{title}", "small", "text", **{"if": "has_track"}),
            T(48, 339, 270, 18, "{artist}", "small", "muted", **{"if": "has_track"}),
            T(16, 322, 300, 34, "Nothing playing yet", "small", "muted", **{"if": "!has_track"}),
            P("titlebar"), T(100, 0, 280, 32, "Bunny Bow", "bartitle", "text", "center")]
    s.parts["row310"] = row_elements(st, 310, False)
    s.parts["row310_focused"] = row_elements(st, 310, True)
    # While music plays the sparkles twinkle (Y2Reborn #141): the second frame without them.
    s.images["twinkle"] = sheet_frames([
        s.images["sparkles"],
        decor([(HEART_PX, 9, 0), (FLOWER_PX, 30, 2)], (36, 16))])
    pixel_icons(s)
    standard(s, st, np, home)
    s.screens["volume"] = [I(40, 290, 400, 52, "frame", slice=[8, 8, 8, 8]),
                           {"type": "icon", "x": 56, "y": 305, "size": 22, "icon": "speaker", "color": "text"},
                           bar(st, 90, 309, 296, 14, "volume"),
                           T(390, 290, 40, 52, "{volume}", "small", "muted", "right")]
    s.screens["keyboard"] = [{"type": "native", "part": "screen", "recolor": False},
                             P("titlebar"), T(100, 0, 280, 32, "{sheet_title}", "bartitle", "text", "center")]
    prune(s)
    return s



# ------------------------------------------------------------------ Pixel Quest
# A premium pixel-art role-playing game: a dusk scene (dithered sky, stars, a moon, two mountain
# ranges with pines) behind bevelled windows with gold corner gems, gold name plates, a gem
# cursor, pixel icons and shadowed text. Every picture is drawn here and shown at its stored size
# (the skin atlas is filtered linearly, so scaled pixel art would blur).

PQ_SHADOW = "#05040F"
PQ_INK = "#2A1A05"
PQC = {
    "k": PQ_SHADOW, "w": "#FFFFFF", "l": "#E8E4FF", "m": "#8C84D8", "d": "#2B2766",
    "g": "#FFD45A", "G": "#FFF2B0", "o": "#C8901E", "O": "#8A5A10", "r": "#FF6E8A",
    "s": "#C9C3E6", "t": "#6EE7A0", "T": "#2FA866",
}
PQ_SKY = [(34, "#0B0A1A"), (92, "#110E2A"), (140, "#18143C"), (184, "#21194F"),
          (222, "#2D1F63"), (254, "#3B2574"), (282, "#4C2C82")]


def pq_art(rows, colours=PQC, k=2):
    return doubled(sprite(rows, colours), k)


def pq_window(fill="#1B1846", alpha="C8"):
    """A 16 x 16 art-pixel window, doubled (slice 12): a shadow line, a light and a mid bevel, a
    dark inner line, a translucent fill and a gold gem in each corner."""
    n = 16
    im = Image.new("RGBA", (n, n), rgba(fill + alpha))
    d = ImageDraw.Draw(im)
    for i, c in enumerate((PQ_SHADOW, "#E8E4FF", "#8C84D8", "#2B2766")):
        d.rectangle([i, i, n - 1 - i, n - 1 - i], outline=rgba(c))
    for cx, cy in ((1, 1), (n - 2, 1), (1, n - 2), (n - 2, n - 2)):
        for dx, dy, c in ((0, -1, "g"), (-1, 0, "g"), (1, 0, "O"), (0, 1, "O"), (0, 0, "G")):
            im.putpixel((cx + dx, cy + dy), rgba(PQC[c]))
    return doubled(im)


def pq_plate():
    """A gold name plate, 12 x 10 art pixels doubled (slice 8): dark outline, a highlight row and
    a gold gradient."""
    w, h = 12, 10
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, w - 1, h - 1], fill=rgba(PQ_SHADOW))
    shades = ["#FFF2B0", "#FFE08A", "#FFD45A", "#F2C04A", "#E3AC38", "#D49A2C", "#C8901E", "#A8741A"]
    for y in range(1, h - 1):
        d.line([(1, y), (w - 2, y)], fill=rgba(shades[y - 1]))
    for x, y in ((0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)):
        im.putpixel((x, y), (0, 0, 0, 0))
    return doubled(im)


def pq_dither(top, bottom, w=240):
    """Two art rows between two sky bands: a checkerboard, doubled to 480 x 4."""
    im = Image.new("RGBA", (w, 2), rgba(top))
    for x in range(w):
        im.putpixel((x, 0), rgba(bottom if x % 2 == 0 else top))
        im.putpixel((x, 1), rgba(top if x % 2 == 0 else bottom))
    return doubled(im)


def pq_rand(seed):
    while True:
        seed = (seed * 1103515245 + 12345) & 0x7FFFFFFF
        yield seed


def pq_stars():
    """Stars on a clear 120 x 110 art grid (doubled to 240 x 220): dim dots, bright dots and a few
    four-point twinkles."""
    im = Image.new("RGBA", (120, 110), (0, 0, 0, 0))
    r = pq_rand(4242)
    for _ in range(46):
        x, y, kind = next(r) % 120, next(r) % 110, next(r) % 9
        if kind < 5:
            im.putpixel((x, y), rgba("#6F68B8"))
        elif kind < 8:
            im.putpixel((x, y), rgba("#E8E4FF"))
        elif 1 <= x < 119 and 1 <= y < 109:
            im.putpixel((x, y), rgba("#FFFFFF"))
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                im.putpixel((x + dx, y + dy), rgba("#8C84D8"))
    return doubled(im)


def pq_moon():
    """A 22 x 22 art moon with a shaded edge, craters and a one-pixel glow ring."""
    n = 22
    im = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    c = (n - 1) / 2
    for y in range(n):
        for x in range(n):
            dist = math.hypot(x - c, y - c)
            if dist <= 8.6:
                shade = math.hypot(x - c + 2.5, y - c + 2.5)
                im.putpixel((x, y), rgba("#FFF2C8" if shade < 8.2 else "#E3CF8E"))
            elif dist <= 10.4 and (x + y) % 2 == 0:
                im.putpixel((x, y), rgba("#FFF2C8" + "40"))
    for cx, cy, rr in ((8, 9, 1.6), (13, 13, 1.2), (12, 7, 0.9)):
        for y in range(n):
            for x in range(n):
                if math.hypot(x - cx, y - cy) <= rr:
                    im.putpixel((x, y), rgba("#E3CF8E"))
    return doubled(im)


def pq_mountains():
    """Two ranges on a 240 x 48 art strip (doubled to 480 x 96): a far violet range with snowy
    peaks and a near dark range with a row of pines."""
    w, h = 240, 48
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    far = [16, 10, 18, 6, 14, 20, 9, 15, 4, 12, 19, 8, 16]
    near = [30, 24, 33, 27, 22, 31, 26, 34, 25, 29, 23, 32, 28]

    def ridge(points, x):
        seg = w / (len(points) - 1)
        i = min(int(x / seg), len(points) - 2)
        t = (x - i * seg) / seg
        return points[i] + (points[i + 1] - points[i]) * t

    for x in range(w):
        top = round(ridge(far, x))
        for y in range(top, h):
            colour = "#3A2C78" if y > top + 1 else "#5A4AA0"
            if y < top + 3 and min(far) + 3 > top:
                colour = "#C9C3E6"
            im.putpixel((x, y), rgba(colour))
    for x in range(w):
        top = round(ridge(near, x))
        for y in range(top, h):
            im.putpixel((x, y), rgba("#16123A" if y > top else "#241E52"))
    r = pq_rand(77)
    x = 2
    while x < w - 4:
        base = round(ridge(near, x)) + 1
        tall = 6 + next(r) % 6
        for i in range(tall):
            half = (i + 2) // 3
            for dx in range(-half, half + 1):
                px, py = x + dx, base - tall + i
                if 0 <= px < w and 0 <= py < h:
                    im.putpixel((px, py), rgba("#0D0A24"))
        x += 5 + next(r) % 7
    for y in range(h - 6, h):
        for x in range(w):
            im.putpixel((x, y), rgba("#0A0818"))
    return doubled(im)


PQ_ICONS = {
    "note": ["...wwww", "...w..w", "...w..w", "...w..w", ".www.ww", "wwww.ww", ".ww...."],
    "person": ["..www..", ".wwwww.", ".wwwww.", "..www..", ".......", ".wwwww.", "wwwwwww"],
    "disc": ["..www..", ".wwwww.", "www.www", "ww...ww", "www.www", ".wwwww.", "..www.."],
    "star": ["...w...", "...w...", "wwwwwww", ".wwwww.", "..www..", ".ww.ww.", ".w...w."],
    "chev": ["k..", "wk.", "wwk", "wk.", "k.."],
    "check": ["....wk", "...wk.", "wk.wk.", ".wwk..", "..k..."],
    "heart": [".kk.kk.", "kwwkwwk", "kwwwwwk", ".kwwwk.", "..kwk..", "...k..."],
    "speaker": ["...k", "..kk", "kkwk", "kwwk", "kkwk", "..kk", "...k"],
}


def pq_icon(name):
    """A white pixel icon with a dark outline, tinted where it is drawn."""
    colours = {"k": PQ_SHADOW + "00", "w": "#FFFFFF"}
    return pq_art(PQ_ICONS[name], colours)


def pq_cursor():
    return pq_art(["kk....", "kGk...", "kgGk..", "kggGk.", "kgggok", "kggok.", "kgok..", "kok...", "kk...."])


def pq_focus():
    """The focused row: gold fading to the right with gold edge rows, 40 x 17 art doubled."""
    w, h = 40, 17
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    gold = rgba("#FFD45A")
    for x in range(w):
        a = round(150 * (1 - x / w) ** 1.3) + 20
        for y in range(h):
            edge = y in (0, h - 1)
            alpha = min(255, a + (90 if edge else 0)) if edge else a // 2
            if not edge and (x + y) % 2 and x > w * 0.6:
                continue
            im.putpixel((x, y), (gold[0], gold[1], gold[2], alpha))
    return doubled(im)


def pq_bar(fill):
    """A recessed bar (slice 6) or its gold-to-amber gem fill with a highlight row."""
    w, h = 12, 7
    im = Image.new("RGBA", (w, h), rgba(PQ_SHADOW))
    d = ImageDraw.Draw(im)
    if fill:
        rows = ["#FFF2B0", "#FFD45A", "#FFC23A", "#F2A72C", "#D4861E"]
        for y, c in enumerate(rows, start=1):
            d.line([(1, y), (w - 2, y)], fill=rgba(c))
    else:
        d.rectangle([1, 1, w - 2, h - 2], fill=rgba("#141133"))
        d.line([(1, h - 2), (w - 2, h - 2)], fill=rgba("#2B2766"))
    for x, y in ((0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)):
        im.putpixel((x, y), (0, 0, 0, 0))
    return doubled(im)


def pq_battery():
    return pq_art(["kkkkkkkkkkkk..", "kssssssssssk..", "ks........skk.", "ks........sksk",
                   "ks........skk.", "kssssssssssk..", "kkkkkkkkkkkk.."])


def TS(x, y, w, h, text, font, color="text", align="left", shadow=PQ_SHADOW, off=2, **kw):
    """Text with a hard drop shadow `off` pixels down and right."""
    return [T(x + off, y + off, w, h, text, font, shadow, align, **kw), T(x, y, w, h, text, font, color, align, **kw)]


def pq_backdrop():
    out = []
    for (y0, c), (y1, _) in zip(PQ_SKY, PQ_SKY[1:] + [(360, "")]):
        out.append(R(0, y0, 480, y1 - y0, c))
    for i in range(1, len(PQ_SKY)):
        out.append(I(0, PQ_SKY[i][0] - 2, 480, 4, f"dither{i}"))
    out += [I(0, 40, 240, 220, "stars"), I(240, 48, 240, 220, "stars"),
            I(352, 58, 44, 44, "moon"), I(0, 264, 480, 96, "mountains")]
    return out


def pq_window_at(x, y, w, h, image="window"):
    return [R(x + 4, y + 4, w, h, PQ_SHADOW + "B0"), I(x, y, w, h, image, slice=[12, 12, 12, 12]),
            {"type": "gradient", "x": x + 8, "y": y + 8, "w": w - 16, "h": min(40, h - 16),
             "top": "#FFFFFF14", "bottom": "#FFFFFF00"}]


def pq_plate_at(x, y, w, text, font="plate", h=24):
    return [I(x, y, w, h, "plate", slice=[8, 8, 8, 8]),
            T(x + 10, y, w - 20, h, text, font, "plate_text", "center")]


def pq_row(w, focused, h=34):
    """One list row: shadowed label, detail, pixel marks; focused rows get the gold bar and cursor."""
    out = []
    if focused:
        out += [I(4, 0, w - 8, h, "focus", slice=[6, 4, 6, 4]),
                I(8, (h - 18) // 2, 12, 18, "cursor", **{"if": "!row_art & !numbered"})]
    fg = "accent" if focused else "text"
    a = h - 8
    out.append({"type": "group", "if": "row_art", "elements": [
        R(5, 3, a + 2, a + 2, PQ_SHADOW, **{"if": "!numbered"}),
        {"type": "art", "x": 6, "y": 4, "size": a, "source": "row"},
        when("!has_detail", T(a + 16, 0, w - a - 56, h, "{label}", "menu", fg)),
        when("has_detail", T(a + 16, 1, w - a - 56, 18, "{label}", "title2", fg)),
        when("has_detail", T(a + 16, 17, w - a - 56, 16, "{detail}", "small", "muted")),
    ]})
    plain = []
    # The detail column fits the row: full-width lists keep 170 px for it, narrower ones less,
    # Home's menu 56 px (Y2Reborn #196: a fixed 170 left the label 18 px, drawn as "...").
    dw = 170 if w >= 400 else 96 if w >= 320 else 56
    for cond, lw in (("has_detail", w - 60 - dw), ("!has_detail", w - 70)):
        plain.append(when(f"{cond} & !disabled", T(28, 0, lw, h, "{label}", "menu", fg)))
        plain.append(when(f"{cond} & disabled", T(28, 0, lw, h, "{label}", "menu", "dim")))
    plain = [e for c in plain for e in ([dict(c, x=c["x"] + 2, y=2, color=PQ_SHADOW)] if c["color"] != "dim" else []) + [c]]
    plain += [
        T(w - 44 - dw, 0, dw, h, "{detail}", "body", "muted", "right"),
        T(w - 134, 0, 90, h, "ON", "small", "success", "right", **{"if": "toggle & on & !has_detail"}),
        T(w - 134, 0, 90, h, "OFF", "small", "dim", "right", **{"if": "toggle & !on & !has_detail"}),
    ]
    out.append({"type": "group", "if": "!row_art", "elements": plain})
    out += [
        I(w - 32, (h - 10) // 2, 12, 10, "i_check", tint="accent", **{"if": "checked"}),
        I(w - 26, (h - 10) // 2, 6, 10, "i_chev", tint="accent" if focused else "dim", **{"if": "chevron & !checked"}),
        I(w - 30, (h - 14) // 2, 8, 14, "i_speaker", tint="accent", **{"if": "current"}),
    ]
    return out


def pq_list_screen(st, x=12, y=46, w=456, h=304):
    rows = (h - 20) // st.row_h
    status_rows = (h - 20 - 36) // st.row_h
    lst = lambda r, cond: {"type": "list", "x": x + 8, "y": y + 10, "w": w - 16, "rows": r, "row_height": st.row_h,
                           "row": [P("row440")], "focused": [P("row440_focused")], "if": cond,
                           "scrollbar": {"x": w - 24, "w": 4, "track": "#2B2766", "thumb": "accent"}}
    return [P("backdrop"), *pq_window_at(x, y, w, h), P("titlebar"), P("title"),
            lst(rows, "!has_status & !empty"), lst(status_rows, "has_status & !empty"),
            R(x + 12, y + h - 44, w - 24, 2, "#8C84D8", **{"if": "has_status"}),
            T(x + 16, y + h - 40, w - 32, 34, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"}),
            *TS(x + 20, 120, w - 40, 32, "{empty_title}", "big", "text", "center", **{"if": "empty"}),
            T(x + 30, 160, w - 60, 60, "{empty_body}", "body", "muted", "center", lines=3, line_height=20, **{"if": "empty"}),
            *[dict(e, **{"if": "empty & has_action"}) for e in pq_plate_at(150, 250, 180, "{empty_action}", h=30)]]


def pq_page_screen(st):
    x, y, w, h = 12, 46, 456, 304
    def rows_from(top):
        return max(1, (y + h - 10 - top) // st.row_h)
    lst = lambda top, cond: {"type": "list", "x": x + 8, "y": top, "w": w - 16, "rows": rows_from(top),
                             "row_height": st.row_h, "row": [P("row440")], "focused": [P("row440_focused")], "if": cond}
    return [P("backdrop"), *pq_window_at(x, y, w, h), P("titlebar"), P("title"),
            *TS(x + 18, y + 12, w - 36, 28, "{page_title}", "big"),
            T(x + 18, y + 44, w - 36, 0, "{page_body}", "body", "muted", lines=3, line_height=19, **{"if": "has_body"}),
            {"type": "list", "x": x + 18, "y": y + 104, "w": w - 36, "rows": 4, "row_height": 24, "source": "facts",
             "row": [R(0, 0, w - 36, 2, "#2B2766", **{"if": "!first"}),
                     T(0, 0, 180, 24, "{label}", "small", "muted"),
                     T(180, 0, w - 216, 24, "{detail}", "small", "text", "right")]},
            lst(y + 206, "has_facts"), lst(y + 106, "!has_facts & has_body"), lst(y + 48, "!has_facts & !has_body"),
            R(x + 12, y + h - 44, w - 24, 2, "#8C84D8", **{"if": "has_status"}),
            T(x + 16, y + h - 40, w - 32, 34, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"})]


def pixel_quest():
    s = Skin("pixel-quest", "Pixel Quest",
             "A pixel-art adventure at dusk: bevelled windows with gold gems, name plates and a gem cursor.")
    s.palette = {"bg": "#0B0A1A", "text": "#FFFFFF", "muted": "#C9C3E6", "dim": "#9089B8", "accent": "#FFD45A",
                 "glass": "#FFFFFF", "scrim": "#05040F", "sheet": "#15133A", "track": "#2A2758",
                 "danger": "#FF6E8A", "success": "#6EE7A0", "warning": "#FFD45A"}
    s.colors = {"bar_text": "#FFFFFF", "panel": "#15133A", "accent_text": PQ_INK, "ink": PQ_SHADOW,
                "plate_text": PQ_INK}
    s.fonts = {"menu": ("PixelifySans-Medium", 19, None), "title2": ("PixelifySans-SemiBold", 16, None),
               "plate": ("PixelifySans-SemiBold", 15, None), "big": ("PixelifySans-Bold", 22, None),
               "body": ("PixelifySans-Regular", 16, None), "small": ("PixelifySans-Medium", 13, None),
               "clock": ("PixelifySans-Bold", 34, "ascii")}
    s.images = {
        "window": pq_window(), "window_solid": pq_window(alpha="FF"), "plate": pq_plate(),
        "stars": pq_stars(), "moon": pq_moon(), "mountains": pq_mountains(),
        "cursor": pq_cursor(), "focus": pq_focus(), "track": pq_bar(False), "fill": pq_bar(True),
        "battery": pq_battery(),
        "battery_fill": vgrad(4, 10, [(0, "#FFF2B0"), (1, "#FFC23A")]),
        "battery_low": vgrad(4, 10, [(0, "#FF9AAA"), (1, "#D7264B")]),
        **{f"i_{k}": pq_icon(k) for k in ("note", "person", "disc", "star", "chev", "check", "heart", "speaker")},
    }
    for i in range(1, len(PQ_SKY)):
        s.images[f"dither{i}"] = pq_dither(PQ_SKY[i - 1][1], PQ_SKY[i][1])
    s.images["prompt"] = sheet_frames([pq_art(["wwwww", ".www.", "..w..", "....."], {"w": "#FFD45A"}),
                                       pq_art([".....", "wwwww", ".www.", "..w.."], {"w": "#FFD45A"})])
    pixel_icons(s)
    st = Style(row_h=34, top=46)
    bar = lambda x, y, w, h, value: {"type": "bar", "x": x, "y": y, "w": w, "h": h, "value": value,
                                     "track_image": "track", "fill_image": "fill", "slice": [6, 6, 6, 6]}
    s.parts["backdrop"] = pq_backdrop()
    s.parts["titlebar"] = [
        {"type": "gradient", "x": 0, "y": 0, "w": 480, "h": 36, "top": "#221E58", "bottom": "#0E0C26"},
        R(0, 36, 480, 2, "#8C84D8"), R(0, 38, 480, 2, PQ_SHADOW),
        *TS(12, 0, 84, 36, "{clock}", "title2", "text", **{"if": "has_clock"}),
        *battery_part(442, 11),
    ]
    s.parts["title"] = pq_plate_at(140, 6, 200, "{screen}")
    s.parts["title"][1]["case"] = "upper"
    for w in (440, 340):
        s.parts[f"row{w}"] = pq_row(w, False)
        s.parts[f"row{w}_focused"] = pq_row(w, True)
    s.parts["row248"] = pq_row(248, False)
    s.parts["row248_focused"] = pq_row(248, True)
    icon = lambda x, y, name, tint="muted": I(x, y, 14, 14, f"i_{name}", tint=tint)
    np = [P("backdrop"), P("titlebar"), *pq_plate_at(140, 6, 200, "NOW PLAYING"),
          *pq_window_at(12, 48, 184, 184),
          R(23, 59, 162, 162, PQ_SHADOW),
          {"type": "art", "x": 24, "y": 60, "size": 160},
          I(83, 113, 28, 28, "i_note", tint="dim", **{"if": "!has_art"}),
          *pq_window_at(206, 48, 262, 184),
          *[dict(e, **{"if": "!live"}) for e in pq_plate_at(218, 38, 150, "TRACK {queue_index}/{queue_length}", h=22)],
          *[dict(e, **{"if": "live"}) for e in pq_plate_at(218, 38, 150, "ON AIR", h=22)],
          *TS(222, 66, 232, 52, "{title}", "big", lines=2, line_height=25),
          icon(222, 126, "person"), T(244, 122, 210, 22, "{artist}", "body", "muted"),
          icon(222, 150, "disc", "dim"), T(244, 146, 210, 22, "{album}", "body", "dim"),
          icon(222, 174, "star", "accent"), T(244, 170, 186, 22, "{quality}", "small", "accent"),
          I(434, 174, 14, 12, "i_heart", tint="danger", **{"if": "favorite"}),
          {"type": "icon", "if": "shuffle", "x": 222, "y": 202, "size": 16, "icon": "shuffle", "color": "muted"},
          {"type": "icon", "if": "repeat", "x": 244, "y": 202, "size": 16, "icon": "repeat_mode", "color": "muted"},
          T(270, 200, 186, 20, "{station}", "small", "dim", "right", **{"if": "live"}),
          *pq_window_at(12, 246, 456, 104),
          *pq_plate_at(24, 236, 172, "{artist}", h=22),
          I(26, 268, 14, 14, "i_note", tint="accent"),
          *TS(46, 264, 404, 24, "{title}", "body", **{"if": "playing"}),
          *TS(46, 264, 404, 24, "Paused · press Play to continue", "body", "muted", **{"if": "paused"}),
          *TS(46, 264, 404, 24, "Choose a song from the menu", "body", "muted", **{"if": "!has_track"}),
          T(28, 292, 50, 18, "TIME", "small", "accent"),
          bar(76, 293, 278, 14, "progress"),
          T(360, 290, 94, 20, "{elapsed}/{duration}", "small", "text", "right"),
          T(28, 318, 404, 22, "{output}", "small", "muted"),
          # A small gold prompt triangle: the dialogue goes on. It bobs (Y2Reborn #141).
          I(444, 332, 10, 8, "prompt", frames=2, fps=3, **{"if": "playing"})]
    home = [P("backdrop"), *pq_window_at(12, 48, 264, 302),
            {"type": "list", "x": 20, "y": 58, "w": 248, "rows": 8, "row_height": 34,
             "row": [P("row248")], "focused": [P("row248_focused")]},
            *pq_window_at(286, 48, 182, 190),
            R(321, 61, 114, 114, PQ_SHADOW, **{"if": "has_art"}),
            {"type": "art", "if": "has_art", "x": 322, "y": 62, "size": 112},
            I(363, 104, 28, 28, "i_note", tint="dim", **{"if": "!has_art"}),
            *TS(296, 184, 162, 20, "{title}", "small", "text", "center", **{"if": "has_track"}),
            T(296, 206, 162, 20, "{artist}", "small", "muted", "center", **{"if": "has_track"}),
            T(296, 194, 162, 20, "NO SONG YET", "small", "dim", "center", **{"if": "!has_track"}),
            *pq_window_at(286, 248, 182, 102),
            *TS(296, 258, 162, 40, "{clock}", "clock", "accent", "center", **{"if": "has_clock"}),
            T(296, 300, 162, 18, "{date}", "small", "muted", "center", **{"if": "has_clock"}),
            bar(304, 326, 108, 12, "battery"), T(414, 322, 46, 20, "{battery}%", "small", "text", "right"),
            P("titlebar"), *pq_plate_at(140, 6, 200, "PIXEL QUEST")]
    s.screens["now_playing"] = np
    s.screens["home"] = home
    s.screens["list"] = pq_list_screen(st)
    s.screens["page"] = pq_page_screen(st)
    s.screens["sheet"] = [R(0, 0, 480, 360, "#05040FB8"), *pq_window_at(60, 44, 360, 272, "window_solid"),
                          *pq_plate_at(120, 34, 240, "{sheet_title}", h=26),
                          T(80, 66, 320, 40, "{sheet_body}", "body", "muted", "center", lines=2, line_height=19),
                          {"type": "list", "x": 70, "y": 110, "w": 340, "rows": 5, "row_height": 34, "source": "sheet",
                           "row": [P("row340")], "focused": [P("row340_focused")]}]
    s.screens["dialog"] = [dict(e) for e in s.screens["sheet"]]
    s.screens["dialog"][4:6] = [I(120, 34, 240, 26, "plate", slice=[8, 8, 8, 8], **{"if": "!danger"}),
                                I(120, 34, 240, 26, "plate", slice=[8, 8, 8, 8], tint="danger", **{"if": "danger"}),
                                T(130, 34, 220, 26, "{sheet_title}", "plate", "plate_text", "center")]
    s.screens["toast"] = [*pq_window_at(60, 282, 360, 64, "window_solid"),
                          T(76, 288, 328, 52, "{message}", "title2", "text", "center", lines=2, line_height=20, **{"if": "!error"}),
                          T(76, 288, 328, 52, "{message}", "title2", "danger", "center", lines=2, line_height=20, **{"if": "error"})]
    s.screens["volume"] = [*pq_window_at(40, 286, 400, 58, "window_solid"),
                           I(58, 306, 8, 14, "i_speaker", tint="accent"),
                           T(74, 286, 70, 58, "VOLUME", "small", "accent"),
                           bar(146, 307, 236, 16, "volume"),
                           T(384, 286, 40, 58, "{volume}", "small", "text", "right")]
    s.screens["keyboard"] = [{"type": "native", "part": "screen", "recolor": False}, P("titlebar"),
                             *pq_plate_at(140, 6, 200, "{sheet_title}")]
    prune(s)
    return s


# ------------------------------------------------------------------ Gilded Grove
# A premium storybook fantasy adventure: a painted forest glade (vignette, light shafts,
# fireflies) behind gold-framed panels with metallic gradients, corner flourishes and emerald
# gems; a laurel crest in the title bar, a glowing medallion around the cover, an emerald meter
# with a gloss and Noto Serif Display headings. Drawn here; no game's symbols.

GOLD, GOLD_LIGHT, GOLD_DARK, PARCHMENT, FOREST = "#E3B54A", "#FFE9A8", "#7A5A1C", "#F4E9C8", "#0E1F1A"
EMERALD, EMERALD_LIGHT = "#1F9E6A", "#7CF0B8"


def ss(w, h, k=4):
    """A supersampled canvas: draw at k x and `down` it for smooth edges."""
    return Image.new("RGBA", (w * k, h * k), (0, 0, 0, 0)), k


def down(im, w, h):
    return im.resize((w, h), Image.Resampling.LANCZOS)


def gg_glade():
    """240 x 180 (shown stretched): a radial glade, soft light shafts from the upper left and a
    dark canopy in the top corners."""
    w, h = 240, 180
    im = Image.new("RGBA", (w, h))
    px = im.load()
    centre, edge = rgba("#1E4636"), rgba("#040C09")
    for y in range(h):
        for x in range(w):
            d = min(1.0, math.hypot((x - w * 0.5) / (w * 0.66), (y - h * 0.46) / (h * 0.72)))
            c = mix(centre, edge, d ** 1.45)
            # Light shafts: bands along a diagonal, brighter near the top.
            u = (x * 0.8 + y * 0.6)
            shaft = max(0.0, math.sin(u / 9.0) ** 8) * max(0.0, 1 - y / h) * 0.22
            c = mix(c, rgba("#F6E7B0"), shaft)
            corner = max(0.0, 1 - math.hypot(x / (w * 0.35), y / (h * 0.42))) + \
                max(0.0, 1 - math.hypot((w - x) / (w * 0.32), y / (h * 0.40)))
            c = mix(c, rgba("#020604"), min(0.75, corner * 0.9))
            px[x, y] = c
    return im


def gg_mote(size=24):
    return glow(size, "#FFE9A8", 1.2)


def gg_frame(fill="#0A1813", alpha="E8"):
    """A 64 x 64 ornate panel for nine-slicing (slice 22): a bronze outer line, a metallic gold
    band, a thin inner gold line, curled corner flourishes with an emerald gem, dark glass."""
    n, k = 64, 4
    big = Image.new("RGBA", (n * k, n * k), (0, 0, 0, 0))
    d = ImageDraw.Draw(big)
    S = lambda v: round(v * k)
    d.rounded_rectangle([S(3), S(3), S(n - 3), S(n - 3)], S(3), fill=rgba(fill + alpha))
    # Metallic band: light at the top, dark at the bottom.
    band = vgrad(n * k, n * k, [(0, GOLD_LIGHT), (0.45, GOLD), (1, GOLD_DARK)])
    mask = Image.new("L", (n * k, n * k), 0)
    md = ImageDraw.Draw(mask)
    md.rounded_rectangle([S(2), S(2), S(n - 2), S(n - 2)], S(4), outline=255, width=S(3))
    big.paste(band, (0, 0), mask)
    d.rounded_rectangle([S(1), S(1), S(n - 1), S(n - 1)], S(5), outline=rgba("#3A2A0C"), width=S(1))
    d.rounded_rectangle([S(7), S(7), S(n - 7), S(n - 7)], S(2), outline=rgba(GOLD + "C0"), width=S(0.8))
    for cx, cy, sx, sy in ((10, 10, 1, 1), (n - 10, 10, -1, 1), (10, n - 10, 1, -1), (n - 10, n - 10, -1, -1)):
        # A stem along each edge ending in a leaf.
        for along in ("x", "y"):
            if along == "x":
                d.line([(S(cx), S(cy)), (S(cx + sx * 10), S(cy))], fill=rgba(GOLD), width=S(0.8))
                lx, ly = cx + sx * 12, cy
                leaf = [(lx - sx * 3, ly), (lx, ly - 1.6), (lx + sx * 3, ly), (lx, ly + 1.6)]
            else:
                d.line([(S(cx), S(cy)), (S(cx), S(cy + sy * 10))], fill=rgba(GOLD), width=S(0.8))
                lx, ly = cx, cy + sy * 12
                leaf = [(lx, ly - sy * 3), (lx - 1.6, ly), (lx, ly + sy * 3), (lx + 1.6, ly)]
            d.polygon([(S(x), S(y)) for x, y in leaf], fill=rgba(GOLD_LIGHT))
        d.ellipse([S(cx - 3.2), S(cy - 3.2), S(cx + 3.2), S(cy + 3.2)], fill=rgba("#3A2A0C"))
        d.ellipse([S(cx - 2.6), S(cy - 2.6), S(cx + 2.6), S(cy + 2.6)], fill=rgba(EMERALD))
        d.ellipse([S(cx - 1.6), S(cy - 2.0), S(cx + 0.2), S(cy - 0.4)], fill=rgba(EMERALD_LIGHT))
    return down(big, n, n)


def gg_banner():
    """The focused row: a warm glow fading to both ends, gold edge rules, 48 x 28 (slice 12)."""
    w, h = 96, 28
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    px = im.load()
    g, l = rgba(GOLD), rgba(GOLD_LIGHT)
    for x in range(w):
        fade = min(1.0, min(x, w - 1 - x) / 14)
        for y in range(h):
            core = 1 - abs(y - h / 2) / (h / 2)
            a = round((40 + 50 * core) * fade)
            c = g
            if y in (1, h - 2):
                a, c = round(230 * fade), l if y == 1 else g
            px[x, y] = (c[0], c[1], c[2], a)
    return im


def gg_rule(w=440, crest=True):
    """A gold rule fading to both ends with a laurel crest and a four-point star in the middle."""
    h = 22
    big, k = ss(w, h)
    d = ImageDraw.Draw(big)
    g = rgba(GOLD)
    for x in range(w * k):
        t = abs(x / (w * k) - 0.5) * 2
        a = round(255 * max(0.0, 1 - t) ** 0.6)
        for y in range(round(10.4 * k), round(11.6 * k)):
            big.putpixel((x, y), (g[0], g[1], g[2], a))
    if crest:
        m = w * k // 2
        S = lambda v: round(v * k)
        d.rectangle([m - S(40), S(6), m + S(40), S(16)], fill=(0, 0, 0, 0))
        for side in (-1, 1):
            for i in range(5):
                cx = m + side * S(10 + i * 6)
                cy = S(11 - (i * 0.6))
                d.ellipse([cx - S(3.2), cy - S(1.6), cx + S(3.2), cy + S(1.6)], fill=rgba(GOLD))
            d.line([(m + side * S(8), S(12)), (m + side * S(38), S(9))], fill=rgba(GOLD_DARK), width=S(1))
        star = [(0, -9), (2, -2), (9, 0), (2, 2), (0, 9), (-2, 2), (-9, 0), (-2, -2)]
        d.polygon([(m + S(x), S(11) + S(y)) for x, y in star], fill=rgba(GOLD_LIGHT))
        d.ellipse([m - S(2), S(9), m + S(2), S(13)], fill=rgba(EMERALD))
    return down(big, w, h)


def gg_flourish(w=200):
    """A small divider: thin rule with a gem in a lozenge."""
    h = 14
    big, k = ss(w, h)
    d = ImageDraw.Draw(big)
    S = lambda v: round(v * k)
    g = rgba(GOLD)
    for x in range(w * k):
        t = abs(x / (w * k) - 0.5) * 2
        a = round(220 * max(0.0, 1 - t) ** 0.8)
        for y in range(S(6.6), S(7.4)):
            big.putpixel((x, y), (g[0], g[1], g[2], a))
    m = w * k // 2
    d.polygon([(m, S(1)), (m + S(7), S(7)), (m, S(13)), (m - S(7), S(7))], fill=rgba(GOLD))
    d.polygon([(m, S(3.4)), (m + S(3.6), S(7)), (m, S(10.6)), (m - S(3.6), S(7))], fill=rgba(EMERALD))
    return down(big, w, h)


def gg_medallion():
    """A 48 x 48 frame for the cover (slice 16): a double gold ring with gems at the corners and a
    clear middle."""
    n = 48
    big, k = ss(n, n)
    d = ImageDraw.Draw(big)
    S = lambda v: round(v * k)
    band = vgrad(n * k, n * k, [(0, GOLD_LIGHT), (0.5, GOLD), (1, GOLD_DARK)])
    mask = Image.new("L", (n * k, n * k), 0)
    ImageDraw.Draw(mask).rounded_rectangle([S(1), S(1), S(n - 1), S(n - 1)], S(7), outline=255, width=S(4))
    big.paste(band, (0, 0), mask)
    d.rounded_rectangle([S(0.5), S(0.5), S(n - 0.5), S(n - 0.5)], S(8), outline=rgba("#3A2A0C"), width=S(1))
    d.rounded_rectangle([S(5), S(5), S(n - 5), S(n - 5)], S(4), outline=rgba("#3A2A0C"), width=S(1))
    for cx, cy in ((6, 6), (n - 6, 6), (6, n - 6), (n - 6, n - 6)):
        d.polygon([(S(cx), S(cy - 4)), (S(cx + 4), S(cy)), (S(cx), S(cy + 4)), (S(cx - 4), S(cy))], fill=rgba(GOLD_LIGHT))
        d.polygon([(S(cx), S(cy - 2.4)), (S(cx + 2.4), S(cy)), (S(cx), S(cy + 2.4)), (S(cx - 2.4), S(cy))], fill=rgba(EMERALD))
    return down(big, n, n)


def gg_meter(fill):
    """The meter (slice 10 x 7): a recessed tube with a gold rim, or its emerald liquid with a gloss."""
    w, h = 28, 16
    big, k = ss(w, h)
    d = ImageDraw.Draw(big)
    S = lambda v: round(v * k)
    if fill:
        liquid = vgrad(w * k, h * k, [(0, EMERALD_LIGHT), (0.45, "#2FC27F"), (1, "#0C5C3A")])
        mask = Image.new("L", (w * k, h * k), 0)
        ImageDraw.Draw(mask).rounded_rectangle([S(2), S(2.5), S(w - 2), S(h - 2.5)], S(5), fill=255)
        big.paste(liquid, (0, 0), mask)
        d.rounded_rectangle([S(5), S(4), S(w - 5), S(6.4)], S(1.2), fill=(255, 255, 255, 120))
    else:
        d.rounded_rectangle([S(0.5), S(1), S(w - 0.5), S(h - 1)], S(7), fill=rgba("#3A2A0C"))
        band = vgrad(w * k, h * k, [(0, GOLD_LIGHT), (0.5, GOLD), (1, GOLD_DARK)])
        mask = Image.new("L", (w * k, h * k), 0)
        ImageDraw.Draw(mask).rounded_rectangle([S(1), S(1.5), S(w - 1), S(h - 1.5)], S(6.5), outline=255, width=S(1.2))
        big.paste(band, (0, 0), mask)
        d.rounded_rectangle([S(2.2), S(2.7), S(w - 2.2), S(h - 2.7)], S(5), fill=rgba("#061410"))
    return down(big, w, h)


def gg_gem():
    n = 16
    big, k = ss(n, n)
    d = ImageDraw.Draw(big)
    S = lambda v: round(v * k)
    d.polygon([(S(8), S(0.5)), (S(15.5), S(8)), (S(8), S(15.5)), (S(0.5), S(8))], fill=rgba(GOLD))
    d.polygon([(S(8), S(3)), (S(13), S(8)), (S(8), S(13)), (S(3), S(8))], fill=rgba(EMERALD))
    d.polygon([(S(8), S(3)), (S(10.5), S(5.5)), (S(8), S(8)), (S(5.5), S(5.5))], fill=rgba(EMERALD_LIGHT))
    return down(big, n, n)


def GS(x, y, w, h, text, font, color="text", align="left", **kw):
    return TS(x, y, w, h, text, font, color, align, shadow="#020604C0", off=1, **kw)


def gg_panel_at(x, y, w, h, image="frame"):
    return [I(x - 4, y + 2, w + 8, h + 6, "shadow", slice=[20, 20, 20, 20]),
            I(x, y, w, h, image, slice=[22, 22, 22, 22])]


def gg_row(w, focused, h=36):
    out = []
    if focused:
        out += [I(2, 1, w - 4, h - 2, "banner", slice=[16, 6, 16, 6]),
                I(8, (h - 12) // 2, 12, 12, "gem", **{"if": "!row_art & !numbered"})]
    fg = "focus" if focused else "text"
    a = h - 8
    out.append({"type": "group", "if": "row_art", "elements": [
        R(5, 3, a + 2, a + 2, GOLD_DARK, radius=3, **{"if": "!numbered"}),
        {"type": "art", "x": 6, "y": 4, "size": a, "radius": 3, "source": "row"},
        when("!has_detail", T(a + 16, 0, w - a - 56, h, "{label}", "menu", fg)),
        when("has_detail", T(a + 16, -1, w - a - 56, 20, "{label}", "row_title", fg)),
        when("has_detail", T(a + 16, 19, w - a - 56, 15, "{detail}", "small", "muted")),
    ]})
    plain = []
    # The detail column fits the row: full-width lists keep 170 px for it, narrower ones less,
    # Home's menu 56 px (Y2Reborn #196: a fixed 170 left the label 18 px, drawn as "...").
    dw = 170 if w >= 400 else 96 if w >= 320 else 56
    for cond, lw in (("has_detail", w - 60 - dw), ("!has_detail", w - 70)):
        plain += GS(26, 0, lw, h, "{label}", "menu", fg, **{"if": f"{cond} & !disabled"})
        plain.append(T(26, 0, lw, h, "{label}", "menu", "dim", **{"if": f"{cond} & disabled"}))
    plain += [
        T(w - 44 - dw, 0, dw, h, "{detail}", "detail", "gold" if focused else "muted", "right"),
        T(w - 134, 0, 90, h, "On", "detail", "gold", "right", **{"if": "toggle & on & !has_detail"}),
        T(w - 134, 0, 90, h, "Off", "detail", "dim", "right", **{"if": "toggle & !on & !has_detail"}),
    ]
    out.append({"type": "group", "if": "!row_art", "elements": plain})
    out += [
        {"type": "icon", "if": "checked", "x": w - 32, "y": (h - 18) // 2, "size": 18, "icon": "check", "color": "gold"},
        {"type": "icon", "if": "chevron & !checked", "x": w - 26, "y": (h - 12) // 2, "size": 12, "icon": "chevron", "color": "gold" if focused else "dim"},
        {"type": "icon", "if": "current", "x": w - 30, "y": (h - 16) // 2, "size": 16, "icon": "speaker", "color": "gold"},
    ]
    return out


def gg_backdrop():
    motes = [(52, 92, 18, "B0"), (120, 300, 12, "90"), (210, 70, 10, "A0"), (300, 250, 16, "80"),
             (410, 110, 20, "B0"), (440, 290, 12, "70"), (30, 230, 10, "80"), (350, 190, 8, "A0"),
             (170, 200, 8, "60"), (260, 330, 10, "70")]
    return [I(0, 0, 480, 360, "glade")] + [I(x, y, size, size, "mote", tint=f"#FFFFFF{alpha}")
                                             for x, y, size, alpha in motes]


def gg_list_screen(st, x=12, y=48, w=456, h=302):
    rows = (h - 24) // st.row_h
    status_rows = (h - 24 - 36) // st.row_h
    lst = lambda r, cond: {"type": "list", "x": x + 10, "y": y + 12, "w": w - 20, "rows": r, "row_height": st.row_h,
                           "row": [P("row436")], "focused": [P("row436_focused")], "if": cond,
                           "scrollbar": {"x": w - 30, "w": 3, "track": "#1E3A2E", "thumb": "gold"}}
    return [P("backdrop"), *gg_panel_at(x, y, w, h), P("titlebar"), P("title"),
            lst(rows, "!has_status & !empty"), lst(status_rows, "has_status & !empty"),
            I(x + 40, y + h - 46, w - 80, 14, "flourish", **{"if": "has_status"}),
            T(x + 20, y + h - 34, w - 40, 30, "{status}", "small", "muted", "center", lines=2, line_height=15, **{"if": "has_status"}),
            *GS(x + 20, 118, w - 40, 34, "{empty_title}", "big", "text", "center", **{"if": "empty"}),
            I(140, 156, 200, 14, "flourish", **{"if": "empty"}),
            T(x + 30, 176, w - 60, 60, "{empty_body}", "body", "muted", "center", lines=3, line_height=20, **{"if": "empty"}),
            I(150, 250, 180, 34, "banner", slice=[16, 6, 16, 6], **{"if": "empty & has_action"}),
            T(150, 250, 180, 34, "{empty_action}", "title2", "focus", "center", **{"if": "empty & has_action"})]


def gg_page_screen(st):
    x, y, w, h = 12, 48, 456, 302
    def rows_from(top):
        return max(1, (y + h - 12 - top) // st.row_h)
    lst = lambda top, cond: {"type": "list", "x": x + 10, "y": top, "w": w - 20, "rows": rows_from(top),
                             "row_height": st.row_h, "row": [P("row436")], "focused": [P("row436_focused")], "if": cond}
    return [P("backdrop"), *gg_panel_at(x, y, w, h), P("titlebar"), P("title"),
            *GS(x + 24, y + 16, w - 48, 30, "{page_title}", "big"),
            I(x + 24, y + 46, 200, 14, "flourish"),
            T(x + 24, y + 62, w - 48, 0, "{page_body}", "body", "muted", lines=3, line_height=19, **{"if": "has_body"}),
            {"type": "list", "x": x + 24, "y": y + 118, "w": w - 48, "rows": 4, "row_height": 24, "source": "facts",
             "row": [R(0, 0, w - 48, 1, "#E3B54A40", **{"if": "!first"}),
                     T(0, 0, 180, 24, "{label}", "small", "muted"),
                     T(180, 0, w - 228, 24, "{detail}", "small", "text", "right")]},
            lst(y + 218, "has_facts"), lst(y + 120, "!has_facts & has_body"), lst(y + 64, "!has_facts & !has_body"),
            I(x + 40, y + h - 46, w - 80, 14, "flourish", **{"if": "has_status"}),
            T(x + 20, y + h - 34, w - 40, 30, "{status}", "small", "muted", "center", lines=2, line_height=15, **{"if": "has_status"})]


def gilded_grove():
    s = Skin("gilded-grove", "Gilded Grove",
             "A storybook forest: gold-framed panels with emerald gems, a glowing medallion and serif type.")
    s.palette = {"bg": FOREST, "text": PARCHMENT, "muted": "#D6C9A0", "dim": "#A89A74", "accent": GOLD,
                 "glass": PARCHMENT, "scrim": "#000000", "sheet": "#0A1813", "track": "#23382F",
                 "danger": "#FF8A78", "success": "#7CF0B8", "warning": "#F2C14E"}
    s.colors = {"bar_text": PARCHMENT, "panel": "#0A1813", "accent_text": "#1A1206", "ink": "#06110D",
                "gold": GOLD, "golddark": GOLD_DARK, "focus": "#FFF6DA"}
    s.fonts = {"menu": ("NotoSerifDisplay-Regular", 19, None), "title2": ("NotoSerifDisplay-Medium", 17, None),
               "row_title": ("NotoSerifDisplay-Medium", 15, None), "big": ("NotoSerifDisplay-Medium", 24, None),
               "detail": ("NotoSerif-Regular", 15, None), "body": ("NotoSerif-Regular", 14, None),
               "small": ("NotoSerif-Regular", 13, None), "clock": ("NotoSerifDisplay-Medium", 34, "ascii")}
    shadow = Image.new("RGBA", (48, 48), (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle([6, 6, 41, 41], 8, fill=(0, 0, 0, 150))
    shadow = shadow.filter(ImageFilter.GaussianBlur(5))
    s.images = {
        "glade": gg_glade(), "mote": gg_mote(), "frame": gg_frame(), "frame_solid": gg_frame(alpha="FF"),
        "shadow": shadow, "banner": gg_banner(), "rule": gg_rule(440), "flourish": gg_flourish(200), "flourish_small": gg_flourish(100),
        "medallion": gg_medallion(), "glow": glow(64, GOLD, 0.9), "gem": gg_gem(),
        "track": gg_meter(False), "fill": gg_meter(True),
        "battery": battery_pictures(GOLD),
        "battery_fill": vgrad(4, 10, [(0, PARCHMENT), (1, "#CDBF95")]),
        "battery_low": vgrad(4, 10, [(0, "#FF9A8A"), (1, "#C8382A")]),
    }
    st = Style(row_h=36, top=48)
    meter = lambda x, y, w, h, value: {"type": "bar", "x": x, "y": y, "w": w, "h": h, "value": value,
                                       "track_image": "track", "fill_image": "fill", "slice": [10, 7, 10, 7]}
    s.parts["backdrop"] = gg_backdrop()
    s.parts["titlebar"] = [
        {"type": "gradient", "x": 0, "y": 0, "w": 480, "h": 38, "top": "#0F241CF0", "bottom": "#050E0BF0"},
        I(20, 30, 440, 22, "rule"),
        *GS(14, 0, 84, 34, "{clock}", "row_title", "gold", **{"if": "has_clock"}),
        *battery_part(442, 10),
    ]
    s.parts["title"] = GS(130, 0, 220, 32, "{screen}", "row_title", "text", "center", case="upper", tracking=3)
    for w in (436, 340):
        s.parts[f"row{w}"] = gg_row(w, False)
        s.parts[f"row{w}_focused"] = gg_row(w, True)
    s.parts["row252"] = gg_row(252, False)
    s.parts["row252_focused"] = gg_row(252, True)
    # Fireflies that glow and fade while music plays (Y2Reborn #141).
    s.images["firefly"] = sheet_frames([gg_mote().copy() for _ in range(6)])
    fly = s.images["firefly"]
    for i, a in enumerate((0.25, 0.5, 0.85, 1.0, 0.7, 0.4)):
        cell = fly.crop((i * 24, 0, i * 24 + 24, 24))
        cell.putalpha(cell.getchannel("A").point(lambda v, a=a: round(v * a)))
        fly.paste(cell, (i * 24, 0))
    np = [P("backdrop"), P("titlebar"),
          *[I(x, y, 20, 20, "firefly", frames=6, fps=4, **{"if": "playing"})
            for x, y in ((448, 56), (206, 230), (440, 238))],
          *GS(130, 0, 220, 32, "NOW PLAYING", "row_title", "text", "center", tracking=3),
          I(-8, 26, 236, 236, "glow"),
          {"type": "art", "x": 24, "y": 58, "size": 172, "radius": 6},
          {"type": "icon", "if": "!has_art", "x": 78, "y": 112, "size": 64, "icon": "note", "color": "dim"},
          I(14, 48, 192, 192, "medallion", slice=[16, 16, 16, 16]),
          *GS(222, 56, 246, 60, "{title}", "big", lines=2, line_height=29),
          I(222, 120, 200, 14, "flourish"),
          T(222, 138, 246, 22, "{artist}", "detail", "muted"),
          T(222, 160, 246, 22, "{album}", "detail", "dim"),
          T(222, 184, 220, 20, "{quality}", "small", "gold"),
          {"type": "icon", "if": "favorite", "x": 448, "y": 186, "size": 16, "icon": "heart", "color": "danger"},
          T(222, 206, 200, 20, "Song {queue_index} of {queue_length}", "small", "dim", **{"if": "!live"}),
          T(222, 206, 200, 20, "On Air · {station}", "small", "gold", **{"if": "live"}),
          {"type": "icon", "if": "shuffle", "x": 400, "y": 208, "size": 16, "icon": "shuffle", "color": "gold"},
          {"type": "icon", "if": "repeat", "x": 422, "y": 208, "size": 16, "icon": "repeat_mode", "color": "gold"},
          {"type": "icon", "x": 446, "y": 206, "size": 20, "icon": "play_pause", "color": "gold"},
          *gg_panel_at(12, 254, 456, 96),
          meter(34, 274, 412, 16, "progress"),
          *GS(34, 294, 120, 20, "{elapsed}", "small", "text"),
          *GS(326, 294, 120, 20, "{remaining}", "small", "text", "right"),
          I(190, 298, 100, 14, "flourish_small"),
          T(34, 318, 412, 22, "{output}", "small", "muted", "center")]
    home = [P("backdrop"), *gg_panel_at(12, 48, 272, 302),
            {"type": "list", "x": 22, "y": 60, "w": 252, "rows": 7, "row_height": 36,
             "row": [P("row252")], "focused": [P("row252_focused")]},
            *gg_panel_at(294, 48, 174, 194),
            I(318, 56, 126, 126, "glow", **{"if": "has_art"}),
            {"type": "art", "if": "has_art", "x": 328, "y": 66, "size": 106, "radius": 5},
            I(320, 58, 122, 122, "medallion", slice=[16, 16, 16, 16], **{"if": "has_art"}),
            {"type": "icon", "if": "!has_art", "x": 349, "y": 88, "size": 64, "icon": "note", "color": "dim"},
            *GS(304, 188, 154, 22, "{title}", "small", "text", "center", **{"if": "has_track"}),
            T(304, 208, 154, 20, "{artist}", "small", "muted", "center", **{"if": "has_track"}),
            T(304, 198, 154, 22, "Nothing playing", "small", "dim", "center", **{"if": "!has_track"}),
            *gg_panel_at(294, 252, 174, 98),
            *GS(304, 262, 154, 40, "{clock}", "clock", "gold", "center", **{"if": "has_clock"}),
            I(331, 304, 100, 14, "flourish_small"),
            T(304, 320, 154, 20, "{date}", "small", "muted", "center", **{"if": "has_clock"}),
            P("titlebar"), *GS(130, 0, 220, 32, "GILDED GROVE", "row_title", "text", "center", tracking=3)]
    s.screens["now_playing"] = np
    s.screens["home"] = home
    s.screens["list"] = gg_list_screen(st)
    s.screens["page"] = gg_page_screen(st)
    sheet = [R(0, 0, 480, 360, "#000000A8"), *gg_panel_at(60, 40, 360, 280, "frame_solid"),
             *GS(80, 54, 320, 30, "{sheet_title}", "big", "text", "center", **{"if": "!danger"}),
             *GS(80, 54, 320, 30, "{sheet_title}", "big", "danger", "center", **{"if": "danger"}),
             I(140, 86, 200, 14, "flourish"),
             T(80, 100, 320, 38, "{sheet_body}", "body", "muted", "center", lines=2, line_height=19),
             {"type": "list", "x": 70, "y": 138, "w": 340, "rows": 4, "row_height": 36, "source": "sheet",
              "row": [P("row340")], "focused": [P("row340_focused")]}]
    s.screens["sheet"] = sheet
    s.screens["toast"] = [*gg_panel_at(60, 282, 360, 64, "frame_solid"),
                          T(80, 288, 320, 52, "{message}", "title2", "text", "center", lines=2, line_height=21, **{"if": "!error"}),
                          T(80, 288, 320, 52, "{message}", "title2", "danger", "center", lines=2, line_height=21, **{"if": "error"})]
    s.screens["volume"] = [*gg_panel_at(40, 284, 400, 62, "frame_solid"),
                           {"type": "icon", "x": 62, "y": 304, "size": 22, "icon": "speaker", "color": "gold"},
                           meter(94, 307, 286, 16, "volume"),
                           T(384, 284, 40, 62, "{volume}", "small", "text", "right")]
    s.screens["keyboard"] = [{"type": "native", "part": "screen", "recolor": False}, P("titlebar"),
                             *GS(130, 0, 220, 32, "{sheet_title}", "row_title", "text", "center")]
    prune(s)
    return s


# ------------------------------------------------------------------ click-wheel generations
# The look of the click-wheel players before Classic (2007, its own script): the grey 2004 screen.
# Original pictures and open-licence fonts; no maker's names or marks.

def walk_elements(elements):
    for e in elements:
        yield e
        yield from walk_elements(e.get("elements", []))


def moving_text(doc):
    """A highlighted row's name and Now Playing's one-line title, artist and album move when too long (#165)."""
    for name, body in doc["parts"].items():
        if "focused" in name:
            for e in walk_elements(body):
                if e.get("type") == "text" and "{label}" in e.get("text", ""):
                    e["scroll"] = True
    for e in walk_elements(doc["screens"]["now_playing"]):
        if e.get("type") == "text" and e.get("text") in ("{title}", "{artist}", "{album}") \
                and e.get("lines", 1) == 1:
            e["scroll"] = True


def no_row_covers(st):
    """Rows without covers, as on a grey screen: the name starts at the left; an album's songs keep
    their numbers in front."""
    def finish(doc):
        for body in doc["parts"].values():
            for group in walk_elements(body):
                if group.get("if") != "row_art":
                    continue
                kept = []
                for e in group["elements"]:
                    if e.get("type") == "art":
                        continue
                    if e.get("type") == "text" and e.get("if") != "numbered" and e["x"] > st.pad:
                        moved = dict(e, x=st.pad, w=e["w"] + e["x"] - st.pad)
                        cond = e.get("if")
                        e = dict(e, **{"if": f"{cond} & numbered" if cond else "numbered"})
                        moved["if"] = f"{cond} & !numbered" if cond else "!numbered"
                        kept.append(moved)
                    kept.append(e)
                group["elements"] = kept
    return finish


def full_home(st, title="Reborn"):
    """The whole width for the menu, as these players had it (no artwork beside it)."""
    rows = (360 - st.top) // st.row_h
    return [P("titlebar"), T(100, 0, 280, st.top, title, "bartitle", "bar_text", "center"),
            rows_list(st, st.top, rows)]


def song_lengths(skin, st):
    """Album songs carry their length on the right ({row_duration})."""
    for name, focused in (("row", False), ("row_focused", True)):
        colour = st.fmuted if focused else st.muted
        skin.parts[name].append(T(480 - 104, 0, 70, st.row_h, "{row_duration}", "detail", colour, "right",
                                  **{"if": "numbered & !has_detail"}))


def scrub_layout(st, y, knob):
    """Now Playing's seek screen ("Scrub Track"): the bar at `y` shows the picked time."""
    e = bar(st, 70, y, 340, 12, "progress")
    e.update(knob=knob, knob_radius=7)
    return [R(0, y - 14, 480, 360 - y + 14, "bg"), e,
            T(0, y - 6, 62, 24, "{elapsed}", "title2", "text", "right"),
            T(418, y - 6, 62, 24, "{remaining}", "title2"),
            T(10, y + 22, 460, 20, "Turn to seek  ·  Select to confirm  ·  Back to cancel", "small", "muted", "center")]


def output_line(y, colour="muted", x=24, w=432):
    """Where the sound goes, with its icon, and the sleep timer while it runs."""
    icons = [{"type": "icon", "if": c, "x": x, "y": y + 3, "size": 16, "icon": i, "color": colour}
             for c, i in (("output_headphones", "headphones"), ("output_speaker", "speaker"),
                          ("output_bluetooth", "bluetooth"))]
    return icons + [T(x + 22, y, w - 22, 22, "{output}", "body", colour, **{"if": "!sleep"}),
                    T(x + 22, y, w - 22, 22, "{output} · {sleep}", "body", colour, **{"if": "sleep"})]


def mono():
    """The grey 2004 screen: dark text on a pale grey LCD, an inverted bar for the selection, a pixel font."""
    s = Skin("mono", "Mono", "A pale grey screen with an inverted selection and a pixel font, after the 2004 click-wheel players.")
    ink, lcd, mid = "#20241F", "#D4D9D0", "#8A9086"
    s.palette = {"bg": lcd, "text": ink, "muted": "#3E443C", "dim": "#5A6157", "accent": ink,
                 "glass": ink, "scrim": "#000000", "sheet": lcd, "track": mid,
                 "danger": "#7A1F1F", "success": ink, "warning": ink}
    s.colors = {"bar_text": ink, "panel": lcd, "accent_text": lcd, "white": lcd, "pale": "#C2C8BE"}
    s.fonts = {"menu": ("PixelifySans-SemiBold", 22, None), "title2": ("PixelifySans-SemiBold", 18, None),
               "bartitle": ("PixelifySans-Bold", 18, None), "big": ("PixelifySans-Bold", 22, None),
               "detail": ("PixelifySans-Regular", 18, None), "body": ("PixelifySans-Regular", 16, None),
               "small": ("PixelifySans-Regular", 14, None)}
    s.images = {"battery": battery_pictures(ink), "battery_fill": vgrad(4, 10, [(0, ink), (1, ink)]),
                "battery_low": vgrad(4, 10, [(0, "#7A1F1F"), (1, "#7A1F1F")])}
    pixel_icons(s)
    st = Style(row_h=34, top=32, ffg="white", fmuted="pale", icon_ffg="white", icon_fg="text",
               highlight=lambda w, h: [R(0, 0, w, h, "text")],
               scroll={"x": -8, "w": 6, "track": "#BFC5BB", "thumb": ink}, sheet_frame=ink, sheet_radius=0,
               scrim="#00000040", toast_bg="#20241FF0", toast_fg=lcd, toast_error="#7A1F1FF0",
               track="pale", fill="text", bar_radius=0)
    s.parts["titlebar"] = [R(0, 0, 480, 32, "bg"), R(0, 31, 480, 2, "text"),
                           {"type": "icon", "if": "playing", "x": 10, "y": 8, "size": 16, "icon": "play", "color": "text"},
                           {"type": "icon", "if": "paused", "x": 10, "y": 8, "size": 16, "icon": "pause", "color": "text"},
                           {"type": "icon", "if": "charging", "x": 420, "y": 8, "size": 16, "icon": "bolt", "color": "text"},
                           *battery_part(440, 9)]
    s.parts["title"] = [T(60, 0, 360, 32, "{screen}", "bartitle", "bar_text", "center")]
    np = [P("titlebar"), T(60, 0, 360, 32, "Now Playing", "bartitle", "bar_text", "center"),
          T(24, 46, 432, 22, "{queue_index} of {queue_length}", "body", "muted"),
          {"type": "icon", "if": "shuffle", "x": 404, "y": 48, "size": 18, "icon": "shuffle", "color": "text"},
          {"type": "icon", "if": "repeat", "x": 432, "y": 48, "size": 18, "icon": "repeat_mode", "color": "text"},
          T(24, 86, 432, 30, "{title}", "big", "text", "center"),
          T(24, 122, 432, 26, "{artist}", "detail", "text", "center"),
          T(24, 152, 432, 26, "{album}", "detail", "muted", "center"),
          R(24, 214, 432, 14, "text", stroke=2),
          {"type": "bar", "x": 26, "y": 216, "w": 428, "h": 10, "value": "progress", "track": "bg", "fill": "text", "radius": 0},
          T(24, 234, 120, 22, "{elapsed}", "body"), T(336, 234, 120, 22, "{remaining}", "body", "text", "right"),
          *output_line(300, "muted")]
    standard(s, st, np, full_home(st))
    song_lengths(s, st)
    s.screens["volume"] = ipod_volume(st, 214)
    s.screens["scrub"] = scrub_layout(st, 214, "text")
    s.finish = [moving_text, no_row_covers(st)]
    return s


def main():
    OUT.mkdir(exist_ok=True)
    skins = [terminal(), paper(), big_type(), cassette(), bunny_bow(), pixel_quest(), gilded_grove(), mono()]
    # Only the skins named on the command line, when any are (the others keep their files).
    only = set(sys.argv[1:])
    for skin in skins:
        if only and skin.id not in only:
            continue
        skin.write()
        print("wrote", skin.dir.relative_to(ROOT))


if __name__ == "__main__":
    main()
