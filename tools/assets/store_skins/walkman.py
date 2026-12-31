"""Tangerine: the fruit. Peel, pith and juicy slices, one more for every tenth of the song."""
import math
import random

from PIL import Image, ImageDraw

from kit import (SCALE, Row, Skin, art, bar, draw, facts, group, icon, image, indicators, menu, native, nothing_here,
                 output, rect, rgba, rows, small, text)

PEEL, DEEP, PITH, JUICE, INK, LEAF = "#FF9020", "#E8640A", "#FFF4DE", "#FFB03A", "#431A02", "#2E7D3A"


def peel():
    """The skin of the fruit: light from above, and pores."""
    s, dice = 2, random.Random(5)
    im = Image.new("RGBA", (480 * s, 360 * s), rgba(PEEL))
    d = ImageDraw.Draw(im)
    for y in range(360 * s):
        t = y / (360 * s)
        d.line([(0, y), (480 * s, y)], fill=(255, round(158 - 26 * t), round(42 - 20 * t), 255))
    for _ in range(900):
        x, y, r = dice.uniform(0, 480), dice.uniform(0, 360), dice.uniform(0.7, 1.5)
        d.ellipse([(x - r) * s, (y - r) * s, (x + r) * s, (y + r) * s], fill=rgba("#F07E14"))
        d.ellipse([(x - r * 0.4) * s, (y + r * 0.5) * s, (x + r * 0.6) * s, (y + r * 1.2) * s], fill=rgba("#FFB45C"))
    return im.resize((480, 360), Image.Resampling.LANCZOS)


def cut(d, s, cx, cy, r, start, end, count, juicy=True):
    """A cut fruit: peel, pith, and its segments from `start` to `end` degrees."""
    disc = lambda q, c: d.pieslice([(cx - q) * s, (cy - q) * s, (cx + q) * s, (cy + q) * s], start, end, fill=rgba(c))
    disc(r, DEEP if juicy else "#E9CFA6")
    disc(r * 0.93, PITH if juicy else "#FBEBCD")
    step = (end - start) / count
    for i in range(count):
        a, b = math.radians(start + i * step), math.radians(start + (i + 1) * step)
        m, gap = (a + b) / 2, r * 0.035
        ox, oy = cx + gap / math.sin(step / 2 * math.pi / 180) * math.cos(m), cy + gap / math.sin(
            step / 2 * math.pi / 180) * math.sin(m)
        points = [(ox * s, oy * s)]
        for k in range(17):
            q = a + (b - a) * (0.1 + 0.8 * k / 16)
            edge = r * (0.86 - 0.05 * abs(k - 8) ** 3 / 512)
            points.append(((cx + edge * math.cos(q)) * s, (cy + edge * math.sin(q)) * s))
        d.polygon(points, fill=rgba(JUICE if juicy else "#F3DDB8"))
        if juicy:
            for k in range(5):
                q = a + (b - a) * (0.25 + 0.125 * k)
                near, far = r * (0.45 + 0.07 * (k % 2)), r * (0.7 + 0.05 * (k % 3))
                d.line([((cx + near * math.cos(q)) * s, (cy + near * math.sin(q)) * s),
                        ((cx + far * math.cos(q)) * s, (cy + far * math.sin(q)) * s)],
                       fill=rgba("#FF9A1E"), width=max(1, round(r * 0.018 * s)))


def big_slice():
    return draw(196, 340, lambda d, s: cut(d, s, 176, 170, 168, 0, 360, 10))


def slices(juicy):
    """Ten half slices in a row."""
    def paint(d, s):
        for i in range(10):
            cut(d, s, 22 + i * 43.5, 5, 20, 0, 180, 5, juicy)
    return draw(436, 28, paint)


