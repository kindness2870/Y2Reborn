/* Covers reach half a texel into their clear gutter (graphics.c
 * reach_gutter). Checked without a GL device: nothing is flushed, so drawing
 * only fills g.vertices. */
#include "../native/graphics.c"
#include <assert.h>
#include <math.h>

static RbGraphics g;

/* Vertices `at` of the quad just drawn, as screen pixels and texels. */
static void read_back(int tex, int n, const int *at, float out[][4]) {
  assert(g.vertices_used == 6);
  for (int i = 0; i < n; i++) {
    const GLfloat *v = g.vertices + at[i] * RB_VERTEX;
    out[i][0] = (v[0] + 1) * g.width / 2;
    out[i][1] = (1 - v[1]) * g.height / 2;
    out[i][2] = v[2] / v[4] * g.tex_w[tex];
    out[i][3] = v[3] / v[4] * g.tex_h[tex];
  }
}
/* A warped quad's corners TL, TR, BR, BL (vertices 0, 1, 5, 2). */
static void warp(const float px[8], int tex, int edge, float out[4][4]) {
  const uint32_t white[4] = {~0u, ~0u, ~0u, ~0u};
  g.vertices_used = 0;
  rb_graphics_quad_warp(&g, px, white, tex, 1, 1, edge, edge);
  read_back(tex, 4, (const int[4]){0, 1, 5, 2}, out);
}
/* A box quad's top-left and bottom-right corners (vertices 2 and 1). */
static void box(float x, float y, float size, int tex, int sx, int edge,
                float out[2][4]) {
  g.vertices_used = 0;
  rb_graphics_quad(&g, x, y, size, size, ~0u, tex, sx, 1, edge, edge);
  read_back(tex, 2, (const int[2]){2, 1}, out);
}
static void expect(int n, const float got[][4], const float want[][4]) {
  for (int i = 0; i < n; i++)
    for (int k = 0; k < 4; k++)
      if (fabsf(got[i][k] - want[i][k]) > 2e-3f) {
        fprintf(stderr, "corner %d value %d: %f, want %f\n", i, k, got[i][k],
                want[i][k]);
        assert(0);
      }
}

int main(void) {
  g.width = 480;
  g.height = 360;
  g.tex_w[0] = g.tex_h[0] = 1;
  g.tex_w[5] = 274;
  g.tex_h[5] = 182;
  g.tex_w[7] = RB_THUMB_W;
  g.tex_h[7] = RB_THUMB_H;
  float got[4][4];

  /* A 128-texel thumbnail drawn 150 px large reaches half a texel (75/128 px)
   * into its clear gutter on every side. */
  const float square[8] = {100, 50, 250, 50, 250, 200, 100, 200};
  const float e = 75.f / 128;
  warp(square, 7, 128, got);
  expect(4, got, (const float[4][4]){{100 - e, 50 - e, .5f, .5f},
                                     {250 + e, 50 - e, 129.5f, .5f},
                                     {250 + e, 200 + e, 129.5f, 129.5f},
                                     {100 - e, 200 + e, .5f, 129.5f}});

  /* Cover Flow's first right cover (flow::cover_corners(1.)): the grown quad
   * is the projection of its 150-unit square grown by half a texel, to
   * 75 + 75/128 units from its centre (worked out with flow.rs's projection). */
  const float side[8] = {341.0110f, 85.1155f, 381.9727f, 65.8424f,
                         381.9727f, 198.1576f, 341.0110f, 178.8845f};
  warp(side, 7, 128, got);
  expect(4, got, (const float[4][4]){{340.8978f, 84.8029f, .5f, .5f},
                                     {382.1989f, 65.2183f, 129.5f, .5f},
                                     {382.1989f, 198.7817f, 129.5f, 129.5f},
                                     {340.8978f, 179.1971f, .5f, 129.5f}});

  /* Other textures keep their quad: solid fills, and the playing cover (Art),
   * whose gutter is replicated. */
  warp(side, 0, 0, got);
  expect(4, got, (const float[4][4]){{side[0], side[1], 0, 0},
                                     {side[2], side[3], 1, 0},
                                     {side[4], side[5], 1, 1},
                                     {side[6], side[7], 0, 1}});
  warp(side, 5, 180, got);
  expect(4, got, (const float[4][4]){{side[0], side[1], 1, 1},
                                     {side[2], side[3], 181, 1},
                                     {side[4], side[5], 181, 181},
                                     {side[6], side[7], 1, 181}});

  /* A list cover: the 64-texel copy drawn 38 px large and half a pixel off
   * the grid (the search keyboard's rows) reaches 19/64 px further each way. */
  const float f = 19.f / 64;
  box(20, 10.5f, 38, 7, 131, 64, got);
  expect(2, got, (const float[2][4]){{20 - f, 10.5f - f, 130.5f, .5f},
                                     {58 + f, 48.5f + f, 195.5f, 65.5f}});
  box(20, 10, 176, 5, 1, 180, got);
  expect(2, got, (const float[2][4]){{20, 10, 1, 1}, {196, 186, 181, 181}});
  return 0;
}
