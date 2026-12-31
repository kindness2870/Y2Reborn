/* The boxes of the first chapter: what each ring plays when it is right, and how far it has slipped.
 * Every box has exactly one solution (Pinwork's check-boxes tried all positions). SPDX-License-Identifier: MIT */
#ifndef BOXES_H
#define BOXES_H
#define BEATS 16
#define RINGS 3
#define BOXES 8
enum { BASS, CHIMES, TUNE, KINDS };
typedef struct { int kind, slipped; unsigned char pin[BEATS]; } ring;   /* a pin is a note (60: middle C) or 0 */
typedef struct { const char *owner, *thing, *thanks; int tempo, count; ring rings[RINGS]; } box;

static const box boxes[BOXES] = {
    {"Mrs. Alder's", "egg timer", "Now breakfast has a tune again.", 92, 2, {
        {BASS, 0, {48, 0, 0, 0, 0, 0, 43, 0, 45, 0, 0, 43, 0, 0, 0, 0}},
        {TUNE, 5, {72, 0, 76, 0, 79, 0, 0, 76, 0, 0, 74, 0, 72, 0, 0, 0}}}},
    {"The baker's", "bread tin", "The rolls rise better with music.", 100, 2, {
        {BASS, 3, {41, 0, 0, 48, 0, 0, 0, 0, 50, 0, 0, 0, 48, 0, 0, 0}},
        {TUNE, 12, {77, 0, 81, 79, 0, 0, 77, 0, 74, 0, 0, 0, 72, 0, 0, 0}}}},
    {"Tom's", "night light", "He was asleep before the last note.", 76, 2, {
        {BASS, 10, {40, 0, 0, 0, 47, 0, 0, 0, 43, 0, 0, 0, 0, 0, 45, 0}},
        {TUNE, 6, {0, 0, 71, 0, 74, 0, 76, 79, 0, 0, 0, 76, 0, 0, 74, 0}}}},
    {"Aunt Vera's", "sewing box", "She is humming along already.", 96, 3, {
        {BASS, 0, {48, 0, 0, 0, 0, 0, 0, 0, 43, 0, 0, 45, 0, 0, 0, 0}},
        {CHIMES, 4, {0, 0, 64, 0, 0, 0, 67, 0, 0, 0, 64, 0, 0, 67, 0, 0}},
        {TUNE, 13, {79, 0, 0, 76, 74, 0, 0, 72, 0, 0, 0, 0, 76, 0, 0, 0}}}},
    {"The ferryman's", "tobacco box", "It sounds like the river at night.", 84, 3, {
        {BASS, 7, {45, 0, 0, 0, 0, 0, 52, 0, 0, 0, 43, 0, 0, 0, 0, 0}},
        {CHIMES, 14, {0, 0, 0, 0, 60, 0, 0, 64, 0, 0, 0, 0, 62, 0, 64, 0}},
        {TUNE, 5, {76, 0, 79, 0, 0, 81, 0, 0, 79, 76, 0, 0, 0, 74, 0, 0}}}},
    {"The twins'", "carousel", "They want to know who rides first.", 116, 3, {
        {BASS, 11, {38, 0, 0, 45, 0, 0, 0, 0, 43, 0, 0, 0, 45, 0, 0, 0}},
        {CHIMES, 6, {0, 0, 62, 0, 0, 66, 0, 0, 0, 0, 67, 0, 0, 0, 0, 66}},
        {TUNE, 9, {78, 0, 0, 0, 81, 0, 83, 81, 0, 0, 0, 78, 0, 0, 76, 0}}}},
    {"Old Mr. Finch's", "bird box", "The sparrows are answering it.", 104, 3, {
        {BASS, 4, {43, 0, 0, 0, 0, 50, 0, 0, 0, 0, 47, 0, 0, 0, 0, 0}},
        {CHIMES, 10, {0, 0, 62, 67, 0, 0, 0, 66, 0, 0, 0, 0, 67, 71, 0, 0}},
        {TUNE, 7, {79, 0, 83, 0, 0, 86, 0, 0, 83, 0, 81, 0, 0, 0, 79, 0}}}},
    {"Mrs. Alder's", "kitchen clock", "The whole kitchen shelf plays again!", 100, 3, {
        {BASS, 9, {40, 0, 0, 47, 0, 0, 40, 0, 0, 0, 0, 45, 0, 0, 47, 0}},
        {CHIMES, 5, {0, 64, 0, 0, 67, 0, 0, 71, 0, 67, 0, 0, 66, 0, 0, 0}},
        {TUNE, 12, {76, 0, 79, 83, 0, 0, 0, 0, 81, 0, 79, 0, 0, 76, 0, 0}}}},
};
#endif
