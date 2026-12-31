#include "platform.h"
volatile sig_atomic_t close_requested;
int pending = -1;
#ifndef LAUNCHER
int setup_paths(void) { return 0; }
int run_selected(int index, bool self_test) {
    (void)index;
    (void)self_test;
    return 1;
}
void session_reset(void) {}
#endif
// No display or input devices are opened for these commands.
int cli(int argc, char **argv) {
    if (setup_paths())
        return 2;
    if (argc == 1)
        return -1;
    if (argc == 2 && !strcmp(argv[1], "--self-test"))
        return app_test();
    if (argc == 2 && !strcmp(argv[1], "--preview")) {
        app_init();
        const uint32_t *px = app_pixels();
        printf("P6\n%d %d\n255\n", W, H);
        for (int n = 0; n < W * H; n++)
            fwrite(px + n, 1, 3, stdout);
        return ferror(stdout) ? 1 : 0;
    }
    fprintf(stderr, "usage: %s [--self-test | --preview]\n", argv[0]);
    return 2;
}
