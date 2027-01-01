//! Defaults that apply when an app sets nothing. These are our look, not a renderer's; the
//! design tokens (specs/13-app-framework.md, section 8) will replace them.

use crate::accent::Part;
use crate::motion::Curve;
use crate::style::{Color, ColorValue, CornerSmoothing};

/// The window's background behind the app's content.
pub fn window_background(dark: bool) -> Color {
    if dark { Color::rgb(0x16171b) } else { Color::rgb(0xf4f5f8) }
}

/// Text colour when no ancestor sets one.
pub fn text(dark: bool) -> Color {
    if dark { Color::rgb(0xf2f3f5) } else { Color::rgb(0x1c1d22) }
}

/// Border colour when a border width is set without a colour.
pub fn border(dark: bool) -> Color {
    if dark { Color::rgb(0x3a3b42) } else { Color::rgb(0xe5e7eb) }
}

/// A text input's placeholder: the input's text colour (or white or black), with its alpha set
/// to this.
pub const PLACEHOLDER_ALPHA: f32 = 0.45;

pub fn placeholder_base(dark: bool) -> Color {
    if dark { Color::WHITE } else { Color::BLACK }
}

/// The spring used by the `layout` prop when no other motion is set: duration, bounce. The
/// standard's Resize (`motion-resize`; D229, kit/docs/motion.md).
pub const LAYOUT_SPRING: (f32, f32) = (0.3, 0.0);
/// The spring a dragged element returns to rest with, when its `drag` prop names none: the
/// standard's Follow (`motion-follow`; D229).
pub const DRAG_RETURN_SPRING: (f32, f32) = (0.3, 0.0);
/// The way of a zoom that is commanded, and back from past a limit: the standard's Resize and
/// Follow (D229), one number.
pub const ZOOM_SPRING: (f32, f32) = (0.3, 0.0);
/// The smoothing spring on bound values (`bind`).
pub const BIND_SMOOTHING: (f32, f32) = (0.35, 0.0);
/// Shortest spring a `motion` style may ask for, in seconds.
pub const MIN_MOTION_DURATION: f32 = 0.05;
/// How a blur fade's blur trails its fade when the style does not say ([`crate::style::Style::blur_trail`]):
/// in step, the blur is the radius × (1 − progress). The animated number and CrossFade trail by 3
/// (`blur-trail-3`: an eighth of the radius at half opacity; T283, the owner, 2026-12-21: "We need
/// it to fade out before the blur is too wide."); whether every blur fade trails is the owner's to
/// say.
pub const BLUR_TRAIL: f32 = 1.0;

/// How an element with an `enter` style and no motion of its own appears: the standard's Appear
/// (`motion-appear`; D229, kit/docs/motion.md), a spring of 0.25 s with no bounce.
pub const ENTER_CURVE: Curve = Curve::Spring { duration: 0.25, bounce: 0.0 };
/// How an element with an `exit` style and no motion of its own leaves: Appear's way out
/// (`motion-appear-out`), a spring of 0.2 s with no bounce.
pub const EXIT_CURVE: Curve = Curve::Spring { duration: 0.2, bounce: 0.0 };
/// The curve a shared-element morph (`matched`) flies on when the element has no motion of its
/// own: duration, bounce.
pub const MATCHED_SPRING: (f32, f32) = (0.4, 0.0);
/// Default row height of a virtual list with no estimate, in points.
pub const VLIST_DEFAULT_ESTIMATE: f32 = 28.0;

/// The design tokens (`kit/design/theme.css`), as the core reads the few it draws with itself.
const DESIGN_THEME: &str = include_str!("../../../design/theme.css");

/// The text caret every text field draws: its shape, ink and blink. Ours, not a renderer's; the
/// values are the `--caret-*` tokens of `kit/design/theme.css` (kit/docs/caret.md).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caret {
    /// Width of the bar, in points.
    pub width: f32,
    /// Radius of its ends, in points (half the width: fully round).
    pub radius: f32,
    /// How tall it is, and where.
    pub extent: CaretExtent,
    /// The ink; `None` is the field's text colour. A field's `caret-*` class wins.
    pub ink: Option<ColorValue>,
    /// The blink.
    pub blink: CaretBlink,
}

