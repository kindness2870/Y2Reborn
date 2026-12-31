"""Platter: a record too big for the screen, a tone arm, and a crate of sleeves."""
import math

from PIL import ImageDraw

from kit import (Row, Skin, art, bar, draw, facts, group, icon, image, indicators, mix, menu, native, nothing_here,
                 output, part, rect, rgba, rows, text)

CREAM, BROWN = "#F3E6CC", "#3A2418"
BANDS = ("#C8401A", "#E07B1F", "#E9A927")
LIBRARY = ("songs", "album", "artist", "artists", "genres", "playlist", "queue", "folders", "search", "audiobooks",
           "podcasts", "videos", "albums")


def record(w, h, cx, cy, radius, hole):
    """Black vinyl with its grooves and two still shines; the label's place is left open."""
    def paint(d: ImageDraw.ImageDraw, s):
        box = lambda r: [(cx - r) * s, (cy - r) * s, (cx + r) * s, (cy + r) * s]
        d.ellipse(box(radius), fill=rgba("#17110F"))
        for i in range(int(radius - hole) // 2):
            r = radius - 3 - i * 2
            if r <= hole + 5:
                break
            gap = i % 17 == 9
            d.ellipse(box(r), outline=rgba("#0B0807" if gap else "#2A2220"), width=s if gap else s // 2)
        for start in (-62, 118):
            for step in range(26):
                strength = 34 * math.sin(math.pi * (step + 0.5) / 26)
                shine = tuple(round(v + strength) for v in rgba("#1F1816")[:3])
                for r in range(int(hole) + 7, int(radius) - 3, 4):
                    d.arc(box(r), start + step, start + step + 1.4, fill=(*shine, 255), width=s * 2)
        d.ellipse(box(hole + 3), fill=rgba("#0B0807"))
        d.ellipse(box(hole), fill=(0, 0, 0, 0))
    return draw(w, h, paint)


def tone_arm():
    def paint(d, s):
        d.rounded_rectangle([13 * s, 16 * s, 19 * s, 176 * s], 3 * s, fill=rgba("#B9B2A6"))
        d.rectangle([14 * s, 16 * s, 15.5 * s, 176 * s], fill=rgba("#EDE8DF"))
        d.rounded_rectangle([8 * s, 170 * s, 24 * s, 204 * s], 3 * s, fill=rgba(BROWN))
        d.rectangle([8 * s, 178 * s, 24 * s, 181 * s], fill=rgba(BANDS[1]))
        d.ellipse([1 * s, 1 * s, 31 * s, 31 * s], fill=rgba("#5C4637"))
        d.ellipse([6 * s, 6 * s, 26 * s, 26 * s], fill=rgba("#D8D1C5"))
        d.ellipse([12 * s, 12 * s, 20 * s, 20 * s], fill=rgba("#7E7467"))
    return draw(32, 208, paint)


def bend():
    """The turn of the three bands on Home."""
    def paint(d, s):
        for i, colour in enumerate((*BANDS, CREAM)):
            r = 150 - i * 20
            d.pieslice([(150 - r) * s, -r * s, (150 + r) * s, r * s], 90, 180, fill=rgba(colour))
    return draw(150, 150, paint)


def stripes():
    """Three bands that come in at the top, turn, and leave on the right."""
    return [image(30, 200, 150, 150, "bend"),
            *[rect(30 + i * 20, 0, 20, 200, f"band{i}") for i in range(3)],
            *[rect(180, 330 - i * 20, 300, 20, f"band{i}") for i in range(3)]]


def bands(x, y, w, value, thick=7, gap=2):
    """A bar of three stripes, each a little ahead of the next."""
    return [bar(x, y + i * (thick + gap), w, thick, value, track="track", fill=f"band{i}", radius=0)
            for i in range(3)]


def bands_fixed(x, y, w, thick=4):
    return [rect(x, y + i * thick, w, thick, f"band{i}") for i in range(3)]


def corner(x, y, color="text"):
    return [indicators(x - 96, y + 3, 13, color, "band0"),
            text(x - 90, y, 54, 18, "{clock}", "small", color, "right"),
            text(x - 34, y, 34, 18, "{battery}", "small", "danger", "right", **{"if": "battery_low"}),
            text(x - 34, y, 34, 18, "{battery}", "small", color, "right", **{"if": "!battery_low"})]


def now_playing():
    arm = lambda cond, angle: image(246, 24, 32, 208, "arm", angle=angle, origin=[262, 40], **{"if": cond})
    return [
        rect(0, 0, 236, 360, "plinth"),
        *[rect(236 + i * 6, 0, 6, 360, f"band{i}") for i in range(3)],
        rect(0, 100, 160, 160, "band1"),
        art(-8, 102, 156, spin=33.3),
        image(0, 15, 235, 330, "record"),
        arm("playing", 27), arm("!playing", 5),
        *corner(468, 8),
        text(286, 52, 184, 0, "{title}", "title", lines=3, line_height=31),
        text(286, 156, 184, 24, "{artist}", "row", "band0", scroll=True),
        text(286, 180, 184, 22, "{album}", "body", "muted", scroll=True, **{"if": "!live"}),
        text(286, 180, 184, 22, "{station}", "body", "muted", scroll=True, **{"if": "live"}),
        group("!live", *bands(286, 226, 182, "progress"),
              text(286, 256, 90, 20, "{elapsed}", "body"),
              text(378, 256, 90, 20, "{remaining}", "body", align="right")),
        group("live", *bands_fixed(286, 226, 182, 8), text(286, 256, 182, 20, "On the air", "body")),
        text(286, 288, 120, 18, "Track {queue_index} of {queue_length}", "small", "muted", **{"if": "!live"}),
        icon(452, 289, 16, "heart", "band0", **{"if": "favorite"}),
        icon(430, 289, 16, "shuffle", "text", **{"if": "shuffle"}),
        icon(408, 289, 16, "repeat_mode", "text", **{"if": "repeat"}),
        *output(286, 322, 184, 18, "small"),
    ]


def home():
    return [
        *stripes(),
        *corner(468, 8),
        image(88, 58, 156, 156, "disc"),
        rect(18, 58, 156, 156, "text"),
        art(20, 60, 152),
        rows(256, 34, 212, 6, 42, "home"),
        rect(18, 222, 226, 44, "bg"),
        text(20, 224, 222, 20, "{title}", "body", scroll=True, **{"if": "has_track"}),
        text(20, 244, 222, 18, "{artist}", "small", "muted", **{"if": "has_track"}),
        text(20, 224, 222, 20, "Put a record on", "body", "muted", **{"if": "!has_track"}),
    ]


def titlebar():
    return [rect(0, 0, 480, 34, "bg"), text(16, 4, 230, 26, "{screen}", "head", scroll=True), *corner(468, 8),
            *bands_fixed(0, 34, 480, 2)]


def plain_list():
    return [part("titlebar"),
            *menu(0, 44, 480, 39, "row", 8, 7, text(16, 322, 448, 0, "{status}", "small", "muted", lines=2,
                                                    line_height=17),
                  {"x": 474, "w": 4, "track": "track", "thumb": "band1"}),
            nothing_here(60, 120, 360, "head", "body", action="band0")]


def crate():
    """The sleeve of the highlighted row stands beside the list, its record half out."""
    return [part("titlebar"),
            group("!empty", image(312, 62, 152, 152, "disc"), rect(306, 126, 164, 164, "text"),
                  art(308, 128, 160, "focused"),
                  text(306, 300, 164, 18, "{position}", "small", "muted", "center")),
            rows(0, 44, 292, 7, 44, "crate", **{"if": "!empty"}),
            nothing_here(60, 120, 360, "head", "body", action="band0")]


def one_sleeve():
    row = [image(118, 34, 252, 252, "disc"), rect(24, 34, 254, 254, "text"), art(26, 36, 250, "row"),
           text(26, 292, 340, 28, "{label}", "head", scroll=True),
           text(26, 319, 340, 20, "{detail}", "body", "band0")]
    return [rect(0, 0, 480, 360, "bg"), *[rect(400 + i * 20, 0, 20, 360, f"band{i}") for i in range(3)],
            {"type": "list", "x": 0, "y": 0, "w": 400, "rows": 1, "row_height": 360, "row": row, "focused": row},
            text(26, 8, 200, 20, "{position}", "small", "muted")]


def page():
    return [part("titlebar"),
            text(16, 46, 448, 28, "{page_title}", "head", "band0"),
            text(16, 76, 448, 0, "{page_body}", "body", "muted", lines=3, line_height=19),
            facts(16, 138, 448, 4, 24, "body", line="track"),
            rows(0, 240, 480, 2, 39, "row", **{"if": "has_facts"}),
            rows(0, 138, 480, 4, 39, "row", **{"if": "!has_facts"}),
            text(16, 322, 448, 0, "{status}", "small", "muted", lines=2, line_height=17, **{"if": "has_status"})]


def sheet():
    return [rect(0, 0, 480, 360, "scrim/60"), rect(70, 30, 340, 300, "bg", radius=14),
            *bands_fixed(70, 76, 340, 3),
            text(86, 38, 308, 32, "{sheet_title}", "head", align="center", **{"if": "!danger"}),
            text(86, 38, 308, 32, "{sheet_title}", "head", "danger", "center", **{"if": "danger"}),
            text(86, 90, 308, 0, "{sheet_body}", "body", "muted", "center", lines=2, line_height=19),
            rows(80, 132, 320, 5, 38, "choice", "sheet")]


def build():
    skin = Skin(
        "platter", "Platter",
        "The cover spins on a record too big for the screen; your music is a crate of sleeves.",
        ["retro", "light"],
        {"bg": CREAM, "text": BROWN, "muted": "#765842", "dim": "#8C6E55", "accent": BANDS[0], "track": "#DCCBAA",
         "sheet": CREAM, "danger": "#B3261E", "success": "#2F7D4F", "warning": "#B36B00", "glass": BROWN},
        {"title": ("Righteous", 27), "head": ("Righteous", 22),
         "row": ("Jost", 19), "body": ("Jost", 16), "small": ("Jost", 14)},
        colors={**{f"band{i}": c for i, c in enumerate(BANDS)}, "cream": CREAM, "plinth": "#%02X%02X%02X" % mix(
            CREAM, "#B98A55", 0.45)[:3]},
        images={"record": record(235, 330, 70, 165, 165, 74), "disc": record(168, 168, 84, 84, 83, 1),
                "arm": tone_arm(), "bend": bend()})
    pill = lambda x, w, h: [rect(x, 2, w, h - 4, "band0", radius=(h - 4) // 2)]
    lit = {"ffg": "cream", "fmuted": "cream", "fmark": "cream"}
    skin.rows("row", Row(480, 39, x=20, detail="body", art=32, detail_w=170,
                         focused_behind=pill(8, 460, 39), **lit))
    skin.rows("crate", Row(292, 44, x=20, right=26, detail="small", stacked=True, detail_w=84, durations=False,
                           focused_behind=pill(8, 280, 44), **lit))
    skin.rows("home", Row(212, 42, x=18, right=12, font="title", label_only=True, focused_behind=pill(0, 212, 42), **lit))
    skin.rows("choice", Row(320, 38, x=18, detail="small", detail_w=90, focused_behind=pill(0, 320, 38), **lit))
    skin.parts["titlebar"] = titlebar()
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": one_sleeve(),
        **{name: crate() for name in LIBRARY}, "sheet": sheet(),
        "toast": [rect(60, 286, 360, 52, "text", radius=26, **{"if": "!error"}),
                  rect(60, 286, 360, 52, "danger", radius=26, **{"if": "error"}),
                  text(84, 292, 312, 40, "{message}", "body", "cream", "center", lines=2, line_height=19)],
        "volume": [rect(90, 268, 300, 74, "text", radius=14), text(106, 274, 200, 24, "Volume", "row", "cream"),
                   text(306, 274, 68, 24, "{volume}", "row", "cream", "right"),
                   *bands(106, 304, 268, "volume")],
        "scrub": [rect(278, 218, 202, 142, "bg"), *bands(286, 226, 182, "progress", 12, 2),
                  text(286, 276, 182, 34, "{elapsed}", "title", "band0"),
                  text(286, 312, 182, 20, "of {duration}", "body", "muted")],
        "keyboard": [native(), rect(0, 0, 480, 32, "bg"), text(16, 2, 300, 28, "{sheet_title}", "head"),
                     *corner(468, 7)],
    }
    return skin
