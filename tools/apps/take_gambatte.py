#!/usr/bin/env python3
"""Copy the emulator of gambatte-libretro into Cartridge as one flat folder, without its libretro frontend.

    git clone https://github.com/libretro/gambatte-libretro   (Cartridge 1 uses commit 5ab5012179b54dd2f8c142f324d3e714c98cecac)
    tools/apps/take_gambatte.py gambatte-libretro community-apps/cartridge/gambatte      (the folder must not exist)
"""
import re
import sys
from pathlib import Path

# y2app gives no -D: what the Makefile of gambatte-libretro sets stands at the top of each file.
QUIET = "".join(f'#pragma GCC diagnostic ignored "-W{what}"\n' for what in (
    "extra", "ignored-qualifiers", "implicit-fallthrough", "reorder", "sign-compare", "unused-function", "unused-parameter",
    "unused-variable"))
START = """/* Changed for Cartridge by tools/apps/take_gambatte.py of Y2Reborn, 2026: one folder, these lines, no libretro.h. */
""" + QUIET + """\
#pragma GCC optimize ("O2")            /* half as fast again as -Os on the player, for 60 KB */
#define __LIBRETRO__
#define HAVE_STDINT_H
#include <cstdint>
#include <cstdlib>
#include <cstring>
"""
LOG = """/* What the emulator has to say, for the app's log. Written for Cartridge. SPDX-License-Identifier: GPL-2.0-only */
#ifndef GAMBATTE_LOG_H
#define GAMBATTE_LOG_H
#include <cstdio>
enum { RETRO_LOG_DEBUG, RETRO_LOG_INFO, RETRO_LOG_WARN, RETRO_LOG_ERROR };
#define gambatte_log(level, ...) ((level) >= RETRO_LOG_WARN ? (void)std::fprintf(stderr, __VA_ARGS__) : (void)0)
#endif
"""
LINKS = ("serial_io.h", "infrared_io.h")        # two players over a cable or infrared: not here


def flat(path: Path) -> str:
    text = path.read_bytes().decode("latin-1").replace("\r\n", "\n")
    text = text.replace("~p.lcdc << 3 & 0x80", "(~p.lcdc & 0xFF) << 3 & 0x80")         # the same, without a negative shift
    text = text.replace("~wavePos_ << 2 & 4", "(~wavePos_ & 1) << 2")
    text = re.sub(r'#include "(?:\.\./|mem/|sound/|video/)+', '#include "', text)
    return re.sub(r'#include [<"](?:libretro\.h|array/rhmap\.h)[>"]\n', "", text)


def main(source: Path, target: Path) -> None:
    library = source / "libgambatte"
    folders = [library / part for part in ("src", "src/mem", "src/sound", "src/video", "include")] + [source / "common"]
    files = [path for folder in folders for path in sorted(folder.iterdir())
             if path.suffix in (".cpp", ".h") and path.name not in LINKS]
    target.mkdir(parents=True)
    for path in files:
        if (target / path.name).exists():
            raise SystemExit(f"two files are called {path.name}")
        (target / path.name).write_text(START + flat(path), encoding="utf-8")
    colours = flat(library / "libretro/gbcpalettes.h")
    kept, _, _ = colours.partition("static const unsigned short **gbcDirPaletteMap")      # what follows needs libretro
    (target / "gbcpalettes.h").write_text("/* Shortened for Cartridge by take_gambatte.py, 2026. */\n" + QUIET + kept + "}\n",
                                          encoding="utf-8")
    (target / "gambatte_log.h").write_text(LOG, encoding="utf-8")
    (target.parent / "LICENSE").write_bytes((source / "COPYING").read_bytes())


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]), Path(sys.argv[2]))
