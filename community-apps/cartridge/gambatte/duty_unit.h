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
//
//   Copyright (C) 2007 by sinamas <sinamas at users.sourceforge.net>
//
//   This program is free software; you can redistribute it and/or modify
//   it under the terms of the GNU General Public License version 2 as
//   published by the Free Software Foundation.
//
//   This program is distributed in the hope that it will be useful,
//   but WITHOUT ANY WARRANTY; without even the implied warranty of
//   MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//   GNU General Public License version 2 for more details.
//
//   You should have received a copy of the GNU General Public License
//   version 2 along with this program; if not, write to the
//   Free Software Foundation, Inc.,
//   59 Temple Place - Suite 330, Boston, MA  02111-1307, USA.
//

#ifndef DUTY_UNIT_H
#define DUTY_UNIT_H

#include "sound_unit.h"
#include "master_disabler.h"
#include "savestate.h"

namespace gambatte {

class DutyUnit : public SoundUnit {
public:
	DutyUnit();
	virtual void event();
	virtual void resetCounters(unsigned long oldCc);
	bool isHighState() const { return high_; }
	void nr1Change(unsigned newNr1, unsigned long cc);
	void nr3Change(unsigned newNr3, unsigned long cc);
	void nr4Change(unsigned newNr4, unsigned long cc);
	void reset();
	void saveState(SaveState::SPU::Duty &dstate, unsigned long cc);
	void loadState(SaveState::SPU::Duty const &dstate, unsigned nr1, unsigned nr4, unsigned long cc);
	void killCounter();
	void reviveCounter(unsigned long cc);

	//intended for use by SweepUnit only.
	unsigned freq() const { return 2048 - (period_ >> 1); }
	void setFreq(unsigned newFreq, unsigned long cc);

private:
	unsigned long nextPosUpdate_;
	unsigned short period_;
	unsigned char pos_;
	unsigned char duty_;
	unsigned char inc_;
	bool high_;
	bool enableEvents_;

	void setCounter();
	void setDuty(unsigned nr1);
	void updatePos(unsigned long cc);
};

class DutyMasterDisabler : public MasterDisabler {
public:
	DutyMasterDisabler(bool &m, DutyUnit &dutyUnit) : MasterDisabler(m), dutyUnit_(dutyUnit) {}
	virtual void operator()() { MasterDisabler::operator()(); dutyUnit_.killCounter(); }

private:
	DutyUnit &dutyUnit_;
};

}

#endif
