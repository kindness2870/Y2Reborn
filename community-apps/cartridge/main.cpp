/* Cartridge: from the start to the end, and what is remembered. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#include "look.h"
#include <cstdio>
#include <cstdlib>

namespace {
const char *const WHERE =
    "Cartridge comes without games. It plays the files of your own ones, ending in .gb or .gbc.\n\n"
    "Connect the player to a computer and copy them into a folder called Games on the SD card or on Internal Storage. "
    "Unpack zip files first.\n\nA save from another emulator is used too: put the .sav file beside the game, under the same name.";

/* Nothing in the file is believed: what doesn't fit stays as in a new app. */
settings load(y2_program *p) {
    settings s;
    char *text = y2_load(p, "settings", nullptr);
    int version = 0, speed = 1, starts = 0, used = 0, old[3];
    if (text && sscanf(text, "2 %d %d%n", &speed, &starts, &used) == 2 && starts >= 0 && speed >= 1 && speed <= SPEEDS) {
        s.speed = speed;
        s.starts = starts;
        s.knows_buttons = true;
    } else if (!text || sscanf(text, "%d %*d %d %d %d%n", &version, &old[0], &old[1], &old[2], &used) != 4 || version != 1) used = 0;
    if (used && text[used] == '\n') s.last = text + used + 1;
    free(text);
    return s;
}
void run(y2_program *p) {
    settings s = load(p);
    std::vector<game> games = find_games(p);
    if (!s.knows_buttons) {
        if (controls_page(p, true) == then::END) return;
        s.knows_buttons = true;
        settings_save(p, s);
    }
    if (games.empty()) { text_page(p, "Your Games", WHERE); return; }
    for (int row; (row = library(p, games, s)) >= 0;) {
        const game &chosen = games[static_cast<size_t>(row)];
        s.last = chosen.path;
        settings_save(p, s);
        if (play(p, chosen, s) == then::END) return;
    }
}
}

void settings_save(y2_program *p, const settings &s) {
    std::string text = "2 " + std::to_string(s.speed) + " " + std::to_string(s.starts) + "\n" + s.last;
    y2_save(p, "settings", text.data(), text.size());
}

int main() {
    y2_program *p = y2_open();
    if (!p) { perror("y2_open"); return 1; }
    if (!look_open()) fprintf(stderr, "cartridge: no fonts\n");
    run(p);
    look_close();
    y2_close(p);
    return 0;
}
