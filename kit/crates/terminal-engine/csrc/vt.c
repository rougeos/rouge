// Flat calls over libghostty-vt 1.x (kit/docs/terminal.md). The bytes a program prints are
// hostile: what the library says of them is capped here, and no call of the library leaves this
// file for Rust, so nothing of Rust unwinds through C.
#include <ghostty/vt.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "vt.h"

// The most that is kept of one feed's answers, of a program's copy, of a title, and of history.
#define REPLIES_MOST (64 * 1024)
// A program's copy: about twenty thousand lines of source, which the desktop holds in memory for as
// long as it is the clipboard. While its sequence is still open the library holds 8 MiB at most, and
// drops a longer one whole (osc.zig, MAX_ALLOCATING_BUF).
#define COPY_MOST (1024 * 1024)
#define TITLE_MOST 1024
#define HISTORY_BYTES_MOST (128 * 1024 * 1024)

typedef struct {
  uint8_t *at;
  size_t len, cap;
} Buf;

struct Kvt {
  GhosttyTerminal t;
  GhosttyRenderState render;
  GhosttyRenderStateRowIterator rows;
  GhosttyRenderStateRowCells cells;
  GhosttyKeyEncoder keys;
  GhosttyKeyEvent key;
  GhosttyMouseEncoder mouse;
  GhosttyMouseEvent mouse_event;
  Buf replies, copy, staged, title;
  bool has_copy, has_title, has_bell;
  // The OSC sequence that is open: its first bytes, whether all of it came from live output, the
  // copy it made, and whether that waits for the second byte of its terminator.
  bool is_in_osc, is_osc_live, is_staged, is_awaiting_st;
  char head[5];
  uint8_t head_len;
  bool is_all_damaged, walks_all;
  uint16_t at_row;
  // Where a selection began, kept across output; the other end of its first unit.
  GhosttyTrackedGridRef anchor, anchor_end;
  int unit;
};

static bool keep(Buf *b, const uint8_t *d, size_t n, size_t most) {
  if (n > most || b->len > most - n) return false;
  if (b->len + n > b->cap) {
    size_t cap = (b->len + n) * 2;
    uint8_t *at = realloc(b->at, cap);
    if (!at) return false;
    b->at = at;
    b->cap = cap;
  }
  if (n) memcpy(b->at + b->len, d, n);
  b->len += n;
  return true;
}

static void on_write(GhosttyTerminal t, void *u, const uint8_t *d, size_t n) {
  (void)t;
  keep(&((Kvt *)u)->replies, d, n, REPLIES_MOST);
}

static void on_bell(GhosttyTerminal t, void *u) {
  (void)t;
  ((Kvt *)u)->has_bell = true;
}

static void on_title(GhosttyTerminal t, void *u) {
  Kvt *g = u;
  GhosttyString s = {0};
  if (ghostty_terminal_get(t, GHOSTTY_TERMINAL_DATA_TITLE, &s) != GHOSTTY_SUCCESS) return;
  // Without room for it the title stays as it was: an empty one says that the program took it away.
  size_t was = g->title.len;
  g->title.len = 0;
  if (keep(&g->title, s.ptr, s.len < TITLE_MOST ? s.len : TITLE_MOST, TITLE_MOST))
    g->has_title = true;
  else
    g->title.len = was;
}

static void on_clip_write(GhosttyTerminal t, void *u, const GhosttyClipboardWrite *w) {
  (void)t;
  Kvt *g = u;
  GhosttyClipboardWriteReply r = GHOSTTY_INIT_SIZED(GhosttyClipboardWriteReply);
  r.result = GHOSTTY_CLIPBOARD_WRITE_RESULT_UNSUPPORTED;
  // OSC 52 to the clipboard alone, named `c` or not at all (tmux). The library hands over every
  // other selection letter as the clipboard too, and other protocols' copies, so the sequence's own
  // first bytes decide.
  bool is_ours = g->is_in_osc && ((g->head_len >= 4 && memcmp(g->head, "52;;", 4) == 0) ||
                                  (g->head_len >= 5 && memcmp(g->head, "52;c;", 5) == 0));
  for (size_t i = 0; is_ours && i < w->contents_len; i++) {
    GhosttyString mime = w->contents[i].mime, data = w->contents[i].data;
    if (mime.len < 10 || memcmp(mime.ptr, "text/plain", 10) != 0) continue;
    g->staged.len = 0;
    g->is_staged = data.len > 0 && keep(&g->staged, data.ptr, data.len, COPY_MOST);
    r.result = g->is_staged ? GHOSTTY_CLIPBOARD_WRITE_RESULT_SUCCESS : GHOSTTY_CLIPBOARD_WRITE_RESULT_DENIED;
    break;
  }
  w->reply(w, &r);
}

