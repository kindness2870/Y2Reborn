#define LEVELS 6
#include "arcade.h"
const char *app_title = "Snake";
static const char *mission = "Eat the fruit. Wrap through the edges.";
static const char *steer_hint = "Turn", *action_hint = "Slow";
enum { COLS = 25, ROWS = 16, STEP = 18 };
typedef struct {
    int x, y;
} Pt;
static Pt body[48], fruit, gold;
static const int dx[] = {1, 0, -1, 0}, dy[] = {0, 1, 0, -1};
static int length, dir, queued, cool, phase, interval, slow, energy, eaten, goal, bonus, chain,
    timer;
static uint32_t backdrop[W * H];
static bool same(Pt a, Pt b) { return a.x == b.x && a.y == b.y; }
static int px(int x) { return 24 + x * STEP; }
static int py(int y) { return 52 + y * STEP; }
static bool rock(int x, int y) {
    int u = abs(x - 12), v = abs(2 * y - 15);
    switch (level) {
    case 2:
        return u <= 3 && v == 9;
    case 3:
        return u == 7 && v <= 7;
    case 4:
        return (u == 8 && v >= 7 && v <= 11) || (u <= 1 && v == 7);
    case 5:
        return (u == 6 && v <= 7) || (v == 11 && u <= 4);
    case 6:
        return ((v == 9 && u >= 3 && u <= 8) || (u == 8 && v >= 5 && v <= 9) ||
                (u == 0 && v >= 5 && v <= 9));
    default:
        return false;
    }
}
static bool occupied(Pt p, int n) {
    for (int i = 0; i < n; i++)
        if (same(p, body[i]))
            return true;
    return false;
}
static Pt free_cell(void) {
    int offset = roll(ROWS * COLS);
    for (int i = 0; i < ROWS * COLS; i++) {
        int k = (i + offset) % (ROWS * COLS);
        Pt p = {k % COLS, k / COLS};
        if (!rock(p.x, p.y) && !occupied(p, length) && !same(p, fruit) &&
            (!bonus || !same(p, gold)) && abs(body[0].x - p.x) + abs(body[0].y - p.y) > 3)
            return p;
    }
    return (Pt){0, 0};
}
static void garden(void) {
    rect(0, 35, W, 303, 0x346947);
    for (int y = 0; y < ROWS; y++)
        for (int x = 0; x < COLS; x++) {
            int a = px(x), b = py(y);
            rect(a - 9, b - 9, STEP, STEP, (x + y) % 2 ? 0xd8df9b : 0xe2e8a7);
            if (hash32(y * COLS + x) % 8 == 1) {
                rect(a - 4, b, 2, 3, 0xb9cc7b);
                rect(a, b - 2, 2, 4, 0xb9cc7b);
            }
            if (rock(x, y)) {
                rect(a - 9, b - 8, 18, 17, 0x554331);
                rect(a - 8, b - 8, 16, 13, 0x9a7951);
                rect(a - 8, b - 8, 16, 3, 0x76604a);
                rect(a - 6, b - 5, 9, 2, 0xc49d68);
                rect(a + 2, b, 4, 3, 0x795b3b);
            }
        }
    for (int y = 0; y < ROWS; y += 3)
        for (int x = 0; x < 2; x++)
            triangle(x ? 469 : 10, py(y), 6, x ? 1 : -1, 0xc4d990);
    memcpy(backdrop, fb, sizeof fb);
}
static void start_level(void) {
    length = 5;
    dir = queued = cool = phase = slow = eaten = bonus = timer = chain = 0;
    energy = 240;
    interval = 25 - 2 * level;
    goal = 4 + level;
    for (int i = 0; i < length; i++)
        body[i] = (Pt){(level == 5 ? 11 : level == 3 ? 10 : 9) - i, 8};
    fruit = (Pt){14, 8};
    garden();
}
static void steer(int delta, bool wheel) {
    // One quarter-turn per cell. A long wheel swipe must not reverse the snake.
    if (!queued && (!wheel || !cool)) {
        queued = delta > 0 ? 1 : -1;
        if (wheel)
            cool = 16;
    }
}
static void special(void) {
    if (energy > 0)
        slow = 32;
}
static void advance(void) {
    if (cool)
        cool--;
    if (timer && !--timer)
        chain = 0;
    if (bonus)
        bonus--;
    bool brake = energy && (held || slow);
    if (brake)
        energy--;
    if (slow)
        slow--;
    phase += brake ? 1 : 2;
    if (phase < 2 * interval)
        return;
    phase -= 2 * interval;
    dir = (dir + queued + 4) % 4;
    queued = 0;
    Pt p = {(body[0].x + dx[dir] + COLS) % COLS, (body[0].y + dy[dir] + ROWS) % ROWS};
    bool eat = same(p, fruit);
    if (rock(p.x, p.y)) {
        stop("Rocky landing");
        return;
    }
    if (occupied(p, length - !eat)) {
        stop("Tangled up!");
        return;
    }
    if (eat)
        length++;
    memmove(body + 1, body, (length - 1) * sizeof *body);
    body[0] = p;
    if (bonus && same(p, gold)) {
        earn(100);
        bonus = 0;
        energy = 240;
        shout(px(p.x), py(p.y), "+100  Full slow", GOLD);
        burst(px(p.x), py(p.y), GOLD);
    }
    if (eat) {
        chain = clamp(chain + 1, 1, 5);
        timer = 420;
        earn(20 * chain);
        char reward[24];
        snprintf(reward, sizeof reward, "+%d", 20 * chain);
        shout(px(p.x), py(p.y), reward, TEAL);
        energy = clamp(energy + 64, 0, 240);
        burst(px(p.x), py(p.y), RED);
        if (++eaten == goal) {
            earn(100 * level);
            finish();
            return;
        }
        if (eaten % 3 == 0)
            interval--;
        fruit = free_cell();
        if (eaten % 2 == 0) {
            gold = free_cell();
            bonus = 480;
        }
    }
}
static void apple(int x, int y, int size, unsigned c) {
    unsigned colors[] = {INK, c, PAPER, 0x32854e, c == GOLD ? 0xcb7215 : 0xb92f19};
    sprite(x - size * 4, y - size * 5, size,
           ".....333.\n...0.33..\n.0000000.\n011141110\n012111110\n011111140\n"
           "011111140\n.0144440.\n..00000..", colors);
}
#define TITLE_SCENE
static void title_scene(void) {
    rect(0, 0, W, 263, 0xffdf8d);
    disk(364, 113, 81, PAPER);
    for (int i = 0; i < 13; i++) {
        int x = i * 41, y = 188 + hash32(i) % 42;
        disk(x, y, 42, 0xa2bd57);
        disk(x, y + 32, 45, 0x5d9f4b);
        disk(x, y + 64, 53, 0x23704c);
    }
    for (int i = 0; i < 36; i++) {
        int x = hash32(i) % 480, y = 214 + hash32(i + 8) % 50;
        rect(x, y, 4, 8, i % 4 ? 0x9ac44e : PAPER);
        rect(x - 2, y + 2, 8, 4, i % 4 ? 0x9ac44e : PAPER);
        if (!(i % 4))
            rect(x, y + 2, 4, 4, GOLD);
    }
    static const char *body_map =
        "....................0000000000....\n"
        "...................033333333330...\n"
        "..................03333300033330..\n"
        "......000000......03111022203330..\n"
        ".....03333330.....01111022003330..\n"
        "....0333311330....011110220011110.\n"
        "...033111113330...011111000111110.\n"
        "...031114111330...011111111111010.\n"
        "000311144411133000111110111111110.\n"
        "333111444411111333111111000000000.\n"
        "11111444114111111111111444444440..\n"
        "1111444100141111111114444444440...\n"
        "4444440....0144444444440000000....\n"
        "000000......00000000000...........";
    const unsigned colors[] = {INK, 0x189050, PAPER, 0x8dd149, GOLD};
    sprite(-6, 112, 9, body_map, colors);
    rect(232, 153, 5, 5, PAPER);
    rect(282, 193, 47, 6, 0xd43219);
    rect(329, 188, 10, 5, 0xd43219);
    rect(329, 199, 10, 5, 0xd43219);
    apple(387, 181, 8, RED);
    for (int i = 0; i < 3; i++)
        star(352 + i * 39, i == 1 ? 122 : 131, 6, PRINT);
    wordmark(240, 54, &snake_title, INK);
    middle(240, 101, SMALL, "by A.Smalko", INK);
}
static void draw_game(void) {
    memcpy(fb, backdrop, sizeof fb);
    apple(px(fruit.x), py(fruit.y), 2, RED);
    if (bonus) {
        int x = px(gold.x), y = py(gold.y);
        apple(x, y, 2, GOLD);
        star(x + 9, y - 7, 2 + (frames / 16) % 3, PAPER);
        rect(x - 9, y + 10, bonus * 18 / 480, 2, GOLD);
    }
    if (queued) {
        int next = (dir + queued + 4) % 4;
        star(px(body[0].x) + 12 * dx[next], py(body[0].y) + 12 * dy[next], 2, GOLD);
    }
    for (int i = length - 1; i >= 0; i--) {
        Pt p = body[i];
        int x = px(p.x), y = py(p.y);
        int r = i == length - 1 ? 6 : i ? 8 : 9;
        unsigned c = i ? (i % 3 ? 0x13804c : 0x339b45) : 0x065c3d;
        if (i && abs(body[i - 1].x - p.x) + abs(body[i - 1].y - p.y) == 1)
            rect(x - 6 + (body[i - 1].x - p.x) * 9, y - 6 + (body[i - 1].y - p.y) * 9, 13, 13, c);
        rounded(x - r, y - r + 2, r * 2 + 1, r * 2 + 1, 5, INK);
        rounded(x - r, y - r, r * 2 + 1, r * 2 + 1, 5, mix(c, INK, 110));
        rounded(x - r, y - r, r * 2 + 1, r * 2 - 2, 5, c);
        rect(x - 4, y - r + 2, 7, 1, 0x86c952);
        if (!i) {
            for (int j = -1; j <= 1; j += 2) {
                int a = x + dx[dir] * 4 + dy[dir] * 5 * j, b = y + dy[dir] * 4 + dx[dir] * 5 * j;
                disk(a, b, 3, PAPER);
                disk(a + dx[dir], b + dy[dir], 2, INK);
            }
            if (frames % 90 < 28)
                rect(x + dx[dir] * 11 - 1, y + dy[dir] * 11 - 1, 3 + abs(dx[dir]) * 2,
                     3 + abs(dy[dir]) * 2, RED);
        } else if (i % 2 == 0)
            rect(x - 2, y - 2, 4, 3, GOLD);
    }
    char info[32];
    snprintf(info, sizeof info, "%d / %d fruit", eaten, goal);
    hud(info, -1);
    rect(15, 333, 450, 3, INK);
    rect(15, 333, 450 * energy / 240, 3, GOLD);
    if (chain > 1) {
        snprintf(info, sizeof info, "x%d", chain);
        label(119, 24, BODY, info, RED);
        rect(119, 28, timer * 25 / 420, 2, RED);
    }
}
static bool rules_test(void) {
    for (int i = 0; i < 20; i++)
        advance();
    if (eaten != 1 || length != 6 || points != 20)
        return false;
    steer(5, true);
    steer(1, true);
    for (int i = 0; i < interval; i++)
        advance();
    return dir == 1 && body[0].y == 9;
}
#include "arcade_loop.h"
