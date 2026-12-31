/* Pinwork: the shelf with the boxes, and what is remembered. SPDX-License-Identifier: MIT */
#include "pinwork.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static state states[BOXES];
static bool sound = true;

static void save(y2_program *p) {
    char text[1024];
    size_t used = (size_t)snprintf(text, sizeof(text), "1 %d\n", sound);
    for (int i = 0; i < BOXES; i++) {
        const state *s = &states[i];
        used += (size_t)snprintf(text + used, sizeof(text) - used, "%d %d %d %d %d %d\n", s->marks, s->turns, s->hummed,
                                 s->slipped[0], s->slipped[1], s->slipped[2]);
    }
    y2_save(p, "shelf", text, used);
}
/* Nothing in the file is believed: what doesn't fit leaves the box as new. */
static void load(y2_program *p) {
    char *text = y2_load(p, "shelf", NULL), *line = text;
    int version = 0, on = 1;
    for (int i = 0; i < BOXES; i++) box_reset(&boxes[i], &states[i]);
    if (line && sscanf(line, "%d %d", &version, &on) == 2 && version == 1) {
        sound = on != 0;
        for (int i = 0; i < BOXES && (line = strchr(line, '\n')); i++) {
            int marks, turns, hummed, at[RINGS];
            line++;
            if (sscanf(line, "%d %d %d %d %d %d", &marks, &turns, &hummed, &at[0], &at[1], &at[2]) != 6) break;
            bool good = marks >= 0 && marks <= 3 && turns >= 0 && turns < 1000000;
            for (int r = 0; r < RINGS; r++) good &= at[r] >= 0 && at[r] < BEATS;
            if (!good) continue;
            states[i].marks = marks; states[i].turns = turns; states[i].hummed = hummed != 0;
            memcpy(states[i].slipped, at, sizeof(at));
        }
    }
    free(text);
}
/* The next box opens when the one before it is repaired. */
static int open_boxes(void) {
    int count = 1;
    while (count < BOXES && states[count - 1].marks) count++;
    return count;
}
static int help(y2_program *p) {
    return y2_message(p, "How it works",
        "Somebody dropped the music boxes, and their rings have slipped. Turn them until the voices fit together again.\n\n"
        "Wheel: turn the ring\nNext, Previous: another ring\nSelect: the customer hums it\nPlay: stop and start\n\n"
        "At the bottom are the 16 beats. The circles show how many notes belong there, the dots how many there are: green fits, "
        "red does not. While the customer hums, the dots have the colours of the rings they belong to.\n\n"
        "One star for the repair, one without humming, one for few turns.\n\n"
        "Bluetooth headphones can't play apps. The game can be solved without sound too.");
}
static int volume(y2_program *p) {
    for (int now = y2_volume(p, 0);;) {
        char text[32];
        if (now < 0) snprintf(text, sizeof(text), "No volume here"); else snprintf(text, sizeof(text), "Volume %d", now);
        y2_working(p, text, now);
        y2_event e = y2_wait(p, -1);
        if (e.kind == Y2_END) return Y2_MUST_END;
        if (e.kind == Y2_RELEASED && (e.button == Y2_BACK || e.button == Y2_SELECT)) return 0;
        if (e.kind == Y2_PRESSED && e.button == Y2_WHEEL_ON) now = y2_volume(p, 2);
        if (e.kind == Y2_PRESSED && e.button == Y2_WHEEL_BACK) now = y2_volume(p, -2);
    }
}
/* The shelf: a box to open (0 on), Y2_WENT_BACK or Y2_MUST_END. */
static int shelf(y2_program *p, int start) {
    static const char *const stars[4] = {"", "★☆☆", "★★☆", "★★★"};
    char names[BOXES][48];
    y2_item items[BOXES + 3];
    for (;;) {
        int count = open_boxes(), n = 0, all = 0;
        char title[48];
        for (int i = 0; i < BOXES; i++) all += states[i].marks;
        for (; n < count; n++) {
            snprintf(names[n], sizeof(names[n]), "%s %s", boxes[n].owner, boxes[n].thing);
            items[n] = (y2_item){names[n], states[n].marks ? stars[states[n].marks] : "new"};
        }
        items[n++] = (y2_item){"How it works", NULL};
        items[n++] = (y2_item){"Sound", sound ? "On" : "Off"};
        items[n++] = (y2_item){"Volume", NULL};
        snprintf(title, sizeof(title), "Pinwork    %d of %d ★", all, 3 * BOXES);
        int chosen = y2_menu(p, title, items, n, start);
        if (chosen < count) return chosen;
        start = chosen;
        if (chosen == count + 1) sound = !sound;
        else if ((chosen == count ? help(p) : volume(p)) == Y2_MUST_END) return Y2_MUST_END;
    }
}
int main(void) {
    y2_program *p = y2_open();
    if (!p) { perror("y2_open"); return 1; }
    y2_style = (y2_look){.background = 0x1B1714, .text = 0xF3E3C2, .dim = 0xA08F7C, .accent = 0xD9A441, .on_accent = 0x1B1714};
    load(p);
    int box = open_boxes() - 1, then = TO_SHELF;
    while (then != TO_END) {
        if (then == TO_SHELF && (box = shelf(p, box)) < 0) break;
        then = play(p, box, &states[box], &sound);
        save(p);
        if (then == TO_NEXT) then = ++box < BOXES ? TO_NEXT : TO_SHELF;
        if (box == BOXES) box = 0;
    }
    save(p);
    picture_free();
    tones_free();
    y2_close(p);
    return 0;
}
