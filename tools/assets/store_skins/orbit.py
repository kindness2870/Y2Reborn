"""Orbit: a star chart. The cover is a planet that turns; the song flies along its path."""
import math
import random

from PIL import Image, ImageDraw, ImageFilter

from kit import (SCALE, Row, Skin, art, bar, draw, facts, group, icon, image, indicators, menu, native, nothing_here,
                 output, rect, rgba, rows, sheet, small, text)

VOID, PALE, CYAN, ORANGE, LINE = "#070A14", "#E9EEFF", "#7FE3E6", "#FF9B5E", "#2B3558"
PLANET = (344, 150, 88)


def stars(d, s, dice, count, w, h):
    for _ in range(count):
        x, y, r = dice.uniform(0, w), dice.uniform(0, h), dice.choice((0.5, 0.5, 0.7, 1.1))
        if x < 250 and dice.random() < 0.85:      # few behind the words
            continue
        d.ellipse([(x - r) * s, (y - r) * s, (x + r) * s, (y + r) * s], fill=rgba(PALE, dice.uniform(60, 230)))


def chart():
    """The chart with a hole for the planet, which it also shades into a ball."""
    s, dice = SCALE, random.Random(21)
    im = Image.new("RGBA", (480 * s, 360 * s), rgba(VOID))
    d = ImageDraw.Draw(im)
    stars(d, s, dice, 230, 480, 360)
    cx, cy, r = PLANET
    for ring in (118, 158, 206, 262, 326):
        d.ellipse([(cx - ring) * s, (cy - ring) * s, (cx + ring) * s, (cy + ring) * s], outline=rgba(LINE), width=s)
    for degrees in range(0, 360, 30):
        a = math.radians(degrees)
        d.line([((cx + 112 * math.cos(a)) * s, (cy + 112 * math.sin(a)) * s),
                ((cx + 124 * math.cos(a)) * s, (cy + 124 * math.sin(a)) * s)], fill=rgba(CYAN), width=s)
    for ring, degrees, size, colour in ((118, 212, 4, ORANGE), (158, 150, 6, "#8EA2E8"), (206, 118, 3, PALE)):
        x, y = cx + ring * math.cos(math.radians(degrees)), cy + ring * math.sin(math.radians(degrees))
        d.ellipse([(x - size) * s, (y - size) * s, (x + size) * s, (y + size) * s], fill=rgba(colour))
    im = small(im, 480, 360)
    ball = Image.new("RGBA", (2 * r + 8, 2 * r + 8))
    px, back = ball.load(), im.load()
    for y in range(ball.height):
        for x in range(ball.width):
            dx, dy = (x + 0.5 - r - 4) / r, (y + 0.5 - r - 4) / r
            far = math.hypot(dx, dy)
            sky = back[cx - r - 4 + x, cy - r - 4 + y]
            depth = math.sqrt(max(0, 1 - far * far))
            light = max(0, min(1, -0.55 * dx - 0.5 * dy + 0.67 * depth))
            shade = round(255 * min(0.93, (1 - light) ** 1.7))
            edge = max(0, min(1, (1 - far) * r))        # smooth over one pixel
            glow = max(0, 1 - abs(far - 1) * r / 4) * 0.55 * max(0, -dx * 0.7 - dy * 0.7 + 0.35)
            outside = tuple(round(a + (b - a) * glow) for a, b in zip(sky[:3], rgba(CYAN)[:3]))
            inside = (4, 6, 14)
            alpha = shade * edge + 255 * (1 - edge)
            mixed = tuple(round((i * shade * edge + o * 255 * (1 - edge)) / max(1, alpha))
                          for i, o in zip(inside, outside))
            px[x, y] = (*mixed, round(alpha))
    im.paste(ball, (cx - r - 4, cy - r - 4))
    return im


