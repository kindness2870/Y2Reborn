#!/usr/bin/env python3
"""clean.py IN OUT: a skin's files made anew, so that no byte a stranger wrote reaches a player's decoders.

Every picture is decoded and encoded again from its pixels, every font read and written again without its
programs (hinting) and metadata tables. Text stays text. It runs where a fault in Pillow or fontTools can do
no harm: in the sandbox of `skins.py` or in a GitHub job without rights. Prints problems as JSON.
"""
import io
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import files as rules  # noqa: E402
from files import Problem  # noqa: E402


def picture(name: str, data: bytes) -> bytes:
    from PIL import Image
    Image.MAX_IMAGE_PIXELS = 480 * 360 * 4
    kinds = {"png": "PNG", "webp": "WEBP"}
    form = kinds.get(rules.kind(name), "JPEG")
    try:
        source = Image.open(io.BytesIO(data), formats=[form])
        width, height = source.size
        if width > 480 or height > 360:
            raise Problem(f"The picture `{name}` is {width} x {height}; at most 480 x 360 is allowed.")
        source.load()
    except Problem:
        raise
    except Exception as error:
        raise Problem(f"The picture `{name}` can't be read as {form}.") from error
    if source.mode == "P" and form == "PNG":
        # Pixels, palette and its transparency alone.
        fresh = Image.frombytes("P", source.size, source.tobytes())
        fresh.putpalette(source.getpalette("RGB"), "RGB")
        alpha = source.info.get("transparency")
        extra = {} if alpha is None else {"transparency": alpha}
    else:
        clear = "A" in source.getbands() or "transparency" in source.info
        mode = "RGB" if form == "JPEG" else "RGBA" if clear else "L" if source.mode == "L" else "RGB"
        pixels = source.convert(mode)
        fresh = Image.frombytes(mode, pixels.size, pixels.tobytes())
        extra = {}
    out = io.BytesIO()
    options = {"PNG": {"optimize": True}, "WEBP": {"lossless": True, "exact": True}, "JPEG": {"quality": 94}}[form]
    fresh.save(out, form, **options, **extra)
    return out.getvalue()


def font(name: str, data: bytes) -> bytes:
    from fontTools import subset
    from fontTools.ttLib import TTFont
    try:
        source = TTFont(io.BytesIO(data), lazy=False, recalcTimestamp=False)
        options = subset.Options()
        options.layout_features = ["*"]
        options.name_IDs = ["*"]
        options.name_languages = ["*"]
        options.notdef_outline = True
        options.glyph_names = False
        options.hinting = False
        options.recalc_timestamp = False
        maker = subset.Subsetter(options)
        maker.populate(unicodes=source.getBestCmap().keys())
        maker.subset(source)
        out = io.BytesIO()
        source.save(out)
    except Exception as error:
        raise Problem(f"The font `{name}` can't be read.") from error
    return out.getvalue()


def text(name: str, data: bytes) -> bytes:
    if len(data) > rules.TEXT_MAX:
        raise Problem(f"`{name}` is larger than 64 KB.")
    plain = data.decode("utf-8-sig", "replace").replace("\r\n", "\n")
    return re.sub(r"[^\n\t\x20-\x7e\xa0-\ufffd]", "", plain).encode()


def clean(name: str, data: bytes) -> bytes:
    kind = rules.kind(name)
    if name == "skin.json":
        rules.manifest({name: data})
        return data.decode("utf-8-sig").encode()
    if kind in rules.PICTURES:
        return picture(name, data)
    return font(name, data) if kind in rules.FONTS else text(name, data)


def main() -> int:
    source, target = map(Path, sys.argv[1:3])
    problems, done = [], {}
    for name, data in rules.read_folder(source).items():
        try:
            done[name] = clean(name, data)
        except Problem as problem:
            problems.append(str(problem))
    if not problems:
        rules.write_folder(target, done)
    print(json.dumps(problems))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
