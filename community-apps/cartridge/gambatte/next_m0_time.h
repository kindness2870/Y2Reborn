/* Changed for Cartridge by tools/apps/take_gambatte.py of Y2Reborn, 2026: one folder, these lines, no libretro.h. */
#pragma GCC diagnostic ignored "-Wextra"
#pragma GCC diagnostic ignored "-Wignored-qualifiers"
#pragma GCC diagnostic ignored "-Wimplicit-fallthrough"
#pragma GCC diagnostic ignored "-Wreorder"
#pragma GCC diagnostic ignored "-Wsign-compare"
#pragma GCC diagnostic ignored "-Wunused-function"
#pragma GCC diagnostic ignored "-Wunused-parameter"
#pragma GCC diagnostic ignored "-Wunused-variable"
#pragma GCC optimize ("O2")            /* half as fast again as -Os on the player, for 60 KB */
#define __LIBRETRO__
#define HAVE_STDINT_H
#include <cstdint>
#include <cstdlib>
#include <cstring>
#ifndef NEXT_M0_TIME_H_
#define NEXT_M0_TIME_H_

namespace gambatte {

class NextM0Time {
public:
	NextM0Time() : predictedNextM0Time_(0) {}
	void predictNextM0Time(class PPU const &v);
	void invalidatePredictedNextM0Time() { predictedNextM0Time_ = 0; }
	unsigned predictedNextM0Time() const { return predictedNextM0Time_; }

private:
	unsigned predictedNextM0Time_;
};

}

#endif