// Never the real clipboard: refused, which the library answers at once as an empty one (D435).
static void on_clip_read(GhosttyTerminal t, void *u, const GhosttyClipboardRead *c) {
  (void)t;
  (void)u;
  GhosttyClipboardReadReply r = GHOSTTY_INIT_SIZED(GhosttyClipboardReadReply);
  r.result = GHOSTTY_CLIPBOARD_READ_RESULT_DENIED;
  c->reply(c, &r);
}

static bool on_attributes(GhosttyTerminal t, void *u, GhosttyDeviceAttributes *a) {
  (void)t;
  (void)u;
  memset(a, 0, sizeof *a);
  a->primary.conformance_level = GHOSTTY_DA_CONFORMANCE_VT220;
  a->primary.features[0] = GHOSTTY_DA_FEATURE_ANSI_COLOR;
  a->primary.features[1] = GHOSTTY_DA_FEATURE_CLIPBOARD;
  a->primary.num_features = 2;
  a->secondary.device_type = GHOSTTY_DA_DEVICE_TYPE_VT220;
  return true;
}

static void drop_anchor(Kvt *g) {
  ghostty_tracked_grid_ref_free(g->anchor);
  ghostty_tracked_grid_ref_free(g->anchor_end);
  g->anchor = g->anchor_end = NULL;
}

static bool set(Kvt *g, GhosttyTerminalOption option, const void *value) {
  return ghostty_terminal_set(g->t, option, value) == GHOSTTY_SUCCESS;
}

Kvt *kvt_new(uint16_t columns, uint16_t rows, size_t history_lines) {
  Kvt *g = calloc(1, sizeof *g);
  if (!g) return NULL;
  if (ghostty_terminal_new(NULL, &g->t, columns, rows) != GHOSTTY_SUCCESS ||
      ghostty_render_state_new(NULL, &g->render) != GHOSTTY_SUCCESS ||
      ghostty_render_state_row_iterator_new(NULL, &g->rows) != GHOSTTY_SUCCESS ||
      ghostty_render_state_row_cells_new(NULL, &g->cells) != GHOSTTY_SUCCESS ||
      ghostty_key_encoder_new(NULL, &g->keys) != GHOSTTY_SUCCESS ||
      ghostty_key_event_new(NULL, &g->key) != GHOSTTY_SUCCESS ||
      ghostty_mouse_encoder_new(NULL, &g->mouse) != GHOSTTY_SUCCESS ||
      ghostty_mouse_event_new(NULL, &g->mouse_event) != GHOSTTY_SUCCESS) {
    kvt_free(g);
    return NULL;
  }
  size_t history_bytes = HISTORY_BYTES_MOST, copy_most = COPY_MOST;
  GhosttyString name = {.ptr = (const uint8_t *)"xterm-256color", .len = 14};
  // A letter as a person sees it takes one place (a family or a flag emoji), until a program says
  // otherwise.
  GhosttyTerminalModeConfig clusters = {.mode = GHOSTTY_MODE_GRAPHEME_CLUSTER, .value = true};
  // A terminal that lacks a limit or a callback is none at all.
  if (!set(g, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_BYTES, &history_bytes) ||
      !set(g, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_LINES, &history_lines) ||
      !set(g, GHOSTTY_TERMINAL_OPT_CLIPBOARD_WRITE_MAX_BYTES, &copy_most) ||
      !set(g, GHOSTTY_TERMINAL_OPT_USERDATA, g) ||
      !set(g, GHOSTTY_TERMINAL_OPT_WRITE_PTY, (const void *)on_write) ||
      !set(g, GHOSTTY_TERMINAL_OPT_BELL, (const void *)on_bell) ||
      !set(g, GHOSTTY_TERMINAL_OPT_TITLE_CHANGED, (const void *)on_title) ||
      !set(g, GHOSTTY_TERMINAL_OPT_CLIPBOARD_WRITE, (const void *)on_clip_write) ||
      !set(g, GHOSTTY_TERMINAL_OPT_CLIPBOARD_READ, (const void *)on_clip_read) ||
      !set(g, GHOSTTY_TERMINAL_OPT_DEVICE_ATTRIBUTES, (const void *)on_attributes) ||
      !set(g, GHOSTTY_TERMINAL_OPT_TERMINFO_NAME, &name) ||
      !set(g, GHOSTTY_TERMINAL_OPT_MODE_DEFAULT, &clusters)) {
    kvt_free(g);
    return NULL;
  }
  bool track = true;
  ghostty_mouse_encoder_set(g->mouse, GHOSTTY_MOUSE_ENCODER_OPT_TRACK_LAST_CELL, &track);
  g->is_all_damaged = true;
  return g;
}

