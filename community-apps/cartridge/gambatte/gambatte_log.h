/* What the emulator has to say, for the app's log. Written for Cartridge. SPDX-License-Identifier: GPL-2.0-only */
#ifndef GAMBATTE_LOG_H
#define GAMBATTE_LOG_H
#include <cstdio>
enum { RETRO_LOG_DEBUG, RETRO_LOG_INFO, RETRO_LOG_WARN, RETRO_LOG_ERROR };
#define gambatte_log(level, ...) ((level) >= RETRO_LOG_WARN ? (void)std::fprintf(stderr, __VA_ARGS__) : (void)0)
#endif
