"""Stray: one bit, one cat. A rooftop at night in white on black; the cat walks the roof ridge as the song plays."""
import random

from PIL import Image

from kit import (Row, Skin, art, bar, facts, group, icon, image, indicators, menu, native, nothing_here, output, rect,
                 rows, sheet, text)

INK, NIGHT = "#F4F4EC", "#000000"
WHITE, NONE, BLACK = (244, 244, 236, 255), (0, 0, 0, 0), (0, 0, 0, 255)

# '#' is ink, 'o' black, '.' nothing.
WALK = ("...................#...#",
        ".#.................##.##",
        "#..................#####",
        "#..................#o#o#",
        "#..................#####",
        "##................####.",
        ".#################.###..",
        "..###################...",
        "..##################....",
        "..#################.....",
        "..#################.....",
        "..####.######.#####.....")
LEGS = (("..##...##...##..##......", ".##....##...##...##.....", ".#......#....#....#....."),
        ("...##.##....##.##.......", "....###......###........", "....#.#......#.#........"))
SIT = ("....#.......#...........",
       "....##.....##...........",
       "....#########...........",
       "...###########..........",
       "...##oo###oo##..........",
       "...##oo###oo##..........",
       "...#####o#####..........",
       "....#########...........",
       ".....#######............",
       "....#########...........",
       "...###########..........",
       "...############.........",
       "..#############.........",
       "..#############.........",
       "..##############........",
       "..##############........",
       "..##############........",
       "..##o###o###o###........",
       "..##o###o###o###........")
TAILS = ((16, 18), (17, 18), (18, 17), (19, 16), (19, 15), (19, 14), (18, 13)), \
        ((16, 18), (17, 18), (18, 18), (19, 18), (20, 17), (21, 16), (21, 15)), \
        ((16, 18), (17, 18), (18, 18), (19, 18), (20, 18), (21, 18), (22, 17))
SLEEP = ("...............#...#....",
         "......#######..##.##....",
         "....###########.####....",
         "...#################....",
         "..##############o#o##...",
         ".####################...",
         ".###o################...",
         "##.##oooooooo#######....",
         "##..###############.....",
         ".#################......")


def bitmap(lines, scale, w=None, h=None, dots=()):
    w, h = w or len(lines[0]), h or len(lines)
    im = Image.new("RGBA", (w, h), NONE)
    top = h - len(lines)
    for y, line in enumerate(lines):
        for x, c in enumerate(line[:w]):
            if c != ".":
                im.putpixel((x, top + y), WHITE if c == "#" else BLACK)
    for x, y in dots:
        im.putpixel((x, y), WHITE)
        im.putpixel((x, y - 1), WHITE)
    lit = {(x, y) for x in range(w) for y in range(h) if im.getpixel((x, y)) == WHITE}
    for x, y in {(x + a, y + b) for x, y in lit for a in (-1, 0, 1) for b in (-1, 0, 1)} - lit:
        if 0 <= x < w and 0 <= y < h:
            im.putpixel((x, y), BLACK)  # a dark rim, so that it stands out from the houses
    return im.resize((w * scale, h * scale), Image.Resampling.NEAREST)


def walking(scale, step):
    return bitmap(WALK + LEGS[step], scale)


def sitting(scale):
    """The tail sways: up, half, down, half."""
    return sheet([bitmap(SIT, scale, dots=TAILS[i]) for i in (0, 0, 1, 2, 2, 1)])


def shade(im, box, light):
    """Ordered dither: `light(x, y)` from 0 to 1 decides how many dots are lit."""
    order = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
    for y in range(box[1], box[3]):
        for x in range(box[0], box[2]):
            if light(x, y) * 16 > order[y % 4][x % 4]:
                im.putpixel((x, y), WHITE)


