"""Green Display: a fluorescent hi-fi display; what isn't lit still shows faintly behind the glass."""
from PIL import Image, ImageDraw

from kit import (Row, Skin, art, bar, draw, facts, group, image, indicators, menu, native, nothing_here, output,
                 rect, rgba, rows, text)

GLASS, LIT, OFF, RED = "#03100D", "#62FFC6", "#0F3A31", "#FF6A4A"


def matrix():
    """The unlit dots of the display behind everything."""
    im = Image.new("RGBA", (480, 360), rgba(GLASS))
    px = im.load()
    for y in range(1, 360, 4):
        for x in range(1, 480, 4):
            for dx in (0, 1):
                for dy in (0, 1):
                    px[x + dx, y + dy] = rgba("#082019")
    return im


def strip(count, w, h, colour, hot=None):
    """`count` segments side by side; the last fifth may have another colour."""
    def paint(d, s):
        step = w / count
        for i in range(count):
            c = hot if hot and i >= count * 0.8 else colour
            d.rectangle([(i * step + 1) * s, 0, ((i + 1) * step - 1) * s, h * s], fill=rgba(c))
    return draw(w, h, paint)


def mesh(size):
    """The wire grid in front of the cover."""
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    for y in range(0, size, 3):
        d.line([(0, y), (size, y)], fill=rgba(GLASS, 120))
    return im


def flag(x, y, w, cond, name):
    """A word of the display: lit, or faintly there."""
    return [rect(x, y, w, 17, "lit", radius=2, **{"if": cond}),
            text(x, y, w, 17, name, "tiny", "glass_bg", "center", **{"if": cond}),
            rect(x, y, w, 17, "off", radius=2, stroke=1, **{"if": f"!{cond}"}),
            text(x, y, w, 17, name, "tiny", "ghost", "center", **{"if": f"!{cond}"})]


def digits(x, y, w, h, value, ghost="8888888", align="right", **more):
    return [text(x, y, w, h, ghost, "digits", "off", align, **more), text(x, y, w, h, value, "digits", "lit", align, **more)]


def meter(y, name, value):
    return [text(20, y - 2, 40, 14, name, "tiny", "muted"), image(62, y, 256, 9, "level_off"),
            bar(62, y, 256, 9, value, track="off/0", fill_image="level_on", fill_mode="reveal", **{"if": "playing"})]


def tinted(x, y, size, source="current", **more):
    return [rect(x - 3, y - 3, size + 6, size + 6, "off", **more), art(x, y, size, source, **more),
            rect(x, y, size, size, "cast", **more), image(x, y, size, size, "mesh", **more)]


def signs(x=460, y=10):
    return [text(x - 74, y, 74, 18, "{clock}", "small", "lit", "right"), indicators(x - 78, y + 2, 14, "lit", "lit"),
            text(x - 194, y, 50, 18, "{battery}%", "small", "muted", "right")]


def now_playing():
    return [
        image(0, 0, 480, 360, "matrix"),
        text(20, 8, 200, 14, "TRACK {queue_index} OF {queue_length}", "tiny", "muted", **{"if": "!live"}),
        text(252, 8, 100, 14, "ELAPSED", "tiny", "muted", "right", **{"if": "!live"}),
        group("!live", *digits(8, 22, 344, 72, "{elapsed}")),
        group("live", text(16, 22, 336, 72, "TUNED", "digits", "lit")),
        *tinted(372, 14, 92), rect(20, 102, 332, 1, "off"),
        text(20, 112, 440, 34, "{title}", "title", "lit", scroll=True, case="upper"),
        text(20, 146, 440, 24, "{artist}", "row", "lit", scroll=True, case="upper"),
        text(20, 171, 440, 20, "{album}", "small", "muted", scroll=True, **{"if": "!live"}),
        text(20, 171, 440, 20, "{station}", "small", "muted", scroll=True, **{"if": "live"}),
        image(20, 198, 440, 12, "track_off"),
        bar(20, 198, 440, 12, "progress", track="off/0", fill_image="track_on", fill_mode="reveal", **{"if": "!live"}),
        image(20, 198, 440, 12, "track_on", **{"if": "live"}),
        *meter(228, "BASS", "level_bass"), *meter(244, "MID", "level_mid"), *meter(260, "HIGH", "level_high"),
        text(372, 220, 92, 14, "REMAIN", "tiny", "muted", "right", **{"if": "!live"}),
        text(326, 234, 138, 34, "{remaining}", "title", "lit", "right", **{"if": "!live"}),
        *flag(20, 288, 56, "playing", "PLAY"), *flag(82, 288, 56, "shuffle", "SHUF"), *flag(144, 288, 56, "repeat", "REP"),
        *flag(206, 288, 40, "eq", "EQ"), *flag(252, 288, 56, "favorite", "FAV"), *flag(314, 288, 62, "sleep", "SLEEP"),
        *flag(382, 288, 78, "bluetooth_connected", "WIRELESS"),
        rect(20, 316, 440, 1, "off"), *output(20, 328, 210, 20, "small", "muted"), *signs(460, 328)]


