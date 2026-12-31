"""Grotesk: a Swiss poster. One typeface, one red, titles that climb the wall."""
from kit import (Row, Skin, art, bar, facts, group, icon, indicators, menu, native, nothing_here, output, rect, rows,
                 text)

WHITE, BLACK, RED = "#F4F2ED", "#111111", "#E3170A"


def signs(x=466, y=12, color="text"):
    return [text(x - 60, y, 60, 18, "{clock}", "small", color, "right"), indicators(x - 58, y + 2, 13, color, color),
            text(x - 170, y, 44, 18, "{battery}", "small", color, "right")]


def now_playing():
    return [
        rect(0, 0, 100, 360, "red"),
        # The title climbs the red wall: 344 long, turned about the wall's lower left corner.
        text(0, 352, 344, 100, "{title}", "title", "white", angle=-90, origin=[0, 352], lines=2, line_height=46),
        art(100, 0, 260),
        rect(100, 260, 380, 6, "red"), bar(100, 260, 380, 6, "progress", track="ink", fill="red", radius=0,
                                           **{"if": "!live"}),
        text(372, 8, 98, 18, "{clock}", "small"), text(372, 26, 98, 18, "{battery} %", "small"),
        indicators(468, 52, 13, "text", "red"),
        text(372, 214, 104, 40, "{queue_index}/{queue_length}", "row", "text", **{"if": "!live"}),
        text(372, 214, 104, 40, "Live", "row", "red", **{"if": "live"}),
        icon(372, 88, 16, "shuffle", "text", **{"if": "shuffle"}),
        icon(396, 88, 16, "repeat_mode", "text", **{"if": "repeat"}),
        icon(420, 88, 16, "heart", "red", **{"if": "favorite"}),
        text(108, 272, 190, 72, "{elapsed}", "giant", "text", tracking=-2, **{"if": "!live"}),
        text(108, 272, 190, 72, "Air", "giant", "text", tracking=-2, **{"if": "live"}),
        text(300, 274, 168, 24, "{artist}", "row", scroll=True),
        text(300, 298, 168, 18, "{album}", "small", scroll=True, **{"if": "!live"}),
        text(300, 298, 168, 18, "{station}", "small", scroll=True, **{"if": "live"}),
        *output(300, 330, 168, 18, "small", "muted"),
    ]


def home():
    return [
        rect(0, 0, 480, 360, "red"),
        rect(300, 0, 180, 360, "white"), art(300, 0, 180, **{"if": "has_art"}),
        text(312, 192, 156, 0, "{title}", "row", lines=2, line_height=23, **{"if": "has_track"}),
        text(312, 242, 156, 18, "{artist}", "small", "muted", **{"if": "has_track"}),
        text(312, 192, 156, 23, "Silence", "row", **{"if": "!has_track"}),
        text(312, 312, 156, 18, "{date}", "small"),
        text(312, 330, 60, 18, "{clock}", "small"), text(372, 330, 40, 18, "{battery}", "small"),
        indicators(468, 332, 13, "text", "red"),
        rows(0, 2, 300, 6, 59, "home"),
    ]


def plain_list():
    return [rect(0, 0, 44, 360, "red"),
            text(0, 352, 340, 44, "{screen}", "head", "white", angle=-90, origin=[0, 352]), *signs(),
            *menu(44, 40, 436, 45, "row", 7, 6,
                  text(56, 318, 412, 0, "{status}", "small", "muted", lines=2, line_height=17)),
            nothing_here(70, 120, 380, "head", "small", "left", action="red")]


