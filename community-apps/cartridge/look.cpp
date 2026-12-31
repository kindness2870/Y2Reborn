/* How Cartridge looks, and its buttons outside a game. SPDX-License-Identifier: GPL-2.0-only */
#include "look.h"
#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <vector>
#pragma GCC optimize ("O3")

namespace {
const struct { const char *file; int height; y2_size instead; } kinds[LETTERS] = {
    {"OpenSans-SemiBold.ttf", 34, Y2_LARGE}, {"OpenSans-SemiBold.ttf", 25, Y2_NORMAL}, {"OpenSans-Regular.ttf", 20, Y2_SMALL}};
char *data[LETTERS];
y2_font *fonts[LETTERS];

/* How solid a corner's pixel is, 0 to 255; dx, dy: how far it is inside the corner's square from the circle's middle. */
int corner(int x, int y, int w, int h, int radius) {
    int dx = x < radius ? radius - x : x >= w - radius ? x - (w - radius - 1) : 0;
    int dy = y < radius ? radius - y : y >= h - radius ? y - (h - radius - 1) : 0;
    if (!dx || !dy) return 255;
    float over = std::sqrt(static_cast<float>(dx * dx + dy * dy)) - static_cast<float>(radius) + 0.5F;
    return static_cast<int>(255 * (1 - std::clamp(over, 0.0F, 1.0F)));
}
size_t fits(const std::string &words, int width, letters kind) {
    return fonts[kind] ? y2_font_fit(fonts[kind], words.c_str(), width) : y2_text_fit(words.c_str(), width, kinds[kind].instead);
}
/* The longest beginning that leaves room for "…", never inside a character. */
std::string cut(const std::string &words, int width, letters kind) {
    if (!width || text_width(words, kind) <= width) return words;
    std::string part = words;
    while (!part.empty() && text_width(part + "…", kind) > width) {
        do part.pop_back(); while (!part.empty() && (words[part.size()] & 0xC0) == 0x80);
    }
    while (!part.empty() && part.back() == ' ') part.pop_back();
    return part + "…";
}
}

bool look_open() {
    for (int i = 0; i < LETTERS; i++) {
        size_t size = 0;
        data[i] = y2_asset(kinds[i].file, &size);
        fonts[i] = data[i] ? y2_font_open(data[i], size, kinds[i].height) : nullptr;
        if (!fonts[i]) return false;
    }
    return true;
}
void look_close() {
    for (int i = 0; i < LETTERS; i++) {
        if (fonts[i]) y2_font_close(fonts[i]);
        free(data[i]);
        fonts[i] = nullptr;
        data[i] = nullptr;
    }
}
int text_width(const std::string &words, letters kind) {
    return fonts[kind] ? y2_font_width(fonts[kind], words.c_str()) : y2_text_width(words.c_str(), kinds[kind].instead);
}
int text_height(letters kind) { return fonts[kind] ? y2_font_height(fonts[kind]) : y2_line_height(kinds[kind].instead); }
void text(y2_program *p, int x, int y, const std::string &words, uint32_t colour, letters kind, int width) {
    std::string shown = cut(words, width, kind);
    if (fonts[kind]) y2_font_text(p, fonts[kind], x, y, shown.c_str(), colour);
    else y2_text_sized(p, x, y, shown.c_str(), colour, kinds[kind].instead);
}
void text_middle(y2_program *p, int x, int y, const std::string &words, uint32_t colour, letters kind, int width) {
    std::string shown = cut(words, width, kind);
    text(p, x - text_width(shown, kind) / 2, y, shown, colour, kind);
}
int text_lines(y2_program *p, int x, int y, int width, const char *words, uint32_t colour, letters kind, bool middle) {
    int lines = 0;
    for (std::string rest = words; !rest.empty(); lines++) {
        size_t length = std::max<size_t>(fits(rest, width, kind), rest[0] == '\n' ? 0 : 1);
        std::string line = rest.substr(0, length);
        int at = y + lines * text_height(kind);
        if (p && middle) text_middle(p, x + width / 2, at, line, colour, kind);
        else if (p) text(p, x, at, line, colour, kind);
        if (length < rest.size() && (rest[length] == ' ' || rest[length] == '\n')) length++;
        rest.erase(0, length);
    }
    return lines;
}

