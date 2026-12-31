"""Full Bleed: the cover fills the screen and drifts; the words stand in what is left."""
from PIL import Image

from kit import (Row, Skin, art, bar, facts, group, icon, image, indicators, menu, native, nothing_here, output, rect,
                 rows, text)


def fade(w, h, across):
    """White that goes from solid to clear, to be tinted in the background's colour."""
    out = Image.new("RGBA", (w, h))
    for i in range(w if across else h):
        t = i / ((w if across else h) - 1)
        alpha = round(255 * (1 - t) ** 1.6 if across else 255 * t ** 1.5)
        for j in range(h if across else w):
            out.putpixel((i, j) if across else (j, i), (255, 255, 255, alpha))
    return out


def shades(left=250, bottom=210):
    return [image(118, 0, left, 360, "left", tint="bg"), image(0, 360 - bottom, 480, bottom, "below", tint="bg")]


def tiny(x=462, y=12):
    return [text(x - 60, y, 60, 18, "{clock}", "small", "text", "right"),
            indicators(x - 62, y + 2, 13, "text", "accent"),
            text(x - 172, y, 44, 18, "{battery}", "small", "text", "right")]


def drifting(source="current"):
    return [rect(0, 0, 480, 360, "bg"), art(120, 0, 360, source, pan=True)]


def now_playing():
    return [
        *drifting(), *shades(),
        *tiny(),
        text(26, 180, 430, 94, "{title}", "title", lines=2, line_height=46),
        text(28, 274, 428, 24, "{artist}", "head", "accent", scroll=True),
        text(28, 300, 300, 18, "{album}", "small", scroll=True, **{"if": "!live"}),
        text(28, 300, 300, 18, "{station}", "small", scroll=True, **{"if": "live"}),
        text(360, 300, 96, 18, "{remaining}", "small", align="right", **{"if": "!live"}),
        *output(28, 326, 340, 18, "small", "muted"),
        icon(442, 328, 14, "heart", "accent", **{"if": "favorite"}),
        icon(420, 328, 14, "shuffle", "muted", **{"if": "shuffle"}),
        icon(398, 328, 14, "repeat_mode", "muted", **{"if": "repeat"}),
        icon(28, 24, 22, "pause_large", "text", **{"if": "paused"}),
        bar(0, 355, 480, 5, "progress", track="text/18", fill="accent", radius=0, **{"if": "!live"}),
        rect(0, 355, 480, 5, "accent", **{"if": "live"}),
    ]


def home():
    return [*drifting(), *shades(300, 120), *tiny(), rows(0, 40, 330, 6, 48, "home"),
            text(230, 326, 232, 18, "{title}", "small", align="right", **{"if": "has_track"}),
            bar(0, 355, 480, 5, "progress", track="text/18", fill="accent", radius=0, **{"if": "has_track & !live"})]


LIBRARY = ("songs", "album", "artist", "artists", "genres", "playlist", "queue", "folders", "search", "audiobooks",
           "podcasts", "videos", "albums")


def library():
    """The highlighted row's cover behind the list."""
    return [*drifting("focused"), rect(120, 0, 360, 360, "bg/35"), *shades(330, 120), *tiny(),
            text(26, 8, 240, 34, "{screen}", "head", scroll=True),
            rows(0, 48, 340, 7, 42, "library", **{"if": "!empty"}),
            text(340, 328, 122, 18, "{position}", "small", "text", "right", **{"if": "!empty"}),
            nothing_here(26, 130, 380, "title", "row", "left")]


def plain_list():
    return [rect(0, 0, 480, 360, "bg"), *tiny(), text(26, 8, 250, 34, "{screen}", "head", scroll=True),
            *menu(0, 48, 480, 42, "row", 7, 6, text(26, 308, 430, 0, "{status}", "small", "muted", lines=2,
                                                    line_height=17),
                  {"x": 477, "w": 3, "track": "bg", "thumb": "accent"}),
            nothing_here(26, 130, 380, "title", "row", "left")]


def gallery():
    row = [art(120, 0, 360, "row"), image(118, 0, 250, 360, "left", tint="bg"),
           image(0, 150, 480, 210, "below", tint="bg"),
           text(26, 220, 430, 50, "{label}", "title", scroll=True), text(28, 274, 428, 24, "{detail}", "head", "accent")]
    return [rect(0, 0, 480, 360, "bg"),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            text(28, 304, 200, 18, "{position}", "small"), *tiny()]


