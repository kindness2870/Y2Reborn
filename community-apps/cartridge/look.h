/* How Cartridge looks, and its buttons outside a game. SPDX-License-Identifier: GPL-2.0-only */
#ifndef CARTRIDGE_LOOK_H
#define CARTRIDGE_LOOK_H
#include "y2program.h"
#include <cstdint>
#include <string>

enum : uint32_t { INK = 0xF4F5F7, SOFT = 0xA9AFB8, FAINT = 0x6D747E, NIGHT = 0x0B0D10, PANEL = 0x15181D, ACCENT = 0x8BE04E, ON_ACCENT = 0x10160A };

enum letters { TITLE, BODY, SMALL, LETTERS };
bool look_open();                          /* the fonts; without them the SDK's own letters are used */
void look_close();
int text_width(const std::string &, letters);
int text_height(letters);
/* `width`: where the text ends with "…"; 0 for all of it. */
void text(y2_program *, int x, int y, const std::string &, uint32_t colour, letters, int width = 0);
void text_middle(y2_program *, int x, int y, const std::string &, uint32_t colour, letters, int width = 0);
/* The lines of `words` in `width`; draws them with `p`, or only counts. */
int text_lines(y2_program *p, int x, int y, int width, const char *words, uint32_t colour, letters, bool middle);

/* Corners are round. `solid` from 0 to 255; `edge`: only a rim this wide, 0 for all. */
void slab(y2_program *, int x, int y, int w, int h, int radius, uint32_t colour, int solid = 255, int edge = 0);
/* A picture in any size and strength (0 to 255) with round corners. */
void slab_picture(y2_program *, int x, int y, int w, int h, int radius, const uint32_t *from, int from_w, int from_h, int strength);
/* `over` on `under`; `level` from 0 to 255. */
inline uint32_t mix(uint32_t under, uint32_t over, int level) {
    uint32_t a = static_cast<uint32_t>(level + (level >> 7)), b = 256 - a;
    return (((under & 0xFF00FF) * b + (over & 0xFF00FF) * a) >> 8 & 0xFF00FF) | (((under & 0xFF00) * b + (over & 0xFF00) * a) >> 8 & 0xFF00);
}
/* Where something is that moves from 0 to 1000 in `ms`: fast at first. */
int eased(int64_t since, int ms);

enum class key { NONE, UP, DOWN, LEFT, RIGHT, WHEEL_ON, WHEEL_BACK, OK, BACK, MENU, DRAW, END };
/* The next button as a direction or answer; a direction that is held comes again and again. */
class keys {
public:
    key next(y2_program *, int ms);
private:
    key held = key::NONE;
    int64_t again = 0;
};
#endif
