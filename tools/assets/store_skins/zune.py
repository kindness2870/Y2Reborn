"""Lowercase: the player talks in sentences; one enormous word fills up as the song goes by."""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from kit import (SCALE, Row, Skin, art, bar, facts, group, icon, image, indicators, menu, native, nothing_here, rect,
                 rgba, rows, small, text)

DRAWS_LETTERS = True
MAGENTA = "#FF2D9B"
LOW = {"case": "lower"}


def word(fonts, letters, colour):
    """A word wider than the page, cut by its lower edge."""
    font = ImageFont.truetype(str(fonts / "jost/Jost[wght].ttf"), 146 * SCALE)
    font.set_variation_by_axes([300])
    im = Image.new("RGBA", (480 * SCALE, 104 * SCALE))
    d = ImageDraw.Draw(im)
    left, _, right, _ = d.textbbox((0, 0), letters, font=font)
    wide = Image.new("RGBA", (right - left, im.height))
    ImageDraw.Draw(wide).text((-left, 112 * SCALE), letters, font=font, fill=rgba(colour), anchor="ls")
    return small(wide, 480, 104)


def say(x, y, w, value, color="muted", font="row", **more):
    return text(x, y, w, 26, value, font, color, **LOW, **more)


def corner():
    return [text(400, 12, 64, 20, "{clock}", "small", "text", "right"), indicators(396, 15, 14, "muted", "magenta"),
            text(280, 12, 46, 20, "{battery}", "small", "muted", "right")]


def now_playing():
    return [
        *corner(), say(20, 10, 250, "you're listening to", **{"if": "playing & !live"}),
        say(20, 10, 250, "you're tuned in to", **{"if": "playing & live"}),
        say(20, 10, 250, "you stopped at", **{"if": "!playing"}),
        text(20, 40, 444, 0, "{title}", "title", lines=2, line_height=40, **LOW),
        say(20, 126, 320, "by {artist}", "magenta", scroll=True),
        say(20, 152, 320, "from {album}", scroll=True, **{"if": "!live"}),
        say(20, 152, 320, "on {station}", scroll=True, **{"if": "live"}),
        say(20, 178, 320, "{elapsed} in, {duration} in all", **{"if": "!live"}),
        say(20, 204, 320, "through {output}", scroll=True, **{"if": "!sleep"}),
        say(20, 204, 320, "through {output} · {sleep}", scroll=True, **{"if": "sleep"}),
        art(364, 130, 100),
        icon(364, 238, 16, "shuffle", "magenta", **{"if": "shuffle"}),
        icon(392, 238, 16, "repeat_mode", "magenta", **{"if": "repeat"}),
        icon(420, 238, 16, "heart", "magenta", **{"if": "favorite"}),
        image(0, 256, 480, 104, "word"),
        bar(0, 256, 480, 104, "progress", track="black/0", fill_image="word_lit", fill_mode="reveal",
            **{"if": "!live"}),
        image(0, 256, 480, 104, "word_lit", **{"if": "live"})]


def home():
    """The highlighted entry again, as large as it goes."""
    big = [text(14, 0, 466, 92, "{label}", "huge", "text", **LOW)]
    return [*corner(),
            {"type": "list", "x": 0, "y": 22, "w": 480, "rows": 1, "row_height": 92, "row": big, "focused": big},
            rows(0, 126, 230, 6, 37, "home"), art(268, 134, 170, **{"if": "has_track"}),
            text(268, 310, 196, 20, "{title}", "small", "text", scroll=True, **LOW, **{"if": "has_track"}),
            text(268, 330, 196, 20, "by {artist}", "small", "magenta", **LOW, **{"if": "has_track"}),
            say(268, 134, 196, "it's quiet here", **{"if": "!has_track"}),
            say(268, 160, 196, "{date}", "dim", **{"if": "!has_track"})]


def plain_list():
    return [*corner(), say(20, 10, 250, "{screen}, {position}", "magenta", **{"if": "!empty"}),
            say(20, 10, 250, "{screen}", "magenta", **{"if": "empty"}),
            *menu(0, 48, 480, 50, "row", 6, 5, text(20, 312, 440, 0, "{status}", "small", "muted", lines=2,
                                                    line_height=18, **LOW)),
            group("empty", text(20, 70, 440, 0, "{empty_title}", "title", lines=2, line_height=40, **LOW),
                  text(20, 160, 400, 0, "{empty_body}", "row", "muted", lines=3, line_height=26, **LOW),
                  text(20, 260, 440, 40, "{empty_action}", "title", "magenta", **LOW, **{"if": "has_action"}))]