/// How tall the caret is; it is centred on the line box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CaretExtent {
    /// A share of the line box, centred on it (1: the whole line box).
    Line(f32),
    /// This many times the text size, centred on the line box and never taller than it
    /// (`--caret-extent: 1.21em`).
    Em(f32),
}

impl CaretExtent {
    /// The caret's height in points, for text of `size` points in a line box `line` points tall.
    pub fn height(self, size: f32, line: f32) -> f32 {
        match self {
            CaretExtent::Line(share) => share * line,
            CaretExtent::Em(em) => (em * size).min(line),
        }
    }
}

/// How the caret blinks while nothing happens in its field. After any activity (focus, a key, a
/// click, a caret move) it is solid for `fade_in + on`; then fade out, hidden, fade in, solid,
/// over and over. A fade changes the opacity in `steps` equal steps, each held. A system that
/// asks for a caret that does not blink, or for reduced motion, gets it solid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaretBlink {
    /// Solid, in seconds.
    pub on: f32,
    /// Fading out, in seconds.
    pub fade_out: f32,
    /// Hidden, in seconds.
    pub off: f32,
    /// Fading in, in seconds.
    pub fade_in: f32,
    /// Steps in each fade (at least 1; 1 is a plain blink).
    pub steps: u8,
}

impl CaretBlink {
    /// The whole cycle, in seconds.
    pub fn period(&self) -> f32 {
        self.on + self.fade_out + self.off + self.fade_in
    }

    /// The caret's opacity `t` seconds after the last activity, as the cycle draws it.
    pub fn opacity_at(&self, t: f32) -> f32 {
        let hold = self.fade_in + self.on;
        if t < hold || self.period() <= 0.0 {
            return 1.0;
        }
        let mut pos = (t - hold) % self.period();
        let n = f32::from(self.steps.max(1));
        let level = |into: f32, len: f32| ((into / (len / n)).floor().clamp(0.0, n - 1.0)) / n;
        if pos < self.fade_out {
            return 1.0 - level(pos, self.fade_out);
        }
        pos -= self.fade_out;
        if pos < self.off {
            return 0.0;
        }
        pos -= self.off;
        if pos < self.fade_in {
            return level(pos, self.fade_in);
        }
        1.0
    }
}

/// The caret every text field draws, from the design tokens. Read once.
pub fn caret() -> Caret {
    static CARET: std::sync::OnceLock<Caret> = std::sync::OnceLock::new();
    *CARET.get_or_init(|| caret_from(DESIGN_THEME))
}

