/* The bench: the disc, the comb, the card of the box and the strip of beats. SPDX-License-Identifier: MIT */
#include "pinwork.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { BENCH = 0x1B1714, WOOD = 0x4B3626, RIM = 0x3A2A1E, SLOT = 0x2A211B, LIFTED = 0x7A5A36, MARK = 0x6B5A4A,
       BRASS = 0xD9A441, CREAM = 0xF3E3C2, FADED = 0xA08F7C, GREEN = 0x7FD8A0, RED = 0xE8785A, WHITE = 0xFFFFFF };
static const uint32_t colours[KINDS] = {0xE8785A, 0xE9B949, 0x5BB99A};
static const char *const names[KINDS] = {"Bass", "Chimes", "Tune"};
static const float CX = 160, CY = 162, OUTER = 142, INNER = 32;
#define CARD 326                     /* where the card begins */
static uint32_t *base;               /* all that stands still */
static int drawn = -1;               /* which disc is in it: drawing one takes longer than a frame */

static float middle_of(const box *b, int r) { return OUTER - (OUTER - INNER) * ((float)r + 0.5f) / (float)b->count; }

static void card(y2_program *p, const scene *s) {
    char text[48];
    snprintf(text, sizeof(text), "Box %d", s->number + 1);
    y2_text(p, CARD, 12, text, CREAM);
    y2_text_sized(p, CARD, 44, s->box->owner, FADED, Y2_SMALL);
    y2_text_sized(p, CARD, 62, s->box->thing, FADED, Y2_SMALL);
    for (int r = 0; r < s->box->count; r++) {
        int kind = s->box->rings[r].kind, y = 94 + 26 * r;
        bool on = r == s->chosen && !s->done;
        if (on) y2_fill(p, CARD - 6, y - 3, 150, 25, RIM);
        y2_disc(p, CARD + 8, (float)y + 9.5f, 7, colours[kind]);
        y2_text_sized(p, CARD + 24, y, names[kind], on ? WHITE : FADED, Y2_SMALL);
        if (on) y2_text_sized(p, CARD + 126, y, "◀", BRASS, Y2_SMALL);
    }
    if (s->done) {
        y2_text(p, CARD, 180, "Repaired", BRASS);
        for (int i = 0; i < 3; i++) y2_text(p, CARD + 28 * i, 212, i < s->now->marks ? "★" : "☆", BRASS);
    } else {
        snprintf(text, sizeof(text), "%d of 16 beats fit", box_fits(s->box, s->now));
        y2_text_sized(p, CARD, 180, text, CREAM, Y2_SMALL);
        snprintf(text, sizeof(text), "%d turns", s->now->turns);
        y2_text_sized(p, CARD, 200, text, s->now->turns > box_few_turns(s->box) ? MARK : FADED, Y2_SMALL);
    }
    const char *at = s->hint;
    for (int y = 246; *at && y < 320; y += 19) {
        size_t length = y2_text_fit(at, 480 - CARD - 4, Y2_SMALL);
        snprintf(text, sizeof(text), "%.*s", (int)length, at);
        y2_text_sized(p, CARD, y, text, s->done || s->humming ? CREAM : FADED, Y2_SMALL);
        at += length;
        if (*at == ' ') at++;
    }
}
static void still(y2_program *p, const scene *s) {
    y2_fill(p, 0, 0, y2_width(p), y2_height(p), BENCH);
    y2_disc(p, CX, CY, 156, RIM);
    y2_disc(p, CX, CY, 150, WOOD);
    float width = (OUTER - INNER) / (float)s->box->count - 5;
    for (int r = 0; r < s->box->count; r++)
        y2_ring(p, CX, CY, middle_of(s->box, r), width, r == s->chosen || s->done ? LIFTED : SLOT);
    y2_disc(p, CX, CY, 22, BRASS);
    y2_disc(p, CX, CY, 8, WOOD);
}

