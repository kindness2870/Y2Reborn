/* At the bench: the disc turns, the wheel moves a ring, the customer hums. SPDX-License-Identifier: MIT */
#include "pinwork.h"
#include <math.h>
#include <string.h>

#define LOUD 90
#define AHEAD (RATE / 20)            /* notes are handed over this long before they are mixed */
#define HEARD (RATE * 8 / 100)       /* what is mixed is heard this much later */
#define REST 700                     /* ms a box has to fit before it counts: no solving in passing */

typedef struct {
    y2_program *p;
    y2_sound *sound;
    state *box;
    scene s;
    int64_t next, due;               /* the next beat to play, and the frame it is due at */
    int64_t last, fits_since, done_at;
    int hum;                         /* beats of the humming to come */
    bool changed;
} bench;

void box_reset(const box *b, state *s) {
    for (int r = 0; r < b->count; r++) s->slipped[r] = b->rings[r].slipped;
    s->turns = 0;
    s->hummed = false;
}
int box_few_turns(const box *b) {
    int least = 0;
    for (int r = 0; r < b->count; r++) least += b->rings[r].slipped < 8 ? b->rings[r].slipped : BEATS - b->rings[r].slipped;
    return 2 * least + 6;
}
int box_notes(const box *b, const state *s, int beat) {
    int count = 0;
    for (int r = 0; r < b->count; r++) count += b->rings[r].pin[(beat - (s ? s->slipped[r] : 0) + BEATS) % BEATS] != 0;
    return count;
}
int box_fits(const box *b, const state *s) {
    int fits = 0;
    for (int i = 0; i < BEATS; i++) fits += box_notes(b, s, i) == box_notes(b, NULL, i);
    return fits;
}

static void strike(bench *b, int kind, int note, int delay, int left, int right) {
    const tone *t = tone_of(kind, note);
    if (t->samples) y2_play_in(b->sound, delay, t->samples, t->frames, false, left, right);
}
/* One beat of the box, or of what it should be. The voices sit a little apart, as in a room. */
static void beat(bench *b, int place, int delay) {
    const box *box = b->s.box;
    for (int r = 0; r < box->count; r++) {
        int kind = box->rings[r].kind, slip = b->hum ? 0 : b->box->slipped[r], note = box->rings[r].pin[(place - slip + BEATS) % BEATS];
        if (!note) continue;
        int left = kind == CHIMES ? LOUD : LOUD * 3 / 4, right = kind == TUNE ? LOUD : LOUD * 3 / 4;
        strike(b, b->hum ? TONE_HUM : kind, b->hum && kind == BASS ? note + 12 : note, delay, left, right);
        if (b->s.done && kind == TUNE) strike(b, CHIMES, note + 12, delay, right / 3, left / 3);
    }
}
static void silence(bench *b) { y2_sound_close(b->sound); b->sound = NULL; }

/* Begin or stop the disc; it goes on at the beat it stands at. */
static void run(bench *b, bool on, bool with_sound) {
    b->s.running = on;
    b->changed = true;
    b->last = y2_ms();
    b->next = (int64_t)ceil(b->s.beat);
    if (!on || !with_sound) { silence(b); return; }
    if (!b->sound) b->sound = y2_sound_open(b->p, RATE, 2);
    if (b->sound) b->due = y2_play_clock(b->sound) + (int64_t)(((double)b->next - b->s.beat) * 60 / b->s.box->tempo / 2 * RATE);
}
/* A beat begins: count the humming. */
static void step(bench *b) {
    b->next++;
    if (b->hum && --b->hum == 0) { b->s.humming = false; b->changed = true; }
}
static void turn_disc(bench *b) {
    int64_t now = y2_ms();
    double seconds = fmin((double)(now - b->last) / 1000, 0.25), beats = b->s.box->tempo * 2 / 60.0;
    b->last = now;
    b->s.since = (double)(now - b->done_at) / 1000;
    for (int r = 0; r < b->s.box->count; r++) b->s.turned[r] *= exp(-seconds * 18);
    if (!b->s.running) return;
    b->s.beat += seconds * beats;
    if (!b->sound) {
        while ((double)b->next <= b->s.beat) step(b);
        return;
    }
    for (int length = (int)(RATE / beats); b->due < y2_play_clock(b->sound) + AHEAD; b->due += length) {
        beat(b, (int)(b->next % BEATS), (int)(b->due - y2_play_clock(b->sound)));
        step(b);
    }
    if (y2_play_on(b->sound) < 0) {
        run(b, false, false);
        b->s.hint = "The headphones are out. Play goes on.";
        return;
    }
    /* The picture follows what is heard. */
    double heard = (double)b->next - (double)(b->due - y2_play_clock(b->sound) + HEARD) / RATE * beats;
    b->s.beat += (heard - b->s.beat) * fmin(seconds * 4, 1);
}

