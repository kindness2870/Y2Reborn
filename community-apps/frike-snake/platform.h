#pragma once
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <stdbool.h>
enum { W = 480, H = 360 };
typedef enum { PREV, NEXT, SELECT, PLAY_KEY, BACK, TURN, TAP, MOTION, BLUR, RESET } Key;
typedef struct {
    Key key;
    int x, y;
} Event;
extern const char *app_title;
void app_init(void);
void app_event(Event event);
void app_step(void);
bool app_animating(void);
uint32_t *app_pixels(void);
int app_test(void);
#include <signal.h>
extern volatile sig_atomic_t close_requested;
extern int pending;
void session_reset(void);
int run_selected(int index, bool self_test);
int setup_paths(void);
int cli(int argc, char **argv);
