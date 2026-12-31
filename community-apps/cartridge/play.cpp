/* One game, from the shelf until it is left. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#include "look.h"
#include <algorithm>
#include <cmath>
#include <memory>

/* The motor of the few cartridges that had one stays still. */
void cartridge_set_rumble(unsigned) {}

namespace {
enum { FRAMES_LATE = 3, LOOK_FRAMES = 60, HINT_FRAMES = 300, HINTS = 5 };
constexpr double FRAME_MS = 1000 / 59.7275;          /* the game's own pace; the player's screen is a little faster */
constexpr unsigned FRAME_SAMPLES = 35112, SPARE_SAMPLES = 2064;
enum class next { GO_ON, MENU, DARK, END };

class session {
public:
    session(y2_program *p, const game &chosen, settings &s, const std::vector<uint8_t> &file)
        : p(p), chosen(chosen), s(s), file(file), pixels(ACROSS * DOWN), samples(FRAME_SAMPLES + 2 * SPARE_SAMPLES) {}
    bool load();
    then run();
private:
    void frame();
    bool turn(int frames);
    void marks();
    next events(double until);
    then pause(const char *note);
    void restart();
    void keep_all();
    y2_program *p;
    const game &chosen;
    settings &s;
    const std::vector<uint8_t> &file;
    pad buttons;
    std::vector<gambatte::video_pixel_t> pixels, shown;     /* `shown` is empty when all has to be drawn */
    std::vector<gambatte::uint_least32_t> samples;
    std::unique_ptr<gambatte::GB> gb;
    std::unique_ptr<keeper> kept;
    speaker sound;
    int until_look = LOOK_FRAMES, hint = 0;
    bool lost_save = false;
};

bool session::load() {
    gb = std::make_unique<gambatte::GB>();
    gb->setInputGetter(&buttons);
    if (gb->load(file.data(), static_cast<unsigned>(file.size()))) return false;
    picture_colours(*gb, file);
    kept = std::make_unique<keeper>(p, *gb, file, chosen.path);
    return true;
}
/* From the start, as if switched off and on: what the game saved stays. */
void session::restart() {
    kept->save();
    gb->reset();
    picture_colours(*gb, file);
}
void session::keep_all() {
    lost_save = !kept->save();
    kept->keep("left");
    picture_keep(p, chosen, pixels.data());
}
/* Until the game has drawn a picture, or as long as one takes: with its screen off it draws none. */
void session::frame() {
    for (unsigned done = 0; done < FRAME_SAMPLES;) {
        unsigned count = FRAME_SAMPLES - done;
        long drawn = gb->runFor(pixels.data(), ACROSS, samples.data(), samples.size(), count);
        sound.add(samples.data(), count);
        done += count;
        if (drawn >= 0) return;
    }
}
/* False when the headphones went. */
bool session::turn(int frames) {
    for (int i = 0; i < frames; i++) {
        bool heard = sound.begin_frame(s.speed);
        for (int k = 0; k < s.speed; k++) { buttons.next_frame(y2_ms()); frame(); }
        sound.end_frame();
        if (!heard) return false;
    }
    if ((until_look -= frames) <= 0) { kept->look(); until_look = LOOK_FRAMES; }
    if (hint > 0 && (hint -= frames) <= 0) shown.clear();
    if (pixels == shown) return true;
    picture_show(p, pixels.data());
    marks();
    y2_present(p);
    shown = pixels;
    return true;
}
/* The little that lies over the picture. */
void session::marks() {
    if (hint > 0) {
        const char *const words = "Hold Power for the menu";
        int wide = text_width(words, BODY) + 36, left = (y2_width(p) - wide) / 2, top = y2_height(p) - 52;
        slab(p, left, top, wide, 40, 20, NIGHT, 225);
        text(p, left + 18, top + 6, words, INK, BODY);
    }
    if (s.speed < 2) return;
    std::string words = std::to_string(s.speed) + "×";
    int w = text_width(words, SMALL) + 18, x = y2_width(p) - w - 8;
    slab(p, x, 8, w, 24, 12, NIGHT, 170);
    text(p, x + 9, 10, words, INK, SMALL);
}
next session::events(double until) {
    for (;;) {
        y2_event e = y2_wait(p, std::max(0, static_cast<int>(std::ceil(until - static_cast<double>(y2_ms())))));
        if (e.kind == Y2_END) return next::END;
        if (e.kind == Y2_MENU) return next::MENU;
        if (e.kind == Y2_NOTHING) return y2_lit(p) ? next::GO_ON : next::DARK;
        buttons.take(e, y2_ms());
    }
}
/* The game waits; it is kept first, whatever comes. */
then session::pause(const char *note) {
    sound.close();
    buttons.let_go();
    keep_all();
    if (lost_save) note = "No room to save";
    pause_menu menu(p, chosen, s, pixels.data());
    for (;;) {
        auto answer = menu.ask(note, kept->has("kept"));
        if (answer == pause_menu::SAVE) { menu.saved(kept->keep("kept")); continue; }
        if (answer == pause_menu::END) return then::END;
        settings_save(p, s);
        if (answer == pause_menu::LIBRARY) return then::LIBRARY;
        if (answer == pause_menu::LOAD && !kept->go_back("kept")) { note = "The state can't be read"; continue; }
        if (answer == pause_menu::LOAD) picture_colours(*gb, file);
        if (answer == pause_menu::RESTART) restart();
        shown.clear();
        sound.open(p);
        return then::GO_ON;
    }
}
then session::run() {
    kept->go_back("left");
    picture_colours(*gb, file);
    y2_fill(p, 0, 0, y2_width(p), y2_height(p), 0);
    sound.open(p);
    if (s.starts < HINTS) { s.starts++; hint = HINT_FRAMES; }
    for (double due = static_cast<double>(y2_ms());;) {
        int late = static_cast<int>((static_cast<double>(y2_ms()) - due) / FRAME_MS);
        if (late >= FRAMES_LATE) { due = static_cast<double>(y2_ms()); late = 0; }      /* it was paused */
        const char *note = turn(1 + late) ? nullptr : "Headphones unplugged";
        due += FRAME_MS * (1 + late);
        next what = note ? next::MENU : events(due);
        if (what == next::GO_ON) continue;
        then after = what == next::END ? then::END : pause(note);
        if (after == then::GO_ON) continue;
        sound.close();
        keep_all();
        return after;
    }
}
}

then play(y2_program *p, const game &chosen, settings &s) {
    const char *why;
    std::vector<uint8_t> file = read_game(p, chosen.path, &why);
    if (file.empty()) return text_page(p, chosen.shown.c_str(), why);
    session now(p, chosen, s, file);
    if (!now.load()) return text_page(p, chosen.shown.c_str(), "This kind of cartridge can't be played here, or the file is damaged.");
    return now.run();
}