void kvt_free(Kvt *g) {
  if (!g) return;
  drop_anchor(g);
  ghostty_mouse_event_free(g->mouse_event);
  ghostty_mouse_encoder_free(g->mouse);
  ghostty_key_event_free(g->key);
  ghostty_key_encoder_free(g->keys);
  ghostty_render_state_row_cells_free(g->cells);
  ghostty_render_state_row_iterator_free(g->rows);
  ghostty_render_state_free(g->render);
  ghostty_terminal_free(g->t);
  free(g->replies.at);
  free(g->copy.at);
  free(g->staged.at);
  free(g->title.at);
  free(g);
}

// The copy that an OSC sequence made counts once the sequence ended as it should, all of it live.
static void publish(Kvt *g) {
  if (g->is_staged && g->is_osc_live) {
    Buf was = g->copy;
    g->copy = g->staged;
    g->staged = was;
    g->has_copy = true;
  }
  g->is_staged = false;
}

// The open sequence's first bytes, read ahead of the library up to where it may end. Inside one the
// library keeps every byte from 0x20 on and passes over the other controls.
static void read_head(Kvt *g, const uint8_t *d, size_t n) {
  for (size_t i = 0; i < n && g->head_len < sizeof g->head; i++) {
    if (d[i] == 0x07 || d[i] == 0x1b || d[i] == 0x18 || d[i] == 0x1a) return;
    if (d[i] >= 0x20) g->head[g->head_len++] = (char)d[i];
  }
}

// Fed from one edge of an OSC sequence to the next, by the library's own parser, so that where a
// copy began and how it ended is never a second parser's guess.
void kvt_feed(Kvt *g, const uint8_t *bytes, size_t len, int is_live) {
  if (g->is_in_osc && !is_live) g->is_osc_live = false;
  while (len) {
    if (g->is_awaiting_st) {
      // ESC ended the sequence: with `\` it was ST; with anything else it was cut off.
      if (bytes[0] == '\\' && is_live) publish(g);
      g->is_staged = false;
      g->is_awaiting_st = false;
    }
    if (g->is_in_osc) read_head(g, bytes, len);
    GhosttyTerminalWriteStop stop = GHOSTTY_INIT_SIZED(GhosttyTerminalWriteStop);
    ghostty_terminal_vt_write_until(g->t, bytes, len,
                                    g->is_in_osc ? GHOSTTY_TERMINAL_BOUNDARY_OSC_END : GHOSTTY_TERMINAL_BOUNDARY_OSC_START,
                                    &stop);
    bytes += stop.consumed;
    len -= stop.consumed;
    if (stop.reached & GHOSTTY_TERMINAL_BOUNDARY_OSC_END) {
      if (stop.end == GHOSTTY_TERMINAL_STRING_END_BEL) publish(g);
      else if (stop.end == GHOSTTY_TERMINAL_STRING_END_ST_ESC) g->is_awaiting_st = true;
      else g->is_staged = false;
      g->is_in_osc = false;
    }
    if (stop.reached & GHOSTTY_TERMINAL_BOUNDARY_OSC_START) {
      g->is_in_osc = true;
      g->is_osc_live = is_live;
      g->head_len = 0;
    }
    if (!stop.consumed) break;
  }
}

// The cell's size in pixels is only what mouse reports in pixels would say.
#define CELL_WIDE 8
#define CELL_HIGH 16

int kvt_resize(Kvt *g, uint16_t columns, uint16_t rows) {
  g->is_all_damaged = true;
  return ghostty_terminal_resize(g->t, columns, rows, CELL_WIDE, CELL_HIGH) == GHOSTTY_SUCCESS;
}

void kvt_history_limit(Kvt *g, size_t lines) {
  ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_LINES, &lines);
  g->is_all_damaged = true;
}

void kvt_clear_history(Kvt *g) {
  // With no room for history the older lines go, and the screen stays. Nothing is fed to the
  // parser for it: a sequence that the program is in the middle of goes on.
  size_t none = 0, history_bytes = HISTORY_BYTES_MOST;
  kvt_select_clear(g);
  set(g, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_BYTES, &none);
  set(g, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_BYTES, &history_bytes);
  g->is_all_damaged = true;
}

static const uint8_t *take(Buf *b, size_t *len) {
  *len = b->len;
  b->len = 0;
  return b->at;
}

const uint8_t *kvt_replies(Kvt *g, size_t *len) { return take(&g->replies, len); }

const uint8_t *kvt_copy(Kvt *g, size_t *len) {
  if (!g->has_copy) return NULL;
  g->has_copy = false;
  const uint8_t *at = take(&g->copy, len);
  return at ? at : (const uint8_t *)"";
}

const uint8_t *kvt_title(Kvt *g, size_t *len) {
  if (!g->has_title) return NULL;
  g->has_title = false;
  const uint8_t *at = take(&g->title, len);
  return at ? at : (const uint8_t *)"";
}

int kvt_bell(Kvt *g) {
  bool has = g->has_bell;
  g->has_bell = false;
  return has;
}

