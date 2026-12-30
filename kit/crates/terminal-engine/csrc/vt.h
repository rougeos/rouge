// The flat calls of vt.c, as src/ffi.rs declares them. Everything that comes out of the library is
// copied into a buffer of a fixed size or capped before it leaves this file.
#include <stddef.h>
#include <stdint.h>

#define KVT_LETTERS 16

typedef struct Kvt Kvt;

// A color: the top byte says what (0 the default, 1 one of 256, 2 RGB), the rest the value.
typedef struct {
  uint32_t letters[KVT_LETTERS];
  uint32_t fg, bg, underline_ink;
  uint16_t flags;  // bit 0 bold, 1 italic, 2 dim, 3 inverse, 4 hidden, 5 struck; 8-10 underline
  uint8_t count;   // of letters
  uint8_t width;   // 1, 2, or 0 for the column a wide letter covers
} KvtCell;

typedef struct {
  uint16_t column, row;
  uint8_t shape;  // 0 bar, 1 block, 2 underline, 3 hollow block
  uint8_t is_visible;
} KvtCursor;

Kvt *kvt_new(uint16_t columns, uint16_t rows, size_t history_lines);
void kvt_free(Kvt *);
void kvt_feed(Kvt *, const uint8_t *bytes, size_t len, int is_live);
int kvt_resize(Kvt *, uint16_t columns, uint16_t rows);  // 0: the size is as it was
void kvt_history_limit(Kvt *, size_t lines);
void kvt_clear_history(Kvt *);

// What the bytes fed since the last call did. Each text is valid until the next feed.
const uint8_t *kvt_replies(Kvt *, size_t *len);
const uint8_t *kvt_copy(Kvt *, size_t *len);  // NULL: the program copied nothing
const uint8_t *kvt_title(Kvt *, size_t *len);  // NULL: the title did not change
int kvt_bell(Kvt *);

// The drawing. `begin` takes in what changed, or gives 0 and nothing is to be read; `next` gives the
// next changed row, or 0 at the end.
void kvt_damage_all(Kvt *);
int kvt_begin(Kvt *);
int kvt_next(Kvt *, uint16_t *row, KvtCell *cells, uint16_t columns, int *is_wrapped, uint16_t selected[2]);
void kvt_end(Kvt *);
KvtCursor kvt_cursor(Kvt *);

void kvt_scroll(Kvt *, intptr_t rows_up);
size_t kvt_scrolled(Kvt *);
size_t kvt_history(Kvt *);
// The cells of a line counted from the oldest of the history. 0 when there is none.
int kvt_line(Kvt *, size_t index, KvtCell *cells, uint16_t columns, int *is_wrapped);

enum { KVT_BRACKETED, KVT_ALTERNATE, KVT_APP_CURSOR, KVT_APP_KEYPAD, KVT_FOCUS, KVT_MOUSE, KVT_ALT_SCROLL };
int kvt_mode(Kvt *, int which);

// `key`: 0 for a letter's key (`unshifted` says which), 1 Enter, 2 Tab, 3 Backspace, 4 Escape,
// 5 Delete, 6 Insert, 7 Home, 8 End, 9 Page Up, 10 Page Down, 11 Up, 12 Down, 13 Left, 14 Right,
// KVT_KEY_F1 + n. `mods`: 1 Shift, 2 Control, 4 Alt, 8 the logo key.
#define KVT_KEY_F1 100

// Each writes at most `cap` bytes and gives how many: 0 when there is nothing to send.
size_t kvt_key(Kvt *, int key, uint32_t unshifted, const uint8_t *text, size_t text_len, unsigned mods,
               int is_repeat, uint8_t *out, size_t cap);
size_t kvt_mouse(Kvt *, int action, int button, uint16_t column, uint16_t row, unsigned mods, int is_held,
                 uint8_t *out, size_t cap);
size_t kvt_focus(Kvt *, int has_keyboard, uint8_t *out, size_t cap);
// `text` is changed in place. With out NULL: the room that is needed.
size_t kvt_paste(Kvt *, uint8_t *text, size_t len, uint8_t *out, size_t cap);

// Selection, in cells of the view. unit: 0 cell, 1 word, 2 line.
void kvt_select_start(Kvt *, uint16_t column, uint16_t row, int unit);
void kvt_select_extend(Kvt *, uint16_t column, uint16_t row);
void kvt_select_all(Kvt *);
void kvt_select_clear(Kvt *);
int kvt_has_selection(Kvt *);
// With out NULL or too small: the room that is needed; 0 with nothing selected.
size_t kvt_selected_text(Kvt *, uint8_t *out, size_t cap);
size_t kvt_link(Kvt *, uint16_t column, uint16_t row, uint8_t *out, size_t cap);
