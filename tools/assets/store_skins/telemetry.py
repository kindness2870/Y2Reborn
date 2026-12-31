"""Telemetry: a signal-yellow instrument panel. Everything is a reading: big black bars, rulers, numbered channels."""
from PIL import Image, ImageDraw

from kit import (Row, Skin, art, bar, facts, group, icon, image, indicators, menu, native, nothing_here, output, rect,
                 rows, text)

PAPER, INK = "#E9F000", "#0B0C00"
BLACK = (11, 12, 0, 255)


def ruler(w, h, step, long):
    """Marks along the lower edge, every `long`th one twice as high."""
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    for i, x in enumerate(range(0, w, step)):
        d.rectangle([x, 0 if i % long == 0 else h // 2, x, h - 1], fill=BLACK)
    d.rectangle([w - 1, 0, w - 1, h - 1], fill=BLACK)
    return im


def upright(w, h, step, long):
    return ruler(h, w, step, long).transpose(Image.Transpose.ROTATE_270)


def hatch(w, h):
    """Slanting lines: nothing measured here."""
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    for y in range(h):
        for x in range(w):
            if (x + y) % 8 < 2:
                im.putpixel((x, y), BLACK)
    return im


def double(y, x=12, w=456):
    return [rect(x, y, w, 3, "ink"), rect(x, y + 5, w, 1, "ink")]


def flag(x, y, w, cond, name):
    """A lamp: black while on, an outline while off."""
    return [rect(x, y, w, 17, "ink", **{"if": cond}), text(x, y, w, 17, name, "tiny", "paper", "center", **{"if": cond}),
            rect(x, y, w, 17, "ink", stroke=1, **{"if": f"!{cond}"}),
            text(x, y, w, 17, name, "tiny", "ink", "center", **{"if": f"!{cond}"})]


def channel(y, name, value):
    """One of the big levels: the name in a black field, the bar on a ruler."""
    return [rect(12, y, 34, 44, "ink"), text(12, y, 34, 44, name, "tiny", "paper", "center"),
            rect(50, y, 1, 44, "ink"), bar(51, y, 288, 38, value, track="paper", fill="ink", **{"if": "playing"}),
            image(51, y, 288, 38, "hatch", **{"if": "!playing"}), image(51, y + 38, 288, 6, "ruler")]


def battery(x=404, y=12):
    return [rect(x, y, 60, 22, "ink", stroke=2), rect(x + 60, y + 6, 4, 10, "ink"),
            bar(x + 4, y + 4, 52, 14, "battery", track="paper", fill="ink"),
            text(x - 52, y, 46, 22, "{battery}%", "tiny", "ink", "right")]


def now_playing():
    return [
        rect(12, 12, 84, 40, "ink"), text(12, 12, 84, 40, "{volume}", "title", "paper", "center"),
        text(104, 10, 60, 14, "GAIN", "tiny", "ink"), bar(104, 26, 156, 14, "volume", track="ink/15", fill="ink"),
        image(104, 42, 156, 10, "scale"), *flag(272, 12, 38, "shuffle", "SHF"), *flag(314, 12, 38, "repeat", "RPT"),
        *flag(272, 35, 38, "eq", "EQ"), *flag(314, 35, 38, "bluetooth_connected", "BT"), *battery(),
        text(364, 38, 104, 14, "{clock}", "tiny", "ink", "right"),
        *double(60), group("!live", rect(12, 69, 456, 12, "ink/15"), bar(12, 69, 456, 12, "progress", track="ink/0", fill="ink")),
        image(12, 69, 456, 12, "hatch_line", **{"if": "live"}), rect(12, 83, 456, 1, "ink"),
        text(12, 90, 318, 34, "{title}", "title", "ink", scroll=True, case="upper"),
        text(12, 124, 330, 22, "{artist}", "row", "ink", scroll=True),
        rect(340, 92, 128, 26, "ink"), text(340, 92, 128, 26, "{quality}", "tiny", "paper", "center", **{"if": "!live"}),
        text(340, 92, 128, 26, "ON AIR", "tiny", "paper", "center", **{"if": "live"}),
        text(352, 122, 116, 22, "{bitrate}", "small", "ink", "right"),
        *channel(152, "LOW", "level_bass"), *channel(200, "MID", "level_mid"), *channel(248, "HI", "level_high"),
        rect(352, 152, 116, 116, "ink"), art(355, 155, 110), text(352, 272, 116, 20, "{year}", "small", "ink", "right"),
        text(352, 272, 60, 20, "{queue_index}/{queue_length}", "small", "ink", **{"if": "!live"}),
        *double(300), icon(12, 314, 18, "play_pause", "ink"),
        text(38, 310, 200, 26, "{elapsed} / {duration}", "row", "ink", **{"if": "!live"}),
        text(38, 310, 200, 26, "{station}", "row", "ink", scroll=True, **{"if": "live"}),
        *output(216, 310, 252, 26, "tiny", "ink", "right"),
        text(12, 338, 456, 16, "{album}", "tiny", "ink", scroll=True)]


def upright_reading(x, name, value, number):
    return [text(x, 12, 62, 16, name, "tiny", "ink", "center"), rect(x, 30, 62, 268, "ink", stroke=2),
            bar(x + 5, 35, 52, 258, value, vertical=True, track="paper", fill="ink"),
            image(x - 12, 32, 8, 264, "stand"), rect(x, 304, 62, 28, "ink"),
            text(x, 304, 62, 28, number, "row", "paper", "center")]


def home():
    return [rect(12, 12, 292, 66, "ink"), text(20, 12, 200, 66, "{clock}", "clock", "paper"),
            indicators(296, 20, 15, "paper", "paper"), text(196, 52, 100, 18, "{date}", "tiny", "paper", "right"),
            rows(12, 88, 292, 6, 40, "home"), *upright_reading(332, "GAIN", "volume", "{volume}"),
            *upright_reading(406, "CELL", "battery", "{battery}"),
            text(12, 338, 456, 16, "{title} / {artist}", "tiny", "ink", scroll=True, **{"if": "has_track"}),
            text(12, 338, 456, 16, "NO SIGNAL", "tiny", "ink", **{"if": "!has_track"})]


def heading():
    return [rect(12, 8, 456, 32, "ink"), text(20, 8, 230, 32, "{screen}", "row", "paper", scroll=True, case="upper"),
            text(396, 8, 64, 32, "{clock}", "small", "paper", "right"), indicators(390, 16, 15, "paper", "paper"),
            text(262, 8, 52, 32, "{battery}%", "small", "paper", "right"), image(12, 42, 456, 8, "long_scale")]


def plain_list():
    return [*heading(), *menu(12, 54, 456, 38, "row", 8, 7,
                              text(16, 324, 448, 0, "{status}", "tiny", "ink", lines=2, line_height=15),
                              {"x": 459, "w": 6, "track": "ink/15", "thumb": "ink"}),
            nothing_here(50, 120, 380, "row", "small", color="ink", muted="ink", action="ink")]


def readings():
    """Albums as measurements: the cover, and its data in a table."""
    line = lambda y, name, value: [rect(262, y, 206, 1, "ink"), text(262, y + 4, 60, 18, name, "tiny", "ink"),
                                   text(322, y + 4, 146, 18, value, "tiny", "ink", "right")]
    row = [rect(12, 62, 236, 236, "ink"), art(16, 66, 228, "row"),
           text(262, 60, 206, 0, "{label}", "title", "ink", lines=3, line_height=32, case="upper"),
           text(262, 168, 206, 0, "{detail}", "row", "ink", lines=2, line_height=22),
           *line(222, "SAMPLE", "{number}"), *line(248, "OF", "{count}")]
    return [{"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            *heading(), *double(306), image(12, 318, 456, 30, "hatch_wide")]


def page():
    return [*heading(), text(12, 54, 456, 28, "{page_title}", "row", "ink", case="upper"),
            text(12, 82, 456, 0, "{page_body}", "small", "ink", lines=3, line_height=18),
            facts(12, 140, 456, 4, 24, "small", "ink", "ink", "ink"), rows(12, 242, 456, 2, 38, "row", **{"if": "has_facts"}),
            rows(12, 140, 456, 4, 38, "row", **{"if": "!has_facts"}),
            text(16, 324, 448, 0, "{status}", "tiny", "ink", lines=2, line_height=15, **{"if": "has_status"})]


def panel():
    return [rect(0, 0, 480, 360, "paper"), image(0, 0, 60, 360, "hatch_side"), rect(60, 0, 3, 360, "ink"),
            rect(76, 12, 392, 40, "ink"), text(86, 12, 372, 40, "{sheet_title}", "row", "paper", scroll=True, case="upper"),
            text(76, 58, 392, 0, "{sheet_body}", "small", "ink", lines=2, line_height=18), *double(100, 76, 392),
            rows(76, 112, 392, 6, 40, "choice", "sheet")]


def build():
    skin = Skin(
        "telemetry", "Telemetry", "A signal-yellow instrument panel: big level bars, rulers and lamps, every value a reading.",
        ["light", "meters", "dense"],
        {"bg": PAPER, "text": INK, "muted": "#3B3D00", "dim": "#5F6200", "accent": INK, "track": "#B9BF00", "sheet": PAPER,
         "glass": INK, "scrim": INK, "danger": "#A00000", "success": INK, "warning": "#7A2E00"},
        {"clock": ("Martian", 44, "ascii"), "title": ("Martian", 25), "row": ("Martian", 17), "small": ("Martian", 13),
         "tiny": ("Martian", 11)},
        colors={"ink": INK, "paper": PAPER},
        images={"ruler": ruler(288, 6, 9, 4), "scale": ruler(156, 10, 5, 5), "long_scale": ruler(456, 8, 6, 5),
                "stand": upright(8, 264, 11, 4), "hatch": hatch(288, 38), "hatch_line": hatch(456, 12),
                "hatch_wide": hatch(456, 30), "hatch_side": hatch(60, 360)})
    dark = {"fg": "ink", "ffg": "paper", "muted": "ink", "fmuted": "paper", "fmark": "paper", "mark": "ink"}
    number = lambda color: [text(6, 0, 30, 40, "{number}", "tiny", color, "center")]
    skin.rows("row", Row(450, 38, x=10, detail="small", art=32, art_x=6, detail_w=160,
                         behind=[rect(0, 37, 450, 1, "ink/25")], focused_behind=[rect(0, 0, 450, 38, "ink")], **dark))
    skin.rows("home", Row(292, 40, x=50, right=6, label_only=True, text={"case": "upper"},
                          behind=[rect(0, 39, 292, 1, "ink"), rect(40, 0, 1, 40, "ink"), *number("ink")],
                          focused_behind=[rect(0, 0, 292, 40, "ink"), rect(40, 4, 1, 32, "paper"), *number("paper")], **dark))
    skin.rows("choice", Row(392, 40, x=10, right=30, detail="small", detail_w=120, behind=[rect(0, 39, 392, 1, "ink/25")],
                            focused_behind=[rect(0, 0, 392, 40, "ink")], **dark))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": readings(),
        "sheet": panel(),
        "toast": [rect(12, 288, 456, 60, "ink"), rect(16, 292, 448, 52, "paper"), rect(20, 296, 60, 44, "ink"),
                  icon(40, 308, 20, "info", "paper", **{"if": "!error"}), icon(40, 308, 20, "warning", "paper", **{"if": "error"}),
                  text(90, 292, 366, 52, "{message}", "small", "ink", lines=2, line_height=18)],
        "volume": [rect(0, 244, 480, 116, "paper"), *double(246, 0, 480), rect(12, 262, 104, 84, "ink"),
                   text(12, 262, 104, 84, "{volume}", "clock", "paper", "center"), text(128, 260, 100, 16, "GAIN", "tiny", "ink"),
                   bar(128, 280, 288, 46, "volume", track="ink/15", fill="ink"), image(128, 328, 288, 6, "ruler"),
                   text(128, 338, 288, 16, "0", "tiny", "ink"), text(128, 338, 288, 16, "100", "tiny", "ink", "right")],
        "scrub": [rect(0, 196, 480, 164, "paper"), *double(198, 0, 480), rect(12, 214, 180, 56, "ink"),
                  text(12, 214, 180, 56, "{elapsed}", "clock", "paper", "center"),
                  text(204, 214, 264, 56, "/ {duration}", "title", "ink"), bar(12, 280, 456, 34, "progress", track="ink/15", fill="ink"),
                  image(12, 316, 456, 8, "long_scale"),
                  text(12, 330, 456, 18, "Turn to seek, select to confirm", "tiny", "ink", "center")],
        "keyboard": [native(), rect(0, 0, 480, 34, "ink"), text(14, 0, 270, 34, "{sheet_title}", "row", "paper", case="upper"),
                     indicators(466, 9, 16, "paper", "paper")],
    }
    return skin
