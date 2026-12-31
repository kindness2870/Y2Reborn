/* Pages to read: the player with its buttons, and texts. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#include "look.h"

namespace {
enum { BODY_X = 24, BODY_Y = 74, BODY_W = 138, BODY_H = 230, RING_X = BODY_X + BODY_W / 2, RING_Y = 232, TAP_MS = 350 };
enum row_of { MOVE, IS_A, IS_B, IS_START, IS_SELECT, IS_MENU, ROWS };
const struct { const char *button, *how, *does; } rows[ROWS] = {
    {"Wheel edges", "press", "Move"}, {"Centre", "", "A"}, {"Volume +", "", "B"},
    {"Volume –", "tap", "Start"}, {"Volume –", "hold", "Select"}, {"Power", "hold", "Menu, exit"}};

void page(y2_program *p, const char *title) {
    y2_fill(p, 0, 0, y2_width(p), y2_height(p), NIGHT);
    text(p, 24, 8, title, INK, TITLE);
}
void hint(y2_program *p, const char *words) {
    text_middle(p, y2_width(p) / 2, y2_height(p) - 30, words, FAINT, SMALL);
}
/* `down`: the button that is pressed, or 0. What is pressed lights up. */
void device(y2_program *p, int down) {
    slab(p, BODY_X, BODY_Y, BODY_W, BODY_H, 18, 0x343A43);
    slab(p, BODY_X + 2, BODY_Y + 2, BODY_W - 4, BODY_H - 4, 16, 0x1B1F25);
    slab(p, BODY_X + 12, BODY_Y + 12, BODY_W - 24, 78, 6, 0x9BBC0F);
    text_middle(p, RING_X, BODY_Y + 38, "GAME", 0x0F380F, BODY);
    y2_disc(p, RING_X, RING_Y, 60, 0x2A3038);
    y2_disc(p, RING_X, RING_Y, 24, 0x1B1F25);
    y2_disc(p, RING_X, RING_Y, 21, down == Y2_SELECT ? INK : ACCENT);
    text_middle(p, RING_X, RING_Y - 13, "A", ON_ACCENT, BODY);
    const struct { int button, x, y; } edges[] = {{Y2_BACK, 0, -42}, {Y2_PLAY, 0, 42}, {Y2_PREVIOUS, -42, 0}, {Y2_NEXT, 42, 0}};
    for (const auto &edge : edges) {
        int x = RING_X + edge.x, y = RING_Y + edge.y;
        bool on = down == edge.button;
        if (on) y2_disc(p, x, y, 15, ACCENT);
        for (int i = -5; i <= 5; i++) {
            int thick = 6 - (i < 0 ? -i : i);
            uint32_t ink = on ? ON_ACCENT : INK;
            if (edge.x) y2_fill(p, edge.x < 0 ? x + 3 - thick : x - 3, y + i, thick, 1, ink);
            else y2_fill(p, x + i, edge.y < 0 ? y + 3 - thick : y - 3, 1, thick, ink);
        }
    }
    const struct { int button, y; const char *does; } side[] = {{0, 88, "Menu"}, {Y2_VOLUME_UP, 128, "B"}, {Y2_VOLUME_DOWN, 164, "Start"}};
    for (const auto &key : side) {
        bool on = key.button && down == key.button;
        slab(p, BODY_X + BODY_W, key.y, on ? 5 : 8, 30, 3, on ? INK : ACCENT);
        text(p, BODY_X + BODY_W + 13, key.y + 4, key.does, on ? INK : SOFT, SMALL);
    }
}
void draw(y2_program *p, bool first, int down, int lit) {
    page(p, "Controls");
    text(p, 24, 44, "Fewer buttons than a Game Boy: Volume – does two jobs.", SOFT, SMALL, y2_width(p) - 40);
    device(p, down);
    for (int i = 0; i < ROWS; i++) {
        int y = 74 + i * 39;
        bool on = i == lit;
        slab(p, 226, y, 240, 35, 9, on ? ACCENT : PANEL);
        text(p, 236, y + 7, rows[i].button, on ? ON_ACCENT : INK, SMALL);
        text(p, 242 + text_width(rows[i].button, SMALL), y + 7, rows[i].how, on ? ON_ACCENT : FAINT, SMALL);
        text(p, 456 - text_width(rows[i].does, BODY), y + 4, rows[i].does, on ? ON_ACCENT : ACCENT, BODY);
    }
    text_middle(p, y2_width(p) / 2, 312, "Press each button to try it.", SOFT, SMALL);
    text_middle(p, y2_width(p) / 2, 332, first ? "Hold Power for 1 second to begin." : "Hold Power for 1 second to go back.", INK, SMALL);
    y2_present(p);
}
int row_for(int button) {
    switch (button) {
    case Y2_BACK: case Y2_PLAY: case Y2_PREVIOUS: case Y2_NEXT: return MOVE;
    case Y2_SELECT: return IS_A;
    case Y2_VOLUME_UP: return IS_B;
    default: return -1;
    }
}
then wait_for_answer(y2_program *p) {
    for (keys k;;) {
        switch (k.next(p, -1)) {
        case key::END: return then::END;
        case key::OK: case key::BACK: case key::MENU: return then::GO_ON;
        case key::DRAW: y2_present(p); break;
        default: break;
        }
    }
}
}

/* Every button only shows what it does, so the one way on is the one to remember: Power held. */
then controls_page(y2_program *p, bool first) {
    int down = 0, lit = -1;
    int64_t since = 0;
    for (;;) {
        draw(p, first, down, lit);
        bool may_be_tap = down == Y2_VOLUME_DOWN && lit < 0;
        y2_event e = y2_wait(p, may_be_tap ? TAP_MS : -1);
        if (e.kind == Y2_END) return then::END;
        if (e.kind == Y2_MENU) return then::GO_ON;
        if (e.kind == Y2_NOTHING && may_be_tap) lit = IS_SELECT;
        if (e.kind == Y2_PRESSED && e.button != Y2_WHEEL_ON && e.button != Y2_WHEEL_BACK) {
            down = e.button;
            lit = row_for(down);
            since = y2_ms();
        }
        if (e.kind == Y2_RELEASED && e.button == down) {
            if (down == Y2_VOLUME_DOWN && y2_ms() - since < TAP_MS) lit = IS_START;
            down = 0;               /* what it does stays lit until the next one */
        }
    }
}
then text_page(y2_program *p, const char *title, const char *words) {
    page(p, title);
    text_lines(p, 24, 66, y2_width(p) - 48, words, SOFT, SMALL, false);
    hint(p, "Press the centre button to go back");
    y2_present(p);
    return wait_for_answer(p);
}
