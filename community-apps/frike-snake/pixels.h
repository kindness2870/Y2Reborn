#pragma once
static uint32_t rgb(unsigned c) {
    return 0xff000000u | ((c & 255) << 16) | (c & 0xff00) | ((c >> 16) & 255);
}
static unsigned mix(unsigned a, unsigned b, int t) {
    unsigned u = 256 - t;
    return ((((a & 0xff00ff) * u + (b & 0xff00ff) * t) >> 8) & 0xff00ff) |
           ((((a & 0xff00) * u + (b & 0xff00) * t) >> 8) & 0xff00);
}
static inline void rect(int x, int y, int w, int h, unsigned c) {
    int x0 = x < 0 ? 0 : x, y0 = y < 0 ? 0 : y, x1 = x + w > WIDTH ? WIDTH : x + w,
        y1 = y + h > HEIGHT ? HEIGHT : y + h;
    uint32_t col = rgb(c);
    for (int j = y0; j < y1; j++)
        for (int i = x0; i < x1; i++)
            fb[j * WIDTH + i] = col;
}
static inline void disk(int x, int y, int r, unsigned c) {
    for (int j = -r; j <= r; j++) {
        int a = r;
        while (a * a + j * j > r * r)
            a--;
        rect(x - a, y + j, 2 * a + 1, 1, c);
    }
}
static inline void rounded(int x, int y, int w, int h, int r, unsigned c) {
    rect(x + r, y, w - 2 * r, h, c);
    rect(x, y + r, w, h - 2 * r, c);
    for (int i = 0; i < r; i++) {
        int dx = r;
        while (dx * dx + (r - i) * (r - i) > r * r)
            dx--;
        rect(x + r - dx, y + i, w - 2 * r + 2 * dx, 1, c);
        rect(x + r - dx, y + h - i - 1, w - 2 * r + 2 * dx, 1, c);
    }
}
static inline void star(int x, int y, int w, unsigned c) {
    rect(x - w, y, 2 * w + 1, 1, c);
    rect(x, y - w, 1, 2 * w + 1, c);
    if (w > 2)
        rect(x - 1, y - 1, 3, 3, c);
}