def page():
    return [rect(0, 0, 480, 360, "bg"), *tiny(), text(26, 8, 250, 34, "{screen}", "head", scroll=True),
            text(26, 44, 430, 40, "{page_title}", "head", "accent"),
            text(26, 80, 430, 0, "{page_body}", "small", "muted", lines=3, line_height=18),
            facts(26, 140, 430, 4, 25, "small", line="text/12"),
            rows(0, 248, 480, 2, 38, "row", **{"if": "has_facts"}),
            rows(0, 140, 480, 4, 42, "row", **{"if": "!has_facts"}),
            text(26, 326, 430, 0, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"})]


def sheet():
    return [rect(0, 0, 480, 360, "scrim/72"),
            text(90, 18, 300, 40, "{sheet_title}", "head", align="center", **{"if": "!danger"}),
            text(90, 18, 300, 40, "{sheet_title}", "head", "danger", "center", **{"if": "danger"}),
            text(70, 58, 340, 0, "{sheet_body}", "small", "muted", "center", lines=2, line_height=18),
            rows(60, 108, 360, 5, 46, "choice", "sheet")]


def build():
    skin = Skin(
        "full-bleed", "Full Bleed", "The cover fills the screen and drifts slowly; almost nothing else is there.",
        ["simple", "dark"],
        {"bg": "#0B0A0C", "text": "#F8F5F0", "muted": "#B8B2AE", "dim": "#8B8580", "accent": "cover",
         "track": "#2C292B", "sheet": "#151316", "glass": "#FFFFFF", "danger": "#FF7C6B", "success": "#7FD69B",
         "warning": "#F2C063"},
        {"title": ("Cormorant", 46), "head": ("Cormorant", 25), "row": ("Jost", 18), "small": ("Jost", 14)},
        images={"left": fade(200, 4, True), "below": fade(4, 160, False)})
    line = lambda h: [rect(0, 6, 5, h - 12, "accent")]
    skin.rows("home", Row(330, 48, x=26, right=8, font="home", label_only=True, fg="text/62", shift=6,
                          focused_behind=line(48)))
    skin.fonts["home"] = ("Cormorant", 34, "ascii")
    skin.rows("library", Row(340, 42, x=26, right=30, detail="small", stacked=True, detail_w=100, fg="text/78", shift=4,
                             fmuted="text", fmark="accent", focused_behind=line(42)))
    skin.rows("row", Row(480, 42, x=26, right=36, detail="small", detail_w=170, art=32, art_x=26, fg="text/78",
                         shift=4, fmuted="text", fmark="accent", focused_behind=line(42)))
    skin.rows("choice", Row(360, 46, x=20, right=20, detail="small", detail_w=1, fg="text/60", fmark="accent",
                            text={"align": "center"}, focused_behind=[rect(130, 43, 100, 2, "accent")]))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": gallery(),
        **{name: library() for name in LIBRARY}, "sheet": sheet(),
        "toast": [image(0, 200, 480, 160, "below", tint="bg"),
                  text(40, 306, 400, 0, "{message}", "row", "text", "center", lines=2, line_height=21,
                       **{"if": "!error"}),
                  text(40, 306, 400, 0, "{message}", "row", "danger", "center", lines=2, line_height=21,
                       **{"if": "error"})],
        "volume": [rect(0, 0, 480, 8, "bg/60", **{"if": "volume_wheel"}),
                   bar(0, 0, 480, 6, "volume", track="text/20", fill="text", radius=0, **{"if": "volume_wheel"}),
                   rect(472, 0, 8, 360, "bg/60", **{"if": "volume_buttons"}),
                   bar(474, 0, 6, 360, "volume", track="text/20", fill="text", radius=0, vertical=True,
                       **{"if": "volume_buttons"})],
        "scrub": [rect(0, 170, 480, 190, "bg"), text(26, 200, 300, 60, "{elapsed}", "title"),
                  text(28, 262, 300, 24, "of {duration}", "head", "accent"),
                  bar(0, 345, 480, 15, "progress", track="text/18", fill="accent", radius=0)],
        "keyboard": [native(), rect(0, 0, 480, 32, "bg"), text(16, 0, 300, 32, "{sheet_title}", "head"), *tiny(468, 7)],
    }
    return skin