def cover_flow():
    """Reborn's own row of covers (Y2Linux #223), told in the skin's voice."""
    return [native(captions=False), rect(0, 0, 480, 40, "black"), *corner(),
            say(20, 10, 250, "{screen}, {position}", "magenta"),
            text(20, 246, 440, 42, "{flow_title}", "title", "text", "center", **LOW),
            say(20, 290, 440, "{flow_artist}", "magenta", align="center"),
            text(20, 318, 440, 20, "{flow_detail}", "small", "muted", "center", **LOW)]


def lowered(element):
    return {**element, "row": [{**e, **LOW} for e in element["row"]]}


def page():
    return [*corner(), say(20, 10, 250, "{screen}", "magenta"), text(20, 40, 440, 0, "{page_body}", "small", "muted",
                                                                  lines=4, line_height=19, **LOW),
            lowered(facts(20, 124, 440, 4, 26, "small")), rows(0, 236, 480, 2, 42, "small_row", **{"if": "has_facts"}),
            rows(0, 128, 480, 4, 46, "small_row", **{"if": "!has_facts"}),
            text(20, 324, 440, 0, "{status}", "small", "muted", lines=2, line_height=17, **LOW,
                 **{"if": "has_status"})]


def question():
    return [rect(0, 0, 480, 360, "black/92"), rect(0, 0, 6, 360, "magenta"),
            text(28, 18, 430, 44, "{sheet_title}", "title", "text", **LOW, **{"if": "!danger"}),
            text(28, 18, 430, 44, "{sheet_title}", "title", "danger", **LOW, **{"if": "danger"}),
            text(28, 64, 430, 0, "{sheet_body}", "small", "muted", lines=2, line_height=19, **LOW),
            rows(8, 112, 472, 5, 46, "small_row", "sheet")]


def build(fonts: Path):
    skin = Skin(
        "zune", "Lowercase", "It talks in quiet sentences, and one enormous word fills up as the song goes by.",
        ["simple", "dark"],
        {"bg": "#000000", "text": "#FFFFFF", "muted": "#A8A8A8", "dim": "#7E7E7E", "accent": MAGENTA,
         "track": "#2A2A2A", "sheet": "#101010", "glass": "#FFFFFF", "scrim": "#000000", "danger": "#FF6B5E",
         "success": "#6EDC8C", "warning": "#FFC24B"},
        {"huge": ("JostLight", 66, "ascii"), "title": ("JostLight", 36), "row": ("JostLight", 21),
         "small": ("Jost", 15)},
        colors={"black": "#000000", "magenta": MAGENTA},
        images={"word": word(fonts, "listening", "#262626"), "word_lit": word(fonts, "listening", MAGENTA)},
        version="2.1", shipped=True)
    # The highlight is size alone.
    look = {"x": 20, "right": 40, "detail": "small", "detail_w": 128, "text": LOW, "detail_text": LOW, "fg": "muted"}
    skin.parts["row"] = Row(480, 50, **look).draw(False)
    skin.parts["row_focused"] = Row(480, 50, font="title", **look, fmark="magenta", fmuted="magenta").draw(True)
    skin.rows("small_row", Row(480, 46, x=20, right=40, detail="small", detail_w=150, text=LOW, detail_text=LOW, fg="muted",
                               fmuted="magenta", ffg="magenta", fmark="magenta"))
    skin.rows("home", Row(230, 37, x=20, right=6, label_only=True, text=LOW, fg="dim", ffg="magenta"))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": cover_flow(),
        "sheet": question(),
        "toast": [rect(0, 284, 480, 76, "magenta", **{"if": "!error"}), rect(0, 284, 480, 76, "#B3261E", **{"if": "error"}),
                  text(20, 284, 440, 76, "{message}", "row", "#FFFFFF", lines=2, line_height=26, **LOW)],
        "volume": [rect(0, 238, 480, 122, "black"), rect(0, 238, 480, 1, "track"),
                   text(14, 252, 200, 86, "{volume}", "huge", "magenta"), text(150, 252, 300, 86, "loud", "huge", "text"),
                   bar(0, 354, 480, 6, "volume", track="track", fill="magenta")],
        "scrub": [rect(0, 120, 480, 240, "black"), say(20, 128, 300, "go to"),
                  text(14, 152, 300, 86, "{elapsed}", "huge", "magenta"),
                  text(264, 190, 200, 30, "of {duration}", "row", "muted", "right"), image(0, 256, 480, 104, "word"),
                  bar(0, 256, 480, 104, "progress", track="black/0", fill_image="word_lit", fill_mode="reveal")],
        "keyboard": [native(), rect(0, 0, 480, 34, "black"),
                     text(20, 4, 250, 28, "{sheet_title}", "row", "magenta", **LOW), *corner()],
    }
    return skin
