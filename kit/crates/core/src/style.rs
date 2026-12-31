//! Our style properties: what a compiled class list or an inline `style` holds, defined by what
//! each property means. The build-time class compiler (`packages/style`) emits this shape; the
//! field names are short because they travel in every patch. `docs/protocol.md` lists them.
//!
//! Conditional parts are resolved here, every time a backend builds a node:
//! - `dark` merges when the appearance is dark, and colours may be light and dark pairs (from
//!   CSS `light-dark()` theme tokens), so switching appearance needs no JavaScript render;
//! - `inactive` merges while the window is not the active one (its selections turn grey, as
//!   on the Mac), or inside an element marked `inactive` (a preview of an inactive window);
//! - `sm` .. `xxl` merge by window width (Tailwind's breakpoints);
//! - the component states `open`, `checked`, `selected`, `highlighted` and `invalid`, then
//!   `disabled`, merge when the element is in that state ([`States`]), and a state's part inside
//!   another's (`selected.open`) when it is in both;
//! - lengths relative to the window (`{"vw": 0.9}`) become points for the window's size.
//!
//! Interaction states (`hover`, `press`, `focus`, `focus_visible`) are not merged: a backend
//! paints them itself, without rebuilding the node, so hovering runs nothing here.

use serde::{Deserialize, Deserializer};

mod text;
mod values;

pub use text::*;
pub use values::*;

// ---------------------------------------------------------------------------------------------
// The style object

