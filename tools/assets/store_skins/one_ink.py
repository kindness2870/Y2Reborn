"""One Ink: black, one colour, and little else. The ink is the cover's own colour; the cover itself stays away."""
from PIL import Image

from kit import (Row, Skin, art, bar, facts, group, image, indicators, menu, native, nothing_here, output, rect, rows,
                 text)

LEFT, WIDE = 60, 360
SOFT, FAINT = "accent/80", "accent/60"


def screen_of(w, h, on):
    """A pattern of 2 px dots; black where `on(x, y)` is false, see-through where the ink shows."""
    im = Image.new("RGBA", (w // 2, h // 2), (0, 0, 0, 0))
    for y in range(h // 2):
        for x in range(w // 2):
            if not on(x, y):
                im.putpixel((x, y), (0, 0, 0, 255))
    return im.resize((w, h), Image.Resampling.NEAREST)


def inked(x, y, w, h, pattern, **more):
    """An area of ink seen through a pattern."""
    return [rect(x, y, w, h, "accent", **more), image(x, y, w, h, pattern, **more)]


def tag(x, y, w, h, value, font="small", **more):
    return [rect(x, y, w, h, "accent", **more), text(x, y, w, h, value, font, "black", "center", **more)]


def level(x, y, w, h, value, pattern):
    """What is reached is solid, the rest is dots."""
    return [*inked(x, y, w, h, pattern), bar(x, y, w, h, value, track="black/0", fill="accent")]


def now_playing():
    return [
        text(LEFT, 60, 200, 20, "TRACK {queue_index}", "small", "accent", **{"if": "!live"}),
        text(LEFT, 60, 200, 20, "RADIO", "small", "accent", **{"if": "live"}),
        group("shuffle", *tag(320, 60, 100, 20, "SHUFFLE")),
        group("repeat & !shuffle", *tag(320, 60, 100, 20, "REPEAT")),
        text(LEFT, 86, WIDE, 46, "{title}", "title", "accent", scroll=True),
        text(LEFT, 132, WIDE, 32, "{artist}", "row", "accent", scroll=True),
        text(LEFT, 170, 300, 20, "{quality}", "small", SOFT, **{"if": "!live"}),
        text(LEFT, 170, 300, 20, "{station}", "small", SOFT, scroll=True, **{"if": "live"}),
        {"type": "icon", "x": 402, "y": 171, "size": 18, "icon": "play_pause", "color": "accent"},
        *level(LEFT, 200, 300, 10, "volume", "fine"), text(366, 194, 54, 20, "{volume}", "small", SOFT, "right"),
        group("!live", *level(LEFT, 222, WIDE, 34, "progress", "coarse"),
              text(LEFT, 264, 120, 22, "{elapsed}", "small", "accent"),
              text(300, 264, 120, 22, "{duration}", "small", "accent", "right")),
        group("live", *inked(LEFT, 222, WIDE, 34, "coarse"), text(LEFT, 264, 120, 22, "LIVE", "small", "accent")),
        *output(LEFT, 322, WIDE, 20, "small", FAINT)]


def home():
    return [rows(LEFT, 66, WIDE, 6, 38, "home"),
            {"type": "icon", "x": LEFT, "y": 322, "size": 18, "icon": "play_pause", "color": "accent", "if": "has_track"},
            text(LEFT + 28, 320, 200, 22, "{title}", "small", SOFT, scroll=True, **{"if": "has_track"}),
            text(300, 320, 120, 22, "{clock}", "small", "accent", "right"),
            indicators(420, 24, 16, SOFT, "accent"), text(LEFT, 22, 100, 20, "{battery}%", "small", FAINT)]


def heading():
    return [text(LEFT, 20, 240, 26, "{screen}", "row", "accent", scroll=True), indicators(420, 25, 16, SOFT, "accent"),
            rect(LEFT, 52, WIDE, 2, "accent")]


def plain_list():
    return [*heading(), *menu(LEFT, 62, WIDE, 36, "row", 7, 7,
                              text(LEFT, 318, 280, 0, "{status}", "small", FAINT, lines=2, line_height=17)),
            text(320, 322, 100, 20, "{position}", "small", FAINT, "right", **{"if": "!has_status & !empty"}),
            nothing_here(LEFT, 120, WIDE, "row", "small", "left", "accent", SOFT)]


def plate():
    """Albums one at a time, seen through the same dots as the bars."""
    row = [art(LEFT, 66, 200, "row"), image(LEFT, 66, 200, 200, "plate"),
           text(280, 62, 150, 46, "{number}", "title", "accent"),
           text(280, 118, 164, 0, "{label}", "row", "accent", lines=3, line_height=30),
           text(280, 216, 164, 0, "{detail}", "small", SOFT, lines=2, line_height=20)]
    return [{"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            text(LEFT, 20, 200, 26, "{screen}", "row", "accent"), indicators(420, 25, 16, SOFT, "accent"),
            text(LEFT, 322, 200, 20, "{position}", "small", FAINT)]


def page():
    return [*heading(), text(LEFT, 64, WIDE, 28, "{page_title}", "row", "accent"),
            text(LEFT, 94, WIDE, 0, "{page_body}", "small", SOFT, lines=3, line_height=18),
            facts(LEFT, 154, WIDE, 3, 24, "small", SOFT, "accent"), rows(LEFT, 236, WIDE, 2, 36, "row", **{"if": "has_facts"}),
            rows(LEFT, 154, WIDE, 4, 36, "row", **{"if": "!has_facts"}),
            text(LEFT, 318, WIDE, 0, "{status}", "small", FAINT, lines=2, line_height=17, **{"if": "has_status"})]


def panel():
    return [rect(0, 0, 480, 360, "black"), *tag(LEFT, 30, WIDE, 34, "{sheet_title}", "row"),
            text(LEFT, 72, WIDE, 0, "{sheet_body}", "small", SOFT, lines=2, line_height=18),
            rows(LEFT, 118, WIDE, 6, 36, "choice", "sheet")]


def build():
    skin = Skin(
        "one-ink", "One Ink", "Black, and one ink that takes its colour from each cover. Few words, a lot of room.",
        ["minimal", "dark", "cover colour"],
        {"bg": "#000000", "text": "#E9E9E6", "muted": "#A3A3A0", "dim": "#7C7C79", "accent": "cover", "track": "#2A2A29",
         "sheet": "#0A0A0A", "glass": "#FFFFFF", "scrim": "#000000", "danger": "#FF5A48", "success": "#E9E9E6",
         "warning": "#FFC24B"},
        {"title": ("DotGothic", 40), "row": ("DotGothic", 24), "small": ("DotGothic", 17)},
        colors={"black": "#000000"},
        images={"coarse": screen_of(360, 34, lambda x, y: (x + y) % 2 == 0 and y % 2 == 0),
                "fine": screen_of(360, 10, lambda x, y: x % 2 == 0 and y % 2 == 0),
                "plate": screen_of(200, 200, lambda x, y: x % 2 == 0 or y % 2 == 0)})
    look = {"fg": "accent", "ffg": "black", "muted": SOFT, "fmuted": "black", "fmark": "black", "dim": FAINT}
    skin.rows("row", Row(WIDE, 36, x=8, right=26, detail="small", detail_w=104,
                         focused_behind=[rect(0, 0, WIDE, 36, "accent")], **look))
    skin.rows("home", Row(WIDE, 38, x=0, right=0, label_only=True, focused_text={"scroll": True}, shift=8,
                          focused_behind=[rect(0, 0, WIDE, 38, "accent")], **look))
    skin.rows("choice", Row(WIDE, 36, x=8, right=26, detail="small", detail_w=110,
                            focused_behind=[rect(0, 0, WIDE, 36, "accent")], **look))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": plate(),
        "sheet": panel(),
        "toast": [rect(0, 288, 480, 72, "black"), rect(LEFT, 296, WIDE, 44, "accent"),
                  text(LEFT + 10, 296, WIDE - 20, 44, "{message}", "small", "black", "center", lines=2, line_height=18)],
        "volume": [rect(0, 258, 480, 102, "black"), text(LEFT, 280, 200, 26, "VOLUME", "row", "accent"),
                   text(300, 276, 120, 34, "{volume}", "row", "accent", "right"), *level(LEFT, 314, WIDE, 22, "volume", "coarse")],
        "scrub": [rect(0, 168, 480, 192, "black"), text(LEFT, 184, 200, 34, "{elapsed}", "row", "accent"),
                  text(260, 184, 160, 34, "{duration}", "row", SOFT, "right"), *level(LEFT, 222, WIDE, 34, "progress", "coarse"),
                  text(LEFT, 266, WIDE, 22, "Turn to seek, select to confirm", "small", SOFT)],
        "keyboard": [native(), rect(0, 0, 480, 34, "black"), text(18, 2, 260, 30, "{sheet_title}", "row", "accent"),
                     indicators(462, 10, 16, SOFT, "accent")],
    }
    return skin
