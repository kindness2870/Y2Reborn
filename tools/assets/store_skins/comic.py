"""Comic: tilted panels, speech bubbles, halftone dots and loud words."""
import math

from PIL import Image, ImageDraw, ImageFont

from kit import (SCALE, Row, Skin, art, bar, draw, facts, group, icon, image, indicators, menu, native, nothing_here,
                 output, rect, rgba, rows, sheet, small, text)

DRAWS_LETTERS = True   # its pictures need the fonts
INK, YELLOW, RED, SKY, PAPER = "#141216", "#FFD91A", "#E4262C", "#39B4E6", "#FFFDF3"


def halftone(w, h, colour):
    """Dots that grow towards the lower right corner."""
    def paint(d, s):
        step = 9
        for j in range(h // step + 2):
            for i in range(w // step + 2):
                x, y = (i + (j % 2) / 2) * step, j * step
                r = 5.2 * max(0, (x / w + y / h) / 2 - 0.18)
                d.ellipse([(x - r) * s, (y - r) * s, (x + r) * s, (y + r) * s], fill=rgba(colour))
    return draw(w, h, paint)


def star(w, h, points, depth, turn, fill):
    """A burst with an ink outline."""
    def paint(d, s):
        for grow, colour in ((0, INK), (4, fill)):
            shape = []
            for i in range(points * 2):
                a = turn + math.pi * i / points
                r = 1 if i % 2 == 0 else depth
                shape.append(((w / 2 + (w / 2 - 1 - grow * 1.5) * r * math.cos(a)) * s,
                              (h / 2 + (h / 2 - 1 - grow * 1.3) * r * math.sin(a)) * s))
            d.polygon(shape, fill=rgba(colour))
    return draw(w, h, paint)


def bubble():
    """A speech bubble whose tail points to the cover on its left."""
    def paint(d, s):
        for grow, colour in ((0, INK), (3, PAPER)):
            d.rounded_rectangle([(22 + grow) * s, grow * s, (90 - grow) * s, (70 - grow) * s], (20 - grow) * s,
                                fill=rgba(colour))
            tail = [(30, 34 + grow), (2 + grow * 3, 57 - grow // 2), (32, 52 - grow)]
            d.polygon([(x * s, y * s) for x, y in tail], fill=rgba(colour))
    return draw(92, 70, paint)


def ragged(fill):
    """The highlighted row: a banner with torn ends."""
    def paint(d, s):
        for grow, colour in ((0, INK), (3, fill)):
            left = [(12, 2), (4, 10), (11, 16), (2, 23), (11, 29), (5, 37)]
            top, bottom = 1 + grow, 39 - grow
            points = [(60, top), (14 + grow, top), *[(x + grow * 1.6, y) for x, y in left[1:5]],
                      (14 + grow, bottom), (60, bottom), (106 - grow, bottom),
                      *[(120 - x - grow * 1.6, y) for x, y in reversed(left[1:5])], (106 - grow, top)]
            d.polygon([(x * s, y * s) for x, y in points], fill=rgba(colour))
    return draw(120, 40, paint)


def loud(font, lit):
    """The volume as a shout that grows (shown as far as the volume goes)."""
    w, h, s = 372, 78, SCALE
    im = Image.new("RGBA", (w * s, h * s))
    d = ImageDraw.Draw(im)
    x = 6
    for i, letter in enumerate("shhh... la la LAAAA!!"):
        size = 18 + i * 2.7
        face = ImageFont.truetype(font, round(size * s))
        y = h - 8 - size * 0.98
        fill = mixed(i / 20) if lit else "#D9D3C2"
        d.text((x * s, y * s), letter, font=face, fill=rgba(fill), stroke_width=round(1.6 * s),
               stroke_fill=rgba(INK if lit else "#B9B29E"))
        x += face.getlength(letter) / s + (3 if letter != " " else 0)
    return small(im, w, h)


def mixed(t):
    a, b = rgba(YELLOW), rgba(RED)
    return "#" + "".join(f"{round(x + (y - x) * t):02X}" for x, y in zip(a[:3], b[:3]))


def dots(colour, back):
    def paint(d, s):
        d.rectangle([0, 0, 12 * s, 12 * s], fill=rgba(back))
        for x, y in ((3, 3), (9, 9)):
            d.ellipse([(x - 1.7) * s, (y - 1.7) * s, (x + 1.7) * s, (y + 1.7) * s], fill=rgba(colour))
    return draw(12, 12, paint)


def panel(x, y, w, h, fill, *inside, angle=0, border=4, **more):
    """A comic panel with its shadow; what is inside turns with it."""
    return {"type": "group", "x": x, "y": y, "angle": angle, "origin": [x + w / 2, y + h / 2],
            "elements": [rect(6, 6, w, h, "ink/45"), rect(0, 0, w, h, "ink"),
                         rect(border, border, w - 2 * border, h - 2 * border, fill), *inside], **more}


def caption(x, y, w, h, value, font="row", fill="yellow", **more):
    return group(more.pop("if", ""), rect(x, y, w, h, "ink"), rect(x + 3, y + 3, w - 6, h - 6, fill),
                 text(x + 8, y, w - 16, h, value, font, "ink", **more))


def backdrop(colour="sky"):
    return [rect(0, 0, 480, 360, colour), image(120, 90, 360, 270, "halftone"),
            image(0, 0, 240, 180, "halftone", angle=180)]


def signs(x, y, color="ink"):
    return [text(x - 58, y, 58, 22, "{clock}", "row", color, "right"), indicators(x - 66, y + 4, 14, color, "red"),
            text(x - 172, y, 44, 22, "{battery}%", "row", color, "right")]


def now_playing():
    return [
        *backdrop(),
        panel(22, 46, 200, 200, "paper", art(6, 6, 188), angle=-4),
        rect(292, 6, 182, 28, "ink"), rect(295, 9, 176, 22, "yellow"), *signs(464, 9),
        image(214, 48, 256, 124, "bubble", slice=[34, 60, 26, 9]),
        text(254, 54, 204, 112, "{title}", "title", "ink", lines=3, line_height=31),
        caption(246, 184, 214, 30, "BY {artist}", "head", "paper", scroll=True),
        text(250, 220, 210, 20, "{album}", "row", "ink", scroll=True, **{"if": "!live"}),
        text(250, 220, 210, 20, "{station}", "row", "ink", scroll=True, **{"if": "live"}),
        image(8, 206, 136, 82, "burst", frames=2, fps=2.5, **{"if": "playing"}),
        text(8, 206, 136, 82, "PLAY!", "title", "paper", "center", angle=-9, **{"if": "playing"}),
        image(8, 206, 136, 82, "hush", **{"if": "!playing"}),
        text(8, 206, 136, 82, "SHHH...", "head", "ink", "center", angle=-9, **{"if": "!playing"}),
        group("!live", rect(150, 256, 312, 30, "ink"),
              bar(154, 260, 304, 22, "progress", track="paper", fill_image="dots", fill_mode="tile", radius=0),
              text(152, 290, 100, 22, "{elapsed}", "head", "ink"),
              text(360, 290, 100, 22, "{remaining}", "head", "ink", "right"),
              text(252, 290, 108, 22, "PAGE {queue_index} OF {queue_length}", "row", "ink", "center")),
        caption(150, 256, 312, 30, "LIVE FROM THE RADIO!", "head", "yellow", align="center", **{"if": "live"}),
        rect(0, 322, 480, 38, "ink"), rect(0, 326, 480, 34, "yellow"),
        *output(16, 326, 330, 34, "row", "ink"),
        icon(446, 334, 18, "heart", "red", **{"if": "favorite"}),
        icon(420, 334, 18, "shuffle", "ink", **{"if": "shuffle"}),
        icon(394, 334, 18, "repeat_mode", "ink", **{"if": "repeat"}),
        icon(368, 334, 18, "eq", "ink", **{"if": "eq"}),
    ]


def home():
    return [
        *backdrop("red"),
        panel(268, 78, 184, 184, "paper", art(6, 6, 172), angle=5),
        image(300, 246, 176, 92, "hush"),
        text(322, 258, 132, 66, "{title}", "row", "ink", "center", lines=2, line_height=19, angle=-4,
             **{"if": "has_track"}),
        text(318, 280, 140, 22, "TOO QUIET!", "head", "ink", "center", angle=-4, **{"if": "!has_track"}),
        rect(292, 6, 182, 28, "ink"), rect(295, 9, 176, 22, "yellow"), *signs(464, 9),
        rows(14, 18, 260, 6, 54, "home"),
    ]


def title_strip(value="{screen}"):
    return [rect(0, 0, 480, 38, "ink"), rect(0, 0, 480, 34, "yellow"),
            text(14, 0, 280, 34, value, "title", "ink", scroll=True), *signs(470, 6)]


def plain_list():
    return [*backdrop(), rect(8, 44, 464, 310, "ink"), rect(12, 48, 456, 302, "paper"), *title_strip(),
            *menu(12, 50, 456, 42, "row", 7, 6,
                  text(24, 308, 432, 0, "{status}", "small", "ink", lines=2, line_height=17),
                  {"x": 450, "w": 4, "track": "dust", "thumb": "red"}),
            nothing_here(60, 120, 360, "title", "row", muted="ink", action="red")]


def one_issue():
    inside = [art(4, 60, 252, "row"), rect(4, 4, 252, 56, "red"),
              text(12, 6, 236, 54, "{label}", "title", "yellow", "center")]
    row = [panel(26, 14, 260, 316, "red", *inside, angle=-3),
           image(296, 60, 178, 134, "burst_one"),
           text(306, 60, 158, 134, "BY {detail}", "head", "paper", "center", angle=-7)]
    return [*backdrop("yellow"),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            caption(324, 230, 132, 32, "NO. {position}", "head", "paper", align="center"),
            text(324, 270, 132, 40, "COLLECT 'EM ALL", "row", "ink", "center")]


def page():
    return [*backdrop(), rect(8, 44, 464, 310, "ink"), rect(12, 48, 456, 302, "paper"), *title_strip(),
            text(24, 52, 432, 28, "{page_title}", "head", "red"),
            text(24, 80, 432, 0, "{page_body}", "small", "ink", lines=3, line_height=18),
            facts(24, 138, 432, 4, 24, "small", line="dust"),
            rows(12, 238, 456, 2, 40, "row", **{"if": "has_facts"}),
            rows(12, 138, 456, 4, 42, "row", **{"if": "!has_facts"}),
            text(24, 318, 432, 0, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"})]


def menu_bubble():
    return [rect(0, 0, 480, 360, "scrim/55"), rect(52, 24, 376, 312, "ink"), rect(56, 28, 368, 304, "paper"),
            rect(56, 28, 368, 40, "yellow", **{"if": "!danger"}), rect(56, 28, 368, 40, "red", **{"if": "danger"}),
            rect(56, 68, 368, 4, "ink"),
            text(68, 28, 344, 40, "{sheet_title}", "title", "ink", "center", **{"if": "!danger"}),
            text(68, 28, 344, 40, "{sheet_title}", "title", "paper", "center", **{"if": "danger"}),
            text(68, 76, 344, 0, "{sheet_body}", "small", "ink", "center", lines=2, line_height=18),
            rows(60, 118, 360, 5, 42, "choice", "sheet")]


def build(fonts):
    font = fonts / "bangers/Bangers-Regular.ttf"
    skin = Skin(
        "comic", "Comic", "Tilted panels, speech bubbles and halftone dots; the volume grows into a shout.",
        ["cute", "light"],
        {"bg": PAPER, "text": INK, "muted": "#5C5661", "dim": "#827B86", "accent": RED, "track": "#D9D3C2",
         "sheet": PAPER, "danger": RED, "success": "#1F8A4C", "warning": "#C77700", "glass": INK},
        {"title": ("Bangers", 28), "head": ("Bangers", 20), "row": ("ComicNeue", 17), "small": ("ComicNeue", 14)},
        colors={"ink": INK, "yellow": YELLOW, "red": RED, "sky": SKY, "paper": PAPER, "dust": "#D9D3C2"},
        images={"halftone": halftone(240, 180, "#14121630"), "bubble": bubble(), "banner": ragged(YELLOW),
                "burst": sheet([star(136, 82, 13, 0.72, 0, RED), star(136, 82, 13, 0.76, 0.24, RED)]),
                "hush": star(136, 82, 15, 0.84, 0.1, PAPER), "burst_one": star(178, 134, 14, 0.76, 0.1, RED),
                "dots": dots("#FF7A3C", RED), "loud": loud(font, True), "quiet": loud(font, False)})
    banner = lambda w, h: [image(2, 0, w - 4, h, "banner", slice=[20, 6, 20, 6])]
    skin.rows("row", Row(456, 42, x=24, right=36, detail="small", art=34, art_x=22, detail_w=150, mark="red", fmark="ink",
                         fmuted="ink", focused_behind=banner(452, 42)))
    skin.rows("home", Row(260, 54, x=12, right=8, font="title", label_only=True, fg="paper", ffg="ink", shift=14,
                          text={"case": "upper"}, focused_text={"angle": -3, "scroll": False},
                          focused_behind=[image(0, 0, 252, 54, "banner", slice=[20, 6, 20, 6], angle=-3)]))
    skin.rows("choice", Row(360, 42, x=24, right=36, detail="small", detail_w=90, fmuted="ink", mark="red",
                            focused_behind=banner(360, 42)))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": one_issue(),
        "sheet": menu_bubble(),
        "toast": [image(40, 270, 400, 74, "bubble", slice=[34, 60, 26, 9], **{"if": "!error"}),
                  text(88, 274, 334, 64, "{message}", "row", "ink", "center", lines=2, line_height=20,
                       **{"if": "!error"}),
                  caption(50, 280, 380, 56, "{message}", "row", "red", align="center", lines=2, line_height=20,
                          **{"if": "error"})],
        "volume": [rect(38, 246, 404, 98, "ink"), rect(42, 250, 396, 90, "paper"), image(54, 256, 372, 78, "quiet"),
                   bar(54, 256, 372, 78, "volume", track="paper/0", fill_image="loud", fill_mode="reveal")],
        "scrub": [rect(146, 226, 334, 94, "ink"), rect(150, 230, 330, 86, "yellow"),
                  rect(158, 238, 308, 30, "ink"),
                  bar(162, 242, 300, 22, "progress", track="paper", fill_image="dots", fill_mode="tile", radius=0),
                  text(162, 274, 150, 34, "{elapsed}", "title", "red"),
                  text(312, 274, 150, 34, "OF {duration}", "head", "ink", "right")],
        "keyboard": [native(), *title_strip("{sheet_title}")],
    }
    return skin
