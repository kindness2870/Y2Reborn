"""Departures: a split-flap board for the lists, a boarding pass for the song."""
from kit import (Row, Skin, art, bar, draw, facts, group, image, indicators, menu, native, nothing_here, output, part,
                 rect, rgba, rows, text)

BOARD, FLAP, AMBER, WHITE = "#0C0D0F", "#1D2024", "#FFC629", "#F4F1E6"
CELL = 15           # one flap; the board's letters are spaced to fit it
PAPER, INK, NAVY = "#F7F3E6", "#1B2440", "#1F3A6E"


def flaps(count, h, face, top):
    """A row of flaps; the split and the hinges go over the letters (`split`)."""
    def paint(d, s):
        for i in range(count):
            x = i * CELL * s
            d.rounded_rectangle([x + s // 2, 0, x + (CELL - 1) * s, h * s - 1], 2 * s, fill=rgba(face))
            d.rounded_rectangle([x + s // 2, 0, x + (CELL - 1) * s, h * s // 2], 2 * s, fill=rgba(top))
    return draw(count * CELL, h, paint)


def split():
    def paint(d, s):
        d.rectangle([0, 0, 8 * s, s], fill=(0, 0, 0, 190))
        d.rectangle([0, s, 8 * s, 2 * s], fill=(255, 255, 255, 22))
    return draw(8, 2, paint)


def plane(colour):
    """The flown part of the route: a line with the plane at its tip (stretched, its right end kept)."""
    def paint(d, s):
        d.rectangle([0, 12.5 * s, 20 * s, 15.5 * s], fill=rgba(colour))
        shape = [(10, 12), (18, 12), (12, 1), (16, 1), (26, 12), (34, 12), (38, 14), (34, 16), (26, 16), (16, 27),
                 (12, 27), (18, 16), (10, 16), (7, 20), (5, 20), (6.5, 14), (5, 8), (7, 8)]
        d.polygon([((x + 6) * s, y * s) for x, y in shape], fill=rgba(colour))
    return draw(46, 28, paint)


def route():
    def paint(d, s):
        for x in range(0, 360, 10):
            d.ellipse([(x + 3) * s, 12.5 * s, (x + 6) * s, 15.5 * s], fill=rgba("#A9A793"))
    return draw(360, 28, paint)


def barcode():
    widths = [2, 1, 3, 1, 1, 2, 4, 1, 2, 1, 1, 3, 2, 1, 1, 4, 1, 2, 3, 1, 1, 1, 2, 3, 1, 2, 1, 4, 1, 1, 2, 1, 3, 1, 2, 2]
    def paint(d, s):
        x = 0
        for i, w in enumerate(widths * 2):
            if i % 2 == 0:
                d.rectangle([x * s, 0, (x + w) * s - 1, 40 * s], fill=rgba(INK))
            x += w
    return draw(sum(widths) * 2, 40, paint)


def notch():
    def paint(d, s):
        d.ellipse([0, 0, 16 * s, 16 * s], fill=rgba(BOARD))
    return draw(16, 16, paint)


def header(title, x=14):
    return [rect(0, 0, 480, 40, "yellow"), text(x, 0, 220, 40, title, "sign", "board", scroll=True, case="upper"),
            text(392, 0, 78, 40, "{clock}", "sign", "board", "right"),
            indicators(384, 13, 14, "board", "board")]


def field(x, y, w, name, value, font="body", color="ink", **more):
    """A box of the boarding pass: a small heading over its value."""
    return group(more.pop("if", ""), text(x, y, w, 13, name, "tiny", "faded"),
                 text(x, y + 13, w, 22, value, font, color, **more))


def now_playing():
    stub = 344
    return [
        rect(0, 0, 480, 360, "board"),
        rect(12, 14, 456, 332, "paper", radius=12),
        rect(12, 14, 456, 40, "navy", radius=12), rect(12, 40, 456, 14, "navy"),
        text(28, 14, 200, 40, "BOARDING PASS", "sign", "paper", **{"if": "!live"}),
        text(28, 14, 200, 40, "OPEN TICKET", "sign", "paper", **{"if": "live"}),
        text(stub, 14, 112, 40, "{clock}", "sign", "paper", "right"),
        indicators(330, 27, 14, "paper", "yellow"),
        *[rect(stub - 12, y, 2, 6, "faded") for y in range(66, 336, 12)],
        image(stub - 19, 46, 16, 16, "notch"), image(stub - 19, 338, 16, 16, "notch"),
        text(28, 62, 296, 13, "FLIGHT", "tiny", "faded"),
        text(28, 74, 296, 0, "{title}", "title", "ink", lines=2, line_height=27, case="upper"),
        field(28, 134, 296, "OPERATED BY", "{artist}", "row", scroll=True),
        field(28, 172, 296, "ROUTE", "{album}", scroll=True, **{"if": "!live"}),
        field(28, 172, 296, "STATION", "{station}", scroll=True, **{"if": "live"}),
        group("!live", bar(28, 214, 296, 28, "progress", track_image="route", fill_image="plane", slice=[2, 0, 42, 0]),
              text(28, 242, 100, 18, "{elapsed}", "body", "ink"),
              text(224, 242, 100, 18, "{duration}", "body", "ink", "right")),
        field(28, 268, 70, "SEAT", "{queue_index}/{queue_length}", **{"if": "!live"}),
        field(28, 268, 70, "SEAT", "FREE", **{"if": "live"}),
        field(104, 268, 220, "CLASS", "{quality}", scroll=True),
        text(28, 306, 296, 13, "GATE", "tiny", "faded"),
        *output(28, 318, 296, 20, "body", "ink"),
        rect(stub, 64, 112, 112, "ink"), art(stub + 2, 66, 108),
        rect(stub, 186, 112, 26, "green", radius=4, **{"if": "playing"}),
        text(stub, 186, 112, 26, "IN THE AIR", "small", "paper", "center", **{"if": "playing"}),
        rect(stub, 186, 112, 26, "red", radius=4, **{"if": "!playing"}),
        text(stub, 186, 112, 26, "DELAYED", "small", "paper", "center", **{"if": "!playing"}),
        text(stub, 218, 112, 18, "SHUFFLE", "small", "ink", "center", **{"if": "shuffle"}),
        text(stub, 236, 112, 18, "ROUND TRIP", "small", "ink", "center", **{"if": "repeat & !repeat_one"}),
        text(stub, 236, 112, 18, "HOLDING", "small", "ink", "center", **{"if": "repeat_one"}),
        text(stub, 254, 112, 18, "FREQUENT FLYER", "small", "red", "center", **{"if": "favorite"}),
        image(stub + 1, 284, 110, 44, "barcode"),
    ]


def home():
    return [rect(0, 0, 480, 360, "board"), *header("DEPARTURES"),
            text(16, 44, 260, 16, "DESTINATION", "tiny", "muted"), text(330, 44, 136, 16, "NOW IN THE AIR", "tiny", "muted"),
            rows(12, 62, 300, 6, 48, "home"),
            rect(330, 64, 136, 136, "flap"), art(332, 66, 132),
            text(330, 206, 136, 0, "{title}", "small", "yellow", lines=2, line_height=17, case="upper",
                 **{"if": "has_track"}),
            text(330, 244, 136, 18, "{artist}", "small", "white", case="upper", **{"if": "has_track"}),
            text(330, 206, 136, 18, "NO FLIGHTS", "small", "muted", **{"if": "!has_track"}),
            text(330, 300, 136, 16, "BATTERY", "tiny", "muted"),
            text(330, 314, 136, 30, "{battery}%", "sign", "white")]


def board():
    status = text(14, 322, 452, 0, "{status}", "small", "muted", lines=2, line_height=16)
    bar_look = {"x": 474, "w": 3, "track": "flap", "thumb": "yellow"}
    return [rect(0, 0, 480, 360, "board"), *header("{screen}"),
            *menu(0, 48, 472, 38, "row", 8, 7, status, bar_look),
            nothing_here(40, 120, 400, "sign", "body", color="yellow", action="yellow")]


def one_flight():
    row = [rect(20, 58, 236, 236, "flap"), art(22, 60, 232, "row"),
           text(274, 60, 190, 14, "DESTINATION", "tiny", "muted"),
           text(274, 76, 190, 0, "{label}", "title", "yellow", lines=4, line_height=29, case="upper"),
           text(274, 208, 190, 14, "OPERATED BY", "tiny", "muted"),
           text(274, 222, 190, 0, "{detail}", "row", "white", lines=2, line_height=22, case="upper"),
           rect(274, 270, 190, 26, "flap", radius=3),
           text(284, 270, 172, 26, "ON TIME", "small", "green_light")]
    return [rect(0, 0, 480, 360, "board"),
            {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            *header("ARRIVALS"), rect(0, 312, 480, 48, "flap"),
            text(20, 312, 440, 48, "BELT {position}", "row", "white", case="upper")]


def page():
    return [rect(0, 0, 480, 360, "board"), *header("{screen}"),
            text(16, 48, 448, 28, "{page_title}", "row", "yellow", case="upper"),
            text(16, 76, 448, 0, "{page_body}", "small", "white", lines=3, line_height=18),
            facts(16, 136, 448, 4, 25, "small", value="yellow", line="flap"),
            rows(0, 242, 472, 2, 38, "row", **{"if": "has_facts"}),
            rows(0, 136, 472, 4, 38, "row", **{"if": "!has_facts"}),
            text(16, 324, 448, 0, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"})]


def sheet():
    return [rect(0, 0, 480, 360, "scrim/65"), rect(40, 34, 400, 292, "paper", radius=10),
            rect(40, 34, 400, 38, "navy", radius=10, **{"if": "!danger"}), rect(40, 60, 400, 12, "navy", **{"if": "!danger"}),
            rect(40, 34, 400, 38, "red", radius=10, **{"if": "danger"}), rect(40, 60, 400, 12, "red", **{"if": "danger"}),
            text(56, 34, 368, 38, "{sheet_title}", "row", "paper", scroll=True, case="upper"),
            text(56, 80, 368, 0, "{sheet_body}", "small", "ink", lines=2, line_height=17),
            rows(48, 122, 384, 5, 39, "choice", "sheet")]


def build():
    skin = Skin(
        "departures", "Departures",
        "Your lists on a split-flap airport board, the song on a boarding pass with a plane that flies along it.",
        ["dark"],
        {"bg": BOARD, "text": WHITE, "muted": "#9AA0A8", "dim": "#747A84", "accent": AMBER, "track": FLAP,
         "sheet": "#17191D", "glass": "#FFFFFF", "danger": "#E2574C", "success": "#4CC27A", "warning": AMBER},
        {"title": ("B612MonoBold", 23), "sign": ("B612MonoBold", 18, "ascii"), "row": ("B612Mono", 17),
         "body": ("B612Mono", 15), "small": ("B612Mono", 13), "tiny": ("B612Mono", 10, "ascii")},
        colors={"board": BOARD, "flap": FLAP, "yellow": AMBER, "white": WHITE, "paper": PAPER, "ink": INK,
                "navy": NAVY, "faded": "#77745F", "green": "#23734A", "green_light": "#5FD08E", "red": "#B3312A"},
        images={"flaps": flaps(20, 32, FLAP, "#26292E"), "flaps_lit": flaps(20, 32, "#F0B51C", AMBER),
                "split": split(), "plane": plane(INK), "route": route(), "barcode": barcode(), "notch": notch()})
    # The font's letters are 0.65 of its size wide; the rest of the flap is letter spacing.
    spaced = {"case": "upper", "tracking": round(CELL - 17 * 0.65, 2)}
    flat = {"ffg": "board", "fmuted": "yellow", "fmark": "yellow", "fnumber": "board"}
    over = [image(12, 18, 300, 2, "split")]
    skin.rows("row", Row(472, 38, x=14, right=26, detail="small", detail_w=126, detail_scroll=True, text=spaced,
                         detail_text={"case": "upper", "align": "left"}, behind=[image(12, 3, 300, 32, "flaps")],
                         focused_behind=[image(12, 3, 300, 32, "flaps_lit")], over=over, focused_over=over, **flat))
    for name in ("row", "row_focused"):
        for element in skin.parts[name]:
            fit_flaps(element)
    lift = [image(0, 23, 300, 2, "split")]
    skin.rows("home", Row(300, 48, x=2, right=0, font="title", label_only=True,
                          text={"case": "upper", "tracking": round(20 - 23 * 0.65, 2)}, ffg="board",
                          behind=[image(0, 4, 300, 40, "flaps_home")], over=lift, focused_over=lift,
                          focused_behind=[image(0, 4, 300, 40, "flaps_home_lit")]))
    skin.images["flaps_home"] = flaps(15, 30, FLAP, "#26292E")
    skin.images["flaps_home_lit"] = flaps(15, 30, "#F0B51C", AMBER)
    skin.rows("choice", Row(384, 39, x=12, right=30, detail="small", fg="ink", ffg="paper", muted="faded",
                            fmuted="paper", dim="faded", mark="navy", fmark="paper",
                            focused_behind=[rect(0, 2, 384, 35, "navy", radius=4)]))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": board(), "page": page(), "cover_flow": one_flight(),
        "sheet": sheet(),
        "toast": [rect(30, 288, 420, 50, "yellow", radius=6, **{"if": "!error"}),
                  rect(30, 288, 420, 50, "red", radius=6, **{"if": "error"}),
                  text(44, 294, 392, 38, "{message}", "small", "board", "center", lines=2, line_height=18,
                       **{"if": "!error"}),
                  text(44, 294, 392, 38, "{message}", "small", "white", "center", lines=2, line_height=18,
                       **{"if": "error"})],
        "volume": [rect(30, 278, 420, 62, "board", radius=8), rect(30, 278, 420, 62, "yellow", radius=8, stroke=2),
                   text(46, 278, 90, 62, "ALTITUDE", "small", "yellow"),
                   bar(136, 300, 240, 18, "volume", track="flap", fill="yellow", radius=2),
                   text(384, 278, 52, 62, "{volume}", "sign", "white", "right")],
        "scrub": [rect(20, 206, 306, 136, "paper"),
                  bar(28, 214, 296, 28, "progress", track_image="route", fill_image="plane", slice=[2, 0, 42, 0]),
                  text(28, 252, 296, 34, "{elapsed}", "title", "ink"),
                  text(28, 290, 296, 20, "ARRIVES {duration}", "small", "faded")],
        "keyboard": [native(), rect(0, 0, 480, 34, "yellow"),
                     text(14, 0, 330, 34, "{sheet_title}", "row", "board", case="upper"),
                     text(392, 0, 78, 34, "{clock}", "row", "board", "right")],
    }
    return skin


def fit_flaps(element):
    """Labels on the board end with the flaps, values stand right of them."""
    for inner in element.get("elements", []):
        fit_flaps(inner)
    if element.get("text") == "{label}":
        element["w"] = 12 + 299 - element["x"]
