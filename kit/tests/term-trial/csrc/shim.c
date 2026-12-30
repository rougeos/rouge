// Flat calls over libghostty-vt 1.x for the trial (T2721).
#include <ghostty/vt.h>
#include <stdlib.h>
#include <string.h>

typedef struct { char *p; size_t len, cap; } Buf;
static void put(Buf *b, const void *d, size_t n) {
  if (b->len + n > b->cap) { b->cap = (b->len + n) * 2; b->p = realloc(b->p, b->cap); }
  memcpy(b->p + b->len, d, n); b->len += n;
}

typedef struct {
  GhosttyTerminal t;
  GhosttyRenderState rs;
  GhosttyRenderStateRowIterator rows;
  GhosttyRenderStateRowCells cells;
  Buf replies, clip;
} G;

typedef struct {
  uint32_t cp[16]; uint32_t ncp;
  uint8_t fg[4], bg[4]; // tag, r or index, g, b
  uint16_t flags; uint8_t wide;
  uint8_t link[256]; size_t nlink;
} GCell;

static void on_write(GhosttyTerminal t, void *u, const uint8_t *d, size_t n) { (void)t; put(&((G *)u)->replies, d, n); }

static void on_clip_write(GhosttyTerminal t, void *u, const GhosttyClipboardWrite *w) {
  (void)t; G *g = u;
  for (size_t i = 0; i < w->contents_len; i++) {
    put(&g->clip, w->contents[i].data.ptr, w->contents[i].data.len);
    put(&g->clip, "", 1);
    break;
  }
  GhosttyClipboardWriteReply r = GHOSTTY_INIT_SIZED(GhosttyClipboardWriteReply);
  r.result = GHOSTTY_CLIPBOARD_WRITE_RESULT_SUCCESS;
  w->reply(w, &r);
}

// Never the real clipboard: refused, which answers with an empty text (D435).
static void on_clip_read(GhosttyTerminal t, void *u, const GhosttyClipboardRead *c) {
  (void)t; (void)u;
  GhosttyClipboardReadReply r = GHOSTTY_INIT_SIZED(GhosttyClipboardReadReply);
  r.result = GHOSTTY_CLIPBOARD_READ_RESULT_DENIED;
  c->reply(c, &r);
}

static bool on_da(GhosttyTerminal t, void *u, GhosttyDeviceAttributes *a) {
  (void)t; (void)u;
  memset(a, 0, sizeof *a);
  a->primary.conformance_level = GHOSTTY_DA_CONFORMANCE_VT220;
  a->primary.features[0] = GHOSTTY_DA_FEATURE_ANSI_COLOR;
  a->primary.num_features = 1;
  a->secondary.device_type = GHOSTTY_DA_DEVICE_TYPE_VT220;
  return true;
}

G *gt_new(size_t cols, size_t rows, size_t scrollback) {
  G *g = calloc(1, sizeof *g);
  if (ghostty_terminal_new(NULL, &g->t, cols, rows) != GHOSTTY_SUCCESS) abort();
  size_t bytes = SIZE_MAX;
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_BYTES, &bytes);
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_LINES, &scrollback);
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_USERDATA, g);
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_WRITE_PTY, (const void *)on_write);
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_CLIPBOARD_WRITE, (const void *)on_clip_write);
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_CLIPBOARD_READ, (const void *)on_clip_read);
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_DEVICE_ATTRIBUTES, (const void *)on_da);
  GhosttyColorRgb fg = {220, 220, 220}, bg = {0, 0, 0};
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_COLOR_FOREGROUND, &fg);
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_COLOR_BACKGROUND, &bg);
  GhosttyString name = {.ptr = (const uint8_t *)"xterm-256color", .len = 14};
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_TERMINFO_NAME, &name);
  if (ghostty_render_state_new(NULL, &g->rs) != GHOSTTY_SUCCESS) abort();
  ghostty_render_state_row_iterator_new(NULL, &g->rows);
  ghostty_render_state_row_cells_new(NULL, &g->cells);
  return g;
}

void gt_free(G *g) {
  ghostty_render_state_row_cells_free(g->cells);
  ghostty_render_state_row_iterator_free(g->rows);
  ghostty_render_state_free(g->rs);
  ghostty_terminal_free(g->t);
  free(g->replies.p); free(g->clip.p); free(g);
}

void gt_feed(G *g, const uint8_t *p, size_t n) { ghostty_terminal_vt_write(g->t, p, n); }
const char *gt_replies(G *g, size_t *n) { *n = g->replies.len; g->replies.len = 0; return g->replies.p; }
const char *gt_clip(G *g, size_t *n) { *n = g->clip.len; g->clip.len = 0; return g->clip.p; }
void gt_resize(G *g, size_t cols, size_t rows) { ghostty_terminal_resize(g->t, cols, rows, 8, 16); }

size_t gt_history(G *g) {
  size_t n = 0;
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_SCROLLBACK_ROWS, &n);
  return n;
}

void gt_cursor(G *g, size_t *row, size_t *col) {
  uint16_t x = 0, y = 0;
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_CURSOR_X, &x);
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_CURSOR_Y, &y);
  *row = y; *col = x;
}

static void color(GhosttyStyleColor c, uint8_t out[4]) {
  out[0] = c.tag;
  if (c.tag == GHOSTTY_STYLE_COLOR_PALETTE) out[1] = c.value.palette;
  if (c.tag == GHOSTTY_STYLE_COLOR_RGB) { out[1] = c.value.rgb.r; out[2] = c.value.rgb.g; out[3] = c.value.rgb.b; }
}