/* Whole rows at once, so that the compiler can take several pixels in one step. */
static void wash(uint32_t *to, int count, uint32_t colour, int solid) {
    if (solid >= 255) { std::fill_n(to, count, colour); return; }
    for (int i = 0; i < count; i++) to[i] = mix(to[i], colour, solid);
}
void slab(y2_program *p, int x, int y, int w, int h, int radius, uint32_t colour, int solid, int edge) {
    int across = y2_width(p), down = y2_height(p);
    const int first = std::max(0, -x), last = std::min(w, across - x);
    for (int row = std::max(0, -y); row < h && y + row < down; row++) {
        uint32_t *to = y2_pixels(p) + static_cast<ptrdiff_t>(y + row) * across + x;
        bool round = row < radius || row >= h - radius;
        for (int column = first; round && column < last; column++) {
            if (column == std::max(first, radius) && w - radius > column) column = std::min(last, w - radius);   /* no corner there */
            if (column < last) to[column] = mix(to[column], colour, corner(column, row, w, h, radius) * solid / 255);
        }
        int from = round ? std::max(first, radius) : first, until = round ? std::min(last, w - radius) : last;
        if (edge && row >= edge && row < h - edge) {      /* only the rim */
            if (edge > from) wash(to + from, std::min(edge, until) - from, colour, solid);
            from = std::max(from, w - edge);
        }
        if (until > from) wash(to + from, until - from, colour, solid);
    }
}
void slab_picture(y2_program *p, int x, int y, int w, int h, int radius, const uint32_t *from, int from_w, int from_h, int strength) {
    int across = y2_width(p), down = y2_height(p);
    const int first = std::max(0, -x), last = std::min(w, across - x);
    if (w < 2 || h < 2 || first >= last) return;
    const int step_x = ((from_w - 1) << 8) / (w - 1), step_y = ((from_h - 1) << 8) / (h - 1);
    /* Two rows of the picture in the new width; most rows of the screen lie between the same two. */
    static std::vector<uint32_t> wide[2], line;
    int have[2] = {-1, -1};
    for (std::vector<uint32_t> *v : {&wide[0], &wide[1], &line}) v->resize(static_cast<size_t>(w));
    auto widen = [&](int which) -> const uint32_t * {
        uint32_t *to = wide[which & 1].data();
        if (have[which & 1] == which) return to;
        have[which & 1] = which;
        const uint32_t *row = from + static_cast<ptrdiff_t>(which) * from_w;
        for (int column = first; column < last; column++) {
            int fx = column * step_x, at = fx >> 8, part = fx & 255;
            to[column] = part ? mix(row[at], row[at + 1], part) : row[at];
        }
        return to;
    };
    for (int row = std::max(0, -y); row < h && y + row < down; row++) {
        int fy = row * step_y, part = fy & 255;
        const uint32_t *upper = widen(fy >> 8), *lower = part ? widen((fy >> 8) + 1) : upper;
        uint32_t *to = y2_pixels(p) + static_cast<ptrdiff_t>(y + row) * across + x, *mixed = line.data();
        for (int column = first; column < last; column++) mixed[column] = mix(upper[column], lower[column], part);
        if (strength < 255) for (int column = first; column < last; column++) mixed[column] = mix(NIGHT, mixed[column], strength);
        if (row >= radius && row < h - radius) { std::copy(mixed + first, mixed + last, to + first); continue; }
        for (int column = first; column < last; column++) to[column] = mix(to[column], mixed[column], corner(column, row, w, h, radius));
    }
}
int eased(int64_t since, int ms) {
    int64_t gone = y2_ms() - since;
    if (gone >= ms) return 1000;
    float left = 1 - static_cast<float>(gone) / static_cast<float>(ms);
    return static_cast<int>(1000 * (1 - left * left * left));
}

key keys::next(y2_program *p, int ms) {
    enum { FIRST = 350, AGAIN = 110 };
    int64_t now = y2_ms();
    if (held != key::NONE) {
        int left = static_cast<int>(std::max<int64_t>(again - now, 0));
        ms = ms < 0 ? left : std::min(ms, left);
    }
    y2_event e = y2_wait(p, ms);
    now = y2_ms();
    /* Only when no release waits: a slow picture must not make two presses of one. */
    if (e.kind == Y2_NOTHING && held != key::NONE && now >= again) { again = now + AGAIN; return held; }
    if (e.kind == Y2_END) return key::END;
    if (e.kind == Y2_MENU) { held = key::NONE; return key::MENU; }
    if (e.kind == Y2_REDRAW) { held = key::NONE; return key::DRAW; }
    if (e.kind == Y2_RELEASED) { held = key::NONE; return key::NONE; }
    if (e.kind != Y2_PRESSED) return key::NONE;
    key now_down = key::NONE;
    switch (e.button) {
    case Y2_WHEEL_ON: return key::WHEEL_ON;
    case Y2_WHEEL_BACK: return key::WHEEL_BACK;
    case Y2_SELECT: return key::OK;
    case Y2_VOLUME_UP: return key::BACK;
    case Y2_BACK: now_down = key::UP; break;
    case Y2_PLAY: now_down = key::DOWN; break;
    case Y2_PREVIOUS: now_down = key::LEFT; break;
    case Y2_NEXT: now_down = key::RIGHT; break;
    default: return key::NONE;
    }
    held = now_down;
    again = now + FIRST;
    return held;
}
