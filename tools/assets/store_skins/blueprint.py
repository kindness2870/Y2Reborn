"""Blueprint: the player as a technical drawing, with measurements, a title block and a parts list."""
from kit import (Row, Skin, art, bar, draw, facts, group, icon, image, indicators, menu, native, nothing_here, output,
                 rect, rgba, rows, text)

BLUE, LINE, CHALK, PENCIL = "#12468C", "#5E8CC8", "#F2F7FF", "#FFE27A"


def grid():
    """One quarter of the sheet; drawn four times."""
    def paint(d, s):
        d.rectangle([0, 0, 240 * s, 180 * s], fill=rgba(BLUE))
        for i in range(0, 240, 12):
            tone = "#2A5DA3" if i % 60 == 0 else "#1C5098"
            d.rectangle([i * s, 0, (i + 1) * s - 1, 180 * s], fill=rgba(tone))
            if i < 180:
                d.rectangle([0, i * s, 240 * s, (i + 1) * s - 1], fill=rgba(tone))
    return draw(240, 180, paint)


def arrow():
    def paint(d, s):
        d.polygon([(0, 5 * s), (11 * s, 1.5 * s), (11 * s, 8.5 * s)], fill=rgba("#FFFFFF"))
    return draw(12, 10, paint)


def hatch():
    """Section lines, the played part of the measuring line."""
    def paint(d, s):
        for x in range(-16, 32, 8):
            d.line([(x * s, 16 * s), ((x + 16) * s, 0)], fill=rgba(CHALK), width=round(1.4 * s))
    return draw(16, 16, paint)


def balloon():
    def paint(d, s):
        d.ellipse([s, s, 25 * s, 25 * s], fill=rgba(PENCIL))
    return draw(26, 26, paint)


def paper():
    return [image(x, y, 240, 180, "grid") for y in (0, 180) for x in (0, 240)]


def measure(x, y, w, value, color="chalk", **more):
    """A dimension line across: arrows at both ends, the measure in a gap."""
    room = min(w - 30, 110)
    side = (w - room) / 2
    return group(more.pop("if", ""), rect(x, y + 4, side, 1, color), rect(x + w - side, y + 4, side, 1, color),
                 image(x, y, 12, 10, "arrow", tint=color), image(x + w - 12, y, 12, 10, "arrow", tint=color, angle=180),
                 text(x + side, y - 5, room, 20, value, "small", color, "center", **more))


def frame(x, y, w, h, color="chalk"):
    return rect(x, y, w, h, color, stroke=1)


def cell(x, y, w, h, name, value, font="small", **more):
    return [frame(x, y, w + 1, h + 1), text(x + 5, y + 2, w - 10, 11, name, "tiny", "line"),
            *([text(x + 5, y + 12, w - 10, h - 13, value, font, scroll=True, **more)] if value else [])]


def border():
    """The sheet's frame with its fold marks."""
    return [*paper(), frame(6, 6, 468, 348),
            *[rect(x, y, 1, 6, "chalk") for x in (123, 240, 357) for y in (0, 354)],
            *[rect(x, y, 6, 1, "chalk") for y in (93, 180, 267) for x in (0, 474)]]