/// [`caret`] from a theme file's text. A token that is missing or that does not read falls
/// back to the measured value and says so on standard error.
pub fn caret_from(css: &str) -> Caret {
    let var = |name: &str| -> Option<&str> {
        let key = format!("--{name}:");
        let at = css.find(&key)? + key.len();
        let rest = &css[at..];
        Some(rest[..rest.find(';')?].trim())
    };
    let num = |name: &str, unit: &str, fallback: f32| -> f32 {
        let parsed = var(name).and_then(|v| v.strip_suffix(unit).unwrap_or(v).trim().parse::<f32>().ok());
        match parsed {
            Some(v) if v.is_finite() && v >= 0.0 => v,
            _ => {
                eprintln!("kit: the theme's --{name} does not read; using {fallback}{unit}");
                fallback
            }
        }
    };
    let ms = |name: &str, fallback: f32| num(name, "ms", fallback * 1000.0) / 1000.0;
    let ink = match var("caret-ink") {
        None | Some("currentColor") | Some("currentcolor") => None,
        Some(v) => {
            let token = v.strip_prefix("var(--").and_then(|v| v.strip_suffix(')'));
            let color = token.and_then(var).and_then(theme_color);
            if color.is_none() {
                eprintln!("kit: the theme's --caret-ink ({v}) does not read; using the text colour");
            }
            color
        }
    };
    Caret {
        width: num("caret-width", "px", 2.0),
        radius: num("caret-radius", "px", 1.0),
        extent: match var("caret-extent") {
            Some(v) if v.ends_with("em") => {
                match v.strip_suffix("em").and_then(|em| em.trim().parse::<f32>().ok()).filter(|v| v.is_finite() && *v > 0.0) {
                    Some(em) => CaretExtent::Em(em),
                    None => {
                        eprintln!("kit: the theme's --caret-extent does not read; using the line box");
                        CaretExtent::Line(1.0)
                    }
                }
            }
            Some(v) => match v.parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0) {
                Some(share) => CaretExtent::Line(share.clamp(0.05, 1.0)),
                None => {
                    eprintln!("kit: the theme's --caret-extent does not read; using the line box");
                    CaretExtent::Line(1.0)
                }
            },
            None => {
                eprintln!("kit: the theme's --caret-extent does not read; using the line box");
                CaretExtent::Line(1.0)
            }
        },
        ink,
        blink: CaretBlink {
            on: ms("caret-on", 0.5),
            fade_out: ms("caret-fade-out", 0.15),
            off: ms("caret-off", 0.2),
            fade_in: ms("caret-fade-in", 0.15),
            steps: num("caret-fade-steps", "", 4.0).round().clamp(1.0, 255.0) as u8,
        },
    }
}

/// The corner radius of every selection highlight, in a field and in selectable text, in points:
/// square. The owner, 2026-12-22 (T207): "Let's not round text selection." A constant, not a design
/// token, so that no theme rounds them again (kit/docs/caret.md, "Selection").
pub const SELECTION_RADIUS: f32 = 0.0;

/// The highlight behind selected text that is not a field (`select-text`), where the element names
/// none of its own (`selection:bg-*`): the design's `--color-selection`, as our fields draw it. The
/// renderer's own is white, which cannot be seen on a light surface (T187). Read once.
pub fn selection() -> ColorValue {
    static SELECTION: std::sync::OnceLock<ColorValue> = std::sync::OnceLock::new();
    *SELECTION.get_or_init(|| selection_from(DESIGN_THEME))
}

/// [`selection`] from a theme file's text; the accent at 35% where the token does not read.
pub fn selection_from(css: &str) -> ColorValue {
    token(css, "--color-selection:").unwrap_or_else(|| {
        eprintln!("kit: the theme's --color-selection does not read; using the accent at 35%");
        ColorValue::Chosen { a: Part::Selection, l: Color { a: 89, ..Color::rgb(0xf0b100) }, d: Color { a: 89, ..Color::rgb(0xd08700) } }
    })
}

/// The box of a document's task, as the Checkbox component draws its own (T791).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskBox {
    pub fill: ColorValue,
    pub edge: ColorValue,
    /// Its fill and its check, once done.
    pub done: ColorValue,
    pub check: ColorValue,
}

pub fn task_box() -> TaskBox {
    static BOX: std::sync::OnceLock<TaskBox> = std::sync::OnceLock::new();
    *BOX.get_or_init(|| {
        task_box_from(DESIGN_THEME).unwrap_or_else(|| {
            eprintln!("kit: the theme's colors of a checkbox do not read; using the accent on white");
            let accent = ColorValue::Fixed(Color::rgb(0xf0b100));
            let white = ColorValue::Fixed(Color::rgb(0xffffff));
            TaskBox { fill: white, edge: accent, done: accent, check: white }
        })
    })
}

/// [`task_box`] from a theme file's text; `None` where a token does not read.
pub fn task_box_from(css: &str) -> Option<TaskBox> {
    let (light, dark) = (token(css, "--color-surface-1:")?, token(css, "--color-fill-3:")?);
    Some(TaskBox {
        fill: ColorValue::LightDark { l: light.resolve(false), d: dark.resolve(true) },
        edge: token(css, "--color-line-2:")?,
        done: token(css, "--color-accent:")?,
        check: token(css, "--color-on-accent:")?,
    })
}

