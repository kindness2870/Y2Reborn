"""Night Garden: the cover is the moon; the garden wakes with the music and sleeps when it stops."""
import math
import random

from PIL import Image, ImageDraw, ImageFilter

from kit import (SCALE, Row, Skin, art, bar, draw, facts, group, icon, image, indicators, menu, mix, native,
                 nothing_here, output, rect, rgba, rows, sheet, small, text)

SKY_TOP, SKY_LOW, CREAM, GOLD = "#0B1238", "#3B3F86", "#FFF3D6", "#FFD778"
MOON = (366, 98, 66)      # centre and radius of the hole in the sky


def hill(d, s, base, height, wave, shift, colour):
    points = [(0, 360 * s)]
    for x in range(0, 484, 4):
        y = base - height * math.sin((x + shift) / wave) - height * 0.4 * math.sin((x + shift) / wave * 2.3)
        points.append((x * s, y * s))
    d.polygon([*points, (480 * s, 360 * s)], fill=rgba(colour))


def garden():
    """The night sky with a hole for the moon, three hills and the grass in front."""
    s, dice = SCALE, random.Random(11)
    im = Image.new("RGBA", (480 * s, 360 * s))
    d = ImageDraw.Draw(im)
    for y in range(360 * s):
        d.line([(0, y), (480 * s, y)], fill=mix(SKY_TOP, SKY_LOW, min(1, y / (290 * s))))
    cx, cy, r = MOON
    halo = Image.new("L", im.size)
    ImageDraw.Draw(halo).ellipse([(cx - r - 16) * s, (cy - r - 16) * s, (cx + r + 16) * s, (cy + r + 16) * s], fill=120)
    im.paste(Image.new("RGBA", im.size, rgba(GOLD)), mask=halo.filter(ImageFilter.GaussianBlur(16 * s)))
    d = ImageDraw.Draw(im)
    for _ in range(150):
        x, y, size = dice.uniform(4, 476), dice.uniform(4, 220), dice.choice((0.6, 0.6, 0.9, 1.3))
        behind_words = 15 < x < 285 and 36 < y < 220 and dice.random() < 0.85
        if math.hypot(x - cx, y - cy) > r + 14 and not behind_words:
            d.ellipse([(x - size) * s, (y - size) * s, (x + size) * s, (y + size) * s],
                      fill=mix(SKY_LOW, CREAM, dice.uniform(0.45, 1)))
    hill(d, s, 262, 16, 74, 40, "#2B3373")
    hill(d, s, 284, 13, 58, 210, "#1E2A5C")
    hill(d, s, 310, 8, 90, 120, "#142148")
    for _ in range(170):
        x, h, lean = dice.uniform(0, 480), dice.uniform(8, 26), dice.uniform(-7, 7)
        d.polygon([((x - 1.6) * s, 360 * s), ((x + lean) * s, (346 - h) * s), ((x + 1.6) * s, 360 * s)],
                  fill=rgba("#0C1734"))
    d.rectangle([0, 344 * s, 480 * s, 360 * s], fill=rgba("#0C1734"))
    d.ellipse([(cx - r) * s, (cy - r) * s, (cx + r) * s, (cy + r) * s], fill=(0, 0, 0, 0))
    return small(im, 480, 360)