static uint32_t ink(GhosttyStyleColor c) {
  if (c.tag == GHOSTTY_STYLE_COLOR_PALETTE) return 1u << 24 | c.value.palette;
  if (c.tag == GHOSTTY_STYLE_COLOR_RGB)
    return 2u << 24 | (uint32_t)c.value.rgb.r << 16 | (uint32_t)c.value.rgb.g << 8 | c.value.rgb.b;
  return 0;
}

static void style_of(const GhosttyStyle *s, KvtCell *out) {
  out->fg = ink(s->fg_color);
  out->bg = ink(s->bg_color);
  out->underline_ink = ink(s->underline_color);
  uint16_t f = s->flags, flags = 0;
  if (f & GHOSTTY_STYLE_FLAG_BOLD) flags |= 1;
  if (f & GHOSTTY_STYLE_FLAG_ITALIC) flags |= 2;
  if (f & GHOSTTY_STYLE_FLAG_FAINT) flags |= 4;
  if (f & GHOSTTY_STYLE_FLAG_INVERSE) flags |= 8;
  if (f & GHOSTTY_STYLE_FLAG_INVISIBLE) flags |= 16;
  if (f & GHOSTTY_STYLE_FLAG_STRIKETHROUGH) flags |= 32;
  out->flags = flags | (uint16_t)(GHOSTTY_STYLE_UNDERLINE(*s) << 8);
}

// Width, and the background of a cell that holds nothing but one.
static void content_of(GhosttyCell c, KvtCell *out) {
  GhosttyCellWide w = GHOSTTY_CELL_WIDE_NARROW;
  ghostty_cell_get(c, GHOSTTY_CELL_DATA_WIDE, &w);
  out->width = w == GHOSTTY_CELL_WIDE_WIDE ? 2 : w == GHOSTTY_CELL_WIDE_SPACER_TAIL ? 0 : 1;
  GhosttyCellContentTag tag = 0;
  ghostty_cell_get(c, GHOSTTY_CELL_DATA_CONTENT_TAG, &tag);
  if (tag == GHOSTTY_CELL_CONTENT_BG_COLOR_PALETTE) {
    GhosttyColorPaletteIndex i = 0;
    ghostty_cell_get(c, GHOSTTY_CELL_DATA_COLOR_PALETTE, &i);
    out->bg = 1u << 24 | i;
  } else if (tag == GHOSTTY_CELL_CONTENT_BG_COLOR_RGB) {
    GhosttyColorRgb rgb = {0};
    ghostty_cell_get(c, GHOSTTY_CELL_DATA_COLOR_RGB, &rgb);
    out->bg = 2u << 24 | (uint32_t)rgb.r << 16 | (uint32_t)rgb.g << 8 | rgb.b;
  }
}

void kvt_damage_all(Kvt *g) { g->is_all_damaged = true; }

int kvt_begin(Kvt *g) {
  // Where the library has no room for it, what changed stays to be read by a later drawing.
  if (ghostty_render_state_update(g->render, g->t) != GHOSTTY_SUCCESS ||
      ghostty_render_state_get(g->render, GHOSTTY_RENDER_STATE_DATA_ROW_ITERATOR, &g->rows) != GHOSTTY_SUCCESS) {
    g->is_all_damaged = true;
    return 0;
  }
  g->walks_all = g->is_all_damaged;
  g->is_all_damaged = false;
  g->at_row = 0;
  return 1;
}

int kvt_next(Kvt *g, uint16_t *row, KvtCell *cells, uint16_t columns, int *is_wrapped, uint16_t selected[2]) {
  if (g->walks_all) {
    if (!ghostty_render_state_row_iterator_next(g->rows)) return 0;
    *row = g->at_row++;
  } else if (!ghostty_render_state_row_iterator_next_dirty(g->rows, row)) {
    return 0;
  }
  memset(cells, 0, (size_t)columns * sizeof *cells);
  for (uint16_t x = 0; x < columns; x++) cells[x].width = 1;
  GhosttyRow raw = 0;
  bool wraps = false;
  if (ghostty_render_state_row_get(g->rows, GHOSTTY_RENDER_STATE_ROW_DATA_RAW, &raw) == GHOSTTY_SUCCESS)
    ghostty_row_get(raw, GHOSTTY_ROW_DATA_WRAP, &wraps);
  *is_wrapped = wraps;
  GhosttyRenderStateRowSelection sel = GHOSTTY_INIT_SIZED(GhosttyRenderStateRowSelection);
  selected[0] = 1;
  selected[1] = 0;
  if (ghostty_render_state_row_get(g->rows, GHOSTTY_RENDER_STATE_ROW_DATA_SELECTION, &sel) == GHOSTTY_SUCCESS) {
    selected[0] = sel.start_x;
    selected[1] = sel.end_x;
  }
  if (ghostty_render_state_row_get(g->rows, GHOSTTY_RENDER_STATE_ROW_DATA_CELLS, &g->cells) != GHOSTTY_SUCCESS)
    return 1;
  for (uint16_t x = 0; x < columns && ghostty_render_state_row_cells_next(g->cells); x++) {
    KvtCell *out = &cells[x];
    GhosttyCell c = 0;
    ghostty_render_state_row_cells_get(g->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_RAW, &c);
    GhosttyStyle s;
    ghostty_style_default(&s);
    ghostty_render_state_row_cells_get(g->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_STYLE, &s);
    style_of(&s, out);
    content_of(c, out);
    // A letter with more marks than are held keeps the first of them.
    GhosttyCodepointBuffer letters = {.ptr = out->letters, .cap = KVT_LETTERS};
    GhosttyResult got =
        ghostty_render_state_row_cells_get(g->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_GRAPHEMES_BUF, &letters);
    if (got == GHOSTTY_SUCCESS || got == GHOSTTY_OUT_OF_SPACE)
      out->count = letters.len < KVT_LETTERS ? (uint8_t)letters.len : KVT_LETTERS;
  }
  return 1;
}