def path(flown):
    """The flight path: an arc over the foot of the screen."""
    def paint(d, s):
        for i in range(0, 432 * 2):
            x = 4 + i / 2
            y = 62 - 52 * math.sin(math.pi * (x - 4) / 432)
            if flown:
                r = 1.6
                d.ellipse([(x - r) * s, (y - r) * s, (x + r) * s, (y + r) * s], fill=rgba(ORANGE))
            elif i % 14 < 5:
                d.ellipse([(x - 0.8) * s, (y - 0.8) * s, (x + 0.8) * s, (y + 0.8) * s], fill=rgba("#7C89BE"))
        for i in range(11):
            x = 4 + i * 43.2
            y = 62 - 52 * math.sin(math.pi * i / 10)
            r = 3.4 if i % 5 == 0 else 2.2
            box = [(x - r) * s, (y - r) * s, (x + r) * s, (y + r) * s]
            d.ellipse(box, fill=rgba(ORANGE if flown else VOID), outline=rgba(ORANGE if flown else "#7C89BE"), width=s)
    return draw(441, 68, paint)


def flare():
    frames = []
    for grow in (0.7, 0.9, 1.0, 0.85):
        s = SCALE
        im = Image.new("RGBA", (36 * s, 36 * s))
        d = ImageDraw.Draw(im)
        d.ellipse([10 * s, 10 * s, 26 * s, 26 * s], fill=rgba(ORANGE, 130 * grow))
        im = im.filter(ImageFilter.GaussianBlur(3 * s))
        d = ImageDraw.Draw(im)
        long = 15 * grow
        for a, b in (((18, 18 - long), (18, 18 + long)), ((18 - long, 18), (18 + long, 18))):
            d.line([(a[0] * s, a[1] * s), (b[0] * s, b[1] * s)], fill=rgba("#FFE1CC", 190), width=s)
        d.ellipse([13.5 * s, 13.5 * s, 22.5 * s, 22.5 * s], fill=rgba("#FFF3EA"))
        frames.append(small(im, 36, 36))
    return sheet(frames)


def signs(x=466, y=10):
    return [text(x - 60, y, 60, 18, "{clock}", "small", "text", "right"), indicators(x - 58, y + 2, 13, "text", "cyan"),
            text(x - 170, y, 44, 18, "{battery}%", "small", "muted", "right")]


def planet(source="current", **more):
    cx, cy, r = PLANET
    return art(cx - r, cy - r, 2 * r, source, **more)


def reading(x, y, w, name, value, **more):
    return [text(x, y, w, 12, name, "tiny", "cyan", more.get("align", "left"), tracking=1), text(x, y + 13, w, 18, value, "small", **more)]


def now_playing():
    return [
        rect(230, 40, 230, 220, "deep"), planet(spin=3),
        image(0, 0, 480, 360, "chart"),
        text(20, 10, 60, 18, "{clock}", "small"), text(72, 10, 50, 18, "{battery}%", "small", "muted"),
        indicators(190, 12, 13, "text", "cyan"),
        text(20, 44, 218, 104, "{title}", "title", lines=3, line_height=34),
        text(20, 154, 214, 24, "{artist}", "row", "orange", scroll=True),
        text(20, 178, 214, 20, "{album}", "small", "muted", scroll=True, **{"if": "!live"}),
        text(20, 178, 214, 20, "{station}", "small", "muted", scroll=True, **{"if": "live"}),
        *reading(20, 210, 130, "SIGNAL", "{quality}", scroll=True),
        icon(166, 222, 15, "shuffle", "cyan", **{"if": "shuffle"}),
        icon(188, 222, 15, "repeat_mode", "cyan", **{"if": "repeat"}),
        icon(210, 222, 15, "heart", "orange", **{"if": "favorite"}),
        image(20, 256, 441, 68, "path"),
        group("!live", bar(20, 256, 441, 68, "progress", track="deep/0", fill_image="flown", fill_mode="reveal"),
              text(20, 334, 80, 18, "{elapsed}", "small", "orange"),
              text(380, 334, 80, 18, "{remaining}", "small", "muted", "right")),
        group("live", image(20, 256, 441, 68, "flown"), text(20, 334, 90, 18, "Live", "small", "orange")),
        *output(110, 334, 260, 18, "small", "muted", "center"),
        text(140, 296, 200, 18, "{queue_index} / {queue_length}", "small", "muted", "center", **{"if": "!live"}),
    ]


