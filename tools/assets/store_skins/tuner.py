"""Tuner: a backlit dial glass over brushed metal; the song moves the needle."""
import math
import random

from PIL import Image, ImageDraw, ImageFilter

from kit import (SCALE, Row, Skin, art, bar, draw, facts, image, indicators, menu, mix, native, nothing_here,
                 output, rect, rgba, rows, small, text)

GLASS_LIGHT, GLASS_DEEP, INK, NEEDLE = "#FFE3A0", "#F0A63C", "#3B1F08", "#E0301E"


def glass(w, h):
    """Lit from behind by two bulbs."""
    im = Image.new("RGBA", (w, h))
    px = im.load()
    for y in range(h):
        for x in range(w):
            near = max(math.exp(-(((x - c * w) / (w * 0.27)) ** 2 + ((y - h * 0.62) / (h * 0.62)) ** 2))
                       for c in (0.24, 0.76))
            px[x, y] = mix(GLASS_DEEP, GLASS_LIGHT, near)
    return im


def metal():
    """Brushed aluminium, drawn as a strip and stretched."""
    dice = random.Random(3)
    im = Image.new("RGBA", (240, 90))
    d = ImageDraw.Draw(im)
    for y in range(90):
        base = 178 - y * 0.35 + dice.uniform(-7, 7)
        for x in range(0, 240, 24):
            v = round(base + dice.uniform(-2.5, 2.5))
            d.line([(x, y), (x + 24, y)], fill=(v, v, round(v * 1.01), 255))
    return im


def scale(w, h):
    """The printed dial: a long mark every tenth, five short ones between."""
    def paint(d, s):
        for i in range(51):
            x = 1.5 + i * (w - 3) / 50
            tall = 20 if i % 5 == 0 else 10
            d.rectangle([(x - (0.9 if i % 5 == 0 else 0.45)) * s, (h - tall) * s,
                         (x + (0.9 if i % 5 == 0 else 0.45)) * s, h * s], fill=rgba(INK))
        d.rectangle([0, (h - 1.6) * s, w * s, h * s], fill=rgba(INK))
    return draw(w, h, paint)


def needle():
    """Stretched with its right end kept: only the needle shows."""
    def paint(d, s):
        d.rectangle([12 * s, 0, 15 * s, 80 * s], fill=rgba(NEEDLE))
        d.rectangle([15 * s, 0, 16.5 * s, 80 * s], fill=rgba("#7A120A", 90))
        d.polygon([(8 * s, 0), (19 * s, 0), (13.5 * s, 9 * s)], fill=rgba(NEEDLE))
    return draw(20, 80, paint)


def knob(size, angle):
    r = size / 2
    def paint(d, s):
        d.ellipse([0, 0, size * s, size * s], fill=rgba("#2A2826"))
        for i in range(60):
            a = i * math.tau / 60
            d.line([((r + (r - 5) * math.cos(a)) * s, (r + (r - 5) * math.sin(a)) * s),
                    ((r + (r - 1) * math.cos(a)) * s, (r + (r - 1) * math.sin(a)) * s)],
                   fill=rgba("#55504B"), width=s)
        for i in range(24):
            v = round(120 + 70 * abs(math.sin(i * math.pi / 12 + 0.6)))
            d.pieslice([6 * s, 6 * s, (size - 6) * s, (size - 6) * s], i * 15, i * 15 + 15.5, fill=(v, v, v, 255))
        a = math.radians(angle)
        d.line([((r + (r - 24) * math.cos(a)) * s, (r + (r - 24) * math.sin(a)) * s),
                ((r + (r - 9) * math.cos(a)) * s, (r + (r - 9) * math.sin(a)) * s)], fill=rgba(NEEDLE), width=4 * s)
    return draw(size, size, paint)