def leaf():
    def paint(d, s):
        d.line([(8 * s, 50 * s), (16 * s, 30 * s)], fill=rgba("#6B4A1E"), width=5 * s)
        top = [(14 + 58 * t, 32 - 26 * math.sin(math.pi * t) - 10 * t) for t in (k / 30 for k in range(31))]
        low = [(14 + 58 * t, 32 + 10 * math.sin(math.pi * t) - 10 * t) for t in (k / 30 for k in range(30, -1, -1))]
        d.polygon([(x * s, y * s) for x, y in top + low], fill=rgba(LEAF))
        d.line([(14 * s, 32 * s), (68 * s, 22 * s)], fill=rgba("#7CC47F"), width=round(1.6 * s))
        for k in range(1, 5):
            x, y = 14 + 11 * k, 32 - 2 * k
            d.line([(x * s, y * s), ((x + 8) * s, (y - 9) * s)], fill=rgba("#58A65E"), width=s)
            d.line([(x * s, y * s), ((x + 8) * s, (y + 4) * s)], fill=rgba("#58A65E"), width=s)
    return draw(76, 54, paint)


def rim():
    """The peel round a cover: wide enough to hide the cover's own square corners."""
    def paint(d, s):
        d.rounded_rectangle([0, 0, 80 * s - 1, 80 * s - 1], 34 * s, fill=rgba(DEEP))
        d.rounded_rectangle([10 * s, 10 * s, 70 * s - 1, 70 * s - 1], 24 * s, fill=(0, 0, 0, 0))
    return draw(80, 80, paint)


def sticker():
    """The small oval label from the shop."""
    def paint(d, s):
        d.ellipse([0, 0, 92 * s, 64 * s], fill=rgba(PITH))
        d.ellipse([3 * s, 3 * s, 89 * s, 61 * s], outline=rgba(LEAF), width=2 * s)
    return draw(92, 64, paint)


def juice_glass(full):
    def paint(d, s):
        shape = [(8, 6), (92, 6), (82, 196), (18, 196)]
        if full:
            d.polygon([(12 * s, 10 * s), (88 * s, 10 * s), (78.5 * s, 190 * s), (21.5 * s, 190 * s)], fill=rgba("#FF9A1E"))
            for x, y, r in ((34, 60, 4), (60, 100, 3), (44, 140, 5), (66, 40, 3), (56, 168, 3), (30, 110, 2.5)):
                d.ellipse([(x - r) * s, (y - r) * s, (x + r) * s, (y + r) * s], fill=rgba("#FFC267"))
        else:
            d.polygon([(x * s, y * s) for x, y in shape], fill=rgba("#FFFFFF"))
            d.line([(92 * s, 6 * s), (82 * s, 196 * s), (18 * s, 196 * s), (8 * s, 6 * s)], fill=rgba("#C9A874"),
                   width=4 * s, joint="curve")
    return draw(100, 200, paint)


def signs(x=462, y=10, color="ink"):
    return [text(x - 74, y, 74, 20, "{clock}", "small", color, "right"), indicators(x - 78, y + 3, 14, color, color),
            text(x - 194, y, 50, 20, "{battery}%", "small", color, "right")]


def slice_bar(y, value):
    return [image(22, y, 436, 28, "slices_off"),
            bar(22, y, 436, 28, value, track="pith/0", fill_image="slices_on", fill_mode="reveal")]


