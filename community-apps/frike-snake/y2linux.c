#include "platform.h"
#include "y2program.h"

static bool button(y2_event e) {
    bool down = e.kind == Y2_PRESSED;
    Key key;
    switch (e.button) {
    case Y2_WHEEL_ON:
    case Y2_WHEEL_BACK:
        if (down)
            app_event((Event){TURN, e.button == Y2_WHEEL_ON ? 1 : -1, 0});
        return down;
    case Y2_PREVIOUS:
        key = PREV;
        break;
    case Y2_NEXT:
        key = NEXT;
        break;
    case Y2_SELECT:
        key = SELECT;
        break;
    case Y2_PLAY:
        key = PLAY_KEY;
        break;
    case Y2_BACK:
        if (!down)
            app_event((Event){BACK, 1, 0});
        return false;
    default:
        return false;
    }
    app_event((Event){key, down, 0});
    return true;
}

static int present(y2_program *p) {
    const uint32_t *src = app_pixels();
    uint32_t *dst = y2_pixels(p);
    for (int i = 0; i < W * H; i++) {
        uint32_t c = src[i];
        dst[i] = ((c & 255) << 16) | (c & 0xff00) | ((c >> 16) & 255);
    }
    return y2_present(p);
}

static int play(y2_program *p) {
    if (y2_width(p) != W || y2_height(p) != H) {
        fprintf(stderr, "Expected a %d x %d display\n", W, H);
        return 1;
    }
    app_init();
    int64_t last = y2_ms();
    int ticks = 0;
    bool dirty = true;
    while (!close_requested) {
        if (dirty && y2_lit(p)) {
            if (present(p)) {
                perror("y2_present");
                return 1;
            }
            dirty = false;
        }
        bool moving = y2_lit(p) && app_animating();
        int64_t wait = last + 16 - y2_ms();
        y2_event e = y2_wait(p, moving ? (wait > 0 ? (int)wait : 1) : -1);
        if (e.kind == Y2_END)
            break;
        int64_t now = y2_ms(), elapsed = now - last;
        last = now;
        if (!y2_lit(p) || e.kind == Y2_REDRAW || (moving && elapsed > 200)) {
            app_event((Event){BLUR, 0, 0});
            ticks = 0;
            dirty = true;
            continue;
        }
        if (moving) {
            ticks += (int)elapsed * 120;
            while (ticks >= 1000) {
                app_step();
                ticks -= 1000;
                dirty = true;
            }
        } else {
            ticks = 0;
        }
        if (e.kind == Y2_PRESSED || e.kind == Y2_RELEASED)
            dirty |= button(e);
    }
    return 0;
}

int main(int argc, char **argv) {
    if (argc > 1)
        return cli(argc, argv);
    y2_program *p = y2_open();
    if (!p) {
        perror("y2_open");
        return 1;
    }
    int result = play(p);
    y2_close(p);
    return result;
}