void kvt_end(Kvt *g) { ghostty_render_state_clean(g->render); }

KvtCursor kvt_cursor(Kvt *g) {
  KvtCursor out = {0};
  GhosttyRenderStateCursor c = GHOSTTY_INIT_SIZED(GhosttyRenderStateCursor);
  ghostty_render_state_update(g->render, g->t);
  if (ghostty_render_state_get(g->render, GHOSTTY_RENDER_STATE_DATA_CURSOR, &c) != GHOSTTY_SUCCESS) return out;
  out.is_visible = c.visible && c.viewport_has_value;
  if (c.viewport_has_value) {
    out.column = c.wide_tail && c.viewport_x ? c.viewport_x - 1 : c.viewport_x;
    out.row = c.viewport_y;
  }
  out.shape = (uint8_t)c.visual_style;
  return out;
}

void kvt_scroll(Kvt *g, intptr_t rows_up) {
  GhosttyTerminalScrollViewport to = {.tag = GHOSTTY_TERMINAL_SCROLL_VIEWPORT_DELTA};
  to.value.delta = rows_up == INTPTR_MIN ? INTPTR_MAX : -rows_up;
  ghostty_terminal_scroll_viewport(g->t, to);
  g->is_all_damaged = true;
}

size_t kvt_scrolled(Kvt *g) {
  GhosttyTerminalScrollbar bar = {0};
  if (ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_SCROLLBAR, &bar) != GHOSTTY_SUCCESS) return 0;
  return bar.total > bar.offset + bar.len ? (size_t)(bar.total - bar.offset - bar.len) : 0;
}

size_t kvt_history(Kvt *g) {
  size_t n = 0;
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_SCROLLBACK_ROWS, &n);
  return n;
}

static bool ref_at(Kvt *g, GhosttyPointTag tag, uint16_t x, uint32_t y, GhosttyGridRef *ref) {
  GhosttyPoint p = {.tag = tag, .value = {.coordinate = {.x = x, .y = y}}};
  memset(ref, 0, sizeof *ref);
  return ghostty_terminal_grid_ref(g->t, p, ref) == GHOSTTY_SUCCESS;
}

int kvt_line(Kvt *g, size_t index, KvtCell *cells, uint16_t columns, int *is_wrapped) {
  memset(cells, 0, (size_t)columns * sizeof *cells);
  *is_wrapped = 0;
  if (index > UINT32_MAX) return 0;
  for (uint16_t x = 0; x < columns; x++) {
    KvtCell *out = &cells[x];
    out->width = 1;
    GhosttyGridRef ref;
    if (!ref_at(g, GHOSTTY_POINT_TAG_SCREEN, x, (uint32_t)index, &ref)) return x > 0;
    GhosttyCell c = 0;
    ghostty_grid_ref_cell(&ref, &c);
    content_of(c, out);
    size_t n = 0;
    GhosttyResult got = ghostty_grid_ref_graphemes(&ref, out->letters, KVT_LETTERS, &n);
    // Too many to hold: the cell's first letter.
    if (got == GHOSTTY_OUT_OF_SPACE && ghostty_cell_get(c, GHOSTTY_CELL_DATA_CODEPOINT, out->letters) == GHOSTTY_SUCCESS)
      out->count = 1;
    else if (got == GHOSTTY_SUCCESS)
      out->count = n < KVT_LETTERS ? (uint8_t)n : KVT_LETTERS;
    if (x == 0) {
      GhosttyRow row = 0;
      bool wraps = false;
      if (ghostty_grid_ref_row(&ref, &row) == GHOSTTY_SUCCESS) ghostty_row_get(row, GHOSTTY_ROW_DATA_WRAP, &wraps);
      *is_wrapped = wraps;
    }
  }
  return 1;
}

static bool mode(Kvt *g, GhosttyMode m) {
  GhosttyTerminalModeConfig c = {.mode = m, .value = false};
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_MODE, &c);
  return c.value;
}