/* How strongly a beat still glows after it passed the comb: 1 to 0. */
static float glow(const scene *s, int beat) {
    double ago = fmod(s->beat - beat + 2 * BEATS, BEATS);
    return ago < 1.5 && s->running ? (float)(1 - ago / 1.5) : 0;
}
static uint32_t blend(uint32_t from, uint32_t to, float part) {
    uint32_t out = 0;
    for (int shift = 0; shift <= 16; shift += 8) {
        float a = (float)(from >> shift & 255), b = (float)(to >> shift & 255);
        out |= (uint32_t)(a + (b - a) * part) << shift;
    }
    return out;
}
static void pins(y2_program *p, const scene *s) {
    for (int r = 0; r < s->box->count; r++) {
        const ring *of = &s->box->rings[r];
        float radius = middle_of(s->box, r);
        for (int i = 0; i < BEATS; i++) {
            int place = (i + s->now->slipped[r]) % BEATS;
            double angle = (place - s->turned[r] - s->beat) * M_PI / 8 - M_PI / 2;
            float x = CX + radius * (float)cos(angle), y = CY + radius * (float)sin(angle);
            if (!of->pin[i]) { y2_disc(p, x, y, 1.6f, MARK); continue; }
            float lit = s->humming ? 0 : glow(s, place);
            y2_disc(p, x, y, 7 + 3 * lit, blend(colours[of->kind], WHITE, lit));
        }
    }
    y2_line(p, CX, 4, CX, CY - 24, 3, CREAM);
    for (int r = 0; r < s->box->count; r++) y2_line(p, CX - 13, CY - middle_of(s->box, r), CX + 13, CY - middle_of(s->box, r), 2, CREAM);
}
/* Rings: how many notes belong here. Dots: how many there are, or while the customer hums, whose they should be. */
static void strip(y2_program *p, const scene *s) {
    int at = (int)s->beat % BEATS;
    for (int i = 0; i < BEATS; i++) {
        int want = box_notes(s->box, NULL, i), have = box_notes(s->box, s->now, i), k = 0;
        float x = 22 + 29 * (float)i;
        if (i == at) y2_fill(p, 12 + 29 * i, 326, 21, 32, RIM);
        if (i % 4 == 0) y2_fill(p, 6 + 29 * i, 332, 2, 22, RIM);
        if (s->humming)
            for (int r = 0; r < s->box->count; r++)
                if (s->box->rings[r].pin[i]) y2_disc(p, x, 351 - 10 * (float)k++, 3.8f, colours[s->box->rings[r].kind]);
        for (k = 0; k < RINGS; k++) {
            float y = 351 - 10 * (float)k;
            if (k < have && !s->humming) y2_disc(p, x, y, 3.8f, have == want ? GREEN : RED);
            if (k < want) y2_ring(p, x, y, 4, 1.3f, CREAM);
        }
    }
}
/* Brass sparks that rise from a finished box. */
static void sparks(y2_program *p, const scene *s) {
    for (int i = 0; i < 26 && s->since < 5; i++) {
        double begin = i * 0.09, t = s->since - begin, way = i * 2.399;
        if (t < 0 || t > 1.8) continue;
        float x = CX + (float)(cos(way) * 95 * t), y = CY + (float)(sin(way) * 95 * t + 34 * t * t);
        y2_disc(p, x, y, 3.5f * (float)(1 - t / 1.8) + 0.5f, i % 3 ? BRASS : CREAM);
    }
}
void picture_draw(y2_program *p, const scene *s, bool changed) {
    size_t size = (size_t)y2_width(p) * (size_t)y2_height(p) * sizeof(*base);
    int disc = s->number * 8 + (s->done ? 7 : s->chosen);
    if (!base) { base = malloc(size); drawn = -1; }
    if (base && disc == drawn) memcpy(y2_pixels(p), base, size);
    else still(p, s);
    if (changed || disc != drawn) {
        y2_fill(p, CARD - 8, 0, y2_width(p), y2_height(p), BENCH);
        card(p, s);
        if (base) { memcpy(base, y2_pixels(p), size); drawn = disc; }
    }
    pins(p, s);
    strip(p, s);
    if (s->done) sparks(p, s);
    y2_present(p);
}
void picture_free(void) { free(base); base = NULL; drawn = -1; }