def home():
    return [image(0, 0, 480, 360, "matrix"), text(20, 12, 130, 14, "TIME", "tiny", "muted"),
            text(20, 30, 130, 20, "{date}", "small", "muted", case="upper"), indicators(94, 56, 15, "lit", "lit"),
            *digits(136, 8, 328, 72, "{clock}"), rect(12, 86, 456, 1, "off"), rows(12, 92, 236, 6, 43, "home"),
            rect(262, 98, 1, 246, "off"), *tinted(280, 104, 92, **{"if": "has_track"}),
            *flag(388, 102, 76, "playing", "PLAY"), *flag(388, 127, 76, "paused", "PAUSE"),
            *flag(388, 152, 76, "wifi_connected", "WI-FI"), *flag(388, 177, 76, "bluetooth_connected", "WIRELESS"),
            text(280, 212, 184, 24, "{title}", "row", "lit", scroll=True, case="upper", **{"if": "has_track"}),
            text(280, 238, 184, 20, "{artist}", "small", "muted", case="upper", **{"if": "has_track"}),
            text(280, 212, 184, 24, "NO DISC", "row", "muted", **{"if": "!has_track"}),
            image(280, 300, 184, 12, "cell_off"),
            bar(280, 300, 184, 12, "battery", track="off/0", fill_image="cell_on", fill_mode="reveal"),
            text(280, 320, 90, 18, "BATTERY", "tiny", "muted"),
            text(374, 320, 90, 18, "{battery}%", "small", "lit", "right")]


def heading():
    return [image(0, 0, 480, 360, "matrix"), text(20, 4, 250, 30, "{screen}", "title", "lit", scroll=True, case="upper"),
            *signs(460, 11), rect(12, 38, 456, 1, "lit/50")]


def plain_list():
    return [*heading(), *menu(0, 44, 480, 38, "row", 8, 7,
                              text(20, 318, 440, 0, "{status}", "small", "muted", lines=2, line_height=17),
                              {"x": 471, "w": 4, "track": "off", "thumb": "lit"}),
            nothing_here(50, 120, 380, "row", "small", color="lit", action="lit")]


def changer():
    row = [*tinted(20, 62, 236, "row"), text(276, 126, 188, 0, "{label}", "title", "lit", lines=3, line_height=32,
                                             case="upper"),
           text(276, 232, 188, 0, "{detail}", "row", "muted", lines=2, line_height=24, case="upper"),
           text(276, 48, 188, 72, "88", "digits", "off", "right"), text(276, 48, 188, 72, "{number}", "digits", "lit", "right")]
    return [image(0, 0, 480, 360, "matrix"),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            text(20, 8, 200, 24, "DISC CHANGER", "row", "muted"), *signs(460, 11), rect(12, 38, 456, 1, "lit/50"),
            text(20, 322, 440, 20, "DISC {position}", "small", "muted")]


