"""Gazette: tonight's paper. The song is the headline."""
from kit import (Row, Skin, art, bar, draw, facts, group, icon, image, indicators, menu, native, nothing_here, output,
                 rect, rgba, rows, text)

PAPER, INK, GREY = "#EFE9DA", "#191613", "#4F4840"


def hand():
    """A printer's fist, pointing right."""
    def paint(d, s):
        d.rounded_rectangle([0, 4 * s, 6 * s, 18 * s], s, fill=rgba(PAPER))
        d.rounded_rectangle([7 * s, 4 * s, 19 * s, 18 * s], 4 * s, fill=rgba(PAPER))
        d.rounded_rectangle([12 * s, 5 * s, 31 * s, 9.5 * s], 2 * s, fill=rgba(PAPER))
        for y in (10.6, 13.6):
            d.line([(12 * s, y * s), (19 * s, y * s)], fill=rgba(INK), width=round(0.9 * s))
    return draw(32, 22, paint)


def ornament():
    def paint(d, s):
        for x in (30, 45, 60):
            d.polygon([((x - 5) * s, 5 * s), (x * s, s), ((x + 5) * s, 5 * s), (x * s, 9 * s)], fill=rgba(INK))
        d.rectangle([0, 4.6 * s, 20 * s, 5.4 * s], fill=rgba(INK))
        d.rectangle([70 * s, 4.6 * s, 90 * s, 5.4 * s], fill=rgba(INK))
    return draw(90, 10, paint)


def double(y, x=14, w=452):
    return [rect(x, y, w, 2, "text"), rect(x, y + 4, w, 1, "text")]


def dateline(y):
    return [rect(14, y, 452, 1, "text"), text(14, y, 150, 20, "{date}", "small"),
            text(165, y, 150, 20, "{clock}", "small", align="center"),
            text(396, y, 70, 20, "{battery} pct.", "small", align="right"), indicators(388, y + 4, 12, "text", "text"),
            rect(14, y + 20, 452, 1, "text")]


def now_playing():
    return [
        text(14, 2, 452, 40, "The Reborn Gazette", "mast", align="center"), *dateline(44),
        text(14, 70, 452, 84, "{title}", "headline", align="center", lines=2, line_height=41),
        image(195, 157, 90, 10, "ornament"),
        rect(14, 174, 138, 138, "text"), art(15, 175, 136),
        text(14, 313, 138, 16, "Picture: {album}", "caption", "muted", scroll=True, **{"if": "!live"}),
        text(14, 313, 138, 16, "Picture: {station}", "caption", "muted", scroll=True, **{"if": "live"}),
        rect(162, 174, 1, 154, "text"),
        text(172, 172, 150, 22, "By {artist}", "byline", scroll=True),
        rect(172, 196, 146, 1, "text"),
        text(172, 200, 148, 0, "“{title}” by {artist} is being played this very moment, our listener reports.",
             "body", lines=6, line_height=18, **{"if": "playing"}),
        text(172, 200, 148, 0, "Silence fell when “{title}” by {artist} was halted. Its return is expected.",
             "body", lines=6, line_height=18, **{"if": "!playing"}),
        rect(328, 174, 1, 154, "text"),
        text(338, 172, 128, 22, "Particulars", "byline"), rect(338, 196, 128, 1, "text"),
        *output(338, 200, 128, 18, "body", "text"),
        text(338, 218, 128, 18, "{quality}", "body", scroll=True),
        text(338, 236, 128, 18, "No. {queue_index} of {queue_length}", "body", **{"if": "!live"}),
        text(338, 236, 128, 18, "By wireless", "body", **{"if": "live"}),
        text(338, 254, 128, 18, "In mixed order", "body", **{"if": "shuffle"}),
        text(338, 272, 128, 18, "To be repeated", "body", **{"if": "repeat"}),
        text(338, 290, 128, 18, "Reader's favourite", "caption", **{"if": "favorite"}),
        group("!live", rect(82, 344, 316, 1, "text"), bar(82, 341, 316, 7, "progress", track="paper/0", fill="text",
                                                         radius=0),
              text(14, 335, 64, 20, "{elapsed}", "small"), text(402, 335, 64, 20, "{duration}", "small", align="right")),
        group("live", *double(341)),
    ]


def home():
    return [
        text(14, 2, 452, 40, "The Reborn Gazette", "mast", align="center"), *dateline(44),
        text(14, 70, 210, 22, "Inside this issue", "byline"), rect(14, 94, 210, 2, "text"),
        rows(14, 100, 210, 6, 40, "home"), rect(236, 72, 1, 274, "text"),
        text(248, 68, 218, 66, "{title}", "second", lines=2, line_height=31, **{"if": "has_track"}),
        text(248, 68, 218, 66, "No news is good news", "second", lines=2, line_height=31, **{"if": "!has_track"}),
        text(248, 134, 218, 20, "By {artist}", "caption", "muted", **{"if": "has_track"}),
        rect(248, 158, 218, 188, "text", **{"if": "has_art"}),
        group("has_art", art(263, 158, 188)),
    ]


def heading():
    return [text(14, 0, 300, 38, "{screen}", "second", scroll=True), text(396, 8, 70, 20, "{clock}", "small", align="right"),
            indicators(410, 12, 12, "text", "text"), text(280, 8, 56, 20, "{battery} pct.", "small", align="right"),
            *double(38)]


