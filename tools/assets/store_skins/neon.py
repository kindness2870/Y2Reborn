"""Neon Night: signs on a brick wall after dark; the song lights up the skyline."""
import random
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

from kit import (SCALE, Row, Skin, art, bar, facts, group, icon, image, indicators, menu, mix, native, nothing_here,
                 output, rect, rgba, rows, small, text)

DRAWS_LETTERS = True
WALL, PINK, CYAN, VIOLET = "#0D0918", "#FF4FB0", "#4FEBFF", "#A56BFF"
SKYLINE = [(0, 60), (18, 60), (18, 38), (40, 38), (40, 50), (56, 50), (56, 22), (66, 12), (76, 22), (76, 54), (98, 54),
           (98, 30), (124, 30), (124, 44), (140, 44), (140, 58), (160, 58), (160, 18), (172, 18), (172, 6), (176, 6),
           (176, 18), (188, 18), (188, 48), (210, 48), (210, 34), (236, 34), (236, 56), (252, 56), (252, 26), (268, 14),
           (284, 26), (284, 46), (304, 46), (304, 58), (322, 58), (322, 28), (350, 28), (350, 40), (366, 40), (366, 10),
           (386, 10), (386, 52), (404, 52), (404, 36), (424, 36), (424, 60), (444, 60)]


def glowing(size, shape, colours, spread=5, lit=True):
    """`shape(draw, scale, width, fill)` as a bent glass tube: a wide glow, the gas and its white core."""
    s = SCALE
    w, h = size[0] * s, size[1] * s
    def mask(width):
        m = Image.new("L", (w, h))
        shape(ImageDraw.Draw(m), s, width, 255)
        return m
    if isinstance(colours, str):
        colours = (colours, colours)
    colour = Image.new("RGBA", (w, 1))
    for x in range(w):
        colour.putpixel((x, 0), mix(*colours, x / w))
    colour = colour.resize((w, h))
    out = Image.new("RGBA", (w, h), rgba(colours[0], 0))
    if lit:
        halo = mask(4).filter(ImageFilter.GaussianBlur(spread * s)).point(lambda v: min(150, round(v * 1.5)))
        near = mask(4).filter(ImageFilter.GaussianBlur(1.6 * s)).point(lambda v: min(190, v))
        colour.putalpha(ImageChops.lighter(ImageChops.lighter(halo, near), mask(3)))
        out = colour
        core = Image.new("RGBA", (w, h), rgba("#FFF4FD"))
        core.putalpha(mask(1.3))
        out.alpha_composite(core)
    else:
        colour.putalpha(mask(2.4))
        out.alpha_composite(colour)
    return small(out, *size)


def wall():
    """Bricks at night, lit pink from the left and blue from the right."""
    dice, s = random.Random(8), 2
    im = Image.new("RGBA", (480 * s, 360 * s), rgba("#080510"))
    d = ImageDraw.Draw(im)
    for row in range(19):
        for col in range(-1, 11):
            x, y = col * 50 + (25 if row % 2 else 0), row * 20
            light = dice.uniform(0.6, 1.1)
            middle = (x + 25, y + 10)
            pink = max(0, 1 - ((middle[0] - 100) ** 2 + (middle[1] - 120) ** 2) ** 0.5 / 270)
            blue = max(0, 1 - ((middle[0] - 430) ** 2 + (middle[1] - 210) ** 2) ** 0.5 / 270)
            base = [c * light for c in (19, 13, 33)]
            tone = [min(255, round(b + pink * p + blue * q)) for b, p, q in zip(base, (44, 8, 32), (4, 26, 42))]
            d.rounded_rectangle([(x + 1) * s, (y + 1) * s, (x + 48) * s, (y + 18) * s], 2 * s, fill=(*tone, 255))
    return im.resize((480, 360), Image.Resampling.LANCZOS)


def skyline(lit):
    def shape(d, s, width, fill):
        d.line([((x + 6) * s, (y + 8) * s) for x, y in SKYLINE], fill=fill, width=round(width * s), joint="curve")
    return glowing((456, 78), shape, (PINK, CYAN) if lit else ("#4B3A6E", "#3A4A6E"), 4, lit)


def frame(colour):
    """A tube bent round a cover or a row; its corners stay when it is stretched."""
    def shape(d, s, width, fill):
        d.rounded_rectangle([(14 - width / 2) * s, (14 - width / 2) * s, (50 + width / 2) * s, (50 + width / 2) * s],
                            (9 + width / 2) * s, outline=fill, width=round(width * s))
    return glowing((64, 64), shape, colour, 4)


def steps():
    """Tubes that grow with the volume."""
    def shape(d, s, width, fill):
        for i in range(20):
            x, top = 12 + i * 20, 54 - 2.2 * i
            d.line([(x * s, 60 * s), (x * s, top * s)], fill=fill, width=round((width + 2) * s))
    return glowing((404, 72), shape, (CYAN, PINK), 4)