int kvt_mode(Kvt *g, int which) {
  switch (which) {
    case KVT_BRACKETED: return mode(g, GHOSTTY_MODE_BRACKETED_PASTE);
    case KVT_ALTERNATE: {
      GhosttyTerminalScreen s = GHOSTTY_TERMINAL_SCREEN_PRIMARY;
      ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_ACTIVE_SCREEN, &s);
      return s == GHOSTTY_TERMINAL_SCREEN_ALTERNATE;
    }
    case KVT_APP_CURSOR: return mode(g, GHOSTTY_MODE_CURSOR_KEYS);
    case KVT_APP_KEYPAD: return mode(g, GHOSTTY_MODE_KEYPAD_KEYS);
    case KVT_FOCUS: return mode(g, GHOSTTY_MODE_FOCUS_EVENT);
    case KVT_MOUSE:
      return mode(g, GHOSTTY_MODE_MOUSE_EVENT_X10) || mode(g, GHOSTTY_MODE_MOUSE_EVENT_NORMAL) ||
             mode(g, GHOSTTY_MODE_MOUSE_EVENT_BUTTON) || mode(g, GHOSTTY_MODE_MOUSE_EVENT_ANY);
    case KVT_ALT_SCROLL: return mode(g, ghostty_mode_new(1007, false));
    default: return 0;
  }
}

// The library's name for a key: ours in vt.h, or the letter's own key.
static GhosttyKey key_of(int key, uint32_t letter) {
  static const GhosttyKey named[] = {
      GHOSTTY_KEY_UNIDENTIFIED, GHOSTTY_KEY_ENTER,      GHOSTTY_KEY_TAB,        GHOSTTY_KEY_BACKSPACE,
      GHOSTTY_KEY_ESCAPE,       GHOSTTY_KEY_DELETE,     GHOSTTY_KEY_INSERT,     GHOSTTY_KEY_HOME,
      GHOSTTY_KEY_END,          GHOSTTY_KEY_PAGE_UP,    GHOSTTY_KEY_PAGE_DOWN,  GHOSTTY_KEY_ARROW_UP,
      GHOSTTY_KEY_ARROW_DOWN,   GHOSTTY_KEY_ARROW_LEFT, GHOSTTY_KEY_ARROW_RIGHT};
  if (key >= KVT_KEY_F1) return key - KVT_KEY_F1 < 24 ? (GhosttyKey)(GHOSTTY_KEY_F1 + key - KVT_KEY_F1) : GHOSTTY_KEY_UNIDENTIFIED;
  if (key > 0) return key < (int)(sizeof named / sizeof *named) ? named[key] : GHOSTTY_KEY_UNIDENTIFIED;
  if (letter >= 'a' && letter <= 'z') return (GhosttyKey)(GHOSTTY_KEY_A + (letter - 'a'));
  if (letter >= '0' && letter <= '9') return (GhosttyKey)(GHOSTTY_KEY_DIGIT_0 + (letter - '0'));
  switch (letter) {
    case ' ': return GHOSTTY_KEY_SPACE;
    case '`': return GHOSTTY_KEY_BACKQUOTE;
    case '\\': return GHOSTTY_KEY_BACKSLASH;
    case '[': return GHOSTTY_KEY_BRACKET_LEFT;
    case ']': return GHOSTTY_KEY_BRACKET_RIGHT;
    case ',': return GHOSTTY_KEY_COMMA;
    case '=': return GHOSTTY_KEY_EQUAL;
    case '-': return GHOSTTY_KEY_MINUS;
    case '.': return GHOSTTY_KEY_PERIOD;
    case '\'': return GHOSTTY_KEY_QUOTE;
    case ';': return GHOSTTY_KEY_SEMICOLON;
    case '/': return GHOSTTY_KEY_SLASH;
    default: return GHOSTTY_KEY_UNIDENTIFIED;
  }
}

size_t kvt_key(Kvt *g, int key, uint32_t unshifted, const uint8_t *text, size_t text_len, unsigned mods,
               int is_repeat, uint8_t *out, size_t cap) {
  ghostty_key_encoder_set_from_terminal(g->keys, g->t);
  ghostty_key_event_set_action(g->key, is_repeat ? GHOSTTY_KEY_ACTION_REPEAT : GHOSTTY_KEY_ACTION_PRESS);
  ghostty_key_event_set_key(g->key, key_of(key, unshifted));
  ghostty_key_event_set_mods(g->key, (GhosttyMods)mods);
  // Shift has done its work in the letter that was typed.
  ghostty_key_event_set_consumed_mods(g->key, (GhosttyMods)(text_len ? mods & GHOSTTY_MODS_SHIFT : 0));
  ghostty_key_event_set_unshifted_codepoint(g->key, unshifted);
  GhosttyString s = {.ptr = text, .len = text_len};
  ghostty_key_event_set_utf8(g->key, s);
  size_t n = 0;
  if (ghostty_key_encoder_encode(g->keys, g->key, out, cap, &n) != GHOSTTY_SUCCESS) n = 0;
  // Control-[ is Escape to every program; the library says it the longer way, which one that did
  // not ask for that does not read.
  uint8_t kitty = 0;
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_KITTY_KEYBOARD_FLAGS, &kitty);
  if (!kitty && key == 0 && unshifted == '[' && mods == GHOSTTY_MODS_CTRL && cap) {
    out[0] = 0x1b;
    n = 1;
  }
  // The event holds our pointer no longer than this call.
  GhosttyString none = {0};
  ghostty_key_event_set_utf8(g->key, none);
  return n;
}