/// Every property is optional; a later style wins field by field ([`Style::merge`]).
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Style {
    // Layout
    pub dir: Option<Direction>,
    pub wrap: Option<bool>,
    pub items: Option<AlignItems>,
    pub justify: Option<Justify>,
    #[serde(rename = "self")]
    pub self_: Option<AlignSelf>,
    pub w: Option<Length>,
    pub h: Option<Length>,
    pub min_w: Option<Length>,
    pub max_w: Option<Length>,
    pub min_h: Option<Length>,
    pub max_h: Option<Length>,
    pub grow: Option<f32>,
    pub shrink: Option<f32>,
    /// `grow` starts from the content's size (`flex-auto`), not from nothing.
    #[serde(rename = "basisAuto")]
    pub basis_auto: Option<bool>,
    pub aspect: Option<f32>,
    pub pt: Option<f32>,
    pub pr: Option<f32>,
    pub pb: Option<f32>,
    pub pl: Option<f32>,
    pub mt: Option<f32>,
    pub mr: Option<f32>,
    pub mb: Option<f32>,
    pub ml: Option<f32>,
    pub gap: Option<f32>,
    /// Placed out of flow in the parent, at these edges.
    pub abs: Option<Insets>,
    pub hidden: Option<bool>,
    // Paint
    pub fill: Option<ColorValue>,
    pub grad: Option<Gradient>,
    pub radius: Option<f32>,
    /// Per-corner radii: top left, top right, bottom right, bottom left.
    pub corners: Option<[f32; 4]>,
    /// How the corners are drawn.
    pub curve: Option<CornerCurve>,
    /// A pill's longer, smoother end with continuous corners ([`CornerSmoothing`], `corner-smoothing-*`).
    #[serde(rename = "cornerSmoothing")]
    pub corner_smoothing: Option<CornerSmoothing>,
    /// Border width and colour.
    pub bw: Option<f32>,
    /// Border widths per side, top, right, bottom, left (instead of `bw`).
    pub bws: Option<[f32; 4]>,
    pub bc: Option<ColorValue>,
    /// The border's line.
    pub bstyle: Option<BorderStyle>,
    pub opacity: Option<f32>,
    /// Shadows, painted as CSS paints a list: the first on top.
    pub shadow: Option<Vec<Shadow>>,
    pub blur: Option<f32>,
    /// Blur of what is drawn behind the element.
    pub bblur: Option<f32>,
    /// Saturation of that blurred backdrop (1: unchanged; above 1 more vivid, as a material).
    /// Only with `bblur`.
    pub bsat: Option<f32>,
    /// Rotation in degrees.
    pub rot: Option<f32>,
    /// Turn about the horizontal axis through `transformOrigin`, in degrees, drawn with
    /// perspective, as CSS's `rotateX()`: a positive angle tips the top edge away from the viewer.
    #[serde(rename = "rotateX")]
    pub rotate_x: Option<f32>,
    /// Turn about the vertical axis through `transformOrigin`, in degrees, drawn with
    /// perspective, as CSS's `rotateY()`: a positive angle tips the end (right) edge away.
    #[serde(rename = "rotateY")]
    pub rotate_y: Option<f32>,
    /// The perspective distance for `rotateX` and `rotateY`, in points (CSS's `perspective()`,
    /// with the vanishing point on the origin; default 1000): smaller foreshortens more.
    pub perspective: Option<f32>,
    /// The point `scale`, `rot`, `rotateX` and `rotateY` turn about (CSS's `transform-origin`;
    /// [`TransformOrigin`]). Default: the centre.
    #[serde(rename = "transformOrigin")]
    pub transform_origin: Option<TransformOrigin>,
    pub scale: Option<f32>,
    /// A scale along one axis about `transformOrigin`, as CSS's `scaleX()` and `scaleY()`;
    /// multiplies with `scale`. The subtree is drawn into a layer of its own and stretched (text
    /// included), and lands at once: it does not move on the element's spring.
    #[serde(rename = "scaleX")]
    pub scale_x: Option<f32>,
    #[serde(rename = "scaleY")]
    pub scale_y: Option<f32>,
    /// Offset `[x, y]` in points, after layout.
    pub off: Option<[f32; 2]>,
    /// Clip children to the element's rounded rectangle.
    pub clip: Option<bool>,
    pub ring: Option<Ring>,
    // The scroll bar of a scrolling element
    /// Room the vertical bar's track leaves at its top and bottom, and the horizontal bar's at
    /// its start and end, from the element's edge: a bar laid over the list, or a corner (T176).
    pub bar_top: Option<f32>,
    pub bar_bottom: Option<f32>,
    pub bar_start: Option<f32>,
    pub bar_end: Option<f32>,
    /// How much further in from the edge it runs along the bar sits than its own gap.
    pub bar_edge: Option<f32>,
    /// `false`: the bar does not keep clear of the element's rounded corners by itself.
    pub bar_corners: Option<bool>,
    /// A drag stretches the content and springs it back on that axis even when it fits.
    pub bounce_x: Option<bool>,
    pub bounce_y: Option<bool>,
    // The edge fade of a scrolling element (`scroll-fade-*`; crate::scroll_fade)
    /// `true`: the content fades toward each end along the scroll axis; `false`: it does not.
    pub fade: Option<bool>,
    /// The full fade's cap at the start (the top, or the start of a horizontal scroller) and at
    /// the end, in points.
    pub fade_s: Option<f32>,
    pub fade_e: Option<f32>,
    /// The full fade as a share of the scroller's length (0..=1), capped by `fade_s`/`fade_e`.
    pub fade_share: Option<f32>,
    /// The fade at rest at each end, in points.
    pub fade_min_s: Option<f32>,
    pub fade_min_e: Option<f32>,
    /// How far the content scrolls from each end before that end's fade is full, in points.
    pub fade_reveal_s: Option<f32>,
    pub fade_reveal_e: Option<f32>,
    /// How far before each edge the fade ends, clear from there to the edge, in points.
    pub fade_inset_s: Option<f32>,
    pub fade_inset_e: Option<f32>,
    // The edge fade of any element (`edge-fade-*`; T315): what it contains fades to transparent
    // toward an edge, as a soft clip. Sides are logical: s and e the start and end, t and b the
    // top and bottom.
    /// `true`: the lengths below apply; `false` (`edge-fade-none`): no edge fade.
    pub edge_fade: Option<bool>,
    /// The fade's length at each side, in points.
    pub edge_fade_s: Option<f32>,
    pub edge_fade_e: Option<f32>,
    pub edge_fade_t: Option<f32>,
    pub edge_fade_b: Option<f32>,
    /// How far in from each side the clip and its fade end, clear between, in points.
    pub edge_fade_inset_s: Option<f32>,
    pub edge_fade_inset_e: Option<f32>,
    pub edge_fade_inset_t: Option<f32>,
    pub edge_fade_inset_b: Option<f32>,
    /// The band of the other axis a side's fade and inset apply to, in points; elsewhere along
    /// that side the element clips hard at its box.
    pub edge_fade_band_s: Option<f32>,
    pub edge_fade_band_e: Option<f32>,
    pub edge_fade_band_t: Option<f32>,
    pub edge_fade_band_b: Option<f32>,
    /// Where each band is measured from: `"t"` or `"b"` for the start and end sides, `"s"` or
    /// `"e"` for the top and bottom; without it, the other axis's start.
    pub edge_fade_band_from_s: Option<String>,
    pub edge_fade_band_from_e: Option<String>,
    pub edge_fade_band_from_t: Option<String>,
    pub edge_fade_band_from_b: Option<String>,
    // Text (inherited by descendants, as CSS does)
    pub size: Option<f32>,
    pub weight: Option<f32>,
    /// Line height in points.
    pub lh: Option<f32>,
    /// Line height as a multiple of the font size (Tailwind's unitless leading).
    pub lhr: Option<f32>,
    /// Letter spacing in em (Tailwind's unit).
    pub tracking: Option<f32>,
    pub color: Option<ColorValue>,
    pub italic: Option<bool>,
    pub mono: Option<bool>,
    /// Preview only (T2870): the family that monospace text below this is drawn with.
    pub face: Option<String>,
    /// Ligatures and contextual alternates; `false` turns them off.
    pub liga: Option<bool>,
    /// Digits of equal width (OpenType `tnum`), for counts and columns of figures; inherited.
    pub tabular: Option<bool>,
    /// Underlined in the text's colour (`underline`; `no-underline` sets `false`). Carried down
    /// to the runs of a paragraph, as CSS's text decoration reaches its descendants.
    pub ul: Option<bool>,
    pub align: Option<TextAlign>,
    // Text (not inherited)
    /// How a text that does not fit is cut ([`Truncate`]): one line with an ellipsis (`true`, the
    /// `truncate` class, which also sets `clip`), one line that fades out at its end where it is
    /// cut (`"fade"`, `truncate-fade`), or one line with the ellipsis in its middle (`"middle"`,
    /// `truncate-middle`). `false` turns each off.
    pub truncate: Option<Truncate>,
    /// The length of `truncate: "fade"`'s fade, in points (`truncate-fade-N`); without it, 1.5
    /// times the text's size.
    pub truncate_fade: Option<f32>,
    /// The text wraps at its element's width (`whitespace-normal`): between words, and inside a
    /// word, between whole characters, only when the word is longer than a line.
    pub wrap_text: Option<bool>,
    /// Where a text that wraps breaks its lines ([`WrapStyle`]).
    pub wrap_style: Option<WrapStyle>,
    pub lines: Option<usize>,
    pub select: Option<bool>,
    /// The pointer's shape over the element (or a descendant that names none) and while a press on
    /// it is held (`cursor-*`). Absent: what the role gives. A descendant inherits it through the
    /// renderer, not through `Inherited`.
    pub cursor: Option<crate::surface::Cursor>,
    // Text fields (not inherited)
    /// The insertion caret's colour.
    pub caret: Option<ColorValue>,
    /// The placeholder's colour.
    pub ph: Option<ColorValue>,
    /// The selected text's background.
    pub sel: Option<ColorValue>,
    // Motion
    pub motion: Option<Motion>,
    /// The curve the entrance and exit play on, when it is one no spring draws (ease-in,
    /// linear): it times `enter` and `exit` alone.
    pub presence: Option<Tween>,
    pub enter: Option<Transition>,
    /// How long after the element is added its `enter` starts (`enter-delay-*`), in seconds. It
    /// takes its place at once and is not seen until then.
    pub enter_delay: Option<f32>,
    pub exit: Option<Transition>,
    /// How long after the element is removed its `exit` starts (`exit-delay-*`), in seconds: it
    /// stays as it was last drawn, loops running, and takes no input.
    pub exit_delay: Option<f32>,
    /// How this element's children leave when a batch removes them: instead of their own
    /// `exit`, which was set before anyone knew why they would go. A counter's old digit leaves
    /// the way the change that removes it goes, which only that change knows.
    pub child_exit: Option<Transition>,
    /// How much the element blurs as it fades in or out ([`BlurFade`]), in all three above.
    pub blur_fade: Option<BlurFade>,
    /// How the blur trails the fade (`blur-trail-*`): the blur is the full radius × (1 − the
    /// fade's progress)^this, so the element has mostly faded before it blurs wide; 1 follows the
    /// fade in a straight line. [`crate::theme::BLUR_TRAIL`] when absent.
    pub blur_trail: Option<f32>,
    #[serde(rename = "loop")]
    pub loop_: Option<Loop>,
    /// An icon draws an arc of a ring in place of its glyph: this share of the ring, 0 to 1,
    /// from twelve o'clock, clockwise, the ring and its line width as the spinner's (T1925). A
    /// change travels for the element's `motion` duration at one speed, else lands at once. With
    /// a `turn` loop the arc goes around; when the loop goes it turns on to twelve.
    pub arc: Option<f32>,
    /// Descendants' `hover` states follow this element's hover (Tailwind's `group`).
    pub group: Option<bool>,
    /// No focus ring of its own, not even the renderer's default one (`outline-none`): a list
    /// whose selection shows the focus by itself (focus.ts, NO_FOCUS_RING). A ring a descendant
    /// draws for it (`group-focus-visible:`) still shows.
    pub ring_off: Option<bool>,
    // Conditional parts
    pub hover: Option<Box<Style>>,
    pub press: Option<Box<Style>>,
    /// While an ancestor marked `group` is pressed (`group-active:`): a switch's thumb while its
    /// track is pressed. The fill and the border only.
    pub group_press: Option<Box<Style>>,
    /// While the element just before or just after this one, among its parent's children, is a
    /// group and is pressed (`adjacent-active:`): the separator between two joined buttons hides
    /// beside a pressed one. Immediate neighbours only. The fill and the border only.
    pub adjacent_press: Option<Box<Style>>,
    /// While an ancestor marked `group` has focus that shows, from the keyboard
    /// (`group-focus-visible:`): the row a list's keyboard is on draws the list's ring. The ring
    /// only.
    pub group_focus_visible: Option<Box<Style>>,
    pub focus: Option<Box<Style>>,
    /// Focus that is shown: reached from the keyboard, not by a click.
    pub focus_visible: Option<Box<Style>>,
    // Component states, merged by `resolve`
    /// A popup the element controls is open (a menu's trigger, a disclosure).
    pub open: Option<Box<Style>>,
    pub checked: Option<Box<Style>>,
    pub selected: Option<Box<Style>>,
    /// The item keyboard or pointer tracking is on, in a menu or a list.
    pub highlighted: Option<Box<Style>>,
    /// The value is not valid.
    pub invalid: Option<Box<Style>>,
    pub disabled: Option<Box<Style>>,
    pub dark: Option<Box<Style>>,
    /// The window is not the active one.
    pub inactive: Option<Box<Style>>,
    /// What is behind the window shows through it: the platform draws a blur of it behind the
    /// window's material (`is_window_material`), so a translucent tint may be painted there.
    pub translucent: Option<Box<Style>>,
    pub sm: Option<Box<Style>>,
    pub md: Option<Box<Style>>,
    pub lg: Option<Box<Style>>,
    pub xl: Option<Box<Style>>,
    pub xxl: Option<Box<Style>>,
}

