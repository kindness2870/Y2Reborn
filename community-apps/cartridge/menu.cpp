/* The menu over a game that waits. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#include "look.h"
#include <algorithm>
#include <cstring>

namespace {
enum { WIDTH = 256, ROW = 36, FIRST_ROW = 62, EDGE = 18, SLIDE_MS = 160 };
enum { GO_ON_ROW, SAVE_ROW, LOAD_ROW, SPEED_ROW, VOLUME_ROW, CONTROLS_ROW, RESTART_ROW, LIBRARY_ROW, ROWS };
const char *const names[ROWS] = {"Continue", "Save State", "Load State", "Speed", "Volume", "Controls", "Restart", "Library"};
const char *const speeds[SPEEDS] = {"Normal", "2×", "3×"};
}

pause_menu::pause_menu(y2_program *p, const game &chosen, settings &s, const gambatte::video_pixel_t *pixels) : p(p), chosen(chosen), s(s) {
    picture_show(p, pixels);
    behind.assign(y2_pixels(p), y2_pixels(p) + static_cast<ptrdiff_t>(y2_width(p)) * y2_height(p));
    for (uint32_t &c : behind) c = mix(c, NIGHT, 110);
    volume = y2_volume(p, 0);
}

/* `slide`: 0 to 1000, how far the panel is in. */
void pause_menu::draw(bool has_state, int slide) {
    memcpy(y2_pixels(p), behind.data(), behind.size() * sizeof(behind[0]));
    int left = (slide - 1000) * WIDTH / 1000;
    slab(p, left, 0, WIDTH, y2_height(p), 0, NIGHT, 240);
    text(p, left + EDGE, 18, note ? note : chosen.shown, note ? ACCENT : INK, BODY, WIDTH - 2 * EDGE);
    for (int i = 0; i < ROWS; i++) {
        int y = FIRST_ROW + i * ROW, end = left + WIDTH - EDGE;
        bool on = i == row, off = i == LOAD_ROW && !has_state;
        uint32_t ink = on ? ON_ACCENT : off ? FAINT : INK, soft = on ? ON_ACCENT : SOFT;
        if (on) slab(p, left + 8, y, WIDTH - 16, ROW - 2, 8, off ? SOFT : ACCENT);
        text(p, left + EDGE, y + 4, names[i], ink, BODY);
        std::string value;
        if (i == SAVE_ROW && said) value = said;
        if (off) value = "None";
        if (i == SPEED_ROW) value = speeds[s.speed - 1];
        if (i == VOLUME_ROW) value = volume < 0 ? "–" : std::to_string(volume);
        if (value.empty()) continue;
        if (on && (i == SPEED_ROW || i == VOLUME_ROW)) value = "‹ " + value + " ›";
        text(p, end - text_width(value, SMALL), y + 7, value, soft, SMALL);
    }
}

/* 1 for `yes`, 0 for Cancel, -1 when the app has to end. */
int pause_menu::sure(const char *title, const char *words, const char *yes) {
    enum { W = 340, H = 212 };
    const char *const answers[2] = {"Cancel", yes};
    int x = (y2_width(p) - W) / 2, y = (y2_height(p) - H) / 2, at = 0;
    for (keys k;;) {
        memcpy(y2_pixels(p), behind.data(), behind.size() * sizeof(behind[0]));
        slab(p, x, y, W, H, 16, PANEL);
        text_middle(p, x + W / 2, y + 14, title, INK, BODY, W - 32);
        text_lines(p, x + 20, y + 48, W - 40, words, SOFT, SMALL, true);
        for (int i = 0; i < 2; i++) {
            slab(p, x + 16, y + H - 90 + i * 40, W - 32, 36, 10, i == at ? ACCENT : 0x272C34);
            text_middle(p, x + W / 2, y + H - 86 + i * 40, answers[i], i == at ? ON_ACCENT : INK, BODY);
        }
        y2_present(p);
        switch (k.next(p, -1)) {
        case key::END: return -1;
        case key::UP: case key::WHEEL_BACK: at = 0; break;
        case key::DOWN: case key::WHEEL_ON: at = 1; break;
        case key::OK: return at;
        case key::BACK: case key::MENU: return 0;
        default: break;
        }
    }
}

pause_menu::answer pause_menu::ask(const char *told, bool has_state) {
    note = told;
    int64_t since = said ? 0 : y2_ms();      /* it stays where it is after Save State */
    for (keys k;;) {
        int slide = eased(since, SLIDE_MS), turn = 0;
        draw(has_state, slide);
        y2_present(p);
        switch (k.next(p, slide < 1000 ? 0 : -1)) {
        case key::END: return END;
        case key::BACK: case key::MENU: return GO_ON;
        case key::UP: case key::WHEEL_BACK: row = (row + ROWS - 1) % ROWS; continue;
        case key::DOWN: case key::WHEEL_ON: row = (row + 1) % ROWS; continue;
        case key::LEFT: turn = -1; break;
        case key::RIGHT: turn = 1; break;
        case key::OK: break;
        default: continue;
        }
        if (row == SPEED_ROW) s.speed = turn ? std::clamp(s.speed + turn, 1, +SPEEDS) : s.speed % SPEEDS + 1;
        if (row == VOLUME_ROW && turn && volume >= 0) volume = y2_volume(p, turn * 4);
        if (turn) continue;
        int yes = 1;
        switch (row) {
        case GO_ON_ROW: return GO_ON;
        case SAVE_ROW: return SAVE;
        case LOAD_ROW:
            if (!has_state) continue;
            yes = sure("Load the saved state?", "What you did since then is lost, also what the game saved itself.", "Load State");
            if (yes > 0) return LOAD;
            break;
        case CONTROLS_ROW: yes = controls_page(p, false) == then::END ? -1 : 0; break;
        case RESTART_ROW:
            yes = sure("Restart the game?", "It begins as if switched off and on. What the game saved itself stays.", "Restart");
            if (yes > 0) return RESTART;
            break;
        case LIBRARY_ROW: return LIBRARY;
        default: break;
        }
        if (yes < 0) return END;
    }
}