def plain_list():
    return [*heading(),
            *menu(14, 46, 452, 38, "row", 8, 7,
                  text(14, 318, 452, 0, "{status}", "caption", "muted", lines=2, line_height=17)),
            nothing_here(60, 120, 360, "second", "body", muted="muted", action="text")]


def one_review():
    row = [text(14, 48, 452, 46, "{label}", "headline", align="center"),
           text(14, 96, 452, 22, "Reviewed: the new work by {detail}", "caption", "muted", "center"),
           rect(131, 124, 218, 218, "text"), art(132, 125, 216, "row")]
    column = lambda x: [rect(x, 126 + i * 9, 104 if i % 6 != 5 else 60, 2, "text/22") for i in range(24)]
    return [text(14, 2, 452, 32, "Arts & Records", "second", align="center"), *double(36),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            *column(14), *column(362), text(14, 344, 452, 16, "Page {position}", "caption", "muted", "center")]


def page():
    return [*heading(), text(14, 48, 452, 26, "{page_title}", "byline"),
            text(14, 76, 452, 0, "{page_body}", "body", "muted", lines=3, line_height=18),
            facts(14, 136, 452, 4, 25, "body", line="text/40"),
            rows(14, 242, 452, 2, 38, "row", **{"if": "has_facts"}),
            rows(14, 136, 452, 4, 38, "row", **{"if": "!has_facts"}),
            text(14, 322, 452, 0, "{status}", "caption", "muted", lines=2, line_height=17, **{"if": "has_status"})]


def notice():
    return [rect(0, 0, 480, 360, "scrim/45"), rect(70, 14, 340, 332, "paper"), rect(74, 18, 332, 324, "text", stroke=3),
            rect(80, 24, 320, 312, "text", stroke=1),
            text(92, 28, 296, 34, "{sheet_title}", "second", align="center", **{"if": "!danger"}),
            text(92, 28, 296, 34, "{sheet_title}", "second", "danger", "center", **{"if": "danger"}),
            image(195, 64, 90, 10, "ornament"),
            text(92, 78, 296, 0, "{sheet_body}", "body", "muted", "center", lines=2, line_height=18),
            rows(88, 120, 304, 5, 41, "choice", "sheet")]


def build():
    skin = Skin(
        "gazette", "Gazette", "Tonight's newspaper: the song is the headline, your lists are the small ads.",
        ["simple", "light"],
        {"bg": PAPER, "text": INK, "muted": GREY, "dim": "#7C7366", "accent": INK, "track": "#CFC6B2", "sheet": PAPER,
         "glass": INK, "danger": "#9C1C12", "success": "#2B5C36", "warning": "#7A4A00"},
        {"mast": ("UnifrakturCook", 38, "ascii"), "headline": ("Playfair", 37), "second": ("Playfair", 25),
         "byline": ("Playfair", 17), "body": ("OldStandard", 16), "small": ("OldStandard", 14),
         "caption": ("OldStandardItalic", 15)},
        colors={"paper": PAPER},
        images={"hand": hand(), "ornament": ornament()})
    def lines(w, h):
        return {"behind": [rect(0, h - 1, w, 1, "text/35")],
                "focused_behind": [rect(0, 1, w, h - 3, "text"), image(8, h // 2 - 11, 32, 22, "hand", **{"if": "!row_art & !numbered"})],
                "ffg": "paper", "fmuted": "paper", "fmark": "paper"}
    skin.rows("row", Row(452, 38, x=8, right=28, font="byline", detail="body", small="caption", art=30, art_x=4,
                         detail_w=160, shift=40, cover_shift=0, **lines(452, 38)))
    skin.rows("home", Row(210, 40, x=4, right=6, font="byline", label_only=True, shift=42, **lines(210, 40)))
    skin.rows("choice", Row(304, 41, x=8, right=28, font="byline", detail="body", detail_w=80, shift=40,
                            **lines(304, 41)))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": one_review(),
        "sheet": notice(),
        "toast": [rect(40, 282, 400, 60, "text"), rect(44, 286, 392, 52, "paper", stroke=1),
                  text(56, 284, 368, 56, "{message}", "body", "paper", "center", lines=2, line_height=19)],
        "volume": [rect(50, 270, 380, 72, "paper"), rect(50, 270, 380, 72, "text", stroke=3),
                   text(66, 276, 200, 28, "Loudness", "byline"), text(334, 276, 80, 28, "{volume}", "byline", align="right"),
                   rect(66, 320, 348, 1, "text"), bar(66, 314, 348, 13, "volume", track="paper/0", fill="text", radius=0)],
        "scrub": [rect(0, 256, 480, 104, "paper"), *double(258),
                  text(14, 268, 200, 50, "{elapsed}", "headline"), text(266, 280, 200, 28, "of {duration}", "byline",
                                                                       align="right"),
                  rect(14, 337, 452, 1, "text"), bar(14, 330, 452, 15, "progress", track="paper/0", fill="text", radius=0)],
        "keyboard": [native(), rect(0, 0, 480, 34, "paper"), text(14, 0, 330, 32, "{sheet_title}", "second"),
                     text(396, 6, 70, 20, "{clock}", "small", align="right"), rect(0, 33, 480, 1, "text")],
    }
    return skin