def lamp(lit):
    im = Image.new("RGBA", (18 * SCALE, 18 * SCALE))
    d = ImageDraw.Draw(im)
    s = SCALE
    if lit:
        d.ellipse([3 * s, 3 * s, 15 * s, 15 * s], fill=rgba("#FF5A36", 150))
        im = im.filter(ImageFilter.GaussianBlur(2 * s))
        d = ImageDraw.Draw(im)
    d.ellipse([5 * s, 5 * s, 13 * s, 13 * s], fill=rgba("#FF7A52" if lit else "#4A2520"))
    d.ellipse([6.5 * s, 6.5 * s, 9.5 * s, 9.5 * s], fill=rgba("#FFE0CC" if lit else "#7A4A42"))
    return small(im, 18, 18)


def segment(colour):
    def paint(d, s):
        d.rectangle([0, s, 12 * s, 6 * s], fill=rgba(colour))
    return draw(12, 7, paint)


def pane(x, y, w, h):
    return [rect(x - 5, y - 5, w + 10, h + 10, "case", radius=9), image(x, y, w, h, "glass"),
            rect(x, y, w, 3, "ink/35"), rect(x, y + 3, w, 2, "ink/15")]


def lamps(x, y, step, *names):
    out = []
    for i, (cond, name) in enumerate(names):
        cx = x + i * step
        out += [image(cx, y, 18, 18, "lamp_on", **{"if": cond}), image(cx, y, 18, 18, "lamp_off", **{"if": f"!{cond}"}),
                text(cx + 20, y, step - 20, 18, name, "tiny", "engraved")]
    return out


def meter(x, name, value):
    return [rect(x, 262, 18, 74, "case"), *[rect(x + 3, 266 + i * 7, 12, 5, "unlit") for i in range(10)],
            bar(x + 3, 265, 12, 70, value, vertical=True, track="case/0",
                                              fill_image="segment", fill_mode="tile", **{"if": "playing"}),
            text(x - 6, 338, 30, 14, name, "tiny", "engraved", "center")]


def face():
    return image(0, 0, 480, 360, "metal")


def now_playing():
    return [
        face(), *pane(16, 16, 448, 176),
        text(28, 24, 300, 0, "{title}", "title", "ink", lines=2, line_height=31),
        text(28, 88, 300, 24, "{artist}", "row", "ink", scroll=True),
        text(28, 112, 300, 20, "{album}", "small", "ink", scroll=True, **{"if": "!live"}),
        text(28, 112, 300, 20, "{station}", "small", "ink", scroll=True, **{"if": "live"}),
        rect(348, 26, 104, 104, "ink"), art(350, 28, 100),
        image(28, 146, 424, 28, "scale"),
        text(28, 172, 90, 18, "{elapsed}", "small", "ink", **{"if": "!live"}),
        text(362, 172, 90, 18, "{duration}", "small", "ink", "right", **{"if": "!live"}),
        text(28, 174, 424, 16, "{quality}", "tiny", "ink", "center"),
        bar(28, 138, 432, 46, "progress", track="ink/0", fill_image="needle", slice=[1, 0, 18, 0], **{"if": "!live"}),
        bar(28, 138, 230, 46, "volume", track="ink/0", fill_image="needle", slice=[1, 0, 18, 0], **{"if": "live"}),
        *lamps(20, 206, 74, ("live", "STEREO"), ("shuffle", "SHUFFLE"), ("repeat", "REPEAT"), ("eq", "EQ"),
               ("favorite", "FAVORITE"), ("bluetooth_connected", "WIRELESS")),
        rect(16, 232, 448, 1, "engraved/35"), rect(16, 233, 448, 1, "shine"),
        image(22, 246, 88, 88, "knob"), text(16, 338, 100, 14, "TUNING", "tiny", "engraved", "center"),
        *meter(136, "LOW", "level_bass"), *meter(168, "MID", "level_mid"), *meter(200, "HIGH", "level_high"),
        *pane(250, 252, 206, 72),
        text(260, 256, 110, 38, "{clock}", "title", "ink"),
        text(388, 256, 60, 20, "{battery}%", "small", "ink", "right"), indicators(448, 278, 14, "ink", "ink"),
        *output(260, 298, 186, 20, "small", "ink"),
        text(250, 338, 206, 14, "CHANNEL {queue_index} OF {queue_length}", "tiny", "engraved", "center",
             **{"if": "!live"}),
    ]