def arrow():
    def shape(d, s, width, fill):
        d.line([(12 * s, 18 * s), (38 * s, 18 * s)], fill=fill, width=round(width * s))
        d.line([(28 * s, 9 * s), (38 * s, 18 * s), (28 * s, 27 * s)], fill=fill, width=round(width * s), joint="curve")
    return glowing((50, 36), shape, CYAN, 3)


def sign(fonts, word, colour, lit):
    font = ImageFont.truetype(str(fonts / "tiltneon/TiltNeon[XROT,YROT].ttf"), 25 * SCALE)
    def shape(d, s, width, fill):
        d.rounded_rectangle([9 * s, 8 * s, 111 * s, 40 * s], 9 * s, outline=fill, width=round(min(width, 2) * s))
        if width != 4:
            d.text((60 * s, 23.5 * s), word, font=font, fill=fill if width > 2 or not lit else 90, anchor="mm")
    return glowing((120, 48), shape, colour, 4, lit)


def framed(x, y, size, colour="tube_pink", **more):
    return [art(x, y, size, radius=6, **more),
            image(x - 19, y - 19, size + 38, size + 38, colour, slice=[26, 26, 26, 26])]


def signs(x=462, y=9):
    return [text(x - 74, y, 74, 18, "{clock}", "small", "cyan", "right"), indicators(x - 78, y + 2, 14, "cyan", "cyan"),
            text(x - 190, y, 46, 18, "{battery}%", "small", "muted", "right")]


def skyline_bar(y, value, low="sky_off", lit="sky_on"):
    return [image(12, y, 456, 78, low), bar(12, y, 456, 78, value, track="wall/0", fill_image=lit, fill_mode="reveal")]


def now_playing():
    return [
        image(0, 0, 480, 360, "wall"), *framed(34, 36, 176), *signs(),
        text(248, 38, 214, 0, "{title}", "title", "lit", lines=3, line_height=32),
        text(248, 142, 214, 24, "{artist}", "row", "cyan", scroll=True),
        text(248, 167, 214, 20, "{album}", "small", "muted", scroll=True, **{"if": "!live"}),
        text(248, 167, 214, 20, "{station}", "small", "muted", scroll=True, **{"if": "live"}),
        image(238, 192, 120, 48, "open", **{"if": "playing"}), image(238, 192, 120, 48, "closed", **{"if": "!playing"}),
        icon(372, 208, 18, "shuffle", "cyan", **{"if": "shuffle"}),
        icon(400, 208, 18, "repeat_mode", "cyan", **{"if": "repeat"}),
        icon(428, 208, 18, "heart", "pink", **{"if": "favorite"}),
        group("!live", *skyline_bar(252, "progress"), text(18, 332, 90, 20, "{elapsed}", "small", "pink"),
              text(372, 332, 90, 20, "{remaining}", "small", "cyan", "right")),
        group("live", image(12, 252, 456, 78, "sky_on")),
        *output(110, 332, 260, 20, "small", "muted", "center")]


def home():
    return [image(0, 0, 480, 360, "wall"), *signs(), rows(0, 30, 290, 6, 49, "home"),
            *framed(312, 74, 132, "tube_cyan", **{"if": "has_track"}),
            image(318, 116, 120, 48, "closed", **{"if": "!has_track"}),
            text(296, 226, 164, 22, "{title}", "small", "lit", "center", scroll=True, **{"if": "has_track"}),
            text(296, 246, 164, 20, "{artist}", "small", "pink", "center", **{"if": "has_track"}),
            text(296, 332, 166, 20, "{date}", "small", "muted", "right")]


def heading():
    return [image(0, 0, 480, 360, "wall"), rect(0, 0, 480, 360, "wall/62"),
            text(20, 4, 250, 32, "{screen}", "head", "pink", scroll=True), *signs(462, 11)]


def plain_list():
    return [*heading(), *menu(0, 42, 480, 44, "row", 7, 6,
                              text(22, 314, 436, 0, "{status}", "small", "muted", lines=2, line_height=17),
                              {"x": 473, "w": 3, "track": "wall", "thumb": "pink"}),
            nothing_here(60, 120, 360, "head", "small", color="lit", action="cyan")]


def window():
    row = [*framed(140, 44, 200, "tube_pink", source="row"),
           text(20, 268, 440, 40, "{label}", "title", "lit", "center"),
           text(20, 306, 440, 24, "{detail}", "row", "cyan", "center")]
    return [image(0, 0, 480, 360, "wall"),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            image(48, 126, 50, 36, "arrow", angle=180), image(382, 126, 50, 36, "arrow"),
            text(18, 9, 60, 18, "{clock}", "small", "cyan"),
            text(20, 334, 440, 18, "{position}", "small", "muted", "center")]


