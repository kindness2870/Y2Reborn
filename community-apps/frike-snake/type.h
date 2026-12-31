#pragma once
#include <stdio.h>
typedef struct {
    unsigned offset;
    int8_t left, top;
    uint8_t w, h, advance;
} Glyph;
#ifdef LAUNCHER
#include "launcher-glyphs.h"
#else
#include "glyphs.h"
#endif
typedef enum { SMALL, BODY, TITLE, LARGE } Face;
static inline const Glyph *letter(Face face, unsigned char c) {
    return &glyphs[face][(c >= 32 && c < 127 ? c : '?') - 32];
}
static inline int measure(Face face, const char *s) {
    int w = 0;
    while (*s)
        w += letter(face, *s++)->advance;
    return w;
}
static inline void blend(int x, int y, unsigned c, int alpha) {
    if ((unsigned)x >= WIDTH || (unsigned)y >= HEIGHT || alpha <= 0)
        return;
    uint32_t *p = &fb[y * WIDTH + x];
    *p = alpha >= 255 ? rgb(c) : rgb(mix(rgb(*p), c, alpha));
}
// Text is laid out relative to the baseline. No runtime font engine.
static inline int label(int x, int baseline, Face face, const char *s, unsigned color) {
    while (*s) {
        const Glyph *g = letter(face, *s++);
        const uint8_t *m = masks + g->offset;
        for (int j = 0; j < g->h; j++)
            for (int i = 0; i < g->w; i++)
                blend(x + i + g->left, baseline + j + g->top, color, *m++);
        x += g->advance;
    }
    return x;
}
static inline void middle(int x, int y, Face face, const char *s, unsigned color) {
    label(x - measure(face, s) / 2, y, face, s, color);
}
static inline void end_label(int x, int y, Face face, const char *s, unsigned color) {
    label(x - measure(face, s), y, face, s, color);
}
static inline int coverage(int dx, int dy, int r) {
    int a = 128 + 128 * (r * r - dx * dx - dy * dy) / r;
    return a < 0 ? 0 : a > 255 ? 255 : a;
}
static inline void circle(int x, int y, int r, unsigned color) {
    for (int j = -r; j <= r; j++)
        for (int i = -r; i <= r; i++)
            blend(x + i, y + j, color, coverage(i, j, r));
}
static inline void box(int x, int y, int w, int h, int r, unsigned color) {
    rect(x + r, y, w - 2 * r, h, color);
    rect(x, y + r, r, h - 2 * r, color);
    rect(x + w - r, y + r, r, h - 2 * r, color);
    for (int j = 1; j <= r; j++)
        for (int i = 1; i <= r; i++) {
            int a = coverage(i, j, r);
            blend(x + r - i, y + r - j, color, a);
            blend(x + r - i, y + h - 1 - r + j, color, a);
            blend(x + w - 1 - r + i, y + r - j, color, a);
            blend(x + w - 1 - r + i, y + h - 1 - r + j, color, a);
        }
}
static inline void triangle(int x, int y, int size, int direction, unsigned color) {
    for (int i = 0; i < size; i++) {
        int half = (size - i) * 2 / 3;
        rect(x + direction * i, y - half, 1, half * 2 + 1, color);
        blend(x + direction * i, y - half - 1, color, ((size - i) * 2 % 3) * 80);
        blend(x + direction * i, y + half + 1, color, ((size - i) * 2 % 3) * 80);
    }
}
static inline int keycap(int x, int y, const char *s, unsigned bg, unsigned fg) {
    int w = measure(SMALL, s) + 16;
    box(x, y, w, 26, 6, bg);
    middle(x + w / 2, y + 18, SMALL, s, fg);
    return x + w;
}