size_t kvt_mouse(Kvt *g, int action, int button, uint16_t column, uint16_t row, unsigned mods, int is_held,
                 uint8_t *out, size_t cap) {
  uint16_t columns = 0, rows = 0;
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_COLS, &columns);
  ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_ROWS, &rows);
  ghostty_mouse_encoder_set_from_terminal(g->mouse, g->t);
  GhosttyMouseEncoderSize size = GHOSTTY_INIT_SIZED(GhosttyMouseEncoderSize);
  size.cell_width = CELL_WIDE;
  size.cell_height = CELL_HIGH;
  size.screen_width = (uint32_t)columns * CELL_WIDE;
  size.screen_height = (uint32_t)rows * CELL_HIGH;
  ghostty_mouse_encoder_set(g->mouse, GHOSTTY_MOUSE_ENCODER_OPT_SIZE, &size);
  bool held = is_held;
  ghostty_mouse_encoder_set(g->mouse, GHOSTTY_MOUSE_ENCODER_OPT_ANY_BUTTON_PRESSED, &held);
  ghostty_mouse_event_set_action(g->mouse_event, (GhosttyMouseAction)action);
  if (button)
    ghostty_mouse_event_set_button(g->mouse_event, (GhosttyMouseButton)button);
  else
    ghostty_mouse_event_clear_button(g->mouse_event);
  ghostty_mouse_event_set_mods(g->mouse_event, (GhosttyMods)mods);
  GhosttyMousePosition at = {.x = (float)column * CELL_WIDE + CELL_WIDE / 2, .y = (float)row * CELL_HIGH + CELL_HIGH / 2};
  ghostty_mouse_event_set_position(g->mouse_event, at);
  size_t n = 0;
  if (ghostty_mouse_encoder_encode(g->mouse, g->mouse_event, out, cap, &n) != GHOSTTY_SUCCESS) n = 0;
  return n;
}

size_t kvt_focus(Kvt *g, int has_keyboard, uint8_t *out, size_t cap) {
  size_t n = 0;
  if (!mode(g, GHOSTTY_MODE_FOCUS_EVENT)) return 0;
  if (ghostty_focus_encode(has_keyboard ? GHOSTTY_FOCUS_GAINED : GHOSTTY_FOCUS_LOST, out, cap, &n) != GHOSTTY_SUCCESS)
    return 0;
  return n;
}

size_t kvt_paste(Kvt *g, uint8_t *text, size_t len, uint8_t *out, size_t cap) {
  size_t n = 0;
  GhosttyResult r = ghostty_paste_encode((char *)text, len, mode(g, GHOSTTY_MODE_BRACKETED_PASTE), out, cap, &n);
  return r == GHOSTTY_SUCCESS || r == GHOSTTY_OUT_OF_SPACE ? n : 0;
}

static bool select_set(Kvt *g, const GhosttySelection *s) {
  g->is_all_damaged = true;
  return ghostty_terminal_set(g->t, GHOSTTY_TERMINAL_OPT_SELECTION, s) == GHOSTTY_SUCCESS;
}

void kvt_select_clear(Kvt *g) {
  drop_anchor(g);
  select_set(g, NULL);
}

// The unit (word or line) at a cell; the cell itself where there is none.
static GhosttySelection unit_at(Kvt *g, GhosttyGridRef ref, int unit) {
  GhosttySelection s = {.start = ref, .end = ref};
  if (unit == 1) {
    GhosttyTerminalSelectWordOptions o = GHOSTTY_INIT_SIZED(GhosttyTerminalSelectWordOptions);
    o.ref = ref;
    GhosttySelection word = {0};
    if (ghostty_terminal_select_word(g->t, &o, &word) == GHOSTTY_SUCCESS) s = word;
  } else if (unit == 2) {
    GhosttyTerminalSelectLineOptions o = GHOSTTY_INIT_SIZED(GhosttyTerminalSelectLineOptions);
    o.ref = ref;
    GhosttySelection line = {0};
    if (ghostty_terminal_select_line(g->t, &o, &line) == GHOSTTY_SUCCESS) s = line;
  }
  return s;
}