def fruit(x, y, size, source="current", **more):
    """The cover as the fruit, with its leaf."""
    return [art(x, y, size, source, radius=0, **more),
            image(x - 10, y - 10, size + 20, size + 20, "rim", slice=[36, 36, 36, 36], **more), image(x + size // 2 - 12, y - 42, 76, 54, "leaf", **more)]


def now_playing():
    return [
        image(0, 0, 480, 360, "peel"), *signs(200, 10),
        text(24, 46, 232, 0, "{title}", "title", "ink", lines=3, line_height=35),
        text(24, 156, 232, 24, "{artist}", "row", "ink", scroll=True),
        text(24, 180, 232, 22, "{album}", "small", "ink", scroll=True, **{"if": "!live"}),
        text(24, 180, 232, 22, "{station}", "small", "ink", scroll=True, **{"if": "live"}),
        icon(24, 210, 18, "shuffle", "ink", **{"if": "shuffle"}),
        icon(52, 210, 18, "repeat_mode", "ink", **{"if": "repeat"}),
        icon(80, 210, 18, "heart", "ink", **{"if": "favorite"}),
        *fruit(276, 46, 178), rect(0, 254, 480, 106, "pith"), rect(0, 250, 480, 4, "deep"),
        group("!live", *slice_bar(272, "progress"), text(22, 304, 100, 22, "{elapsed}", "small", "ink"),
              text(358, 304, 100, 22, "{remaining}", "small", "ink", "right"),
              text(140, 304, 200, 22, "{queue_index} of {queue_length}", "small", "leaf", "center")),
        group("live", image(22, 272, 436, 28, "slices_on"), text(22, 304, 436, 22, "Fresh from the air", "small", "leaf",
                                                                "center")),
        *output(22, 330, 436, 22, "small", "ink", "center")]


def home():
    return [image(0, 0, 480, 360, "peel"), image(284, 10, 196, 340, "slice"), rows(0, 26, 300, 6, 48, "home"),
            rect(300, 296, 164, 48, "pith", radius=24, **{"if": "has_track"}),
            text(316, 300, 132, 22, "{title}", "small", "ink", "center", scroll=True, **{"if": "has_track"}),
            text(316, 320, 132, 20, "{artist}", "small", "leaf", "center", **{"if": "has_track"}),
            text(24, 332, 120, 20, "{date}", "small", "ink"), text(24, 6, 60, 20, "{clock}", "small", "ink"),
            text(90, 6, 50, 20, "{battery}%", "small", "ink"), indicators(208, 9, 14, "ink", "ink")]


def heading():
    return [rect(0, 0, 480, 360, "pith"), image(0, 0, 480, 42, "peel_top"), rect(0, 42, 480, 3, "deep"),
            text(20, 3, 250, 38, "{screen}", "head", "ink", scroll=True), *signs(462, 12)]


def plain_list():
    return [*heading(), *menu(0, 50, 480, 43, "row", 7, 6,
                              text(24, 314, 432, 0, "{status}", "small", "muted", lines=2, line_height=18),
                              {"x": 471, "w": 5, "track": "#F1DDB9", "thumb": "peel"}),
            nothing_here(60, 130, 360, "head", "small", action="leaf")]


def crate():
    """Every album is a fruit with a sticker on it."""
    row = [*fruit(28, 66, 226, "row"),
           text(284, 62, 180, 0, "{label}", "title", "ink", lines=4, line_height=35),
           text(284, 208, 180, 0, "{detail}", "row", "ink", lines=2, line_height=24)]
    return [image(0, 0, 480, 360, "peel"),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            image(204, 256, 92, 64, "sticker", angle=-10), text(204, 268, 92, 20, "No.", "small", "leaf", "center", angle=-10,
                                                               origin=[250, 288]),
            text(204, 285, 92, 20, "{position}", "small", "ink", "center", angle=-10, origin=[250, 288]),
            *signs(462, 10)]


def page():
    return [*heading(), text(24, 50, 432, 28, "{page_title}", "row"),
            text(24, 78, 432, 0, "{page_body}", "small", "muted", lines=3, line_height=18),
            facts(24, 138, 432, 4, 25, "small", line="deep/30"), rows(0, 240, 480, 2, 41, "row", **{"if": "has_facts"}),
            rows(0, 138, 480, 4, 43, "row", **{"if": "!has_facts"}),
            text(24, 324, 432, 0, "{status}", "small", "muted", lines=2, line_height=17, **{"if": "has_status"})]


def label():
    return [rect(0, 0, 480, 360, "scrim/55"), rect(64, 20, 352, 324, "deep", radius=32),
            rect(70, 26, 340, 312, "pith", radius=28), image(330, 0, 76, 54, "leaf"),
            text(94, 34, 250, 34, "{sheet_title}", "head", "ink", **{"if": "!danger"}),
            text(94, 34, 250, 34, "{sheet_title}", "head", "danger", **{"if": "danger"}),
            text(94, 70, 292, 0, "{sheet_body}", "small", "muted", lines=2, line_height=18),
            rows(78, 112, 324, 5, 43, "choice", "sheet")]


def build():
    ground = peel()
    skin = Skin(
        "walkman", "Tangerine", "Bright peel and juicy slices: one more is ripe for every tenth of the song.",
        ["cute", "light"],
        {"bg": PITH, "text": INK, "muted": "#7A4A22", "dim": "#8F6238", "accent": "#B84A00", "track": "#F1DDB9",
         "sheet": PITH, "glass": INK, "scrim": "#2A1000", "danger": "#B3200E", "success": LEAF, "warning": "#8A5200"},
        {"title": ("Lilita", 33), "head": ("Lilita", 25), "row": ("Nunito", 19), "small": ("Nunito", 15)},
        colors={"ink": INK, "pith": PITH, "deep": DEEP, "peel": PEEL, "leaf": "#23672E", "white": "#FFFFFF"},
        images={"peel": ground, "peel_top": ground.crop((0, 0, 480, 42)), "slice": big_slice(),
                "slices_on": slices(True), "slices_off": slices(False), "leaf": leaf(), "rim": rim(), "sticker": sticker(),
                "glass_empty": juice_glass(False), "glass_full": juice_glass(True)},
        cover_shape="rounded", version="2.0", shipped=True)
    pill = lambda x, w, h, c: [rect(x, 2, w, h - 4, c, radius=(h - 4) // 2)]
    skin.rows("row", Row(462, 43, x=30, right=34, detail="small", art=33, art_x=26, art_look={"radius": 0}, detail_w=170,
                         ffg="ink", fmuted="ink", fmark="ink", focused_behind=pill(12, 450, 43, "peel")))
    skin.rows("home", Row(300, 48, x=26, right=10, font="title", label_only=True, fg="ink", ffg="ink", shift=16,
                          focused_behind=[rect(8, 1, 268, 46, "pith", radius=23)]))
    skin.rows("choice", Row(324, 43, x=24, detail="small", detail_w=90, ffg="ink", fmuted="ink", fmark="ink",
                            focused_behind=pill(6, 312, 43, "peel")))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": crate(),
        "sheet": label(),
        "toast": [rect(40, 288, 400, 54, "leaf", radius=27, **{"if": "!error"}),
                  rect(40, 288, 400, 54, "danger", radius=27, **{"if": "error"}),
                  text(66, 288, 348, 54, "{message}", "small", "white", "center", lines=2, line_height=19)],
        "volume": [rect(318, 56, 146, 290, "deep", radius=30), rect(323, 61, 136, 280, "pith", radius=26),
                   image(341, 76, 100, 200, "glass_empty"),
                   bar(341, 76, 100, 200, "volume", vertical=True, track="pith/0", fill_image="glass_full",
                       fill_mode="reveal"),
                   text(323, 286, 136, 44, "{volume}", "title", "ink", "center")],
        "scrub": [rect(0, 214, 480, 146, "pith"), rect(0, 210, 480, 4, "deep"),
                  text(24, 224, 220, 46, "{elapsed}", "title", "ink"),
                  text(236, 224, 220, 46, "of {duration}", "row", "leaf", "right"), *slice_bar(288, "progress")],
        "keyboard": [native(), image(0, 0, 480, 34, "peel_top"), text(20, 1, 250, 32, "{sheet_title}", "head", "ink"),
                     *signs(462, 7)],
    }
    return skin
