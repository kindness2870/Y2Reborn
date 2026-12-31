/* The shelf with the games. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#include "look.h"
#include <algorithm>
#include <cstdlib>
#include <map>
#include <strings.h>
#pragma GCC optimize ("O3")

namespace {
/* A card has the shape of the screen, so a picture looks as it did in the game. */
enum { CARD_W = 264, CARD_H = 198, SIDE_W = 176, SIDE_H = 132, APART = 238, CARDS_Y = 146, SLIDE_MS = 220, CARDS_KEPT = 24 };

struct card { picture pixels; uint32_t tint; bool played; };

uint32_t tint_of(const picture &pixels) {
    uint64_t sum[3] = {};
    for (uint32_t c : pixels) { sum[0] += c >> 16 & 255; sum[1] += c >> 8 & 255; sum[2] += c & 255; }
    uint32_t tint = 0;
    for (uint64_t part : sum) tint = tint << 8 | static_cast<uint32_t>(part / std::max<size_t>(pixels.size(), 1));
    return tint;
}

class shelf {
public:
    shelf(y2_program *p, const std::vector<game> &games, int at) : p(p), games(games), at(at), from(at * 1000) {}
    int choose();
private:
    int count() const { return static_cast<int>(games.size()); }
    const card &card_of(int i);
    card new_card(const game &);
    void go(int to);
    void go_letter(int way);
    int place() const;                     /* the shelf's place now, a thousand a card */
    void draw();
    void draw_card(int i, int off);
    y2_program *p;
    const std::vector<game> &games;
    std::map<int, card> cards;
    int at, from;
    int64_t since = 0;
};

/* A game that was never played shows its cartridge, in a colour of its own. */
card shelf::new_card(const game &g) {
    static const uint32_t labels[] = {0xC8503C, 0x3C78C8, 0x3FA15A, 0xD09A2C, 0x8A5AC8, 0x2FA3A0, 0xC85A92, 0x6C7A89};
    uint32_t label = labels[sum_of(g.name.data(), g.name.size()) % (sizeof(labels) / sizeof(*labels))];
    uint32_t body = g.color ? 0x5D4A86 : 0x8C9096;
    std::vector<uint32_t> screen(y2_pixels(p), y2_pixels(p) + static_cast<ptrdiff_t>(y2_width(p)) * y2_height(p));
    y2_fill(p, 0, 0, CARD_W, CARD_H, mix(NIGHT, label, 60));
    slab(p, 52, 16, 160, CARD_H, 10, body);
    for (int y = 24; y < 44; y += 6) y2_fill(p, 66, y, 132, 2, mix(body, 0, 70));
    slab(p, 66, 54, 132, 116, 8, mix(body, 0, 90));
    slab(p, 69, 57, 126, 110, 6, label);
    y2_fill(p, 69, 74, 126, 1, mix(label, INK, 120));
    text_middle(p, 132, 56, g.color ? "COLOR" : "GAME", mix(label, INK, 190), SMALL);
    int lines = std::min(4, text_lines(nullptr, 0, 0, 114, g.shown.c_str(), INK, SMALL, true));
    text_lines(p, 75, 122 - lines * text_height(SMALL) / 2, 114, g.shown.c_str(), INK, SMALL, true);
    y2_fill(p, 52, 167, 160, 3, body);
    card made{picture(CARD_W * CARD_H), label, false};
    for (int y = 0; y < CARD_H; y++) std::copy_n(y2_pixels(p) + y * y2_width(p), CARD_W, made.pixels.begin() + y * CARD_W);
    std::copy(screen.begin(), screen.end(), y2_pixels(p));
    return made;
}
const card &shelf::card_of(int i) {
    auto found = cards.find(i);
    if (found != cards.end()) return found->second;
    while (cards.size() >= CARDS_KEPT) cards.erase(std::abs(cards.begin()->first - i) > std::abs(cards.rbegin()->first - i) ? cards.begin() : std::prev(cards.end()));
    const game &g = games[static_cast<size_t>(i)];
    picture kept = picture_of(p, g);
    if (kept.empty()) return cards.emplace(i, new_card(g)).first->second;
    uint32_t tint = tint_of(kept);
    return cards.emplace(i, card{std::move(kept), tint, true}).first->second;
}