def home():
    return [rect(230, 40, 230, 220, "deep"), planet(spin=3), image(0, 0, 480, 360, "chart"), *signs(),
            rect(33, 34, 1, 292, "line"), rows(10, 28, 260, 6, 50, "home"),
            text(262, 262, 200, 22, "{title}", "row", "text", "right", **{"if": "has_track"}),
            text(262, 284, 200, 18, "{artist}", "small", "muted", "right", **{"if": "has_track"}),
            text(262, 334, 200, 18, "{date}", "small", "muted", "right")]


LIBRARY = ("songs", "album", "artist", "artists", "genres", "playlist", "queue", "folders", "search", "audiobooks",
           "podcasts", "videos", "albums")


def library():
    """A constellation of songs; the highlighted one's planet hangs beside it."""
    return [rect(230, 40, 230, 220, "deep"), planet("focused"), image(0, 0, 480, 360, "chart"),
            text(20, 6, 230, 28, "{screen}", "head", scroll=True), *signs(),
            rect(33, 44, 1, 304, "line", **{"if": "!empty"}),
            rows(10, 42, 246, 7, 44, "library", **{"if": "!empty"}),
            text(262, 320, 200, 24, "{position}", "row", "cyan", "right", **{"if": "!empty"}),
            nothing_here(20, 130, 236, "head", "small", "left", action="orange")]


def plain_list():
    return [rect(0, 0, 480, 360, "deep"), text(20, 6, 230, 28, "{screen}", "head", scroll=True), *signs(),
            rect(33, 44, 1, 268, "line", **{"if": "!empty"}),
            *menu(10, 42, 460, 39, "row", 8, 7,
                  text(20, 322, 440, 0, "{status}", "small", "muted", lines=2, line_height=16),
                  {"x": 458, "w": 2, "track": "line", "thumb": "cyan"}),
            nothing_here(60, 120, 360, "head", "small", action="orange")]


