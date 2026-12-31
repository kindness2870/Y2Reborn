/* Changed for Cartridge by tools/apps/take_gambatte.py of Y2Reborn, 2026: one folder, these lines, no libretro.h. */
#pragma GCC diagnostic ignored "-Wextra"
#pragma GCC diagnostic ignored "-Wignored-qualifiers"
#pragma GCC diagnostic ignored "-Wimplicit-fallthrough"
#pragma GCC diagnostic ignored "-Wreorder"
#pragma GCC diagnostic ignored "-Wsign-compare"
#pragma GCC diagnostic ignored "-Wunused-function"
#pragma GCC diagnostic ignored "-Wunused-parameter"
#pragma GCC diagnostic ignored "-Wunused-variable"
#pragma GCC optimize ("O2")            /* half as fast again as -Os on the player, for 60 KB */
#define __LIBRETRO__
#define HAVE_STDINT_H
#include <cstdint>
#include <cstdlib>
#include <cstring>
#ifndef LCDDEF_H
#define LCDDEF_H

namespace gambatte {

enum { lcdc_bgen = 0x01,
       lcdc_objen = 0x02,
       lcdc_obj2x = 0x04,
       lcdc_tdsel = 0x10,
       lcdc_we = 0x20,
       lcdc_en = 0x80 };

enum { lcdstat_lycflag = 0x04,
       lcdstat_m0irqen = 0x08,
       lcdstat_m1irqen = 0x10,
       lcdstat_m2irqen = 0x20,
       lcdstat_lycirqen = 0x40 };

}

#endif
