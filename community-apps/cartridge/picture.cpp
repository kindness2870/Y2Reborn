/* The game's screen on the player's, and as it is kept for the library. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#include "gambatte/gbcpalettes.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#pragma GCC optimize ("O3")

namespace {
enum { WIDE = ACROSS * 3, HIGH = DOWN * 5 / 2 };
uint32_t between(uint32_t a, uint32_t b) { return (a & b) + (((a ^ b) & 0xFEFEFE) >> 1); }
/* The emulator gives 5 bits a colour. */
uint32_t full(uint32_t c) { return (c << 3 & 0xF8F8F8) | (c >> 2 & 0x070707); }
void widen(const gambatte::video_pixel_t *from, uint32_t *to) {
    for (int x = 0; x < ACROSS; x++) { uint32_t c = full(from[x]); *to++ = c; *to++ = c; *to++ = c; }
}
std::string kept_as(const game &g) {
    char name[32];
    snprintf(name, sizeof(name), "picture-%08x", sum_of(g.name.data(), g.name.size()));
    return name;
}
}

/* 3 times as wide and 2.5 times as high: two rows of the game are five of the screen, the middle one a mix. */
void picture_show(y2_program *p, const gambatte::video_pixel_t *pixels) {
    int row = y2_width(p);
    if (WIDE > row || HIGH > y2_height(p)) return;
    uint32_t *to = y2_pixels(p) + static_cast<ptrdiff_t>((y2_height(p) - HIGH) / 2) * row + (row - WIDE) / 2;
    constexpr size_t BYTES = WIDE * sizeof(*to);
    for (int y = 0; y < DOWN; y += 2, pixels += 2 * ACROSS, to += 5 * row) {
        widen(pixels, to);
        memcpy(to + row, to, BYTES);
        widen(pixels + ACROSS, to + 3 * row);
        memcpy(to + 4 * row, to + 3 * row, BYTES);
        for (int x = 0; x < WIDE; x++) to[2 * row + x] = between(to[x], to[3 * row + x]);
    }
}

/* Games made for the Color bring their own. For the others a Game Boy Color knows some by name. */
void picture_colours(gambatte::GB &gb, const std::vector<uint8_t> &file) {
    char title[17] = {};
    if (file.size() > 0x143) memcpy(title, &file[0x134], 16);
    for (size_t end = strlen(title); end && title[end - 1] == ' ';) title[--end] = 0;
    const unsigned short *known = p31C;
    for (const auto &entry : gbcTitlePalettes)
        if (!strcmp(entry.title, title)) known = entry.p;
    for (unsigned part = 0; part < 3; part++)
        for (unsigned shade = 0; shade < 4; shade++) gb.setDmgPaletteColor(part, shade, gb.gbcToRgb32(known[part * 4 + shade]));
}

bool picture_keep(y2_program *p, const game &g, const gambatte::video_pixel_t *pixels) {
    std::vector<uint16_t> small(ACROSS * DOWN);
    for (size_t i = 0; i < small.size(); i++) small[i] = static_cast<uint16_t>((pixels[i] >> 6 & 0x7C00) | (pixels[i] >> 3 & 0x3E0) | (pixels[i] & 0x1F));
    return y2_save(p, kept_as(g).c_str(), small.data(), small.size() * sizeof(small[0])) == 0;
}
picture picture_of(y2_program *p, const game &g) {
    size_t size = 0;
    char *kept = y2_load(p, kept_as(g).c_str(), &size);
    picture all;
    if (kept && size == ACROSS * DOWN * sizeof(uint16_t)) {
        all.resize(ACROSS * DOWN);
        for (size_t i = 0; i < all.size(); i++) {
            uint16_t c;
            memcpy(&c, kept + i * sizeof(c), sizeof(c));
            all[i] = full((c & 0x7C00U) << 6 | (c & 0x3E0U) << 3 | (c & 0x1FU));
        }
    }
    free(kept);
    return all;
}