def one_planet():
    row = [rect(230, 40, 230, 220, "deep"), planet("row"), image(0, 0, 480, 360, "chart"),
           text(20, 60, 218, 104, "{label}", "title", lines=3, line_height=34),
           text(20, 172, 214, 24, "{detail}", "row", "orange")]
    return [{"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 360, "row": row, "focused": row},
            text(20, 10, 60, 18, "{clock}", "small"), *reading(20, 306, 200, "BODY", "{position}"),
            *reading(262, 306, 200, "SYSTEM", "Albums", align="right")]


def page():
    return [rect(0, 0, 480, 360, "deep"), text(20, 6, 230, 28, "{screen}", "head", scroll=True), *signs(),
            text(20, 42, 440, 28, "{page_title}", "row", "orange"),
            text(20, 70, 440, 0, "{page_body}", "small", "muted", lines=3, line_height=18),
            facts(20, 132, 440, 4, 25, "small", line="line"),
            rows(10, 240, 460, 2, 39, "row", **{"if": "has_facts"}),
            rows(10, 132, 460, 4, 39, "row", **{"if": "!has_facts"}),
            text(20, 322, 440, 0, "{status}", "small", "muted", lines=2, line_height=16, **{"if": "has_status"})]


def capsule():
    return [rect(0, 0, 480, 360, "scrim/62"), rect(70, 20, 340, 320, "hull", radius=30),
            rect(70, 20, 340, 320, "cyan/60", radius=30, stroke=1),
            text(96, 32, 288, 32, "{sheet_title}", "head", align="center", **{"if": "!danger"}),
            text(96, 32, 288, 32, "{sheet_title}", "head", "danger", "center", **{"if": "danger"}),
            text(96, 66, 288, 0, "{sheet_body}", "small", "muted", "center", lines=2, line_height=18),
            rect(109, 122, 1, 196, "line"), rows(86, 112, 308, 5, 42, "choice", "sheet")]


def build():
    skin = Skin(
        "orbit", "Orbit", "A star chart: the cover is a turning planet and the song flies along its orbit.",
        ["dark"],
        {"bg": VOID, "text": PALE, "muted": "#9AA6D0", "dim": "#6B77A3", "accent": ORANGE, "track": LINE,
         "sheet": "#10162A", "glass": PALE, "danger": "#FF7F7F", "success": CYAN, "warning": ORANGE},
        {"title": ("SpaceGroteskLight", 31), "head": ("SpaceGroteskLight", 24), "row": ("SpaceGrotesk", 18),
         "small": ("SpaceGrotesk", 14), "tiny": ("SpaceGrotesk", 10, "ascii")},
        colors={"deep": VOID, "cyan": CYAN, "orange": ORANGE, "line": LINE, "hull": "#10162A"},
        images={"chart": chart(), "path": path(False), "flown": path(True), "flare": flare()}, cover_shape="rounded")
    def star(y):
        return [rect(19, y - 4, 8, 8, "deep", radius=4), rect(20, y - 3, 7, 7, "muted", radius=3)]
    def lit(y):
        return [image(5, y - 18, 36, 36, "flare", frames=4, fps=3)]
    skin.rows("home", Row(260, 50, x=48, right=6, font="head", label_only=True, fg="muted", shift=4, behind=star(25),
                          focused_behind=lit(25)))
    skin.rows("library", Row(246, 44, x=48, right=22, detail="small", stacked=True, detail_w=70, durations=False, shift=4,
                             fmark="orange", fmuted="orange", behind=star(22), focused_behind=lit(22)))
    skin.rows("row", Row(460, 39, x=48, right=34, detail="small", art=30, art_x=46, art_look={"radius": 15},
                         detail_w=170, fg="muted", shift=4, fmark="orange", fmuted="orange", behind=star(19),
                         focused_behind=lit(19)))
    skin.rows("choice", Row(308, 42, x=48, right=26, detail="small", detail_w=90, fg="muted", shift=4, fmark="orange",
                            fmuted="orange", behind=star(21), focused_behind=lit(21)))
    skin.screens = {
        "now_playing": now_playing(), "home": home(), "list": plain_list(), "page": page(), "cover_flow": one_planet(),
        **{name: library() for name in LIBRARY}, "sheet": capsule(),
        "toast": [rect(60, 288, 360, 52, "hull", radius=26),
                  rect(60, 288, 360, 52, "cyan", radius=26, stroke=1, **{"if": "!error"}),
                  rect(60, 288, 360, 52, "danger", radius=26, stroke=1, **{"if": "error"}),
                  text(86, 293, 308, 42, "{message}", "small", align="center", lines=2, line_height=18)],
        "volume": [rect(8, 240, 464, 112, "hull", radius=20), image(20, 256, 441, 68, "path"),
                   bar(20, 256, 441, 68, "volume", track="deep/0", fill_image="flown", fill_mode="reveal"),
                   text(140, 292, 200, 36, "{volume}", "title", align="center"),
                   text(140, 326, 200, 16, "VOLUME", "tiny", "cyan", "center", tracking=1)],
        "scrub": [rect(0, 246, 480, 114, "deep"), image(20, 256, 441, 68, "path"),
                  bar(20, 256, 441, 68, "progress", track="deep/0", fill_image="flown", fill_mode="reveal"),
                  text(140, 290, 200, 36, "{elapsed}", "title", "orange", "center"),
                  text(140, 330, 200, 18, "of {duration}", "small", "muted", "center")],
        "keyboard": [native(), rect(0, 0, 480, 34, "deep"), text(20, 2, 230, 30, "{sheet_title}", "head"),
                     *signs(466, 8)],
    }
    return skin