def now_playing():
    return [
        *border(),
        measure(34, 18, 180, "{queue_index} of {queue_length}", **{"if": "!live"}),
        measure(34, 18, 180, "LIVE", **{"if": "live"}),
        rect(34, 30, 1, 8, "line"), rect(213, 30, 1, 8, "line"),
        art(34, 40, 180), rect(34, 40, 180, 180, "blue/22"), frame(33, 39, 182, 182),
        rect(20, 130, 208, 1, "chalk/55"), rect(124, 32, 1, 196, "chalk/55"),
        text(234, 16, 230, 72, "{title}", "note", "pencil", lines=2, line_height=32, angle=-2),
        rect(236, 96, 220, 1, "pencil"),
        *cell(236, 108, 226, 36, "DRAWN BY", "{artist}", "row"),
        group("!live", *cell(236, 144, 226, 34, "ASSEMBLY", "{album}")),
        group("live", *cell(236, 144, 226, 34, "ASSEMBLY", "{station}")),
        *cell(236, 178, 150, 34, "MATERIAL", "{quality}"), *cell(386, 178, 76, 34, "TRACK", "{track_number}"),
        frame(236, 212, 227, 35), text(241, 214, 216, 11, "CONNECTED TO", "tiny", "line"),
        *output(241, 224, 216, 21, "small", "chalk"),
        rect(28, 262, 1, 40, "chalk"), rect(452, 262, 1, 40, "chalk"),
        frame(28, 270, 425, 24, "line"),
        group("!live", bar(28, 271, 424, 22, "progress", track="blue/0", fill_image="hatch", fill_mode="tile"),
              text(28, 300, 90, 18, "{elapsed}", "small", "pencil"),
              text(362, 300, 90, 18, "{duration}", "small", "chalk", "right"),
              measure(120, 305, 240, "{remaining}")),
        text(28, 270, 424, 24, "LENGTH NOT SPECIFIED", "small", "line", "center", **{"if": "live"}),
        rect(6, 326, 468, 1, "chalk"),
        text(14, 327, 90, 26, "{clock}", "row"), text(84, 327, 60, 26, "{battery}%", "small"),
        indicators(200, 334, 13, "chalk", "pencil"),
        text(344, 327, 122, 26, "IN MOTION", "small", "pencil", "right", **{"if": "playing"}),
        text(344, 327, 122, 26, "AT REST", "small", "chalk", "right", **{"if": "!playing"}),
        icon(226, 333, 14, "shuffle", "chalk", **{"if": "shuffle"}),
        icon(248, 333, 14, "repeat_mode", "chalk", **{"if": "repeat"}),
        icon(270, 333, 14, "heart", "pencil", **{"if": "favorite"}),
    ]


def footer(name="{screen}"):
    return [rect(6, 326, 468, 28, "blue"), frame(6, 326, 468, 28), text(14, 327, 200, 26, name, "row", scroll=True),
            rect(222, 326, 1, 28, "chalk"), text(230, 327, 60, 26, "{clock}", "small"),
            text(284, 327, 50, 26, "{battery}%", "small"), indicators(388, 334, 13, "chalk", "pencil"),
            rect(396, 326, 1, 28, "chalk")]


def home():
    return [
        *border(), text(20, 12, 250, 34, "General arrangement", "note", "pencil", angle=-1),
        rows(16, 52, 236, 6, 44, "home"),
        art(286, 66, 150), rect(286, 66, 150, 150, "blue/22"), frame(285, 65, 152, 152),
        measure(286, 46, 150, "FIG. 1"), rect(286, 56, 1, 8, "line"), rect(435, 56, 1, 8, "line"),
        *[rect(262 + i * 6, 74, 3, 1, "pencil") for i in range(4)],
        *cell(272, 236, 190, 34, "NOW IN PRODUCTION", None),
        text(277, 248, 180, 21, "{title}", "small", "chalk", scroll=True, **{"if": "has_track"}),
        text(277, 248, 180, 21, "Nothing yet", "small", "line", **{"if": "!has_track"}),
        *cell(272, 270, 190, 34, "DATE", "{date}"), *footer("Reborn"),
        text(402, 327, 66, 26, "SHEET 1", "small"),
    ]


def plain_list():
    return [*border(), rect(6, 6, 468, 24, "blue"), frame(6, 6, 468, 24),
            text(14, 6, 40, 24, "ITEM", "tiny", "line"), text(62, 6, 150, 24, "DESCRIPTION", "tiny", "line"),
            text(300, 6, 150, 24, "SPECIFICATION", "tiny", "line", "right"),
            *menu(6, 30, 468, 37, "row", 8, 6,
                  text(16, 266, 450, 54, "Note: {status}", "small", "pencil", lines=3, line_height=17)),
            nothing_here(60, 110, 360, "note", "small", action="pencil"), *footer(),
            text(402, 327, 66, 26, "{position}", "small", align="center")]


