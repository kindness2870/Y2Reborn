/* The games on Internal Storage and the SD card. SPDX-License-Identifier: GPL-2.0-only */
#include "app.h"
#include <algorithm>
#include <cstdlib>
#include <strings.h>
#include <sys/stat.h>
#include <unistd.h>

namespace {
constexpr size_t GAMES_MAX = 500;
constexpr int DEPTH_MAX = 4;
constexpr off_t SIZE_MIN = 0x4000, SIZE_MAX_GAME = 8 << 20;

bool is_game(const std::string &name) {
    size_t dot = name.rfind('.');
    return dot != std::string::npos && dot > 0 && name[0] != '.'
        && (!strcasecmp(name.c_str() + dot, ".gb") || !strcasecmp(name.c_str() + dot, ".gbc"));
}
/* Only these are searched: a music collection has thousands of folders. */
bool is_games_folder(const char *name) {
    for (const char *known : {"Games", "Game Boy", "Gameboy", "GB", "GBC", "ROMs"})
        if (!strcasecmp(name, known)) return true;
    return false;
}
std::string plain(const std::string &name) {
    size_t end = name.find_first_of("([");
    if (end == std::string::npos) return name;
    while (end && name[end - 1] == ' ') end--;
    return end ? name.substr(0, end) : name;
}
void look(y2_program *p, const std::string &folder, int depth, std::vector<game> &found) {
    y2_entry *entries = nullptr;
    int count = y2_list(p, folder.c_str(), &entries);
    for (int i = 0; i < count && found.size() < GAMES_MAX; i++) {
        std::string name = entries[i].name, path = folder + "/" + name;
        if (entries[i].folder) {
            if (name[0] != '.' && depth < DEPTH_MAX && (depth || is_games_folder(entries[i].name))) look(p, path, depth + 1, found);
        } else if (is_game(name)) {
            size_t dot = name.rfind('.');
            found.push_back({path, name.substr(0, dot), plain(name.substr(0, dot)), !strcasecmp(name.c_str() + dot, ".gbc")});
        }
    }
    if (count >= 0) free(entries);
}
}

std::vector<game> find_games(y2_program *p) {
    std::vector<game> found;
    look(p, "sd", 0, found);
    look(p, "internal", 0, found);
    std::stable_sort(found.begin(), found.end(), [](const game &a, const game &b) { return strcasecmp(a.name.c_str(), b.name.c_str()) < 0; });
    /* Two versions of one game keep their full names. */
    for (size_t i = 1; i < found.size(); i++)
        if (!strcasecmp(plain(found[i - 1].name).c_str(), plain(found[i].name).c_str()))
            for (size_t k : {i - 1, i}) found[k].shown = found[k].name;
    return found;
}
std::vector<uint8_t> read_game(y2_program *p, const std::string &path, const char **why) {
    struct stat about;
    int fd = y2_open_file(p, path.c_str());
    *why = "The file can't be opened. Is the SD card still in?";
    if (fd < 0) return {};
    std::vector<uint8_t> file;
    if (!fstat(fd, &about) && (about.st_size < SIZE_MIN || about.st_size > SIZE_MAX_GAME)) *why = "This is not a game file.";
    else {
        file.resize(static_cast<size_t>(about.st_size));
        size_t used = 0;
        ssize_t n;
        while (used < file.size() && (n = read(fd, file.data() + used, file.size() - used)) > 0) used += static_cast<size_t>(n);
        if (used < file.size()) { *why = "The file can't be read whole."; file.clear(); }
    }
    close(fd);
    return file;
}
