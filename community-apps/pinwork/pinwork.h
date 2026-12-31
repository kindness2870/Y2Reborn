/* Pinwork: turn the rings of a music box until the voices fit. SPDX-License-Identifier: MIT */
#ifndef PINWORK_H
#define PINWORK_H
#include "boxes.h"
#include "y2ui.h"

#define RATE 44100

/* What is known of a box, kept between starts. */
typedef struct {
    int slipped[RINGS];              /* how far each ring is off now, 0 to 15 */
    int turns;                       /* since it was taken from the shelf */
    bool hummed;                     /* the customer had to help */
    int marks;                       /* the best so far: 0 to 3 */
} state;

void box_reset(const box *, state *);
int box_few_turns(const box *);      /* as many turns still earn the third mark */
/* Beats on which as many notes sound as should. */
int box_fits(const box *, const state *);
int box_notes(const box *, const state *, int beat);      /* how many sound on this beat; without a state: should */

/* tones.c: every note is computed once and kept. */
enum { TONE_HUM = KINDS, TONE_CLICK, TONES };
typedef struct { int16_t *samples; int frames; } tone;
const tone *tone_of(int kind, int note);
void tones_free(void);

/* picture.c */
typedef struct {
    const box *box;
    const state *now;
    int number, chosen;
    double beat;                     /* where the disc is, in beats */
    double turned[RINGS];            /* what is left of a ring's last turn, in beats, for a smooth move */
    bool running, humming, done;
    double since;                    /* seconds since it was done */
    const char *hint;
} scene;
void picture_draw(y2_program *, const scene *, bool changed);
void picture_free(void);

/* play.c: at the bench with one box. What to do then: */
enum { TO_SHELF, TO_NEXT, TO_END };
int play(y2_program *, int number, state *, bool *sound);
#endif