def dial_marks(x, y, h, step):
    """Marks down the left of a list, as on an upright dial."""
    return [rect(x, y + i * step, 14 if i % 4 == 0 else 7, 2 if i % 4 == 0 else 1, "ink")
            for i in range(int(h / step) + 1)]


def home():
    return [
        face(), *pane(16, 16, 268, 328), *dial_marks(24, 30, 300, 12.5), rows(16, 24, 268, 6, 52, "home"),
        image(320, 24, 124, 124, "knob_big"), text(300, 152, 164, 14, "TUNING", "tiny", "engraved", "center"),
        *pane(310, 184, 144, 112),
        text(320, 188, 124, 34, "{clock}", "title", "ink", "center"),
        text(320, 226, 124, 20, "{title}", "small", "ink", "center", scroll=True, **{"if": "has_track"}),
        text(320, 246, 124, 18, "{artist}", "small", "ink", "center", **{"if": "has_track"}),
        text(320, 236, 124, 20, "NO SIGNAL", "small", "ink", "center", **{"if": "!has_track"}),
        text(320, 272, 50, 18, "{battery}%", "small", "ink"), indicators(444, 274, 14, "ink", "ink"),
        *lamps(312, 314, 78, ("playing", "ON AIR"), ("wifi_connected", "WI-FI")),
    ]


def heading(value="{screen}"):
    return [face(), text(18, 4, 236, 32, value, "head", "engraved", scroll=True),
            text(392, 4, 70, 32, "{clock}", "head", "engraved", "right"), indicators(388, 13, 14, "engraved", "engraved"),
            text(264, 4, 50, 32, "{battery}%", "small", "engraved", "right")]


def plain_list():
    return [*heading(), *pane(14, 42, 452, 306), *dial_marks(20, 48, 294, 9.8),
            *menu(14, 44, 452, 43, "row", 7, 6,
                  text(46, 308, 410, 0, "{status}", "small", "ink", lines=2, line_height=16),
                  {"x": 446, "w": 4, "track": "ink/20", "thumb": "ink"}),
            nothing_here(60, 120, 360, "head", "small", color="ink", muted="ink", action="needle")]


def one_station():
    row = [rect(30, 60, 216, 216, "ink"), art(32, 62, 212, "row"),
           text(264, 58, 186, 0, "{label}", "title", "ink", lines=4, line_height=31),
           text(264, 190, 186, 0, "{detail}", "row", "ink", lines=2, line_height=23)]
    return [*heading("Albums"), *pane(14, 42, 452, 250),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            image(264, 250, 186, 28, "scale"), rect(356, 236, 3, 42, "needle"),
            text(18, 308, 444, 36, "STATION {position}", "head", "engraved", "center")]


def page():
    return [*heading(), *pane(14, 42, 452, 306),
            text(28, 46, 424, 28, "{page_title}", "row", "ink"),
            text(28, 74, 424, 0, "{page_body}", "small", "ink", lines=3, line_height=17),
            facts(28, 132, 424, 4, 24, "small", "ink", "ink", "ink/25"),
            rows(14, 234, 452, 2, 42, "row", **{"if": "has_facts"}),
            rows(14, 132, 452, 4, 43, "row", **{"if": "!has_facts"}),
            text(28, 314, 424, 0, "{status}", "small", "ink", lines=2, line_height=16, **{"if": "has_status"})]


def menu_plate():
    return [rect(0, 0, 480, 360, "scrim/60"), rect(56, 16, 368, 328, "case", radius=12),
            image(62, 22, 356, 316, "metal"),
            text(76, 26, 328, 32, "{sheet_title}", "head", "engraved", "center", **{"if": "!danger"}),
            text(76, 26, 328, 32, "{sheet_title}", "head", "alarm", "center", **{"if": "danger"}),
            text(76, 58, 328, 0, "{sheet_body}", "small", "engraved", "center", lines=2, line_height=17),
            *pane(76, 104, 328, 222), rows(76, 108, 328, 5, 43, "choice", "sheet")]