def one_part():
    row = [*border(), art(36, 52, 230, "row"), rect(36, 52, 230, 230, "blue/22"), frame(35, 51, 232, 232),
           measure(36, 28, 230, "{position}"), rect(24, 167, 254, 1, "chalk/55"), rect(151, 42, 1, 250, "chalk/55"),
           text(284, 40, 180, 130, "{label}", "note", "pencil", lines=4, line_height=32, angle=-2),
           *cell(284, 190, 178, 40, "DRAWN BY", "{detail}", "row"), *cell(284, 230, 178, 36, "SCALE", "1 : 1")]
    return [{"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            *footer("Albums"), text(402, 327, 66, 26, "FRONT", "small", align="center")]


def page():
    return [*border(), text(20, 10, 440, 34, "{page_title}", "note", "pencil"),
            text(20, 46, 440, 0, "{page_body}", "small", lines=3, line_height=17),
            facts(20, 104, 440, 5, 25, "small", "line", line="line/60"),
            rows(6, 238, 468, 2, 40, "row", **{"if": "has_facts"}),
            rows(6, 104, 468, 4, 40, "row", **{"if": "!has_facts"}),
            rect(7, 288, 466, 37, "blue", **{"if": "has_status & !has_facts"}),
            text(20, 290, 440, 0, "{status}", "small", "pencil", lines=2, line_height=16,
                 **{"if": "has_status & !has_facts"}),
            *footer()]


def detail_sheet():
    return [rect(0, 0, 480, 360, "scrim/55"), rect(60, 16, 360, 328, "blue"), frame(60, 16, 360, 328),
            frame(64, 20, 352, 320), text(78, 22, 324, 40, "{sheet_title}", "note", "pencil", **{"if": "!danger"}),
            text(78, 22, 324, 40, "{sheet_title}", "note", "danger", **{"if": "danger"}),
            text(78, 64, 324, 0, "{sheet_body}", "small", lines=2, line_height=17), rect(64, 104, 352, 1, "chalk"),
            rows(64, 106, 352, 5, 46, "choice", "sheet")]


def build():
    skin = Skin(
        "blueprint", "Blueprint", "Your player as a technical drawing: measured covers, a title block, a parts list.",
        ["dark"],
        {"bg": BLUE, "text": CHALK, "muted": "#B7CDEE", "dim": "#8FB0DE", "accent": PENCIL, "track": "#2A5DA3",
         "sheet": "#0F3D7A", "glass": CHALK, "danger": "#FFB0A0", "success": "#A8F0C0", "warning": PENCIL},
        {"note": ("ArchitectsDaughter", 25), "row": ("ShareTechMono", 18), "small": ("ShareTechMono", 15),
         "tiny": ("ShareTechMono", 11, "ascii")},
        colors={"blue": BLUE, "chalk": CHALK, "line": "#A9C5EC", "pencil": PENCIL},
        images={"grid": grid(), "arrow": arrow(), "hatch": hatch(), "balloon": balloon()})
    number = lambda h, color: text(10, 0, 30, h, "{number}", "small", color, "center")
    def looks(w, h):
        return {"behind": [rect(0, h - 1, w, 1, "line/60"), number(h, "line")],
                "focused_behind": [rect(0, 0, w, h - 1, "chalk"), image(12, h // 2 - 13, 26, 26, "balloon"),
                                   number(h, "blue")],
                "ffg": "blue", "fmuted": "blue", "fmark": "blue", "mark": "pencil"}
    skin.rows("row", Row(468, 37, x=56, right=30, detail="small", art=29, art_x=54, detail_w=160, **looks(468, 37)))
    skin.rows("choice", Row(352, 46, x=56, right=28, detail="small", detail_w=100, **looks(352, 46)))
    skin.rows("home", Row(236, 44, x=50, right=6, label_only=True, **looks(236, 44)))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": one_part(),
        "sheet": detail_sheet(),
        "toast": [rect(50, 270, 380, 56, "pencil", **{"if": "!error"}),
                  rect(50, 270, 380, 56, "danger", **{"if": "error"}),
                  text(64, 272, 352, 52, "{message}", "small", "blue", "center", lines=2, line_height=19)],
        "volume": [rect(28, 256, 424, 70, "blue"), frame(28, 256, 424, 70), measure(44, 266, 392, "VOLUME {volume}"),
                   frame(44, 288, 392, 24, "line"),
                   bar(44, 289, 392, 22, "volume", track="blue/0", fill_image="hatch", fill_mode="tile")],
        "scrub": [rect(7, 250, 466, 76, "blue"), frame(28, 262, 425, 32, "line"),
                  bar(28, 263, 424, 30, "progress", track="blue/0", fill_image="hatch", fill_mode="tile"),
                  text(28, 296, 200, 30, "{elapsed}", "note", "pencil"),
                  text(252, 300, 200, 20, "of {duration}", "small", "chalk", "right")],
        "keyboard": [native(), rect(0, 0, 480, 34, "blue"), rect(0, 33, 480, 1, "chalk"),
                     text(14, 0, 300, 33, "{sheet_title}", "note", "pencil"),
                     text(400, 0, 66, 33, "{clock}", "small", "chalk", "right")],
    }
    return skin
