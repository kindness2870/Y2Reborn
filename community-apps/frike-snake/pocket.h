#pragma once
#include <stdlib.h>
#include <string.h>
#include "pixels.h"
#include "type.h"

enum {
    INK = 0x112725,
    PAPER = 0xfff3d4,
    GOLD = 0xffbd38,
    RED = 0xff5938,
    TEAL = 0x62dfb1,
    ICE = 0x90dff1,
    MUTED = 0xa2beb2,
    PRINT = 0x096252
};

typedef struct {
    int w, h;
    const uint8_t *ink, *fill;
} TitleMask;
#include "titles.h"

static inline void wordmark(int cx, int cy, const TitleMask *title, unsigned color) {
    int x = cx - title->w / 2, y = cy - title->h / 2;
    const uint8_t *ink = title->ink, *fill = title->fill;
    for (int j = 0; j < title->h; j++)
        for (int i = 0; i < title->w; i++) {
            blend(x + i, y + j, INK, *ink++);
            blend(x + i, y + j, color, *fill++);
        }
}
static inline void counter(int cx, int baseline, Face face, const char *s, unsigned color) {
    int cell = letter(face, '0')->advance;
    int x = cx - (int)strlen(s) * cell / 2;
    for (; *s; s++, x += cell) {
        char digit[] = {*s, 0};
        middle(x + cell / 2, baseline, face, digit, color);
    }
}
static inline void score_readout(int points) {
    char value[20];
    snprintf(value, sizeof value, "%06d", points);
    rect(0, 0, WIDTH, 35, INK);
    for (int j = 0; j < 7; j++) {
        const int rows[] = {8,8,127,62,28,54,34};
        for (int i = 0; i < 7; i++)
            if (rows[j] & (1 << i))
                rect(13 + i * 2, 10 + j * 2, 2, 2, GOLD);
    }
    counter(74, 24, BODY, value, PAPER);
}
static inline void level_readout(int level, int total) {
    char value[24];
    snprintf(value, sizeof value, "Level %d", level);
    int x = (WIDTH - total * 10 + 68) / 2;
    end_label(x - 10, 24, BODY, value, PAPER);
    for (int i = 0; i < total; i++)
        rect(x + 10 * i, 12, 7, 11, i < level ? TEAL : 0x38524d);
}
static inline void life_readout(int n, int total) {
    for (int i = 0; i < total; i++) {
        int x = WIDTH - 7 - (total - i) * 22;
        unsigned c = i < n ? RED : 0x455b53;
        rect(x + 2, 11, 4, 2, c);
        rect(x + 8, 11, 4, 2, c);
        rect(x, 13, 14, 4, c);
        for (int j = 1; j <= 3; j++)
            rect(x + 2 * j, 15 + j * 2, 14 - 4 * j, 2, c);
    }
}

#if defined(__APPLE__) || defined(Y2_DESKTOP)
#define TURN_NAME "Arrows"
#define OK_NAME "Enter"
#define BACK_NAME "Esc"
#define PAUSE_NAME "Space"
#else
#define TURN_NAME "Wheel"
#define OK_NAME "Center"
#define BACK_NAME "Back"
#define PAUSE_NAME "Play"
#endif

static inline void legend(int cx, const char *key, const char *verb) {
    int x = cx - (measure(SMALL, key) + measure(SMALL, verb) + 7) / 2;
    label(label(x, 355, SMALL, key, PRINT) + 7, 355, SMALL, verb, INK);
}
static inline void strip(const char *turn, const char *press, int playing) {
    rect(0, 338, WIDTH, 22, PAPER);
    rect(160, 343, 1, 12, 0xbeaf8c);
    rect(320, 343, 1, 12, 0xbeaf8c);
    legend(80, TURN_NAME, turn);
    legend(240, OK_NAME, press);
    legend(400, playing ? PAUSE_NAME : BACK_NAME, playing ? "Pause" : "Exit");
}
static inline void start_prompt(int cy, Face face) {
    const char *prompt = "Press " OK_NAME;
    int arrow = face == BODY ? 9 : 13;
    int w = measure(face, prompt) + arrow + 10;
    int x = (WIDTH - w) / 2;
    if (face == BODY)
        rect(x - 13, cy - 14, w + 26, 28, INK);
    triangle(x, cy, arrow, 1, RED);
    label(x + arrow + 10, cy + (face == BODY ? 6 : 9), face, prompt, GOLD);
}
static inline void start_strip(const char *mission) {
    rect(0, 263, WIDTH, 97, INK);
    rect(0, 267, WIDTH, 40, PAPER);
    middle(240, 294, BODY, mission, INK);
    start_prompt(333, TITLE);
}
static inline void result_strip(const char *name, int level, int total, const char *title,
                                int points, int best, const char *detail, unsigned accent) {
    char value[96];
    for (int j = 35; j < 338; j++)
        for (int i = j & 1; i < WIDTH; i += 2)
            fb[j * WIDTH + i] = rgb(INK);
    rect(57, 110, 376, 166, INK);
    rect(50, 103, 376, 166, INK);
    rect(54, 107, 368, 158, PAPER);
    rect(54, 107, 368, 30, accent);
    snprintf(value, sizeof value, "Level %d of %d", level, total);
    if (measure(SMALL, name) + measure(SMALL, value) > 324)
        snprintf(value, sizeof value, "%d/%d", level, total);
    label(70, 127, SMALL, name, INK);
    end_label(406, 127, SMALL, value, INK);
    middle(238, 181, LARGE, title, INK);
    snprintf(value, sizeof value, "Score  %d", points);
    end_label(219, 215, BODY, value, PRINT);
    rect(238, 202, 1, 15, 0xbeaf8c);
    snprintf(value, sizeof value, "Best  %d", best);
    label(257, 215, BODY, value, PRINT);
    middle(238, 249, SMALL, detail, INK);
}
static inline void sprite(int x, int y, int size, const char *map, const unsigned *colors) {
    int col = 0;
    for (; *map; map++) {
        if (*map == '\n') {
            col = 0;
            y += size;
        } else {
            if (*map != '.')
                rect(x + col * size, y, size, size, colors[*map - '0']);
            col++;
        }
    }
}