def build():
    skin = Skin(
        "tuner", "Tuner", "A receiver with a backlit dial: the song moves the needle, the music lights the meters.",
        ["retro", "light"],
        {"bg": "#B4B3B2", "text": "#1F1A16", "muted": "#3F3833", "dim": "#5F564F", "accent": "#A52313",
         "track": "#8E8B87", "sheet": "#C9C6C2", "glass": "#1F1A16", "danger": "#A01C10", "success": "#1F5F38",
         "warning": "#7A4A00"},
        {"title": ("BarlowCondensedSemi", 30), "head": ("BarlowCondensedSemi", 23), "row": ("BarlowCondensed", 21),
         "small": ("BarlowCondensed", 16), "tiny": ("BarlowCondensedSemi", 12, "ascii")},
        colors={"ink": INK, "case": "#1C1A19", "engraved": "#2B2724", "shine": "#FFFFFF70", "needle": NEEDLE,
                "alarm": "#A01C10", "amber": GLASS_LIGHT, "unlit": "#4A3018"},
        images={"glass": glass(224, 88), "metal": metal(), "scale": scale(424, 28), "needle": needle(),
                "knob": knob(88, -70), "knob_big": knob(124, -130), "lamp_on": lamp(True), "lamp_off": lamp(False),
                "segment": segment("#FF9A2E")})
    line = lambda x, w, h: [rect(x, 1, w, h - 4, "ink"), rect(x, h - 3, w, 3, "needle")]
    plain = {"fg": "ink", "muted": "ink", "ffg": "amber", "fmuted": "amber", "fmark": "amber", "dim": "ink/55",
             "mark": "needle"}
    skin.rows("row", Row(452, 43, x=44, right=34, detail="small", art=34, art_x=32, detail_w=160,
                         focused_behind=line(28, 414, 43), **plain))
    skin.rows("home", Row(268, 52, x=46, right=10, font="title", label_only=True, fg="ink", ffg="ink", shift=8,
                          focused_behind=[rect(0, 42, 268, 4, "needle"), rect(0, 46, 268, 2, "ink/20")]))
    skin.rows("choice", Row(328, 43, x=20, detail="small", detail_w=90, focused_behind=line(6, 316, 43), **plain))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": one_station(),
        "sheet": menu_plate(),
        "toast": [rect(56, 286, 368, 54, "case", radius=8), rect(62, 292, 356, 42, "ink"),
                  text(72, 292, 336, 42, "{message}", "small", "amber", "center", lines=2, line_height=18,
                       **{"if": "!error"}),
                  text(72, 292, 336, 42, "{message}", "small", "#FF9A80", "center", lines=2, line_height=18,
                       **{"if": "error"})],
        "volume": [rect(42, 262, 396, 84, "case", radius=9), image(48, 268, 384, 72, "glass"),
                   text(60, 270, 200, 24, "VOLUME", "row", "ink"),
                   text(360, 270, 60, 24, "{volume}", "row", "ink", "right"), image(60, 304, 360, 26, "scale"),
                   bar(60, 294, 368, 42, "volume", track="ink/0", fill_image="needle", slice=[1, 0, 18, 0])],
        "scrub": [*pane(16, 16, 448, 176), text(28, 24, 220, 50, "{elapsed}", "title", "needle"),
                  text(232, 24, 220, 50, "of {duration}", "row", "ink", "right"), image(28, 120, 424, 28, "scale"),
                  bar(28, 84, 432, 80, "progress", track="ink/0", fill_image="needle", slice=[1, 0, 18, 0])],
        "keyboard": [native(), image(0, 0, 480, 34, "metal"),
                     text(18, 2, 300, 30, "{sheet_title}", "head", "engraved"),
                     text(392, 2, 70, 30, "{clock}", "head", "engraved", "right")],
    }
    return skin