int shelf::place() const { return from + (at * 1000 - from) * eased(since, SLIDE_MS) / 1000; }
void shelf::go(int to) {
    from = place();
    at = std::clamp(to, 0, count() - 1);
    since = y2_ms();
}
/* To the next or previous first letter. */
void shelf::go_letter(int way) {
    auto same = [this](int a, int b) { return !strncasecmp(games[static_cast<size_t>(a)].name.c_str(), games[static_cast<size_t>(b)].name.c_str(), 1); };
    int to = at;
    while (to + way >= 0 && to + way < count() && same(to, at)) to += way;
    if (way < 0) while (to > 0 && same(to - 1, to)) to--;
    go(to);
}

/* `off`: how far from the middle, a thousand a card. */
void shelf::draw_card(int i, int off) {
    const card &c = card_of(i);
    int far = std::min(std::abs(off), 1000);
    int w = CARD_W - (CARD_W - SIDE_W) * far / 1000, h = CARD_H - (CARD_H - SIDE_H) * far / 1000;
    int x = y2_width(p) / 2 + off * APART / 1000 - w / 2, y = CARDS_Y - h / 2;
    if (x >= y2_width(p) || x + w <= 0) return;
    if (far < 500) slab(p, x - 3, y - 3, w + 6, h + 6, 15, INK, 200 - far * 2 / 5, 16);
    int across = c.played ? +ACROSS : +CARD_W, down = c.played ? +DOWN : +CARD_H;
    slab_picture(p, x, y, w, h, 12, c.pixels.data(), across, down, 255 - 150 * far / 1000);
}
void shelf::draw() {
    int width = y2_width(p), height = y2_height(p), now = place();
    uint32_t tint = card_of(at).tint;
    for (int y = 0; y < height; y++) std::fill_n(y2_pixels(p) + y * width, width, mix(NIGHT, tint, 90 - 90 * y / height));
    text(p, 20, 10, "Cartridge", INK, BODY);
    std::string number = std::to_string(at + 1) + " / " + std::to_string(count());
    text(p, width - 20 - text_width(number, SMALL), 13, number, SOFT, SMALL);
    int nearest = (now + 500) / 1000;
    for (int apart = 2; apart >= 0; apart--)      /* the one in the middle last, over the others */
        for (int i : {nearest - apart, nearest + apart})
            if (i >= 0 && i < count() && (apart || i == nearest)) draw_card(i, i * 1000 - now);
    text_middle(p, width / 2, 251, games[static_cast<size_t>(at)].shown, INK, TITLE, width - 40);
    slab(p, width / 2 - 62, 293, 124, 32, 16, ACCENT);
    text_middle(p, width / 2, 295, card_of(at).played ? "Continue" : "Play", ON_ACCENT, BODY);
    text_middle(p, width / 2, 332, "Centre: play     Left, Right: choose     Hold Power: exit", SOFT, SMALL);
}
int shelf::choose() {
    for (keys k;;) {
        draw();
        y2_present(p);
        bool moves = eased(since, SLIDE_MS) < 1000;
        switch (k.next(p, moves ? 0 : -1)) {
        case key::END: case key::MENU: case key::BACK: return -1;
        case key::LEFT: case key::WHEEL_BACK: go(at - 1); break;
        case key::RIGHT: case key::WHEEL_ON: go(at + 1); break;
        case key::UP: go_letter(-1); break;
        case key::DOWN: go_letter(1); break;
        case key::OK: return at;
        default: break;
        }
    }
}
}

int library(y2_program *p, const std::vector<game> &games, const settings &s) {
    int start = 0;
    for (size_t i = 0; i < games.size(); i++)
        if (games[i].path == s.last) start = static_cast<int>(i);
    return shelf(p, games, start).choose();
}
