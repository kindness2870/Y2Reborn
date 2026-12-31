/* The voices: struck metal for the box, a soft hum for the customer. SPDX-License-Identifier: MIT */
#include "pinwork.h"
#include <math.h>
#include <stdlib.h>

#define NOTES 128
#define PARTIALS 4
typedef struct { float seconds, loud, attack; struct { float times, level, fade; } part[PARTIALS]; } voice;
/* `fade`: how fast a partial dies away, per second. The odd partials make it sound like metal. */
static const voice voices[TONES] = {
    [BASS] = {1.3f, 9500, 0.004f, {{1, 1, 3}, {2, 0.45f, 5}, {3, 0.2f, 8}, {5.4f, 0.08f, 25}}},
    [CHIMES] = {1.2f, 6500, 0.002f, {{1, 1, 4}, {2.76f, 0.4f, 7}, {5.4f, 0.2f, 14}, {8.9f, 0.08f, 30}}},
    [TUNE] = {1.2f, 8000, 0.002f, {{1, 1, 4.5f}, {2, 0.25f, 7}, {6.27f, 0.25f, 22}, {3, 0.08f, 10}}},
    [TONE_HUM] = {0.55f, 6500, 0.06f, {{1, 1, 3}, {2, 0.25f, 4}, {3, 0.08f, 5}, {0, 0, 0}}},
    [TONE_CLICK] = {0.03f, 3500, 0.0005f, {{1, 1, 160}, {1.7f, 0.6f, 220}, {2.9f, 0.4f, 300}, {0, 0, 0}}}};
static tone kept[TONES][NOTES];

static tone make(const voice *v, int note) {
    tone t = {.frames = (int)(v->seconds * RATE)};
    float *sum = calloc((size_t)t.frames, sizeof(*sum));
    t.samples = malloc((size_t)t.frames * sizeof(*t.samples));
    if (!sum || !t.samples) { free(sum); free(t.samples); return (tone){0}; }
    float pitch = 440 * powf(2, (float)(note - 69) / 12);
    for (int i = 0; i < PARTIALS; i++) {
        float hertz = pitch * v->part[i].times;
        if (hertz <= 0 || hertz > RATE * 0.45f) continue;
        /* A turning arrow that gets shorter: a sine without a sine for every sample. */
        float shorter = expf(-v->part[i].fade / RATE), angle = 2 * (float)M_PI * hertz / RATE;
        float c = cosf(angle) * shorter, s = sinf(angle) * shorter, x = v->part[i].level, y = 0;
        for (int k = 0; k < t.frames; k++) {
            float next = x * c - y * s;
            y = x * s + y * c;
            x = next;
            sum[k] += y;
        }
    }
    int rise = (int)(v->attack * RATE), fall = t.frames / 5;
    for (int k = 0; k < t.frames; k++) {
        float level = k < rise ? (float)k / (float)rise : 1;
        if (t.frames - k < fall) level *= (float)(t.frames - k) / (float)fall;
        t.samples[k] = (int16_t)fmaxf(-32767, fminf(32767, sum[k] * level * v->loud));
    }
    free(sum);
    return t;
}
const tone *tone_of(int kind, int note) {
    tone *t = &kept[kind][note % NOTES];
    if (!t->samples) *t = make(&voices[kind], note % NOTES);
    return t;
}
void tones_free(void) {
    for (int kind = 0; kind < TONES; kind++)
        for (int note = 0; note < NOTES; note++) { free(kept[kind][note].samples); kept[kind][note] = (tone){0}; }
}