def sky(w, h, moon, stars, seed):
    """Stars, a dithered moon and its glow; drawn at half size, so that every dot is a square."""
    im = Image.new("RGBA", (w // 2, h // 2), BLACK)
    dice = random.Random(seed)
    for _ in range(stars):
        im.putpixel((dice.randrange(w // 2), dice.randrange(h // 2)), WHITE)
    if moon:
        cx, cy, r = moon

        def light(x, y):
            d = ((x - cx) ** 2 + (y - cy) ** 2) ** 0.5
            if d > r:
                return max(0.0, 0.2 - (d - r) / r * 0.5)
            craters = ((-0.3, -0.25, 0.24), (0.32, 0.12, 0.3), (-0.12, 0.45, 0.18))
            dark = any((x - cx - a * r) ** 2 + (y - cy - b * r) ** 2 < (c * r) ** 2 for a, b, c in craters)
            return (0.62 if dark else 1.0) - max(0.0, (x - cx) / r) * 0.35
        shade(im, (max(0, cx - 2 * r), max(0, cy - 2 * r), min(w // 2, cx + 2 * r), min(h // 2, cy + 2 * r)), light)
    return im.resize((w, h), Image.Resampling.NEAREST)


def roof(w, h, seed):
    """Roof tiles under the ridge, fading into the dark, with a chimney of the neighbour's now and then."""
    im = Image.new("RGBA", (w // 2, h // 2), BLACK)
    for y in range(h // 2):
        row, left = divmod(y, 8)
        for x in range(w // 2):
            across = (x + (row % 2) * 8) % 16
            edge = left == 7 - (2 if across in (0, 15) else 1 if across in (1, 14) else 0)
            if edge and (row < 2 or (x + y) % (row * 2 - 1) == 0) or (y < 1):
                im.putpixel((x, y), WHITE)
    return im.resize((w, h), Image.Resampling.NEAREST)


def city(w, h, seed):
    """Houses far away: dithered walls, lit windows."""
    im = Image.new("RGBA", (w // 2, h // 2), NONE)
    dice = random.Random(seed)
    x = 0
    while x < w // 2:
        wide, tall = dice.randrange(14, 30), dice.randrange(h // 6, h // 2 - 2)
        right, top = min(w // 2, x + wide), h // 2 - tall
        for px in range(x, right):
            for py in range(top, h // 2):
                im.putpixel((px, py), WHITE if py == top or (px + py) % 2 == 0 and py % 4 == 0 else BLACK)
        for wx in range(x + 3, right - 4, 5):
            for wy in range(top + 4, h // 2 - 3, 6):
                if dice.random() < 0.45:
                    for dx in range(2):
                        for dy in range(3):
                            im.putpixel((wx + dx, wy + dy), WHITE)
        if dice.random() < 0.5 and top > 6 and x + 6 < w // 2:
            for py in range(top - 6, top):
                im.putpixel((x + 5, py), WHITE)
        x = right
    return im.resize((w, h), Image.Resampling.NEAREST)


def checker(w, h, cell=2):
    """Black dots over something light: one bit's grey."""
    im = Image.new("RGBA", (w // cell, h // cell), NONE)
    for y in range(h // cell):
        for x in range(w // cell):
            if (x + y) % 2:
                im.putpixel((x, y), BLACK)
    return im.resize((w, h), Image.Resampling.NEAREST)


def tip(cat, w=120, h=44):
    """The cat at the end of what has been played; the rest of the bar is see-through."""
    im = Image.new("RGBA", (w, h), NONE)
    im.alpha_composite(cat, (w - cat.width, h - cat.height))
    return im


def tiled(name, w, h, down, across=2, top=0):
    """A repeating pattern from one small picture."""
    return [image(i * w, top + j * h, w, h, name) for j in range(down) for i in range(across)]


def framed(x, y, size, source="current", **more):
    """A cover as a poster: a white rim with clipped corners."""
    return [rect(x - 6, y - 4, size + 12, size + 8, "ink", **more), rect(x - 4, y - 6, size + 8, size + 12, "ink", **more),
            rect(x - 2, y - 2, size + 4, size + 4, "night", **more), art(x, y, size, source, **more)]


def tag(x, y, w, cond, name):
    return group(cond, rect(x, y, w, 16, "ink"), text(x, y, w, 16, name, "tiny", "night", "center"))


def signs(x=462, y=12):
    return [text(x - 70, y, 70, 18, "{clock}", "small", "ink", "right"), indicators(x - 78, y + 1, 16, "ink", "ink"),
            text(x - 200, y, 48, 18, "{battery}%", "small", "ink", "right")]


def ridge(y, value, walks="playing", rests="!playing"):
    """The cat, `value` of the way across. The bar starts outside the screen: a cat narrower than itself is never
    seen, it walks in from the left."""
    look = {"track": "night/0", "slice": [0, 0, 74, 0]}
    return [bar(-58, y - 44, 522, 44, value, fill_image="cat_walks", **look, **{"if": walks}),
            bar(-58, y - 44, 522, 44, value, fill_image="cat_sits", **look, **{"if": rests})]


def now_playing():
    return [
        *tiled("night_sky", 240, 210, 1), image(0, 200, 480, 70, "houses"), image(0, 268, 480, 92, "roof"),
        rect(172, 8, 308, 140, "night"), *framed(24, 22, 132),
        text(180, 14, 200, 16, "{queue_index} OF {queue_length}", "tiny", "ink", **{"if": "!live"}),
        text(180, 14, 200, 16, "ON THE AIR", "tiny", "ink", **{"if": "live"}),
        text(180, 32, 284, 36, "{title}", "title", "ink", scroll=True),
        text(180, 68, 284, 26, "{artist}", "row", "ink", scroll=True),
        text(180, 95, 284, 22, "{album}", "small", "soft", scroll=True, **{"if": "!live"}),
        text(180, 95, 284, 22, "{station}", "small", "soft", scroll=True, **{"if": "live"}),
        tag(180, 126, 62, "shuffle", "SHUFFLE"), tag(248, 126, 56, "repeat", "REPEAT"), tag(310, 126, 28, "eq", "EQ"),
        icon(346, 126, 16, "heart", "ink", **{"if": "favorite"}),
        group("!live", *ridge(270, "progress")),
        image(208, 212, 72, 57, "cat", frames=6, fps=3, **{"if": "live"}),
        rect(12, 300, 92, 26, "night"), rect(376, 300, 92, 26, "night"),
        text(16, 300, 84, 26, "{elapsed}", "row", "ink"),
        text(378, 300, 86, 26, "{remaining}", "row", "ink", "right"),
        rect(100, 332, 280, 22, "night"), *output(104, 332, 272, 22, "small", "ink", "center"),
        rect(12, 334, 78, 20, "night"), text(16, 334, 70, 20, "{clock}", "small", "ink"),
        rect(394, 334, 74, 20, "night"), text(398, 334, 66, 20, "{battery}%", "small", "ink", "right")]


def home():
    return [image(0, 0, 480, 124, "moon_sky"), image(0, 54, 480, 70, "houses"),
            text(20, 10, 190, 60, "{clock}", "clock", "ink"), rect(16, 66, 112, 20, "night", **{"if": "has_clock"}), text(22, 66, 180, 20, "{date}", "small", "ink"),
            indicators(462, 14, 16, "ink", "ink"), text(340, 34, 122, 20, "{battery}%", "small", "ink", "right"),
            image(384, 67, 72, 57, "cat", frames=6, fps=3, **{"if": "!paused"}),
            image(384, 94, 72, 30, "cat_sleeps", **{"if": "paused"}),
            text(352, 76, 34, 20, "z z", "small", "ink", **{"if": "paused"}),
            rect(0, 122, 480, 238, "night"), rect(0, 122, 480, 2, "ink"), rows(0, 130, 480, 5, 38, "home"),
            image(0, 322, 480, 38, "roof"), rect(16, 330, 448, 26, "night", **{"if": "has_track"}),
            icon(22, 335, 16, "play_pause", "ink", **{"if": "has_track"}),
            text(46, 330, 412, 26, "{title} · {artist}", "small", "ink", scroll=True, **{"if": "has_track"})]


def heading():
    return [rect(0, 0, 480, 360, "night"), text(18, 4, 256, 34, "{screen}", "title", "ink", scroll=True), *signs(462, 12),
            image(0, 40, 480, 4, "wire")]


def plain_list():
    return [*heading(), *menu(0, 50, 480, 38, "row", 8, 7,
                              text(18, 320, 444, 0, "{status}", "small", "soft", lines=2, line_height=17),
                              {"x": 472, "w": 4, "track": "night", "thumb": "ink"}),
            image(204, 106, 72, 30, "cat_sleeps", **{"if": "empty"}),
            nothing_here(50, 146, 380, "row", "small", color="ink", muted="soft", action="ink")]


def posters():
    """Albums as posters on a wall of bricks, one at a time."""
    row = [*framed(40, 72, 200, "row"), text(272, 112, 190, 0, "{label}", "title", "ink", lines=3, line_height=32),
           text(272, 216, 190, 0, "{detail}", "row", "ink", lines=2, line_height=24),
           rect(272, 76, 70, 24, "ink"), text(272, 76, 70, 24, "No. {number}", "small", "night", "center")]
    return [*tiled("bricks", 240, 108, 3), rect(260, 56, 214, 230, "night"),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            rect(0, 0, 480, 40, "night"), text(18, 4, 256, 34, "{screen}", "title", "ink"), *signs(462, 12),
            rect(0, 40, 480, 2, "ink"), image(0, 322, 480, 38, "roof"),
            image(376, 279, 72, 45, "cat_step"), rect(16, 332, 150, 22, "night"),
            text(20, 332, 142, 22, "{position}", "small", "ink")]


def page():
    return [*heading(), text(18, 50, 444, 28, "{page_title}", "row", "ink"),
            text(18, 78, 444, 0, "{page_body}", "small", "soft", lines=3, line_height=18),
            facts(18, 136, 444, 4, 25, "small", "soft", "ink", "ink/35"), rows(0, 242, 480, 2, 38, "row", **{"if": "has_facts"}),
            rows(0, 136, 480, 4, 38, "row", **{"if": "!has_facts"}),
            text(18, 322, 444, 0, "{status}", "small", "soft", lines=2, line_height=16, **{"if": "has_status"})]


def box(x, y, w, h):
    """A window with clipped corners."""
    return [rect(x + 4, y, w - 8, h, "ink"), rect(x, y + 4, w, h - 8, "ink"), rect(x + 4, y + 4, w - 8, h - 8, "night")]


def panel():
    return [*tiled("grey", 160, 120, 3, 3), *box(56, 40, 368, 308),
            image(318, 2, 96, 40, "cat_lies"),
            text(76, 50, 328, 32, "{sheet_title}", "title", "ink"),
            text(76, 84, 328, 0, "{sheet_body}", "small", "soft", lines=2, line_height=18), rect(60, 122, 360, 2, "ink"),
            rows(66, 128, 348, 5, 42, "choice", "sheet")]


def build():
    cat = sitting(3)
    skin = Skin(
        "stray", "Stray", "Black, white and a cat: it walks the roof ridge as your song plays, and sits down when you pause.",
        ["dark", "animated"],
        {"bg": NIGHT, "text": INK, "muted": "#C4C4BC", "dim": "#8E8E88", "accent": INK, "track": "#4A4A46", "sheet": "#000000",
         "glass": INK, "scrim": "#000000", "danger": INK, "success": INK, "warning": INK},
        {"clock": ("Jersey", 58, "ascii"), "title": ("Jersey", 32), "row": ("Jersey", 24), "small": ("Jersey", 18),
         "tiny": ("Silkscreen", 12, "ascii")},
        colors={"ink": INK, "night": NIGHT, "soft": "#C4C4BC"},
        images={"night_sky": sky(240, 210, None, 26, 4), "moon_sky": sky(480, 124, (136, 27, 20), 34, 9),
                "houses": city(480, 70, 12), "roof": roof(480, 92, 3), "cat": cat, "cat_sleeps": bitmap(SLEEP, 3),
                "cat_step": bitmap(WALK + LEGS[0], 3), "cat_walks": tip(walking(3, 0)),
                "cat_sits": tip(bitmap(SIT, 2, dots=TAILS[0]), 120), "cat_lies": bitmap(SLEEP, 4),
                "grey": checker(160, 120), "wire": checker(480, 4), "bricks": bricks(240, 108)},
        version="1.0")
    dark = {"ffg": "night", "fmuted": "night", "fmark": "night", "mark": "ink", "muted": "soft"}
    strip = lambda x, w, h: [rect(x + 2, 1, w - 4, h - 2, "ink"), rect(x, 3, w, h - 6, "ink")]
    skin.rows("row", Row(464, 38, x=20, detail="small", art=32, art_x=16, detail_w=170,
                         focused_behind=strip(8, 456, 38), **dark))
    skin.rows("home", Row(480, 38, x=22, right=30, font="title", label_only=True, focused_behind=strip(12, 456, 38), **dark))
    skin.rows("choice", Row(348, 42, x=14, detail="small", detail_w=90, focused_behind=strip(4, 340, 42), **dark))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": posters(),
        "sheet": panel(),
        "toast": [*box(36, 286, 408, 56), icon(52, 305, 18, "warning", "ink", **{"if": "error"}),
                  text(76, 286, 328, 56, "{message}", "small", "ink", "center", lines=2, line_height=19)],
        "volume": [rect(0, 226, 480, 134, "night"), rect(0, 226, 480, 2, "ink"), text(18, 236, 160, 34, "Volume", "title", "ink"),
                   text(340, 236, 124, 34, "{volume}", "title", "ink", "right"),
                   *ridge(322, "volume", "volume_wheel | playing", "!volume_wheel & !playing"),
                   rect(16, 324, 448, 16, "ink"), image(16, 324, 448, 16, "wide_grey"),
                   bar(16, 324, 448, 16, "volume", track="ink/0", fill="ink")],
        "scrub": [rect(0, 164, 480, 196, "night"), rect(0, 164, 480, 2, "ink"),
                  text(24, 172, 200, 34, "{elapsed}", "title", "ink"), text(300, 172, 156, 34, "{duration}", "title", "soft", "right"),
                  *ridge(254, "progress", "interactive | !interactive", "error"),
                  image(0, 254, 480, 92, "roof"), rect(70, 318, 340, 26, "night"),
                  text(70, 318, 340, 26, "Turn to seek · Select to confirm", "small", "ink", "center")],
        "keyboard": [native(), rect(0, 0, 480, 34, "night"), text(18, 1, 256, 32, "{sheet_title}", "title", "ink"), *signs(462, 9)],
    }
    skin.images["wide_grey"] = checker(448, 16)
    return skin


def bricks(w, h):
    im = Image.new("RGBA", (w // 2, h // 2), BLACK)
    for y in range(h // 2):
        row, down = divmod(y, 9)
        for x in range(w // 2):
            along = (x + (row % 2) * 12) % 24
            if (down == 0 or along == 0) and (x + y) % 3 == 0:
                im.putpixel((x, y), WHITE)
    return im.resize((w, h), Image.Resampling.NEAREST)