def one_poster():
    row = [rect(0, 0, 480, 360, "white"), art(180, 0, 300, "row"),
           rect(0, 0, 180, 360, "red"),
           text(0, 352, 344, 126, "{label}", "title", "white", angle=-90, origin=[0, 352], lines=2, line_height=46),
           text(190, 306, 280, 26, "{detail}", "row", scroll=True)]
    return [{"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            text(190, 332, 200, 18, "{position}", "small", "muted"),
            text(136, 8, 40, 18, "{clock}", "small", "white", "right")]


def page():
    return [rect(0, 0, 44, 360, "red"),
            text(0, 352, 340, 44, "{screen}", "head", "white", angle=-90, origin=[0, 352]), *signs(),
            text(58, 38, 408, 30, "{page_title}", "head"),
            text(58, 70, 408, 0, "{page_body}", "small", "muted", lines=3, line_height=17),
            facts(58, 128, 408, 4, 26, "small", line="ink"),
            rows(44, 240, 436, 2, 40, "row", **{"if": "has_facts"}),
            rows(44, 128, 436, 4, 45, "row", **{"if": "!has_facts"}),
            text(58, 324, 408, 0, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"})]


def sheet():
    return [rect(0, 0, 480, 360, "scrim/45"), rect(120, 0, 360, 360, "red", **{"if": "!danger"}),
            rect(120, 0, 360, 360, "ink", **{"if": "danger"}),
            text(138, 14, 324, 56, "{sheet_title}", "head", "white", lines=2, line_height=26),
            text(138, 74, 324, 0, "{sheet_body}", "small", "white", lines=2, line_height=17),
            rows(120, 118, 360, 5, 47, "choice", "sheet")]


def build():
    skin = Skin(
        "grotesk", "Grotesk", "A Swiss poster: one heavy typeface, one red, and titles that climb the wall.",
        ["simple", "light"],
        {"bg": WHITE, "text": BLACK, "muted": "#4D4A47", "dim": "#7B7772", "accent": RED, "track": "#D2CFC8",
         "sheet": WHITE, "glass": BLACK, "danger": RED, "success": "#1C7A3E", "warning": "#A35A00"},
        {"giant": ("ArchivoBlack", 55, "ascii"), "title": ("ArchivoBlack", 42), "head": ("ArchivoBlack", 25),
         "row": ("Archivo", 19), "small": ("Archivo", 14)},
        colors={"red": RED, "white": WHITE, "ink": BLACK})
    skin.rows("row", Row(436, 45, x=14, right=30, detail="small", art=45, art_x=0, detail_w=150, ffg="white",
                         fmuted="white", mark="red", fmark="white", behind=[rect(14, 44, 408, 1, "track")],
                         focused_behind=[rect(0, 0, 436, 45, "ink")]))
    skin.rows("home", Row(300, 59, x=12, right=4, font="giant", label_only=True, fg="ink", ffg="white",
                          text={"tracking": -3, "case": "lower"}))
    skin.rows("choice", Row(360, 47, x=18, detail="small", detail_w=100, fg="white", ffg="ink", muted="white",
                            fmuted="ink", dim="white/60", mark="white", fmark="ink",
                            focused_behind=[rect(0, 0, 360, 47, "white")]))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": one_poster(),
        "sheet": sheet(),
        "toast": [rect(0, 288, 480, 72, "ink", **{"if": "!error"}), rect(0, 288, 480, 72, "red", **{"if": "error"}),
                  text(18, 288, 444, 72, "{message}", "row", "white", lines=2, line_height=24)],
        "volume": [group("volume_wheel", rect(0, 264, 480, 96, "ink"),
                         text(12, 268, 160, 88, "{volume}", "giant", "white", tracking=-2),
                         bar(180, 300, 282, 24, "volume", track="white/25", fill="red", radius=0)),
                   group("volume_buttons", rect(380, 0, 100, 360, "ink"),
                         bar(380, 0, 100, 360, "volume", track="ink", fill="red", radius=0, vertical=True),
                         text(380, 262, 100, 88, "{volume}", "title", "white", "center"))],
        "scrub": [rect(100, 200, 380, 160, "ink"), text(108, 226, 240, 80, "{elapsed}", "giant", "white", tracking=-2),
                  text(340, 262, 128, 24, "/ {duration}", "row", "white", "right"),
                  bar(100, 330, 380, 30, "progress", track="white/25", fill="red", radius=0)],
        "keyboard": [native(), rect(0, 0, 480, 34, "red"), text(14, 0, 300, 34, "{sheet_title}", "head", "white"),
                     *signs(466, 9, "white")],
    }
    return skin
