//! A paragraph (a `text` with runs, `kit_core::paragraph`) as one Rune text: its stretches as
//! spans, its pressable runs as links, its icons as inline elements on the line.

use std::collections::HashMap;
use std::rc::Rc;

use kit_core::NodeId;
use kit_core::paragraph::{Paragraph, Stretch};
use kit_core::protocol::{Event, PressMods};
use kit_core::role::Role;
use kit_core::style::{Env, Inherited, TextStyle};
use kit_core::theme;
use rune::{El, InlineBox, Link, LinkPaint, Span, SpanStyle, Tx, text};

use crate::emit;
use crate::icons;
use crate::paint::{self, color};
use crate::view::Host;

/// The horizontal room a link's ring or background takes beyond its glyphs, in points (the
/// renderer's own default for a link).
const LINK_PAD: f32 = 2.0;

/// Builds paragraph `id`, whose own text look is `look` and font `font`.
pub fn element(h: &Host, id: NodeId, look: &Inherited, font: &TextStyle, env: Env) -> El {
    let (tree, overrides) = (h.tree(), h.overrides());
    let resolve = |n: NodeId| overrides.effective_style(&tree, n, &env);
    let p = Paragraph::build(&tree, id, look, &resolve);
    let dark = env.dark;
    crate::script_fonts::prepare(&p.text);
    let mut e = text(p.text.clone()).font(paint::text_style(font));
    let spans: Vec<Span> = p.stretches.iter().filter_map(|s| span(s, look, font, dark)).collect();
    let mut styles: Vec<SpanStyle> = Vec::new();
    for s in &p.stretches {
        let t = s.look.text_style();
        if t.tracking != font.tracking || t.ligatures != font.ligatures || s.look.tabular != look.tabular {
            let mut st = SpanStyle::new(s.range.start, s.range.end).letter_spacing(t.tracking.unwrap_or(0.0));
            let mut feats: Vec<([u8; 4], u16)> = Vec::new();
            if !t.ligatures {
                feats.extend([(*b"liga", 0), (*b"calt", 0)]);
            }
            if s.look.tabular == Some(true) {
                feats.push((*b"tnum", 1));
            }
            if !feats.is_empty() {
                st = st.features(feats);
            }
            styles.push(st);
        }
    }
    // A preview's forced keyboard focus: the link's ring drawn always, over a clear background
    // (the renderer draws a range's ring inside its background).
    let mut forced: Vec<(usize, usize, rune::Color, f32)> = Vec::new();
    let mut spans = spans;
    let mut links: HashMap<String, NodeId> = HashMap::new();
    let mut is_ringed = false;
    for l in p.presses.iter().filter(|l| !l.disabled && !l.range.is_empty()) {
        let mut link = Link::new(l.range.clone(), l.key.clone()).role(role(l.role));
        if let Some(label) = &l.label {
            link = link.label(label.clone());
        }
        if let Some(c) = &l.hovered {
            link = link.hover(LinkPaint::new().color(paint::cv(c, dark)));
        }
        if let Some(c) = &l.pressed {
            link = link.pressed(LinkPaint::new().color(paint::cv(c, dark)));
        }
        // Keyboard focus: the ring (focus-visible:ring-*) and nothing else; with no ring the
        // renderer's own default (an underline) would show, so a run with none draws none.
        let focused = match &l.ring {
            Some(r) => LinkPaint::new().bg(rune::Color::TRANSPARENT).ring(paint::cv(&r.2, dark), r.0),
            None => LinkPaint::new().bg(rune::Color::TRANSPARENT),
        };
        link = link.focused(focused);
        is_ringed |= l.ring.is_some() || l.forced_ring.is_some();
        if let Some(r) = &l.forced_ring {
            forced.push((l.range.start, l.range.end, paint::cv(&r.2, dark), r.0));
            let mut s = Span::new(l.range.start, l.range.end);
            s.bg = Some(rune::Color::TRANSPARENT);
            s.bg_pad = LINK_PAD;
            spans.push(s);
        }
        links.insert(l.key.clone(), l.node);
        e = e.link(link);
    }
    e = e.spans(spans);
    // A link that wraps has one ring around its lines, not one a line (T284). Only a paragraph
    // with a ringed link asks: no other text does anything more.
    if is_ringed {
        e = e.ring_one_shape();
    }
    if !styles.is_empty() {
        e = e.span_styles(styles);
    }
    for (a, b, c, w) in forced {
        e = e.span_ring(a, b, c, w);
    }
    if !links.is_empty() {
        let links = Rc::new(links);
        e = e
            // The text's own focus ring is the links' business: the element is focusable only
            // for them.
            .link_menu(false)
            .on_link(move |_h: &mut Host, key: &str, tx: &mut Tx| {
                if let Some(&id) = links.get(key) {
                    let m = tx.mods();
                    emit(Event::Press { id, mods: PressMods { shift: m.shift, cmd: m.cmd, alt: m.alt, count: tx.press_clicks() } });
                }
                tx.live_only();
            });
    }
    for i in &p.icons {
        let size = i.size();
        let c = color(i.look.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::text(dark)));
        let mut child = match &i.glyph {
            Some(g) => rune::icon(icons::drawing(g, i.stroke.unwrap_or(2.0), i.filled), size).color(c),
            None => rune::el(),
        };
        child = child.key(i.key.clone());
        if let Some(l) = &i.label {
            child = child.role("image").label(l.clone());
        }
        e = e.inline(i.at, InlineBox::new(size, size).baseline(i.baseline()), child);
    }
    // A labelled icon is read in its place in the sentence.
    if p.icons.iter().any(|i| i.label.is_some()) {
        e = e.label(p.spoken());
    }
    e
}

fn role(r: Role) -> &'static str {
    r.name()
}

/// The span that draws stretch `s` where its look differs from the paragraph's.
fn span(s: &Stretch, look: &Inherited, font: &TextStyle, dark: bool) -> Option<Span> {
    let l = &s.look;
    let t = l.text_style();
    let mut sp = Span::new(s.range.start, s.range.end);
    let mut any = false;
    if t.weight != font.weight {
        sp.weight = Some(t.weight);
        any = true;
    }
    if t.size != font.size {
        sp.size = Some(t.size);
        any = true;
    }
    if t.italic && !font.italic {
        sp.italic = true;
        any = true;
    }
    if t.mono && !font.mono {
        sp.mono = true;
        any = true;
    }
    let ink = l.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::text(dark));
    if l.color != look.color {
        sp.color = Some(color(ink));
        any = true;
    }
    if l.ul == Some(true) {
        sp.underline = Some(color(ink));
        any = true;
    }
    any.then_some(sp)
}