def page():
    return [*heading(), text(22, 42, 436, 28, "{page_title}", "row", "lit"),
            text(22, 72, 436, 0, "{page_body}", "small", "muted", lines=3, line_height=18),
            facts(22, 134, 436, 4, 25, "small", "muted", "lit", "violet/40"),
            rows(0, 238, 480, 2, 42, "row", **{"if": "has_facts"}),
            rows(0, 134, 480, 4, 44, "row", **{"if": "!has_facts"}),
            text(22, 324, 436, 0, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"})]


def board():
    return [rect(0, 0, 480, 360, "scrim/70"), rect(72, 20, 336, 320, "wall", radius=12),
            image(55, 3, 370, 354, "tube_pink", slice=[26, 26, 26, 26]),
            text(92, 30, 296, 32, "{sheet_title}", "head", "cyan", "center", **{"if": "!danger"}),
            text(92, 30, 296, 32, "{sheet_title}", "head", "danger", "center", **{"if": "danger"}),
            text(92, 64, 296, 0, "{sheet_body}", "small", "muted", "center", lines=2, line_height=18),
            rows(78, 108, 324, 5, 44, "choice", "sheet")]


def build(fonts: Path):
    skin = Skin(
        "neon", "Neon Night", "Neon signs on a brick wall after dark, and a skyline that lights up with the song.",
        ["dark"],
        {"bg": WALL, "text": "#F6ECFF", "muted": "#BBA9DA", "dim": "#8E7DB2", "accent": PINK, "track": "#33254F",
         "sheet": "#1A1230", "glass": "#FFFFFF", "scrim": "#000000", "danger": "#FF6B6B", "success": CYAN,
         "warning": "#FFC95C"},
        {"title": ("TiltNeon", 28), "head": ("TiltNeon", 24), "row": ("Jost", 20), "small": ("Jost", 15)},
        colors={"wall": WALL, "pink": PINK, "cyan": CYAN, "violet": VIOLET, "lit": "#FFE3F4", "off": "#9583B8", "unlit": "#43396B"},
        images={"wall": wall(), "sky_on": skyline(True), "sky_off": skyline(False), "tube_pink": frame(PINK),
                "tube_cyan": frame(CYAN), "steps": steps(), "arrow": arrow(),
                "open": sign(fonts, "open", CYAN, True), "closed": sign(fonts, "closed", "#6B5A92", False)},
        version="2.0", shipped=True)
    tube = lambda x, y, w, h: [image(x - 14, y - 14, w + 28, h + 28, "tube_cyan", slice=[26, 26, 26, 26])]
    skin.rows("row", Row(464, 44, x=24, detail="small", art=34, art_x=22, art_look={"radius": 4}, detail_w=170,
                         ffg="lit", fmuted="cyan", fmark="cyan", focused_behind=[
                             rect(12, 0, 452, 44, "violet/22", radius=8), *tube(12, 0, 452, 44)]))
    skin.rows("home", Row(290, 49, x=30, right=10, font="title", label_only=True, fg="off", ffg="lit", shift=30,
                          focused_behind=[image(4, 6, 50, 36, "arrow")]))
    skin.rows("choice", Row(324, 44, x=26, detail="small", detail_w=90, ffg="lit", fmuted="cyan", fmark="cyan",
                            focused_behind=[rect(12, 3, 300, 38, "violet/22", radius=8), *tube(12, 3, 300, 38)]))
    box = lambda y, h, colour: [rect(24, y, 432, h, "wall", radius=12),
                                image(7, y - 17, 466, h + 34, colour, slice=[26, 26, 26, 26])]
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": window(),
        "sheet": board(),
        "toast": [*box(288, 48, "tube_cyan"),
                  text(44, 288, 392, 48, "{message}", "small", "text", "center", lines=2, line_height=18,
                       **{"if": "!error"}),
                  text(44, 288, 392, 48, "{message}", "small", "danger", "center", lines=2, line_height=18,
                       **{"if": "error"})],
        "volume": [*box(246, 92, "tube_pink"), *[rect(46 + i * 20, 308 - round(2.2 * i), 4, 6 + round(2.2 * i), "unlit", radius=2) for i in range(20)],
                   bar(36, 254, 404, 72, "volume", track="wall/0", fill_image="steps", fill_mode="reveal"),
                   text(44, 250, 80, 34, "{volume}", "head", "lit")],
        "scrub": [rect(0, 196, 480, 164, "wall"), rect(0, 196, 480, 2, "pink"),
                  text(24, 204, 200, 42, "{elapsed}", "title", "lit"),
                  text(256, 204, 200, 42, "of {duration}", "row", "cyan", "right"), *skyline_bar(262, "progress")],
        "keyboard": [native(), rect(0, 0, 480, 34, "wall"), text(18, 2, 260, 30, "{sheet_title}", "head", "pink"),
                     *signs(462, 8)],
    }
    return skin
