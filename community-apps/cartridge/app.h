/* Cartridge: plays the owner's own Game Boy and Game Boy Color games. SPDX-License-Identifier: GPL-2.0-only */
#ifndef CARTRIDGE_APP_H
#define CARTRIDGE_APP_H
#include "gambatte/gambatte.h"
#include "y2program.h"
#include <cstdint>
#include <string>
#include <vector>

enum { ACROSS = 160, DOWN = 144, RATE = 44100, SPEEDS = 3 };

struct settings {
    int speed = 1;                         /* 1 to SPEEDS, as many times as fast */
    std::string last;                      /* the game played last, as in `game::path` */
    bool knows_buttons = false;            /* the page with the buttons was seen */
    int starts = 0;                        /* games opened: the first few times one says how to get the menu */
};
void settings_save(y2_program *, const settings &);

/* What a page ends with. */
enum class then { GO_ON, LIBRARY, END };

/* games.cpp: what is on the storages. */
struct game { std::string path, name, shown; bool color; };     /* shown: without "(Europe)" and the like */
std::vector<game> find_games(y2_program *);
/* The file, or nothing with the reason in `why`. */
std::vector<uint8_t> read_game(y2_program *, const std::string &path, const char **why);

/* keep.cpp: what a game saves by itself, and the moment it was left at. */
uint32_t sum_of(const void *data, size_t size);
class keeper {
public:
    keeper(y2_program *, gambatte::GB &, const std::vector<uint8_t> &file, const std::string &path);
    /* Once a second: what the game wrote is saved when it has finished writing. */
    void look();
    /* Now: the game's own save. False when it could not be written. */
    bool save();
    /* The moment itself: where the game was left ("left") or what the owner kept ("kept"). */
    bool keep(const char *what);
    bool has(const char *what);
    /* Back to it. The moment of leaving counts only while the game's own save is still the one of then. */
    bool go_back(const char *what);
private:
    std::string name(const char *what) const;
    std::vector<uint8_t> battery() const;
    y2_program *p;
    gambatte::GB &gb;
    uint32_t mark;
    std::vector<uint8_t> saved, seen;
    uint64_t clock = 0;
    int waited = 0;
};

/* picture.cpp: the game's picture, 0xRRGGBB, ACROSS x DOWN. */
typedef std::vector<uint32_t> picture;
void picture_show(y2_program *, const gambatte::video_pixel_t *pixels);     /* fills the screen */
void picture_colours(gambatte::GB &, const std::vector<uint8_t> &file);
/* Where a game was left, for the library; empty when it was never played. */
bool picture_keep(y2_program *, const game &, const gambatte::video_pixel_t *pixels);
picture picture_of(y2_program *, const game &);

/* sound.cpp: from the 2 MHz of the game to the player's rate, never far behind the picture. */
class speaker {
public:
    ~speaker() { close(); }
    void open(y2_program *p);
    void close();
    /* False when the headphones went. */
    bool begin_frame(int speed);
    void add(const gambatte::uint_least32_t *samples, unsigned count);
    void end_frame();
private:
    void push(float left, float right);
    y2_sound *out = nullptr;
    float step = 0, left_over = 0, sum[2] = {}, before[2] = {}, level[2] = {};
    std::vector<int16_t> ready;
};

/* pad.cpp: the player's buttons as those of the game. */
class pad : public gambatte::InputGetter {
public:
    void take(const y2_event &, int64_t now);
    void next_frame(int64_t now);          /* Start, and what was pressed only briefly, end by themselves */
    void let_go();
    unsigned operator()() override;
private:
    unsigned held = 0;
    unsigned struck = 0;                   /* pressed just now: seen by the game however short it was */
    int struck_left = 0, start_left = 0;
    int64_t quieter_since = 0;             /* Start when it is let go soon, Select while it is held */
};

/* play.cpp: one game until it is left. */
then play(y2_program *, const game &, settings &);

/* menu.cpp: the pages over a game that waits. */
class pause_menu {
public:
    enum answer { GO_ON, SAVE, LOAD, RESTART, LIBRARY, END };
    pause_menu(y2_program *, const game &, settings &, const gambatte::video_pixel_t *pixels);
    /* `note`: what to tell at the top instead of the game's name, or NULL. `has_state`: there is one to load. */
    answer ask(const char *note, bool has_state);
    void saved(bool good) { said = good ? "Saved" : "No room"; }
private:
    void draw(bool has_state, int slide);
    int sure(const char *title, const char *text, const char *yes);
    y2_program *p;
    const game &chosen;
    settings &s;
    picture behind;
    const char *note = nullptr, *said = nullptr;
    int row = 0, volume = -1;
};

/* library.cpp: the shelf. The game to play, as its place in `games`, or -1 with `end`. */
int library(y2_program *, const std::vector<game> &games, const settings &);
/* controls.cpp: the player and what its buttons do. */
then controls_page(y2_program *, bool first);
then text_page(y2_program *, const char *title, const char *text);
#endif
