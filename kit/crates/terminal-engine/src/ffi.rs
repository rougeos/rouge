//! csrc/vt.h, which says what each call does.

#[repr(C)]
pub struct Kvt {
    _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Cell {
    pub letters: [u32; 16],
    pub fg: u32,
    pub bg: u32,
    pub underline_ink: u32,
    pub flags: u16,
    pub count: u8,
    pub width: u8,
}

#[repr(C)]
pub struct Cursor {
    pub column: u16,
    pub row: u16,
    pub shape: u8,
    pub is_visible: u8,
}

pub const BRACKETED: i32 = 0;
pub const ALTERNATE: i32 = 1;
pub const APP_CURSOR: i32 = 2;
pub const APP_KEYPAD: i32 = 3;
pub const FOCUS: i32 = 4;
pub const MOUSE: i32 = 5;
pub const ALT_SCROLL: i32 = 6;

unsafe extern "C" {
    pub fn kvt_new(columns: u16, rows: u16, history_lines: usize) -> *mut Kvt;
    pub fn kvt_free(g: *mut Kvt);
    pub fn kvt_feed(g: *mut Kvt, bytes: *const u8, len: usize, is_live: i32);
    pub fn kvt_resize(g: *mut Kvt, columns: u16, rows: u16) -> i32;
    pub fn kvt_history_limit(g: *mut Kvt, lines: usize);
    pub fn kvt_clear_history(g: *mut Kvt);
    pub fn kvt_replies(g: *mut Kvt, len: *mut usize) -> *const u8;
    pub fn kvt_copy(g: *mut Kvt, len: *mut usize) -> *const u8;
    pub fn kvt_title(g: *mut Kvt, len: *mut usize) -> *const u8;
    pub fn kvt_bell(g: *mut Kvt) -> i32;
    pub fn kvt_damage_all(g: *mut Kvt);
    pub fn kvt_begin(g: *mut Kvt) -> i32;
    pub fn kvt_next(g: *mut Kvt, row: *mut u16, cells: *mut Cell, columns: u16, is_wrapped: *mut i32, selected: *mut [u16; 2]) -> i32;
    pub fn kvt_end(g: *mut Kvt);
    pub fn kvt_cursor(g: *mut Kvt) -> Cursor;
    pub fn kvt_scroll(g: *mut Kvt, rows_up: isize);
    pub fn kvt_scrolled(g: *mut Kvt) -> usize;
    pub fn kvt_history(g: *mut Kvt) -> usize;
    pub fn kvt_line(g: *mut Kvt, index: usize, cells: *mut Cell, columns: u16, is_wrapped: *mut i32) -> i32;
    pub fn kvt_mode(g: *mut Kvt, which: i32) -> i32;
    pub fn kvt_key(g: *mut Kvt, key: i32, unshifted: u32, text: *const u8, text_len: usize, mods: u32, is_repeat: i32, out: *mut u8, cap: usize) -> usize;
    pub fn kvt_mouse(g: *mut Kvt, action: i32, button: i32, column: u16, row: u16, mods: u32, is_held: i32, out: *mut u8, cap: usize) -> usize;
    pub fn kvt_focus(g: *mut Kvt, has_keyboard: i32, out: *mut u8, cap: usize) -> usize;
    pub fn kvt_paste(g: *mut Kvt, text: *mut u8, len: usize, out: *mut u8, cap: usize) -> usize;
    pub fn kvt_select_start(g: *mut Kvt, column: u16, row: u16, unit: i32);
    pub fn kvt_select_extend(g: *mut Kvt, column: u16, row: u16);
    pub fn kvt_select_all(g: *mut Kvt);
    pub fn kvt_select_clear(g: *mut Kvt);
    pub fn kvt_has_selection(g: *mut Kvt) -> i32;
    pub fn kvt_selected_text(g: *mut Kvt, out: *mut u8, cap: usize) -> usize;
    pub fn kvt_link(g: *mut Kvt, column: u16, row: u16, out: *mut u8, cap: usize) -> usize;
}