void gt_cell(G *g, long line, size_t col, GCell *out) {
  memset(out, 0, sizeof *out);
  GhosttyPoint pt = {.tag = GHOSTTY_POINT_TAG_ACTIVE, .value = {.coordinate = {.x = col, .y = line}}};
  if (line < 0) { pt.tag = GHOSTTY_POINT_TAG_HISTORY; pt.value.coordinate.y = gt_history(g) + line; }
  GhosttyGridRef ref = {0};
  if (ghostty_terminal_grid_ref(g->t, pt, &ref) != GHOSTTY_SUCCESS) return;
  GhosttyCell c = 0;
  ghostty_grid_ref_cell(&ref, &c);
  GhosttyCellWide w = 0;
  ghostty_cell_get(c, GHOSTTY_CELL_DATA_WIDE, &w);
  out->wide = w == GHOSTTY_CELL_WIDE_WIDE ? 1 : w == GHOSTTY_CELL_WIDE_SPACER_TAIL ? 2 : 0;
  size_t n = 0;
  if (ghostty_grid_ref_graphemes(&ref, out->cp, 16, &n) == GHOSTTY_SUCCESS) out->ncp = n;
  GhosttyStyle s; ghostty_style_default(&s);
  ghostty_grid_ref_style(&ref, &s);
  color(s.fg_color, out->fg);
  color(s.bg_color, out->bg);
  GhosttyCellContentTag tag = 0;
  ghostty_cell_get(c, GHOSTTY_CELL_DATA_CONTENT_TAG, &tag);
  if (tag == GHOSTTY_CELL_CONTENT_BG_COLOR_PALETTE) {
    GhosttyColorPaletteIndex i = 0;
    ghostty_cell_get(c, GHOSTTY_CELL_DATA_COLOR_PALETTE, &i);
    out->bg[0] = GHOSTTY_STYLE_COLOR_PALETTE; out->bg[1] = i;
  } else if (tag == GHOSTTY_CELL_CONTENT_BG_COLOR_RGB) {
    GhosttyColorRgb rgb = {0};
    ghostty_cell_get(c, GHOSTTY_CELL_DATA_COLOR_RGB, &rgb);
    out->bg[0] = GHOSTTY_STYLE_COLOR_RGB; out->bg[1] = rgb.r; out->bg[2] = rgb.g; out->bg[3] = rgb.b;
  }
  out->flags = s.flags;
  size_t ln = 0;
  if (ghostty_grid_ref_hyperlink_uri(&ref, out->link, sizeof out->link, &ln) == GHOSTTY_SUCCESS) out->nlink = ln;
}

// The changed screen rows; with `read`, their cells are read as a renderer would.
size_t gt_changed(G *g, uint16_t *out, size_t cap, int read, size_t *cells) {
  ghostty_render_state_update(g->rs, g->t);
  ghostty_render_state_get(g->rs, GHOSTTY_RENDER_STATE_DATA_ROW_ITERATOR, &g->rows);
  size_t n = 0;
  uint16_t y = 0;
  GhosttyRenderStateDirty dirty = GHOSTTY_RENDER_STATE_DIRTY_FALSE;
  ghostty_render_state_get(g->rs, GHOSTTY_RENDER_STATE_DATA_DIRTY, &dirty);
  while (ghostty_render_state_row_iterator_next_dirty(g->rows, &y)) {
    if (n < cap) out[n++] = y;
    if (!read) continue;
    ghostty_render_state_row_get(g->rows, GHOSTTY_RENDER_STATE_ROW_DATA_CELLS, &g->cells);
    while (ghostty_render_state_row_cells_next(g->cells)) {
      uint32_t len = 0, cp[16];
      GhosttyStyle s; ghostty_style_default(&s);
      ghostty_render_state_row_cells_get(g->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_GRAPHEMES_LEN, &len);
      ghostty_render_state_row_cells_get(g->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_STYLE, &s);
      if (len) {
        GhosttyCodepointBuffer b = {.ptr = cp, .cap = 16};
        ghostty_render_state_row_cells_get(g->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_GRAPHEMES_BUF, &b);
      }
      (*cells)++;
    }
  }
  ghostty_render_state_clean(g->rs);
  return n;
}

void gt_compress(G *g) {
  GhosttyTerminalCompressionResult r = GHOSTTY_TERMINAL_COMPRESSION_RESULT_PENDING;
  for (int i = 0; i < 100000 && r == GHOSTTY_TERMINAL_COMPRESSION_RESULT_PENDING; i++)
    if (ghostty_terminal_compress(g->t, GHOSTTY_TERMINAL_COMPRESSION_MODE_FULL, &r) != GHOSTTY_SUCCESS) return;
}

static bool mode(G *g, GhosttyMode m) {
  GhosttyTerminalModeConfig c = {.mode = m, .value = false};
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_MODE, &c);
  return c.value;
}

void gt_modes(G *g, uint8_t out[4]) {
  out[0] = mode(g, GHOSTTY_MODE_BRACKETED_PASTE);
  out[1] = mode(g, GHOSTTY_MODE_MOUSE_EVENT_NORMAL) || mode(g, GHOSTTY_MODE_MOUSE_EVENT_BUTTON) || mode(g, GHOSTTY_MODE_MOUSE_EVENT_ANY) || mode(g, GHOSTTY_MODE_MOUSE_EVENT_X10);
  out[2] = mode(g, GHOSTTY_MODE_MOUSE_FORMAT_SGR);
  uint8_t k = 0;
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_KITTY_KEYBOARD_FLAGS, &k);
  out[3] = k;
}
