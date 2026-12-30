use std::sync::{Arc, Mutex};

use termwiz::input::KeyboardEncoding;
use wezterm_term::color::{ColorAttribute, ColorPalette};
use wezterm_term::{Clipboard, ClipboardSelection, Intensity, Terminal, TerminalConfiguration, TerminalSize, Underline};

use crate::engine::*;

#[derive(Debug)]
struct Config {
    scrollback: usize,
}

impl TerminalConfiguration for Config {
    fn scrollback_size(&self) -> usize {
        self.scrollback
    }
    fn color_palette(&self) -> ColorPalette {
        ColorPalette::default()
    }
    fn enable_kitty_keyboard(&self) -> bool {
        true
    }
}

#[derive(Clone, Default)]
struct Shared(Arc<Mutex<(Vec<u8>, Vec<String>)>>);

impl std::io::Write for Shared {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().0.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Clipboard for Shared {
    fn set_contents(&self, _: ClipboardSelection, data: Option<String>) -> anyhow::Result<()> {
        if let Some(d) = data {
            self.0.lock().unwrap().1.push(d);
        }
        Ok(())
    }
}

pub struct Wezterm {
    term: Terminal,
    out: Shared,
    drawn: usize,
}

fn color(c: ColorAttribute) -> Color {
    match c {
        ColorAttribute::Default => Color::Default,
        ColorAttribute::PaletteIndex(i) => Color::Indexed(i),
        ColorAttribute::TrueColorWithDefaultFallback(c) | ColorAttribute::TrueColorWithPaletteFallback(c, _) => {
            let (r, g, b, _) = c.to_srgb_u8();
            Color::Rgb(r, g, b)
        }
    }
}

fn size(cols: usize, rows: usize) -> TerminalSize {
    TerminalSize { rows, cols, pixel_width: cols * 8, pixel_height: rows * 16, dpi: 96 }
}

impl Wezterm {
    fn visible(&mut self) -> Vec<wezterm_term::Line> {
        let history = self.history();
        let s = self.term.screen();
        s.lines_in_phys_range(history..history + s.physical_rows)
    }
}

impl Engine for Wezterm {
    const NAME: &'static str = "wezterm";
    fn new(cols: usize, rows: usize, scrollback: usize) -> Self {
        let out = Shared::default();
        let mut term = Terminal::new(size(cols, rows), Arc::new(Config { scrollback }), "trial", "0", Box::new(out.clone()));
        let clip: Arc<dyn Clipboard> = Arc::new(out.clone());
        term.set_clipboard(&clip);
        Wezterm { term, out, drawn: 0 }
    }
    fn feed(&mut self, bytes: &[u8]) {
        self.term.advance_bytes(bytes);
    }
    fn take_replies(&mut self) -> Vec<u8> {
        // The engine writes its answers from a thread of its own.
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::mem::take(&mut self.out.0.lock().unwrap().0)
    }
    fn take_clipboard(&mut self) -> Vec<String> {
        std::mem::take(&mut self.out.0.lock().unwrap().1)
    }
    fn history(&mut self) -> usize {
        let s = self.term.screen();
        s.scrollback_rows() - s.physical_rows
    }
    fn cursor(&mut self) -> (usize, usize) {
        let p = self.term.cursor_pos();
        (p.y as usize, p.x)
    }
    fn cell(&mut self, line: isize, col: usize) -> Cell {
        let history = self.history() as isize;
        let s = self.term.screen();
        let idx = (history + line) as usize;
        let lines = s.lines_in_phys_range(idx..idx + 1);
        let Some(l) = lines.first() else { return Cell::default() };
        for c in l.visible_cells() {
            let start = c.cell_index();
            if col >= start && col < start + c.width().max(1) {
                let a = c.attrs();
                let mut flags = 0;
                if a.intensity() == Intensity::Bold {
                    flags |= BOLD;
                }
                if a.italic() {
                    flags |= ITALIC;
                }
                if a.underline() != Underline::None {
                    flags |= UNDERLINE;
                }
                if a.reverse() {
                    flags |= INVERSE;
                }
                if a.strikethrough() {
                    flags |= STRIKE;
                }
                let second = col != start;
                let text = if second || c.str() == " " { String::new() } else { c.str().to_owned() };
                let wide = if second { 2 } else if c.width() > 1 { 1 } else { 0 };
                return Cell { text, fg: color(a.foreground()), bg: color(a.background()), flags, wide, link: a.hyperlink().map(|h| h.uri().to_owned()) };
            }
        }
        Cell::default()
    }
    fn changed(&mut self) -> Vec<usize> {
        let since = self.drawn;
        let rows = self.visible().iter().enumerate().filter(|(_, l)| l.changed_since(since)).map(|(i, _)| i).collect();
        self.drawn = self.term.current_seqno();
        rows
    }
    fn frame(&mut self) -> usize {
        // `Screen::with_phys_lines` panics once the history wraps its ring, so the rows are
        // copied out instead (40 rows a frame).
        let since = self.drawn;
        let mut n = 0;
        for l in self.visible().iter().filter(|l| l.changed_since(since)) {
            for c in l.visible_cells() {
                n += 1;
                std::hint::black_box((c.str(), c.attrs().foreground(), c.attrs().background()));
            }
        }
        self.drawn = self.term.current_seqno();
        n
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        self.term.resize(size(cols, rows));
    }
    fn modes(&mut self) -> Modes {
        let kitty = match self.term.get_keyboard_encoding() {
            KeyboardEncoding::Kitty(f) => Some(f.bits() as u8),
            _ => Some(0),
        };
        // The SGR mouse mode has no getter.
        Modes { bracketed_paste: self.term.bracketed_paste_enabled(), mouse: self.term.is_mouse_grabbed(), mouse_sgr: false, kitty_flags: kitty }
    }
}