/// The overlay scroll bar every scrolling element draws: its size, place, timing and colours.
/// Ours, not a renderer's; the values are the `--scroll-bar-*` tokens of `kit/design/theme.css`
/// (kit/docs/scrolling.md, "The overlay scroll bar").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollBar {
    /// The thumb's width (its height, on a horizontal bar), in points.
    pub width: f32,
    /// The thumb's and track's width under the pointer.
    pub width_hover: f32,
    /// The thumb's gap from the edge it runs along.
    pub edge: f32,
    /// The track's least gap from an end of the scrolling element where it has a rounded corner
    /// of its own; at an end without one the track has no gap of its own (T176).
    pub inset: f32,
    /// The thumb's least length.
    pub min_length: f32,
    /// How long the bar stays after the last scroll event (a trackpad's: the fingers lifting),
    /// in seconds.
    pub hold: f32,
    /// How long it stays after a glide's content stops moving.
    pub hold_glide: f32,
    /// How long it stays after the pointer leaves it.
    pub hold_leave: f32,
    /// How long it then fades out (ease-in-out), in seconds.
    pub fade_out: f32,
    /// A click on the track pages by the scrolling element's length less this many points.
    pub page: f32,
    /// How long the page's glide takes, in seconds.
    pub page_glide: f32,
    /// How long the thumb takes to widen under the pointer, in seconds.
    pub widen: f32,
    /// The thumb.
    pub thumb: ColorValue,
    /// The track under the pointer.
    pub track_hover: ColorValue,
}

/// The scroll bar from the design tokens. Read once.
pub fn scroll_bar() -> ScrollBar {
    static BAR: std::sync::OnceLock<ScrollBar> = std::sync::OnceLock::new();
    *BAR.get_or_init(|| scroll_bar_from(DESIGN_THEME))
}

/// [`scroll_bar`] from a theme file's text. A token that is missing or that does not read falls
/// back to the measured value and says so on standard error.
pub fn scroll_bar_from(css: &str) -> ScrollBar {
    let var = |name: &str| -> Option<&str> {
        let key = format!("--{name}:");
        let at = css.find(&key)? + key.len();
        let rest = &css[at..];
        Some(rest[..rest.find(';')?].trim())
    };
    let num = |name: &str, unit: &str, fallback: f32| -> f32 {
        let parsed = var(name).and_then(|v| v.strip_suffix(unit).unwrap_or(v).trim().parse::<f32>().ok());
        match parsed {
            Some(v) if v.is_finite() && v >= 0.0 => v,
            _ => {
                eprintln!("kit: the theme's --{name} does not read; using {fallback}{unit}");
                fallback
            }
        }
    };
    let ms = |name: &str, fallback: f32| num(name, "ms", fallback * 1000.0) / 1000.0;
    // Black and white at the alphas AppKit draws, as fallbacks.
    let colour = |name: &str, l: u8, d: u8| -> ColorValue {
        let fallback = || ColorValue::LightDark {
            l: Color { r: 0, g: 0, b: 0, a: l },
            d: Color { r: 255, g: 255, b: 255, a: d },
        };
        match var(name).and_then(theme_color) {
            Some(c) => c,
            None => {
                eprintln!("kit: the theme's --{name} does not read; using the measured colour");
                fallback()
            }
        }
    };
    ScrollBar {
        width: num("scroll-bar-width", "px", 6.0),
        width_hover: num("scroll-bar-width-hover", "px", 11.0),
        edge: num("scroll-bar-edge", "px", 3.0),
        inset: num("scroll-bar-inset", "px", 3.0),
        min_length: num("scroll-bar-min-length", "px", 26.0),
        hold: ms("scroll-bar-hold", 0.55),
        hold_glide: ms("scroll-bar-hold-glide", 0.7),
        hold_leave: ms("scroll-bar-hold-leave", 0.8),
        fade_out: ms("scroll-bar-fade-out", 0.24),
        page: num("scroll-bar-page", "px", 10.0),
        page_glide: ms("scroll-bar-page-glide", 0.24),
        widen: ms("scroll-bar-widen", 0.085),
        thumb: colour("scroll-bar-thumb", 0x80, 0x8c),
        track_hover: colour("scroll-bar-track-hover", 0x0d, 0x0d),
    }
}

