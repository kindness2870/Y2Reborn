// Included after each game's rules so the compiler can inline the tick path.
static void stage(void) {
    clear_keys();
    memset(sparks, 0, sizeof sparks);
    frames = cursor = feedback_ticks = 0;
    seed = hash32(9149 * level + run * 197u);
    start_level();
}
void app_init(void) {
    points = checkpoint = best = run = 0;
    level = 1;
    mode = READY;
    stage();
}
static void start_or_resume(void) {
    if (mode == CLEARED) {
        level++;
        checkpoint = points;
        stage();
    } else if (mode == FAILED) {
        points = checkpoint;
        stage();
    } else if (mode == COMPLETE) {
        run++;
        level = 1;
        points = checkpoint = 0;
        stage();
    }
    mode = PLAYING;
}
void app_event(Event e) {
    if ((e.key == BACK && e.x) || (e.key == TAP && e.y >= 339 && e.x >= 366)) {
        close_requested = 1;
        return;
    }
    if (e.key == BLUR || (e.key == PLAY_KEY && e.x)) {
        if (mode == PLAYING) {
            mode = PAUSED;
            clear_keys();
        } else if (e.key == PLAY_KEY)
            start_or_resume();
        return;
    }
    if (e.key == SELECT || e.key == TAP) {
        if (e.key == SELECT && !e.x) {
            held = 0;
            return;
        }
        if (mode != PLAYING)
            start_or_resume();
        else {
            held = (e.key == SELECT);
            special();
        }
        return;
    }
    if (mode != PLAYING)
        return;
    if (e.key == PREV)
        left = e.x;
    if (e.key == NEXT)
        right = e.x;
    if (e.key == TURN && e.x)
        steer(clamp(e.x, -8, 8), true);
    if ((e.key == PREV || e.key == NEXT) && e.x)
        steer(e.key == PREV ? -1 : 1, false);
}
bool app_animating(void) {
    if (mode != PLAYING)
        return false;
#ifdef TURN_BASED
    // Stop presenting duplicate frames while the player studies the next fork.
    if (!travel && !lockout && !feedback_ticks)
        return false;
#endif
    return true;
}
void app_step(void) {
    if (mode != PLAYING)
        return;
    frames++;
    if (feedback_ticks)
        feedback_ticks--;
    for (int i = 0; i < 48; i++) {
        Glint *p = &sparks[i];
        if (p->ttl) {
            p->x += p->dx;
            p->y += p->dy++;
            p->ttl--;
        }
    }
    advance();
}
uint32_t *app_pixels(void) {
    if (mode == READY) {
#ifdef TITLE_SCENE
        title_scene();
#else
        draw_game();
#endif
        start_strip(mission);
        return fb;
    }
    draw_game();
    for (int i = 0; i < 48; i++) {
        Glint p = sparks[i];
        if (p.ttl && p.y > 37 * 32 && p.y < 336 * 32)
            rect(p.x / 32, p.y / 32, p.ttl > 25 ? 3 : 2, 2, p.color);
    }
    if (mode == PLAYING && feedback_ticks) {
        int span = measure(SMALL, feedback) + 16, y = fy - (84 - feedback_ticks) / 6;
        rect(fx - span / 2, y - 14, span, 22, INK);
        middle(fx, y + 2, SMALL, feedback, tint);
    }
    if (mode != PLAYING) {
        const char *title = mode == PAUSED     ? "Paused"
                            : mode == FAILED   ? reason
                            : mode == COMPLETE ? "All clear!"
                                               : "Level clear!";
        result_strip(app_title, level, LEVELS, title, points, best,
                     mode == PAUSED     ? mission
                     : mode == FAILED   ? "Try this level again"
                     : mode == COMPLETE ? "Play a fresh run"
                                        : "Keep your score and continue",
                     mode == FAILED ? RED : mode == PAUSED ? GOLD : TEAL);
    }
    strip(steer_hint, mode == PAUSED     ? "Resume"
                      : mode == CLEARED  ? "Next"
                      : mode == FAILED   ? "Retry"
                      : mode == COMPLETE ? "Replay"
                                         : action_hint,
          mode == PLAYING);
    return fb;
}
int app_test(void) {
    app_init();
    if (app_animating() || !app_pixels())
        return 1;
    app_event((Event){SELECT, 1, 0});
    for (int i = 0; i < 96; i++)
        app_step();
    if (mode != PLAYING || !app_pixels())
        return 1;
    app_event((Event){BLUR, 0, 0});
    app_step();
    if (frames != 96 || mode != PAUSED)
        return 1;
    app_event((Event){PLAY_KEY, 1, 0});
    if (mode != PLAYING || !rules_test())
        return 1;
    app_event((Event){BACK, 1, 0});
    printf("%s: rules, input, pause and exit OK\n", app_title);
    return !close_requested;
}
