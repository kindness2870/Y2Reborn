/* The sound of the game for the player's output. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#pragma GCC optimize ("O2")
#include <algorithm>

namespace {
constexpr float GAME_RATE = 2097152;
constexpr int WANTED = RATE * 55 / 1000;          /* frames that wait in the output: enough for a late picture */
constexpr float CORRECTION = 0.01F;               /* the pitch changes by at most this, which nobody hears */
}

void speaker::open(y2_program *p) {
    if (out) return;
    out = y2_sound_open(p, RATE, 2);
    left_over = 0;
}
void speaker::close() {
    if (out) y2_sound_close(out);
    out = nullptr;
}
bool speaker::begin_frame(int speed) {
    if (!out) return true;
    int waiting = y2_sound_waiting(out);
    if (waiting < 0) { close(); return false; }
    ready.clear();
    if (waiting == 0) ready.assign(static_cast<size_t>(WANTED) * 2, 0);
    /* No two clocks agree: hold the waiting part level. */
    float off = waiting ? std::clamp(static_cast<float>(waiting - WANTED) / WANTED, -1.0F, 1.0F) : 0;
    step = GAME_RATE / RATE * (1 + CORRECTION * off) * static_cast<float>(speed);
    return true;
}
void speaker::push(float left, float right) {
    const float now[2] = {left, right};
    for (int i = 0; i < 2; i++) {
        /* The game's sound rests beside zero; without this a pause would click. */
        level[i] = now[i] - before[i] + 0.996F * level[i];
        before[i] = now[i];
        ready.push_back(static_cast<int16_t>(std::clamp(level[i], -32767.0F, 32767.0F)));
    }
}
/* Each output sample is the mean of all game samples it stands for, the ones at its edges by their part. */
void speaker::add(const gambatte::uint_least32_t *samples, unsigned count) {
    if (!out) return;
    if (left_over <= 0) left_over = step;
    for (unsigned i = 0; i < count; i++) {
        float l = static_cast<int16_t>(samples[i] & 0xFFFF), r = static_cast<int16_t>(samples[i] >> 16);
        if (left_over > 1) { sum[0] += l; sum[1] += r; left_over -= 1; continue; }
        push((sum[0] + l * left_over) / step, (sum[1] + r * left_over) / step);
        float rest = 1 - left_over;
        sum[0] = l * rest; sum[1] = r * rest;
        left_over = step - rest;
    }
}
void speaker::end_frame() {
    if (out) y2_sound_write(out, ready.data(), static_cast<int>(ready.size() / 2));
}
