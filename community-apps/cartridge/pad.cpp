/* The player's buttons as those of the game. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"

enum { STRUCK_FRAMES = 3, START_FRAMES = 6, HELD_MS = 350 };

/* The wheel does nothing: a thumb on its way to a button brushes it. */
void pad::take(const y2_event &e, int64_t now) {
    if (e.kind != Y2_PRESSED && e.kind != Y2_RELEASED) return;
    bool down = e.kind == Y2_PRESSED;
    unsigned button = 0;
    switch (e.button) {
    case Y2_BACK: button = UP; break;
    case Y2_PLAY: button = DOWN; break;
    case Y2_PREVIOUS: button = LEFT; break;
    case Y2_NEXT: button = RIGHT; break;
    case Y2_SELECT: button = A; break;
    case Y2_VOLUME_UP: button = B; break;
    case Y2_VOLUME_DOWN:
        if (!down && quieter_since && now - quieter_since < HELD_MS) start_left = START_FRAMES;
        quieter_since = down ? now : 0;
        if (!down) held &= ~SELECT;
        return;
    default: return;
    }
    held = down ? held | button : held & ~button;
    if (down) { struck |= button; struck_left = STRUCK_FRAMES + 1; }
}
void pad::next_frame(int64_t now) {
    if (struck_left > 0 && --struck_left == 0) struck = 0;
    if (start_left > 0) start_left--;
    if (quieter_since && now - quieter_since >= HELD_MS) held |= SELECT;
}
void pad::let_go() {
    held = struck = 0;
    struck_left = start_left = 0;
    quieter_since = 0;
}
/* A real cross can't be pressed on two opposite sides, and some games go wrong when it seems so. */
unsigned pad::operator()() {
    unsigned now = held | struck | (start_left ? static_cast<unsigned>(START) : 0U);
    if ((now & (LEFT | RIGHT)) == (LEFT | RIGHT)) now &= ~(LEFT | RIGHT);
    if ((now & (UP | DOWN)) == (UP | DOWN)) now &= ~(UP | DOWN);
    return now;
}