static GhosttyTrackedGridRef track(Kvt *g, const GhosttyGridRef *ref) {
  GhosttyPointCoordinate at = {0};
  GhosttyTrackedGridRef tracked = NULL;
  if (ghostty_terminal_point_from_grid_ref(g->t, ref, GHOSTTY_POINT_TAG_SCREEN, &at) != GHOSTTY_SUCCESS) return NULL;
  GhosttyPoint p = {.tag = GHOSTTY_POINT_TAG_SCREEN, .value = {.coordinate = at}};
  if (ghostty_terminal_grid_ref_track(g->t, p, &tracked) != GHOSTTY_SUCCESS) return NULL;
  return tracked;
}

void kvt_select_start(Kvt *g, uint16_t column, uint16_t row, int unit) {
  GhosttyGridRef ref;
  kvt_select_clear(g);
  if (!ref_at(g, GHOSTTY_POINT_TAG_VIEWPORT, column, row, &ref)) return;
  GhosttySelection s = unit_at(g, ref, unit);
  g->unit = unit;
  g->anchor = track(g, &s.start);
  g->anchor_end = track(g, &s.end);
  if (unit) select_set(g, &s);
}

static bool is_before(GhosttyPointCoordinate a, GhosttyPointCoordinate b) {
  return a.y < b.y || (a.y == b.y && a.x < b.x);
}

void kvt_select_extend(Kvt *g, uint16_t column, uint16_t row) {
  GhosttyGridRef to, start, end;
  GhosttyPointCoordinate from = {0}, at = {0};
  if (!g->anchor || !g->anchor_end) return;
  // The line it began on may be gone from the history.
  memset(&start, 0, sizeof start);
  end = start;
  if (ghostty_tracked_grid_ref_snapshot(g->anchor, &start) != GHOSTTY_SUCCESS ||
      ghostty_tracked_grid_ref_snapshot(g->anchor_end, &end) != GHOSTTY_SUCCESS ||
      !ref_at(g, GHOSTTY_POINT_TAG_VIEWPORT, column, row, &to))
    return;
  if (ghostty_terminal_point_from_grid_ref(g->t, &start, GHOSTTY_POINT_TAG_SCREEN, &from) != GHOSTTY_SUCCESS ||
      ghostty_terminal_point_from_grid_ref(g->t, &to, GHOSTTY_POINT_TAG_SCREEN, &at) != GHOSTTY_SUCCESS)
    return;
  GhosttySelection there = unit_at(g, to, g->unit);
  GhosttySelection s = is_before(at, from) ? (GhosttySelection){.start = end, .end = there.start}
                                           : (GhosttySelection){.start = start, .end = there.end};
  select_set(g, &s);
}

void kvt_select_all(Kvt *g) {
  GhosttySelection s = {0};
  drop_anchor(g);
  if (ghostty_terminal_select_all(g->t, &s) == GHOSTTY_SUCCESS) select_set(g, &s);
}

int kvt_has_selection(Kvt *g) {
  GhosttySelection s = {0};
  return ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_SELECTION, &s) == GHOSTTY_SUCCESS;
}

size_t kvt_selected_text(Kvt *g, uint8_t *out, size_t cap) {
  GhosttySelection s = {0};
  if (ghostty_terminal_get(g->t, GHOSTTY_TERMINAL_DATA_SELECTION, &s) != GHOSTTY_SUCCESS) return 0;
  GhosttyFormatter f = NULL;
  if (ghostty_formatter_terminal_new(NULL, &f, g->t) != GHOSTTY_SUCCESS) return 0;
  bool yes = true;
  GhosttyFormatterFormat plain = GHOSTTY_FORMATTER_FORMAT_PLAIN;
  ghostty_formatter_set(f, GHOSTTY_FORMATTER_OPT_EMIT, &plain);
  ghostty_formatter_set(f, GHOSTTY_FORMATTER_OPT_UNWRAP, &yes);
  ghostty_formatter_set(f, GHOSTTY_FORMATTER_OPT_TRIM, &yes);
  ghostty_formatter_set(f, GHOSTTY_FORMATTER_OPT_SELECTION, &s);
  size_t n = 0;
  GhosttyResult r = ghostty_formatter_format_buf(f, out, cap, &n);
  ghostty_formatter_free(f);
  return r == GHOSTTY_SUCCESS || r == GHOSTTY_OUT_OF_SPACE ? n : 0;
}

size_t kvt_link(Kvt *g, uint16_t column, uint16_t row, uint8_t *out, size_t cap) {
  GhosttyGridRef ref;
  size_t n = 0;
  if (!ref_at(g, GHOSTTY_POINT_TAG_VIEWPORT, column, row, &ref)) return 0;
  // An address longer than the room is no link.
  return ghostty_grid_ref_hyperlink_uri(&ref, out, cap, &n) == GHOSTTY_SUCCESS && n <= cap ? n : 0;
}