static const char *hint_for(const bench *b) {
    if (b->s.done) return b->s.box->thanks;
    if (b->s.humming) return "The customer hums how it should go.";
    if (!b->s.running) return "Play: the disc turns again";
    if (b->s.number == 0 && b->box->turns < 3) return "Turn the wheel until all beats are green";
    if (b->s.number == 0) return "Next: the other ring  Select: a hint";
    if (b->s.number == 1) return "Fewer turns and no humming: more stars";
    return "";
}
static void finish(bench *b) {
    int marks = 1 + !b->box->hummed + (b->box->turns <= box_few_turns(b->s.box));
    if (marks > b->box->marks) b->box->marks = marks;
    b->s.done = b->changed = true;
    b->done_at = y2_ms();
    b->hum = 0;
    b->s.humming = false;
}
/* A button at the bench; what to do then, or -1 to stay. */
static int press(bench *b, int button, bool with_sound) {
    int turn = button == Y2_WHEEL_ON ? 1 : button == Y2_WHEEL_BACK ? -1 : 0;
    b->changed = true;
    if (b->s.done) return button == Y2_SELECT || button == Y2_NEXT ? TO_NEXT : -1;
    if (turn) {
        int r = b->s.chosen;
        b->box->slipped[r] = (b->box->slipped[r] + turn + BEATS) % BEATS;
        b->s.turned[r] += turn;
        b->box->turns++;
        b->fits_since = y2_ms();
        if (b->sound) strike(b, TONE_CLICK, 84, 0, 60, 60);
    }
    if (button == Y2_NEXT) b->s.chosen = (b->s.chosen + 1) % b->s.box->count;
    if (button == Y2_PREVIOUS) b->s.chosen = (b->s.chosen + b->s.box->count - 1) % b->s.box->count;
    if (button == Y2_PLAY) run(b, !b->s.running, with_sound);
    if (button == Y2_SELECT && b->hum) { b->hum = 0; b->s.humming = false; }
    else if (button == Y2_SELECT) {
        if (!b->s.running) run(b, true, with_sound);
        /* From the next first beat on it is easier to follow, but nobody likes to wait: at once, two rounds. */
        b->hum = 2 * BEATS;
        b->s.humming = b->box->hummed = true;
    }
    return -1;
}
int play(y2_program *p, int number, state *box, bool *sound) {
    bench b = {.p = p, .box = box, .changed = true, .s = {.box = &boxes[number], .now = box, .number = number,
               .chosen = boxes[number].count - 1, .hint = ""}};
    int then = -1;
    bool again = false;              /* it ran when the screen went dark */
    y2_working(p, "On the bench …", -1);
    for (int r = 0; r < b.s.box->count; r++)
        for (int i = 0; i < BEATS; i++)
            if (*sound && b.s.box->rings[r].pin[i]) tone_of(b.s.box->rings[r].kind, b.s.box->rings[r].pin[i]);
    b.fits_since = y2_ms();
    run(&b, true, *sound);
    while (then < 0) {
        int64_t began = y2_ms();
        if (!y2_lit(p)) {
            if (b.s.running) { again = true; run(&b, false, false); }
        } else {
            turn_disc(&b);
            if (!b.s.done && box_fits(b.s.box, box) == BEATS && began - b.fits_since > REST) finish(&b);
            const char *hint = b.s.running || b.s.done || strncmp(b.s.hint, "The head", 8) ? hint_for(&b) : b.s.hint;
            b.changed |= hint != b.s.hint;
            b.s.hint = hint;
            picture_draw(p, &b.s, b.changed);
            b.changed = false;
        }
        int left = y2_lit(p) ? 16 - (int)(y2_ms() - began) : -1;
        for (y2_event e = y2_wait(p, left == -1 || left > 1 ? left : 1); e.kind != Y2_NOTHING && then < 0; e = y2_wait(p, 0)) {
            if (e.kind == Y2_END) then = TO_END;
            else if (e.kind == Y2_REDRAW) {
                b.changed = true;
                if (again) run(&b, true, *sound);
                again = false;
            } else if (e.kind == Y2_RELEASED && e.button == Y2_BACK) then = TO_SHELF;
            else if (e.kind == Y2_PRESSED) then = press(&b, e.button, *sound);
            if (!y2_lit(p)) break;
        }
    }
    silence(&b);
    if (b.s.done) box_reset(b.s.box, box);
    return then;
}