/// The edge fade a scrolling element draws when it asks for one: the `--scroll-fade-*` tokens of
/// `kit/design/theme.css`, the defaults behind the `scroll-fade` class ([`crate::scroll_fade`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollFadeTokens {
    /// The full fade's cap, in points.
    pub length: f32,
    /// The full fade as a share of the scroller's length (0.12 for 12%).
    pub share: f32,
    /// The fade at rest at an end, in points.
    pub min: f32,
    /// The distance scrolled from an end over which the fade grows to full, in points.
    pub reveal: f32,
}

/// The scroll fade's defaults from the design tokens. Read once.
pub fn scroll_fade() -> ScrollFadeTokens {
    static FADE: std::sync::OnceLock<ScrollFadeTokens> = std::sync::OnceLock::new();
    *FADE.get_or_init(|| scroll_fade_from(DESIGN_THEME))
}

/// [`scroll_fade`] from a theme file's text; a token that does not read falls back to the
/// reference's value and says so on standard error.
pub fn scroll_fade_from(css: &str) -> ScrollFadeTokens {
    let num = |name: &str, unit: &str, fallback: f32| -> f32 {
        let key = format!("--{name}:");
        let parsed = css.find(&key).and_then(|at| {
            let rest = &css[at + key.len()..];
            let v = rest[..rest.find(';')?].trim();
            v.strip_suffix(unit).unwrap_or(v).trim().parse::<f32>().ok()
        });
        match parsed {
            Some(v) if v.is_finite() && v >= 0.0 => v,
            _ => {
                eprintln!("kit: the theme's --{name} does not read; using {fallback}{unit}");
                fallback
            }
        }
    };
    ScrollFadeTokens {
        length: num("scroll-fade-length", "px", 40.0),
        share: num("scroll-fade-share", "%", 12.0) / 100.0,
        min: num("scroll-fade-min", "px", 4.0),
        reveal: num("scroll-fade-reveal", "px", 96.0),
    }
}

/// The end of the bar's black pills (`--corner-smoothing-bar-pill` of `kit/design/theme.css`,
/// the value behind `corner-smoothing-bar-pill`), for what draws such a pill itself: the liquid
/// scene's pill, so that it is the element's. Read once.
pub fn bar_pill_end() -> CornerSmoothing {
    static END: std::sync::OnceLock<CornerSmoothing> = std::sync::OnceLock::new();
    *END.get_or_init(|| bar_pill_end_from(DESIGN_THEME))
}

/// [`bar_pill_end`] from a theme file's text; a token that does not read falls back to the
/// owner's value (0.25) and says so on standard error.
pub fn bar_pill_end_from(css: &str) -> CornerSmoothing {
    let key = "--corner-smoothing-bar-pill:";
    let parsed = css.find(key).and_then(|at| {
        let rest = &css[at + key.len()..];
        rest[..rest.find(';')?].trim().parse::<f32>().ok()
    });
    let s = match parsed {
        Some(v) if v.is_finite() && v >= 0.0 => v,
        _ => {
            eprintln!("kit: the theme's --corner-smoothing-bar-pill does not read; using 0.25");
            0.25
        }
    };
    CornerSmoothing::from_smoothing(s)
}

/// The light line just inside the edge of a window the compositor frames: its width, in points,
/// as the components' frame draws it (windowFrame.tsx).
pub const WINDOW_RIM_WIDTH: f32 = 0.5;

/// That line's color, from the design tokens (`--color-window-rim`). Read once.
pub fn window_rim() -> ColorValue {
    static RIM: std::sync::OnceLock<ColorValue> = std::sync::OnceLock::new();
    *RIM.get_or_init(|| window_rim_from(DESIGN_THEME))
}