def page():
    return [*heading(), text(20, 44, 440, 28, "{page_title}", "row", "lit", case="upper"),
            text(20, 72, 440, 0, "{page_body}", "small", "muted", lines=3, line_height=18),
            facts(20, 134, 440, 4, 25, "small", "muted", "lit", "off"), rows(0, 240, 480, 2, 38, "row", **{"if": "has_facts"}),
            rows(0, 134, 480, 4, 38, "row", **{"if": "!has_facts"}),
            text(20, 322, 440, 0, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"})]


def panel():
    return [rect(0, 0, 480, 360, "scrim/65"), rect(58, 16, 364, 328, "lit"), rect(60, 18, 360, 324, "glass_bg"),
            text(76, 26, 328, 32, "{sheet_title}", "title", "lit", case="upper", **{"if": "!danger"}),
            text(76, 26, 328, 32, "{sheet_title}", "title", "red", case="upper", **{"if": "danger"}),
            text(76, 62, 328, 0, "{sheet_body}", "small", "muted", lines=2, line_height=18), rect(76, 104, 328, 1, "off"),
            rows(66, 112, 348, 5, 44, "choice", "sheet")]


def build():
    skin = Skin(
        "winamp", "Green Display", "The fluorescent display of a hi-fi: dots, segments and level meters behind dark glass.",
        ["retro", "dark"],
        {"bg": GLASS, "text": LIT, "muted": "#3FC79B", "dim": "#2E9A78", "accent": LIT, "track": OFF, "sheet": "#071B16",
         "glass": LIT, "scrim": "#000000", "danger": RED, "success": LIT, "warning": "#FFC24B"},
        {"digits": ("Doto", 72, "ascii"), "title": ("Doto", 27), "row": ("Doto", 20), "small": ("ShareTechMono", 16),
         "tiny": ("ShareTechMono", 12, "ascii")},
        colors={"lit": LIT, "off": OFF, "ghost": "#1F6352", "glass_bg": GLASS, "red": RED, "cast": "#0A5A4470"},
        images={"matrix": matrix(), "track_on": strip(50, 440, 12, LIT), "track_off": strip(50, 440, 12, OFF),
                "level_on": strip(32, 256, 9, LIT, RED), "level_off": strip(32, 256, 9, OFF, "#3A1A12"),
                "cell_on": strip(16, 184, 12, LIT), "cell_off": strip(16, 184, 12, OFF), "mesh": mesh(96)},
        version="2.0", shipped=True)
    block = lambda x, w, h: [rect(x, 1, w, h - 2, "lit")]
    dark = {"ffg": "glass_bg", "fmuted": "glass_bg", "fmark": "glass_bg", "text": {"case": "upper"}}
    skin.rows("row", Row(464, 38, x=20, detail="small", art=32, art_x=18, detail_w=170,
                         focused_behind=block(12, 452, 38), **dark))
    skin.rows("home", Row(236, 43, x=10, right=4, font="title", label_only=True, fg="muted",
                          focused_behind=[rect(0, 2, 236, 39, "lit")], **{k: dark[k] for k in ("ffg", "text")}))
    skin.rows("choice", Row(348, 44, x=14, detail="small", detail_w=90, focused_behind=block(4, 340, 44), **dark))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": changer(),
        "sheet": panel(),
        "toast": [rect(38, 288, 404, 52, "lit", **{"if": "!error"}), rect(38, 288, 404, 52, "red", **{"if": "error"}),
                  rect(40, 290, 400, 48, "glass_bg"),
                  text(52, 290, 376, 48, "{message}", "small", "lit", "center", lines=2, line_height=18, **{"if": "!error"}),
                  text(52, 290, 376, 48, "{message}", "small", "red", "center", lines=2, line_height=18, **{"if": "error"})],
        "volume": [rect(8, 214, 464, 100, "lit"), rect(10, 216, 460, 96, "glass_bg"),
                   text(22, 222, 120, 16, "VOLUME", "tiny", "muted"), *digits(310, 218, 148, 72, "{volume}", "888"),
                   text(22, 238, 200, 34, "MASTER", "title", "lit"), image(20, 292, 440, 12, "track_off"),
                   bar(20, 292, 440, 12, "volume", track="off/0", fill_image="track_on", fill_mode="reveal")],
        "scrub": [rect(0, 104, 480, 256, "glass_bg"), rect(0, 104, 480, 2, "lit"),
                  text(20, 116, 110, 34, "SEEK", "title", "lit"), *digits(132, 116, 328, 72, "{elapsed}"),
                  text(20, 156, 112, 24, "/{duration}", "row", "muted"), image(20, 212, 440, 12, "track_off"),
                  bar(20, 212, 440, 12, "progress", track="off/0", fill_image="track_on", fill_mode="reveal"),
                  text(20, 240, 440, 20, "Turn to seek · Select to confirm", "small", "muted", "center")],
        "keyboard": [native(), rect(0, 0, 480, 34, "glass_bg"),
                     text(20, 2, 250, 30, "{sheet_title}", "title", "lit", case="upper"), *signs(460, 8)],
    }
    return skin
