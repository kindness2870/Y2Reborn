/* What a game saves by itself, and the moments it was left at. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <ctime>
#include <sys/stat.h>
#include <unistd.h>

namespace {
constexpr int LOOKS_AT_MOST = 30;                 /* a game that never stops writing is saved this often, in looks */
constexpr char KIND[4] = {'C', 'R', 'T', '1'};
struct head { char kind[4]; uint32_t battery; };

std::vector<uint8_t> load(y2_program *p, const std::string &name) {
    size_t size = 0;
    char *data = y2_load(p, name.c_str(), &size);
    std::vector<uint8_t> all(data, data ? data + size : data);
    free(data);
    return all;
}
/* A save of another emulator, beside the game under its name: where a new player begins. */
std::vector<uint8_t> beside(y2_program *p, const std::string &path) {
    int fd = y2_open_file(p, (path.substr(0, path.rfind('.')) + ".sav").c_str());
    if (fd < 0) return {};
    struct stat about;
    std::vector<uint8_t> all;
    if (!fstat(fd, &about) && about.st_size > 0 && about.st_size <= 1 << 20) {
        all.resize(static_cast<size_t>(about.st_size));
        ssize_t n = read(fd, all.data(), all.size());
        all.resize(n > 0 ? static_cast<size_t>(n) : 0);
    }
    close(fd);
    return all;
}
}

uint32_t sum_of(const void *data, size_t size) {
    uint32_t crc = ~0U;
    for (const uint8_t *at = static_cast<const uint8_t *>(data), *end = at + size; at < end; at++) {
        crc ^= *at;
        for (int i = 0; i < 8; i++) crc = crc >> 1 ^ (crc & 1 ? 0xEDB88320U : 0);
    }
    return ~crc;
}

keeper::keeper(y2_program *p, gambatte::GB &gb, const std::vector<uint8_t> &file, const std::string &path)
    : p(p), gb(gb), mark(sum_of(file.data(), file.size())) {
    std::vector<uint8_t> found = load(p, name("battery"));
    /* Some emulators write the clock behind it. */
    if (found.empty() && (found = beside(p, path)).size() < gb.savedata_size()) found.clear();
    if (gb.savedata_ptr() && !found.empty()) memcpy(gb.savedata_ptr(), found.data(), std::min<size_t>(found.size(), gb.savedata_size()));
    if (gb.rtcdata_ptr()) {
        found = load(p, name("clock"));
        clock = static_cast<uint64_t>(time(nullptr));
        if (found.size() == sizeof(clock)) memcpy(&clock, found.data(), sizeof(clock));
        memcpy(gb.rtcdata_ptr(), &clock, sizeof(clock));
    }
    saved = seen = battery();
}
std::string keeper::name(const char *what) const {
    char text[64];
    snprintf(text, sizeof(text), "%s-%08x", what, mark);
    return text;
}
std::vector<uint8_t> keeper::battery() const {
    const uint8_t *from = static_cast<const uint8_t *>(gb.savedata_ptr());
    return from ? std::vector<uint8_t>(from, from + gb.savedata_size()) : std::vector<uint8_t>();
}
bool keeper::save() {
    std::vector<uint8_t> now = battery();
    uint64_t base = clock;
    if (gb.rtcdata_ptr()) memcpy(&base, gb.rtcdata_ptr(), sizeof(base));
    if (now != saved) {
        if (y2_save(p, name("battery").c_str(), now.data(), now.size())) return false;
        saved = now;
    }
    if (base != clock) {
        if (y2_save(p, name("clock").c_str(), &base, sizeof(base))) return false;
        clock = base;
    }
    seen = now;
    waited = 0;
    return true;
}
void keeper::look() {
    std::vector<uint8_t> now = battery();
    if (now == saved) { waited = 0; return; }
    if (now == seen || ++waited >= LOOKS_AT_MOST) save();
    seen = now;
}
bool keeper::keep(const char *what) {
    head h;
    memcpy(h.kind, KIND, sizeof(KIND));
    std::vector<uint8_t> own = battery();
    h.battery = sum_of(own.data(), own.size());
    std::vector<uint8_t> all(sizeof(h) + gb.stateSize());
    memcpy(all.data(), &h, sizeof(h));
    gb.saveState(all.data() + sizeof(h));
    return y2_save(p, name(what).c_str(), all.data(), all.size()) == 0;
}
bool keeper::has(const char *what) { return !load(p, name(what)).empty(); }
bool keeper::go_back(const char *what) {
    std::vector<uint8_t> all = load(p, name(what));
    head h;
    if (all.size() <= sizeof(h)) return false;
    memcpy(&h, all.data(), sizeof(h));
    if (memcmp(h.kind, KIND, sizeof(KIND))) return false;
    std::vector<uint8_t> own = battery();
    if (!strcmp(what, "left") && h.battery != sum_of(own.data(), own.size())) return false;
    return gb.loadState(all.data() + sizeof(h), all.size() - sizeof(h));
}
