#pragma once
#include "platform.h"
enum { WIDTH = W, HEIGHT = H };
static uint32_t fb[W * H];
#include "pocket.h"

// Same 120 Hz clock and 480 x 360 canvas as Orbit Break. Games provide a
// level initializer, control handlers, simulation, drawing and a smoke test.
enum { READY, PLAYING, PAUSED, CLEARED, FAILED, COMPLETE };
static int mode, level, points, checkpoint, best, frames, left, right, held, run;
static unsigned seed;
static const char *reason;
static int feedback_ticks, fx, fy;
static unsigned tint;
static char feedback[32];
static void shout(int x, int y, const char *text, unsigned color) {
    snprintf(feedback, sizeof feedback, "%s", text);
    int pad = measure(SMALL, feedback) / 2 + 12;
    fx = x < pad ? pad : x > W - pad ? W - pad : x;
    fy = y > 88 ? y - 24 : y + 37;
    tint = color;
    feedback_ticks = 84;
}
static inline int clamp(int x, int lo, int hi) { return x < lo ? lo : x > hi ? hi : x; }
static unsigned hash32(unsigned x) {
    x ^= x >> 16;
    x *= 0x7feb352du;
    x ^= x >> 15;
    x *= 0x846ca68bu;
    return x ^ (x >> 16);
}
static inline int roll(int n) {
    seed = 1664525u * seed + 1013904223u;
    return (seed >> 8) % n;
}
static void clear_keys(void) { left = right = held = 0; }
static inline void stop(const char *why) {
    reason = why;
    mode = FAILED;
    clear_keys();
}
static void finish(void) {
    mode = level == LEVELS ? COMPLETE : CLEARED;
    clear_keys();
}
static void earn(int value) {
    points += value;
    if (points > best)
        best = points;
}

typedef struct {
    int x, y, dx, dy, ttl;
    unsigned color;
} Glint;
static Glint sparks[48];
static int cursor;
static void burst(int x, int y, unsigned color) {
    for (int i = 0; i < 14; i++) {
        unsigned z = hash32(i + frames);
        sparks[cursor++ % 48] = (Glint){x * 32,
                                        y * 32,
                                        (int)(z % 65) - 32,
                                        -(int)((z >> 8) % 44),
                                        28 + (int)(z % 28),
                                        i % 4 ? color : PAPER};
    }
}
static void hud(const char *goal, int lives) {
    score_readout(points);
    if (lives >= 0) {
        middle(240, 24, BODY, goal, PAPER);
        life_readout(lives, 3);
    } else {
        level_readout(level, LEVELS);
        end_label(464, 24, BODY, goal, TEAL);
    }
}
static inline void jewel(int x, int y, int r, unsigned color) {
    for (int i = -r; i <= r; i++) {
        int w = r - abs(i);
        rect(x - w, y + i, 2 * w + 1, 1, i < 0 ? color : mix(color, INK, 70));
        rect(x - w, y + i, w, 1, i < 0 ? mix(color, PAPER, 96) : color);
    }
    star(x - 2, y - 2, 2, PAPER);
}
static inline void field_sky(unsigned top, unsigned bottom, int count) {
    for (int y = 35; y < 339; y++)
        rect(0, y, W, 1, mix(top, bottom, (y - 35) * 256 / 304));
    for (int i = 0; i < count; i++) {
        unsigned n = hash32(i + 197);
        star(n % 480, 36 + (n >> 11) % 301, i % 23 ? 0 : 2, i % 5 ? mix(top, PAPER, 64) : PAPER);
    }
}
