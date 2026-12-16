//! Text on Parley: shaping, bidi, line breaking, font fallback (fontique over fontconfig) and the
//! editor (`PlainEditor`) behind `<input>`. Layouts are built at scale 1 in logical points and
//! painted under the window's scale transform.

use parley::{
    Alignment, AlignmentOptions, FontContext, FontFamily, FontStyle, FontWeight, GenericFamily, Layout, LayoutContext, LineHeight,
    PlainEditor, PositionedLayoutItem, StyleProperty,
};

use crate::paint::Painter;
use crate::style::{Inh, Rgba};

pub type Brush = [u8; 4];

pub struct Fonts {
    pub fcx: FontContext,
    pub lcx: LayoutContext<Brush>,
}

impl Fonts {
    pub fn new() -> Fonts {
        Fonts { fcx: FontContext::new(), lcx: LayoutContext::new() }
    }

    pub fn build(&mut self, text: &str, inh: &Inh) -> Layout<Brush> {
        let mut b = self.lcx.ranged_builder(&mut self.fcx, text, 1.0, false);
        b.push_default(StyleProperty::FontSize(inh.size()));
        b.push_default(StyleProperty::FontWeight(FontWeight::new(inh.weight.unwrap_or(400.0))));
        b.push_default(StyleProperty::LineHeight(LineHeight::Absolute(inh.line_height())));
        let fam = if inh.mono == Some(true) { GenericFamily::Monospace } else { GenericFamily::SansSerif };
        b.push_default(StyleProperty::FontFamily(FontFamily::from(fam)));
        if inh.italic == Some(true) {
            b.push_default(StyleProperty::FontStyle(FontStyle::Italic));
        }
        if let Some(t) = inh.tracking {
            b.push_default(StyleProperty::LetterSpacing(t * inh.size()));
        }
        b.build(text)
    }

    pub fn editor(&mut self, inh: &Inh, multiline: bool) -> PlainEditor<Brush> {
        let mut e = PlainEditor::new(inh.size());
        let st = e.edit_styles();
        st.insert(StyleProperty::FontWeight(FontWeight::new(inh.weight.unwrap_or(400.0))));
        st.insert(StyleProperty::LineHeight(LineHeight::Absolute(inh.line_height())));
        st.insert(StyleProperty::FontFamily(FontFamily::from(GenericFamily::SansSerif)));
        if !multiline {
            e.set_width(None);
        }
        e
    }
}

pub fn align(layout: &mut Layout<Brush>, width: Option<f32>, inh: &Inh) {
    layout.break_all_lines(width);
    let a = match inh.align.as_deref() {
        Some("center") => Alignment::Center,
        Some("end") | Some("right") => Alignment::End,
        _ => Alignment::Start,
    };
    layout.set_alignment(a, AlignmentOptions::default());
    layout.break_all_lines(width);
}

/// Paints a layout's glyph runs at (x, y), optionally cut at `max_w` with an ellipsis run drawn
/// after the last whole cluster that fits (`ellipsis` is a pre-built layout of "…").
pub fn draw(p: &mut dyn Painter, layout: &Layout<Brush>, x: f64, y: f64, color: Rgba, clip_w: Option<f32>, ellipsis: Option<&Layout<Brush>>) {
    let mut cut_at = None;
    if let (Some(w), Some(_)) = (clip_w, ellipsis) {
        if layout.full_width() > w + 0.5 {
            cut_at = Some(w - ellipsis.map(|e| e.full_width()).unwrap_or(0.0));
        }
    }
    let mut end_x: f32 = 0.0;
    for line in layout.lines() {
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(run) = item else { continue };
            let r = run.run();
            let font = r.font();
            let size = r.font_size();
            let coords: Vec<i16> = r.normalized_coords().iter().map(|c| c.to_bits()).collect();
            let glyphs: Vec<(u32, f32, f32)> = run
                .positioned_glyphs()
                .filter(|g| match cut_at {
                    Some(c) => g.x + g.advance <= c,
                    None => true,
                })
                .map(|g| (g.id as u32, g.x, g.y))
                .collect();
            if let Some(last) = run.positioned_glyphs().filter(|g| cut_at.is_none_or(|c| g.x + g.advance <= c)).last() {
                end_x = end_x.max(last.x + last.advance);
            }
            if !glyphs.is_empty() {
                p.glyphs(font, size, &coords, &glyphs, x, y, color);
            }
        }
        if cut_at.is_some() {
            break;
        }
    }
    if let (Some(_), Some(e)) = (cut_at, ellipsis) {
        draw(p, e, x + end_x as f64, y, color, None, None);
    }
}