def vine(grown):
    """The song as a vine that grows and blossoms along the way."""
    stem, leaf = ("#8FD694", "#5DB075") if grown else ("#31427A", "#31427A")
    petals = ("#FF9EC4", GOLD, "#C6A6FF", "#FF9E7A")
    def paint(d, s):
        y = lambda x: 23 + 5 * math.sin(x / 21)
        for x in range(0, 432):
            d.ellipse([(x - 1.3) * s, (y(x) - 1.3) * s, (x + 1.3) * s, (y(x) + 1.3) * s], fill=rgba(stem))
        for i, x in enumerate(range(14, 424, 27)):
            up = -1 if i % 2 else 1
            tip = (x + 11, y(x) + up * 10)
            d.polygon([(x * s, y(x) * s), ((x + 9) * s, (y(x) + up * 2) * s), (tip[0] * s, tip[1] * s),
                       ((x + 2) * s, (y(x) + up * 7) * s)], fill=rgba(leaf))
            if i % 2 == 0:
                fx, fy = x + 15, y(x + 15) - 8
                for k in range(5):
                    a = k * math.tau / 5
                    px, py = fx + 4 * math.cos(a), fy + 4 * math.sin(a)
                    d.ellipse([(px - 3) * s, (py - 3) * s, (px + 3) * s, (py + 3) * s],
                              fill=rgba(petals[i // 2 % 4] if grown else leaf))
                d.ellipse([(fx - 2) * s, (fy - 2) * s, (fx + 2) * s, (fy + 2) * s], fill=rgba(CREAM if grown else leaf))
    return draw(436, 42, paint)


def fireflies():
    dice = random.Random(4)
    flies = [(dice.uniform(12, 108), dice.uniform(12, 68), dice.uniform(0, math.tau)) for _ in range(7)]
    frames = []
    for i in range(4):
        im = Image.new("RGBA", (120, 80))
        px = im.load()
        for x, y, phase in flies:
            a = i / 4 * math.tau + phase
            fx, fy, light = x + 3 * math.cos(a), y + 3 * math.sin(a), 0.35 + 0.65 * (0.5 + 0.5 * math.sin(a))
            for py in range(int(fy) - 8, int(fy) + 9):
                for qx in range(int(fx) - 8, int(fx) + 9):
                    if 0 <= qx < 120 and 0 <= py < 80:
                        near = max(0, 1 - math.hypot(qx - fx, py - fy) / 8)
                        alpha = round(255 * light * min(1, near ** 2.4 * 1.5))
                        if alpha > px[qx, py][3]:
                            px[qx, py] = (255, 236, 150, alpha)
        frames.append(im)
    return sheet(frames)


def cat_awake(blink, tail):
    fur, light = "#0A1230", "#28356E"
    def paint(d, s):
        e = lambda x0, y0, x1, y1, c: d.ellipse([x0 * s, y0 * s, x1 * s, y1 * s], fill=rgba(c))
        d.arc([44 * s, (28 - tail) * s, 78 * s, 66 * s], 280, 100, fill=rgba(fur), width=6 * s)
        e(20, 30, 58, 74, fur)
        e(16, 10, 50, 40, fur)
        d.polygon([(18 * s, 20 * s), (18 * s, 2 * s), (31 * s, 12 * s)], fill=rgba(fur))
        d.polygon([(48 * s, 20 * s), (48 * s, 2 * s), (35 * s, 12 * s)], fill=rgba(fur))
        for x in (24, 36):
            if blink:
                d.rectangle([x * s, 25 * s, (x + 6) * s, 26.2 * s], fill=rgba(GOLD))
            else:
                e(x, 21, x + 6.5, 28.5, GOLD)
                e(x + 2.2, 21.5, x + 4.2, 28, "#0A1230")
        d.polygon([(32 * s, 30 * s), (35 * s, 30 * s), (33.5 * s, 32 * s)], fill=rgba("#FF9EC4"))
        e(24, 66, 34, 74, light)
        e(38, 66, 48, 74, light)
    return draw(80, 74, paint)


def cat_asleep(breath):
    fur = "#0A1230"
    def paint(d, s):
        e = lambda x0, y0, x1, y1, c: d.ellipse([x0 * s, y0 * s, x1 * s, y1 * s], fill=rgba(c))
        e(12, 44 - breath, 72, 76, fur)
        e(4, 48, 36, 74, fur)
        d.polygon([(8 * s, 54 * s), (6 * s, 41 * s), (18 * s, 49 * s)], fill=rgba(fur))
        d.polygon([(32 * s, 54 * s), (32 * s, 41 * s), (21 * s, 49 * s)], fill=rgba(fur))
        for x in (11, 22):
            d.arc([x * s, 57 * s, (x + 7) * s, 63 * s], 10, 170, fill=rgba(GOLD), width=round(1.3 * s))
        for i, (x, y) in enumerate(((44, 28), (54, 16))):
            y -= breath * 2
            z = 5 + i * 3
            d.line([(x * s, y * s), ((x + z) * s, y * s), (x * s, (y + z) * s), ((x + z) * s, (y + z) * s)],
                   fill=rgba("#AEB6E8"), width=round(1.6 * s))
    return draw(80, 74, paint)


def lantern():
    """The highlighted row: warm light with soft ends."""
    im = Image.new("RGBA", (96 * 2, 40 * 2))
    ImageDraw.Draw(im).rounded_rectangle([8, 8, 183, 71], 30, fill=rgba(GOLD))
    soft = im.filter(ImageFilter.GaussianBlur(5))
    soft.putalpha(soft.getchannel("A").point(lambda v: v // 2))
    soft.alpha_composite(im)
    return small(soft, 96, 40)


def scene(cat=(392, 246)):
    cx, cy, r = MOON
    x, y = cat
    return [rect(cx - r - 2, cy - r - 2, 2 * r + 4, 2 * r + 4, "cream"),
            art(cx - r - 1, cy - r - 1, 2 * r + 2, **{"if": "has_art"}),
            image(0, 0, 480, 360, "garden"),
            image(x, y, 80, 74, "awake", frames=6, fps=2, **{"if": "playing"}),
            image(x, y, 80, 74, "asleep", frames=2, fps=0.7, **{"if": "!playing"}),
            image(200, 214, 180, 120, "flies", frames=4, fps=3, **{"if": "playing"})]


def signs(x=466, y=10):
    return [text(x - 60, y, 60, 18, "{clock}", "small", "cream", "right"),
            indicators(x - 58, y + 2, 13, "cream", "mint"),
            text(x - 170, y, 44, 18, "{battery}%", "small", "cream", "right")]


def now_playing():
    return [
        *scene((392, 220)),
        text(20, 10, 90, 18, "{clock}", "small", "cream"), text(76, 10, 50, 18, "{battery}%", "small", "haze"),
        indicators(196, 12, 13, "cream", "mint"),
        text(20, 52, 262, 96, "{title}", "title", lines=3, line_height=32),
        text(20, 154, 262, 24, "{artist}", "row", "gold", scroll=True),
        text(20, 178, 262, 20, "{album}", "small", "haze", scroll=True, **{"if": "!live"}),
        text(20, 178, 262, 20, "{station}", "small", "haze", scroll=True, **{"if": "live"}),
        *output(20, 202, 262, 18, "small", "haze"),
        icon(20, 232, 16, "heart", "rose", **{"if": "favorite"}),
        icon(44, 232, 16, "shuffle", "haze", **{"if": "shuffle"}),
        icon(68, 232, 16, "repeat_mode", "haze", **{"if": "repeat"}),
        group("!live", image(22, 288, 436, 42, "seedling"),
              bar(22, 288, 436, 42, "progress", track="cream/0", fill_image="vine", fill_mode="reveal"),
              text(22, 334, 90, 18, "{elapsed}", "small", "cream"),
              text(368, 334, 90, 18, "{remaining}", "small", "cream", "right"),
              text(140, 334, 200, 18, "{queue_index} of {queue_length}", "small", "haze", "center")),
        group("live", image(22, 288, 436, 42, "vine"), text(22, 334, 436, 18, "On the air", "small", "cream", "center")),
    ]


def home():
    return [*scene((386, 230)), *signs(270, 10), rows(8, 40, 270, 6, 44, "home"),
            text(290, 176, 154, 20, "{title}", "small", "cream", "center", scroll=True, **{"if": "has_track"}),
            text(290, 194, 154, 18, "{artist}", "small", "haze", "center", **{"if": "has_track"}),
            text(20, 330, 300, 20, "{date}", "small", "haze")]


def night():
    """The garden dimmed behind the lists, without the moon."""
    return [rect(296, 28, 140, 140, "sky"), image(0, 0, 480, 360, "garden"), rect(0, 0, 480, 360, "sky/72")]


def plain_list():
    return [*night(), text(18, 6, 260, 30, "{screen}", "head", "gold", scroll=True), *signs(),
            *menu(0, 42, 480, 39, "row", 8, 7,
                  text(20, 322, 440, 0, "{status}", "small", "haze", lines=2, line_height=16),
                  {"x": 474, "w": 3, "track": "sky", "thumb": "gold"}),
            nothing_here(60, 120, 360, "head", "small", muted="haze", action="gold")]


def moon_shelf():
    """Every album is a moon of its own."""
    cx, cy, r = MOON
    row = [rect(cx - r - 2, cy - r - 2, 2 * r + 4, 2 * r + 4, "cream"), art(cx - r - 1, cy - r - 1, 2 * r + 2, "row"),
           image(0, 0, 480, 360, "garden"),
           text(20, 70, 262, 100, "{label}", "title", lines=3, line_height=32),
           text(20, 180, 262, 24, "{detail}", "row", "gold")]
    return [{"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            image(392, 220, 80, 74, "awake", frames=6, fps=2, **{"if": "playing"}),
            image(392, 220, 80, 74, "asleep", **{"frames": 2, "fps": 0.7, "if": "!playing"}),
            text(20, 10, 200, 18, "{clock}", "small", "cream"),
            text(20, 334, 440, 18, "Moon {position}", "small", "haze")]


def page():
    return [*night(), text(18, 6, 260, 30, "{screen}", "head", "gold", scroll=True), *signs(),
            text(20, 42, 440, 28, "{page_title}", "row"),
            text(20, 70, 440, 0, "{page_body}", "small", "haze", lines=3, line_height=18),
            facts(20, 132, 440, 4, 25, "small", "haze", line="cream/14"),
            rows(0, 240, 480, 2, 39, "row", **{"if": "has_facts"}),
            rows(0, 132, 480, 4, 39, "row", **{"if": "!has_facts"}),
            text(20, 322, 440, 0, "{status}", "small", "haze", lines=2, line_height=16, **{"if": "has_status"})]


def menu_sheet():
    return [rect(0, 0, 480, 360, "scrim/55"), rect(74, 24, 332, 312, "dusk", radius=26),
            text(94, 34, 292, 32, "{sheet_title}", "head", "gold", "center", **{"if": "!danger"}),
            text(94, 34, 292, 32, "{sheet_title}", "head", "danger", "center", **{"if": "danger"}),
            text(94, 68, 292, 0, "{sheet_body}", "small", "haze", "center", lines=2, line_height=18),
            rows(84, 114, 312, 5, 41, "choice", "sheet")]


def build():
    awake = [cat_awake(i == 5, 5 * math.sin(i / 6 * math.tau)) for i in range(6)]
    skin = Skin(
        "night-garden", "Night Garden",
        "The cover is the moon over a garden that wakes with the music; a cat naps when you pause.",
        ["cute", "dark"],
        {"bg": SKY_TOP, "text": CREAM, "muted": "#AEB6E8", "dim": "#7C86C4", "accent": GOLD, "track": "#2B3373",
         "sheet": "#1A2358", "glass": CREAM, "danger": "#FF9E8A", "success": "#8FD694", "warning": GOLD},
        {"title": ("Fredoka", 29), "head": ("Fredoka", 23), "row": ("Fredoka", 18), "small": ("Fredoka", 14)},
        colors={"cream": CREAM, "gold": GOLD, "haze": "#B9C0EE", "sky": SKY_TOP, "dusk": "#1A2358", "rose": "#FF9EC4",
                "mint": "#8FD694", "night": "#141B47"},
        images={"garden": garden(), "vine": vine(True), "seedling": vine(False), "flies": fireflies(),
                "awake": sheet(awake), "asleep": sheet([cat_asleep(0), cat_asleep(2)]), "lantern": lantern()},
        cover_shape="rounded")
    glow = lambda x, w, h: [image(x, -3, w, h + 6, "lantern", slice=[22, 18, 22, 18])]
    lit = {"ffg": "night", "fmuted": "night", "fmark": "night"}
    skin.rows("row", Row(480, 39, x=24, detail="small", art=31, art_x=20, art_look={"radius": 15}, detail_w=170,
                         muted="haze", focused_behind=glow(4, 470, 39), **lit))
    skin.rows("home", Row(270, 44, x=20, right=10, font="head", label_only=True, ffg="night",
                          focused_behind=glow(0, 236, 44)))
    skin.rows("choice", Row(312, 41, x=24, detail="small", detail_w=90, muted="haze", focused_behind=glow(0, 312, 41),
                            **lit))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(),
        "cover_flow": moon_shelf(), "sheet": menu_sheet(),
        "toast": [rect(50, 290, 380, 50, "gold", radius=25, **{"if": "!error"}),
                  rect(50, 290, 380, 50, "danger", radius=25, **{"if": "error"}),
                  text(76, 294, 328, 42, "{message}", "small", "night", "center", lines=2, line_height=18)],
        "volume": [rect(12, 262, 456, 84, "dusk", radius=26), text(34, 268, 200, 22, "Volume", "row", "gold"),
                   text(386, 268, 60, 22, "{volume}", "row", "cream", "right"), image(22, 294, 436, 42, "seedling"),
                   bar(22, 294, 436, 42, "volume", track="cream/0", fill_image="vine", fill_mode="reveal")],
        "scrub": [rect(0, 236, 480, 124, "sky/80"), text(22, 244, 300, 40, "{elapsed}", "title", "gold"),
                  text(258, 244, 200, 40, "of {duration}", "row", "haze", "right"), image(22, 290, 436, 42, "seedling"),
                  bar(22, 290, 436, 42, "progress", track="cream/0", fill_image="vine", fill_mode="reveal")],
        "keyboard": [native(), rect(0, 0, 480, 34, "sky"), text(18, 2, 260, 30, "{sheet_title}", "head", "gold"),
                     *signs(466, 8)],
    }
    return skin