macro_rules! merge_fields {
    ($dst:ident, $src:ident; $($f:ident)*) => { $( if $src.$f.is_some() { $dst.$f = $src.$f.clone(); } )* };
}
// By path, for the text module (text.rs), which is declared before this.
use merge_fields;
macro_rules! merge_boxes {
    ($dst:ident, $src:ident; $($f:ident)*) => { $(
        if let Some(b) = &$src.$f {
            match &mut $dst.$f { Some(d) => d.merge(b), None => $dst.$f = Some(b.clone()) }
        }
    )* };
}

/// Tailwind's breakpoints, in points of window width.
pub const BREAKPOINTS: [f32; 5] = [640.0, 768.0, 1024.0, 1280.0, 1536.0];

impl Style {
    /// A style from the JSON form the style compilers emit (the form the protocol carries).
    pub fn from_json(s: &str) -> Result<Style, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }

    /// Later wins, field by field; conditional parts merge recursively.
    pub fn merge(&mut self, o: &Style) {
        merge_fields!(self, o; dir wrap items justify self_ w h min_w max_w min_h max_h grow shrink basis_auto aspect
            pt pr pb pl mt mr mb ml gap abs hidden fill grad radius corners curve corner_smoothing bw bws bc bstyle opacity shadow
            blur bblur bsat rot rotate_x rotate_y perspective transform_origin scale scale_x scale_y off clip ring bar_top bar_bottom bar_start bar_end bar_edge bar_corners bounce_x bounce_y fade fade_s fade_e fade_share fade_min_s fade_min_e fade_reveal_s fade_reveal_e fade_inset_s fade_inset_e edge_fade edge_fade_s edge_fade_e edge_fade_t edge_fade_b
            edge_fade_inset_s edge_fade_inset_e edge_fade_inset_t edge_fade_inset_b edge_fade_band_s edge_fade_band_e edge_fade_band_t edge_fade_band_b
            edge_fade_band_from_s edge_fade_band_from_e edge_fade_band_from_t edge_fade_band_from_b size weight lh lhr tracking color italic mono face liga tabular ul align truncate truncate_fade
            wrap_text wrap_style lines select cursor caret ph sel motion presence enter enter_delay exit exit_delay child_exit blur_fade blur_trail loop_ arc group ring_off);
        merge_boxes!(self, o; hover press group_press adjacent_press group_focus_visible focus focus_visible open checked selected highlighted invalid disabled
            dark inactive translucent sm md lg xl xxl);
    }

    /// Merges the parts of `from` for the component states the element is in, in their fixed order,
    /// each with the parts inside it right after it: `selected.open` lies over `selected` and under
    /// `highlighted`, as the class `open:selected:` does in Tailwind's CSS.
    fn merge_states(&mut self, from: &Style, states: States) {
        for (on, part) in [
            (states.open, &from.open),
            (states.checked, &from.checked),
            (states.selected, &from.selected),
            (states.highlighted, &from.highlighted),
            (states.invalid, &from.invalid),
            (states.disabled, &from.disabled),
        ] {
            if on && let Some(p) = part {
                self.merge(p);
                self.merge_states(p, states);
            }
        }
    }

    /// The style in effect now, in the order Tailwind's CSS applies variants: base, then the
    /// component states in a fixed order (open, checked, selected, highlighted, invalid,
    /// disabled; two that hold together over each alone), then the breakpoints up to the window width, then translucent, then inactive,
    /// then dark (each of
    /// these resolved in turn, so `dark:checked:` applies in dark when checked). Window-relative
    /// lengths become points. Interaction states stay as nested parts for the backend to paint.
    pub fn resolve(&self, env: &Env, states: States) -> Style {
        let mut s = self.clone();
        s.merge_states(self, states);
        for (min, part) in BREAKPOINTS.iter().zip([&self.sm, &self.md, &self.lg, &self.xl, &self.xxl]) {
            if env.width >= *min && let Some(p) = part {
                s.merge(&p.resolve(env, states))
            }
        }
        if env.translucent && let Some(d) = &self.translucent {
            s.merge(&d.resolve(env, states));
        }
        if env.inactive && let Some(d) = &self.inactive {
            s.merge(&d.resolve(env, states));
        }
        if env.dark && let Some(d) = &self.dark {
            s.merge(&d.resolve(env, states));
        }
        for l in [&mut s.w, &mut s.h, &mut s.min_w, &mut s.max_w, &mut s.min_h, &mut s.max_h].into_iter().flatten() {
            *l = l.in_window(env.width, env.height)
        }
        s
    }

    /// A resolved style painted as if in the interaction states `f` forces: the hover and press
    /// parts merged into the base (the press part's colours only: a pressed control stays put,
    /// so its scale and offset are left out); for focus, the focus part merged and the focus
    /// ring returned, to be drawn as a ring that always shows (keyboard focus's ring when there
    /// is one). The one place that decides what a forced state paints.
    pub fn forced(&self, f: crate::props::Forced) -> (Style, Option<Ring>) {
        let mut s = self.clone();
        let mut ring = None;
        if f.hover && let Some(p) = &self.hover {
            s.merge(p)
        }
        if f.focus {
            if let Some(p) = &self.focus {
                let mut p = (**p).clone();
                ring = p.ring.take();
                s.merge(&p);
            }
            if let Some(r) = self.focus_visible.as_ref().and_then(|p| p.ring) {
                ring = Some(r);
            }
        }
        if f.press && let Some(p) = &self.press {
            let mut p = (**p).clone();
            p.scale = None;
            p.off = None;
            s.merge(&p)
        }
        (s, ring)
    }

    /// Whether a length here, or in a conditional part, is relative to the window, so the
    /// resolved style changes with the window's size and not only at a breakpoint.
    pub fn uses_window(&self) -> bool {
        let own = [self.w, self.h, self.min_w, self.max_w, self.min_h, self.max_h].iter().any(|l| matches!(l, Some(Length::Window { .. })));
        own || [&self.dark, &self.inactive, &self.translucent, &self.sm, &self.md, &self.lg, &self.xl, &self.xxl, &self.open, &self.checked, &self.selected, &self.highlighted, &self.invalid, &self.disabled]
            .iter()
            .any(|p| p.as_ref().is_some_and(|p| p.uses_window()))
    }
}