/// [`window_rim`] from a theme file's text. A token that is missing or that does not read falls
/// back to white at 90% in light and 20% in dark, and says so on standard error.
pub fn window_rim_from(css: &str) -> ColorValue {
    token(css, "--color-window-rim:").unwrap_or_else(|| {
        eprintln!("kit: the theme's --color-window-rim does not read; using white at 90% and 20%");
        ColorValue::LightDark { l: Color { r: 255, g: 255, b: 255, a: 0xe6 }, d: Color { r: 255, g: 255, b: 255, a: 0x33 } }
    })
}

/// The content panel's color (`--color-window-content`), opaque: what a window's content lies on,
/// and a terminal's ground.
pub fn window_content(dark: bool) -> Color {
    static CONTENT: std::sync::OnceLock<ColorValue> = std::sync::OnceLock::new();
    let content = CONTENT.get_or_init(|| {
        token(DESIGN_THEME, "--color-window-content:").unwrap_or_else(|| {
            eprintln!("kit: the theme's --color-window-content does not read; using white and #040404");
            ColorValue::LightDark { l: Color::rgb(0xffffff), d: Color::rgb(0x040404) }
        })
    });
    content.resolve(dark)
}

/// A material's color made opaque over the content's ([`window_content`]), as the theme makes
/// the window's chrome of it: for a material with nothing behind it to blur.
pub fn over_content(c: Color, dark: bool) -> Color {
    let under = window_content(dark);
    let mix = |over: u8, under: u8| ((over as u32 * c.a as u32 + under as u32 * (255 - c.a as u32) + 127) / 255) as u8;
    Color { r: mix(c.r, under.r), g: mix(c.g, under.g), b: mix(c.b, under.b), a: 255 }
}

/// The value of the color token written `key` in a theme file's text.
fn token(css: &str, key: &str) -> Option<ColorValue> {
    css.find(key).map(|at| &css[at + key.len()..]).and_then(|rest| rest.split_once(';')).and_then(|(v, _)| theme_color(v.trim()))
}

/// A theme colour, or `light-dark(a, b)` of two, each written `#hex` or `rgb(r g b / a)`, and either
/// of them as ours beside the accent a person chose, `var(--chosen-name, ours)`; other forms are not
/// read here.
fn theme_color(v: &str) -> Option<ColorValue> {
    if let Some(inner) = v.strip_prefix("var(--chosen-").and_then(|v| v.strip_suffix(')')) {
        let (token, own) = inner.split_once(',')?;
        let part = Part::named(token.trim())?;
        return Some(match theme_color(own.trim())? {
            ColorValue::LightDark { l, d } => ColorValue::Chosen { a: part, l, d },
            ColorValue::Fixed(c) => ColorValue::Chosen { a: part, l: c, d: c },
            chosen => chosen,
        });
    }
    if let Some(inner) = v.strip_prefix("light-dark(").and_then(|v| v.strip_suffix(')')) {
        let (l, d) = inner.split_once(',')?;
        return Some(ColorValue::LightDark { l: one_color(l.trim())?, d: one_color(d.trim())? });
    }
    one_color(v).map(ColorValue::Fixed)
}

/// `#hex`, `rgb(r g b)` or `rgb(r g b / a)`, with `a` from 0 to 1.
fn one_color(v: &str) -> Option<Color> {
    let Some(inner) = v.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) else {
        return Color::parse_hex(v);
    };
    let (rgb, a) = inner.split_once('/').unwrap_or((inner, "1"));
    let a = a.trim().parse::<f32>().ok().filter(|a| (0.0..=1.0).contains(a))?;
    let mut parts = rgb.split_whitespace().map(|p| p.parse::<u8>().ok());
    let c = Color { r: parts.next()??, g: parts.next()??, b: parts.next()??, a: (a * 255.0).round() as u8 };
    parts.next().is_none().then_some(c)
}