/// The component states an element is in; they select the style's state parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct States {
    pub open: bool,
    pub checked: bool,
    pub selected: bool,
    pub highlighted: bool,
    pub invalid: bool,
    pub disabled: bool,
}

/// What conditional styles depend on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Env {
    pub dark: bool,
    /// The window is not the active one (or the element is inside one marked `inactive`).
    pub inactive: bool,
    /// The platform draws a blur of what is behind the window behind its material (`translucent:`
    /// styles apply).
    pub translucent: bool,
    /// The platform paints the background of the window's material itself (T815): an element
    /// marked `is_window_material` resolves to its own as always, and leaves it unpainted.
    pub material_filled: bool,
    /// Window width in points.
    pub width: f32,
    /// Window height in points.
    pub height: f32,
}

impl Env {
    /// The environment an element and its subtree resolve in, inside `self`: as in an inactive
    /// window when the element is marked `inactive`, and in the appearance it names, if any (the
    /// innermost that names one wins).
    pub fn within(self, p: &crate::props::Props) -> Env {
        use crate::props::Appearance;
        let dark = match p.appearance {
            Some(Appearance::Dark) => true,
            Some(Appearance::Light) => false,
            None => self.dark,
        };
        Env { dark, inactive: self.inactive || p.inactive, ..self }
    }

    /// A number that changes only when what is drawn of a style could: the breakpoint, the
    /// appearance, whether the window is active, whether it is translucent, who paints its
    /// material, and the accent. A resize within one breakpoint keeps it, so cached subtrees stay
    /// valid.
    pub fn bucket(&self) -> u64 {
        let bp = BREAKPOINTS.iter().filter(|&&m| self.width >= m).count() as u64;
        let accent = u64::from(crate::accent::key()) << 32;
        accent + bp * 16 + self.dark as u64 + 2 * self.inactive as u64 + 4 * self.translucent as u64 + 8 * self.material_filled as u64
    }
}
