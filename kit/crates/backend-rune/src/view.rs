//! The Rune app state (the core's tree plus what only Rune keeps) and the view that turns the
//! tree into Rune elements.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::time::Instant;

use kit_core::NodeId;
use kit_core::props::{Axis, BindTarget};
use kit_core::protocol::{Batch, Event, Kind, listen};
use kit_core::role::Role;
use kit_core::style::{Direction, Env, Inherited, Length, Style, single_line_input_padding};
use kit_core::theme;
use kit_core::tree::{Effect, Tree};
use rune::{Cx, El, Live, Phase, ScrollSpec, Spring, TextEdit, Tx, col, el, row, text, text_input};

use crate::icons;
use crate::live::{Slot, scalar, shared};
use crate::motion;
use crate::overlay;
use kit_core::motion::Curve;
use crate::paint::{self, color, spring};
use crate::{STATS, emit, now_ms};

#[derive(Default)]
pub struct Host {
    pub tree: Tree,
    /// Rune's editor for each text input: the text, caret, selection and composition.
    pub editors: HashMap<NodeId, TextEdit>,
    built: Cell<u64>,
    /// Test stand-in for the desktop's colour-scheme signal (request `appearance`).
    pub dark_override: Option<bool>,
    /// The window is not the active one (the platform's window activation), for `inactive:`.
    pub window_inactive: bool,
    /// States and styles a review tool forces on elements (kit_core::overrides).
    pub overrides: kit_core::overrides::Overrides,
    /// The environment of the last view run, for the review requests.
    pub env: Cell<Option<Env>>,
}

impl Host {
    pub fn apply_batch(&mut self, b: Batch, tx: &mut Tx) -> bool {
        let t0 = Instant::now();
        let n = b.ops.len() as u64;
        let mut changed = false;
        for op in b.ops {
            match self.tree.apply(op) {
                Ok(c) => changed |= c,
                Err(message) => emit(Event::Error { message }),
            }
        }
        for message in self.tree.take_warnings() {
            eprintln!("kit: {message}");
        }
        for fx in self.tree.take_effects() {
            self.effect(fx, tx);
        }
        // Rune animates a commit only when input in the window caused it, or when asked; a
        // batch from the interface is neither, so it says. What then moves is each element's
        // own choice (motion.rs). Unmarked batches stay instant, as Rune treats them.
        if b.animate {
            tx.animated();
        }
        if b.notify {
            let seq = b.seq;
            tx.after_presented(move |_h: &mut Host, _o, _tx: &mut Tx| emit(Event::Presented { seq, ms: now_ms() }));
        }
        let us = t0.elapsed().as_secs_f64() * 1e6;
        let mut s = STATS.lock().unwrap();
        s.batches += 1;
        s.ops += n;
        s.apply_us += us;
        s.last_apply_us = us;
        s.last_ops = n;
        changed
    }

    fn effect(&mut self, fx: Effect, tx: &mut Tx) {
        match fx {
            // Focus the app moves (a list a click selected in, a field a dialog opens on) shows
            // its ring only when the keyboard was the last input, as focus a key moved does: a
            // dialog opened by a click shows none, one opened by Return or Space does (the
            // owner, 2026-12-16: rings come from the keyboard only).
            Effect::Focus(key) => {
                let ring = tx.focus_visible();
                tx.focus(key, ring)
            }
            Effect::Blur => tx.blur(),
            // A scroll asked for by the app jumps, as it did before batches could be animated
            // (`tx.scroll_to` glides in an animated commit).
            Effect::ScrollTo(key, x, y) => tx.scroll_to_with(key, x, y, Spring::NONE),
            // A list that follows its end and was there stays there, at once (no glide).
            Effect::Follow(key, id) => {
                if shared().at_end.get(&id).copied().unwrap_or(true) {
                    tx.scroll_to_bottom_instant(key);
                }
            }
            // A place shown at once, in the frame that draws this batch (a list built already
            // scrolled, or moved with its new rows): a row by its virtual slot's key, centred
            // unless it is already in view.
            Effect::Show(key, id, place) => match place {
                kit_core::props::ScrollPlace::Start => tx.scroll_to_y(key, 0.0),
                kit_core::props::ScrollPlace::End => tx.scroll_to_bottom_instant(key),
                kit_core::props::ScrollPlace::Row(k) => tx.scroll_center_unless_visible_in_instant(key, crate::template::row_key(id, &k)),
                // The smallest move, at once (the renderer's reveal is not animated).
                kit_core::props::ScrollPlace::Visible(k) => tx.scroll_into_view_in(key, crate::template::row_key(id, &k)),
            },
            Effect::InputCreated(id) => {
                if let Some(i) = self.tree.inputs.get(&id) {
                    let mut edit = TextEdit::new(&i.value);
                    edit.set_single_line(!i.multiline);
                    edit.set_secure(i.secure);
                    self.editors.insert(id, edit);
                }
            }
            Effect::InputReplaced(id) => {
                if let (Some(i), Some(e)) = (self.tree.inputs.get(&id), self.editors.get_mut(&id)) {
                    e.replace_text(&i.value);
                }
            }
            Effect::InputConfigured(id) => {
                if let (Some(i), Some(e)) = (self.tree.inputs.get(&id), self.editors.get_mut(&id)) {
                    e.set_secure(i.secure);
                    e.set_single_line(!i.multiline);
                }
            }
            Effect::InputRemoved(id) => {
                self.editors.remove(&id);
            }
            // What is bound to the value follows in this frame, laid out again with no view run
            // (a table's column widths during a resize, bound by every row).
            Effect::Value(name, v) => shared().set_value(&name, v, true),
        }
    }
}

fn role(r: Role) -> &'static str {
    // Rune's role names are ARIA's, as ours are; `image` is `image` there too.
    r.name()
}

fn mix(a: u64, b: u64) -> u64 {
    (a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15)).rotate_left(17).wrapping_mul(0xBF58_476D_1CE4_E5B9)
}

fn curve_hash(c: Option<Curve>) -> u64 {
    match c {
        None => 0,
        Some(Curve::Spring { duration, bounce }) => mix(1 + duration.to_bits() as u64, bounce.to_bits() as u64),
        Some(Curve::Ease { duration, bezier }) => bezier.iter().fold(2 + duration.to_bits() as u64, |h, x| mix(h, x.to_bits() as u64)),
    }
}

/// The curve a node asks for itself, from its props and its style before resolution (enough to
/// tell its siblings what to follow; kit_core::motion::flow).
fn own_curve(n: &kit_core::tree::Node) -> Option<Curve> {
    let p = &n.props;
    let mut st = Style::default();
    for s in [&p.tw, &p.style].into_iter().flatten() {
        st.motion = s.motion.or(st.motion);
    }
    kit_core::motion::own_curve(p, &st)
}

/// Whether a node is marked `group`, from its style before resolution (enough for its
/// neighbours' `adjacent-active:`; a group is not made one by a variant).
fn is_group(n: &kit_core::tree::Node) -> bool {
    [&n.props.tw, &n.props.style].into_iter().flatten().any(|s| s.group == Some(true))
}

/// Whether a node follows its neighbours' press (`adjacent-active:`, in light or dark), from its
/// style before resolution.
fn follows_neighbours(n: &kit_core::tree::Node) -> bool {
    [&n.props.tw, &n.props.style].into_iter().flatten().any(|s| s.adjacent_press.is_some() || s.dark.as_ref().is_some_and(|d| d.adjacent_press.is_some()))
}

/// `flow`: the curve this node's size and place follow when it has none of its own.
pub(crate) fn build(h: &Host, id: NodeId, inh: &Inherited, env: Env, flow: Option<Curve>) -> El {
    // Taken first, so a cached subtree cannot leave it set for the next element.
    let row_root = crate::rows::take_row_root();
    let Some(n) = h.tree.nodes.get(&id) else { return el() };
    // A subtree with no text input and no virtual list is reused while its version, the
    // breakpoint, the appearance, what it inherits and the curve it follows are unchanged. (An
    // input's editor lives outside the tree's versions, so subtrees with inputs are rebuilt.)
    if n.inputs_below == 0 && !matches!(n.kind, Kind::VList | Kind::TList | Kind::Surface) {
        let mut ver = mix(mix(mix(n.ver, env.bucket()), inh.hash()), curve_hash(flow));
        // A surface's popup, cursor and caret are element properties its producer changes
        // outside the tree; any such change invalidates what was built (they are rare).
        ver = mix(ver, crate::surface::revision());
        ver = mix(ver, row_root as u64);
        // An element beside groups starts as their forced press says (a preview's pressed
        // neighbour), which its own version does not see.
        if follows_neighbours(n)
            && let Some(parent) = h.tree.nodes.get(&n.parent)
        {
            for s in crate::group_press::neighbours(&parent.children, id, |s| h.tree.nodes.get(&s).is_some_and(is_group)) {
                ver = mix(ver, h.tree.nodes[&s].props.forced().press as u64 + 1);
            }
        }
        // What the window's own controls take, for the element that holds them (window.rs).
        ver = mix(ver, crate::window::version());
        // Window-relative lengths depend on the exact size, not only on the breakpoint.
        if h.tree.window_relative {
            ver = mix(ver, (env.width.to_bits() as u64) << 32 | env.height.to_bits() as u64);
        }
        // The memo's id becomes the element's key, so it is the node's own key; for a scroll area
        // that draws a scroll bar, the key of the area the bar wraps it in (scroll_bar.rs), so the
        // node's key still names the scrolling element.
        let key = if crate::scroll_bar::wraps(n) { crate::scroll_bar::area_key(&n.key) } else { n.key.clone() };
        rune::memo::memo_with_hash(key, ver, || build_inner(h, id, inh, env, flow, row_root))
    } else {
        build_inner(h, id, inh, env, flow, row_root)
    }
}

/// `row_root`: the element is the root of a list's row (rows::row_root).
fn build_inner(h: &Host, id: NodeId, inh: &Inherited, env: Env, flow: Option<Curve>, row_root: bool) -> El {
    h.built.set(h.built.get() + 1);
    let n = &h.tree.nodes[&id];
    let p = &n.props;
    // An element marked inactive draws itself and its subtree as in an inactive window.
    let env = if p.inactive { Env { inactive: true, ..env } } else { env };
    // tw, then style, resolved for the environment and states, with the forced interaction
    // states (the `force` prop and review requests, joined in the core) painted in.
    let (mut st, forced_ring) = h.overrides.effective_style(&h.tree, id, &env);
    let inh2 = inh.with(&st);
    let ts = inh2.text_style();
    if n.kind == Kind::Input
        && !p.multiline
        && let Some(pad) = single_line_input_padding(&st, &ts)
    {
        st.pt = Some(pad);
        st.pb = Some(pad);
    }
    let dark = env.dark;
    let mut e = match n.kind {
        Kind::View => {
            if st.dir == Some(Direction::Row) { row() } else { col() }
        }
        Kind::Scroll => {
            let s = match (p.horizontal, p.vertical) {
                // Both ways: a trackpad gesture moves its dominant axis, or with `panning="free"`
                // both at once.
                (true, true) => col().scroll_xy().free_pan(p.panning == kit_core::props::Panning::Free),
                (true, false) => row().scroll_x(),
                _ => col().scroll(ScrollSpec::default()),
            };
            let mut s = s.min_h(0.0);
            if p.scroll_value.is_some() || p.listens(listen::SCROLL) {
                let name = p.scroll_value.clone();
                let report = p.listens(listen::SCROLL);
                // Answers the `scroll` request with the top before the first scroll.
                shared().scrolls.entry(id).or_insert([0.0, 0.0]);
                s = s.on_scroll_offset(move |pos| {
                    let mut sh = shared();
                    sh.scrolls.insert(id, pos.offset);
                    if let Some(name) = &name {
                        sh.set_value(name, pos.offset[1], true)
                    }
                    drop(sh);
                    if report {
                        emit(Event::Scroll { id, x: pos.offset[0], y: pos.offset[1] })
                    }
                });
            }
            s
        }
        Kind::VList => {
            let count = p.count.unwrap_or(0);
            let est = p.estimate.unwrap_or(theme::VLIST_DEFAULT_ESTIMATE);
            let inh3 = inh2.clone();
            let range = Cell::new((usize::MAX, usize::MAX));
            let list = col()
                .w_full()
                .growth(rune::GrowthSpec::default())
                // The rows' container lands at once in every commit (D62): without it the renderer's
                // default spring moves the rows when a change of data animates.
                .motion(rune::Spring::NONE)
                .virtual_rows(
                    count,
                    est,
                    move |h: &Host, i| -> Cow<'_, str> { Cow::Owned(crate::rows::key(h, id, i)) },
                    // A row the core lacks is waited for, not drawn empty (D70; rows.rs).
                    move |h: &Host, i| match h.tree.row(id, i) {
                        Some(c) => {
                            crate::rows::built(id, i, false);
                            crate::rows::row_root();
                            build(h, c, &inh3, env, None)
                        }
                        None => crate::rows::missing(h, id, i, count, est, &inh3, env),
                    },
                )
                .virtual_rows_version(n.ver);
            let list = crate::rows::anchoring(list, id);
            let list_key = n.key.clone();
            shared().scrolls.entry(id).or_insert([0.0, 0.0]);
            col()
                .scroll(ScrollSpec::default())
                .min_h(0.0)
                .on_scroll_offset(move |pos| {
                    shared().scrolls.insert(id, pos.offset);
                    crate::rows::scrolled(id, &list_key, pos.offset[1], pos.viewport[1], est, count);
                    let (first, last) = kit_core::bindings::visible_rows(pos.offset[1], pos.viewport[1], est);
                    if range.get() != (first, last) {
                        range.set((first, last));
                        crate::rows::range_sent(id, first, last.min(count));
                        emit(Event::Range { id, first, last: last.min(count) });
                    }
                })
                .child(list)
        }
        Kind::Surface => crate::surface::element(p.source.as_deref().unwrap_or("")),
        Kind::TList => crate::template::list(h, id, n.ver, &n.key, &inh2, env),
        // A text with runs inside: one paragraph (paragraph.rs). Its runs are drawn by it and
        // never built on their own.
        Kind::Text if kit_core::paragraph::Paragraph::is_paragraph(&h.tree, id) => {
            let e = crate::paragraph::element(h, id, &inh2, &ts, env);
            paint::apply_text(e, &st, &inh2, dark)
        }
        Kind::Text | Kind::Raw => {
            let t = p.text.clone().unwrap_or_default();
            let mut e = text(t.clone()).font(paint::text_style(&ts));
            // An underlined text: the underline in its own colour, under all of it.
            if inh2.ul == Some(true) && !t.is_empty() {
                let ink = inh2.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::text(dark));
                e = e.spans(vec![rune::Span::new(0, t.len()).underline(color(ink))]);
            }
            paint::apply_text(e, &st, &inh2, dark)
        }
        Kind::Icon => {
            // The glyph's box is its style's size (the containing control sets it), or the text size.
            let size = match st.w {
                Some(Length::Points(w)) => w,
                _ => ts.size,
            };
            let c = inh2.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::text(dark));
            match &p.glyph {
                Some(g) => rune::icon(icons::drawing(g, p.stroke.unwrap_or(2.0), p.filled), size).color(color(c)),
                None => el().size(size, size),
            }
        }
        Kind::Input => {
            let fallback;
            let edit = match h.editors.get(&id) {
                Some(e) => e,
                None => {
                    fallback = TextEdit::default();
                    &fallback
                }
            };
            let mut e = text_input(edit, paint::text_style(&ts));
            e = paint::apply_text(e, &st, &inh2, dark);
            if let Some(ph) = &p.placeholder {
                let c = match &st.ph {
                    Some(c) => color(c.resolve(dark)),
                    None => color(inh2.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::placeholder_base(dark))).alpha(theme::PLACEHOLDER_ALPHA),
                };
                e = e.placeholder(ph.as_str(), c);
            }
            // The caret every field draws (kit-core's `theme::caret`, from the design tokens); a
            // field's own `caret-*` colour wins over the token's ink.
            let caret = kit_core::theme::caret();
            e = e.caret_style(paint::caret_style(&caret, &ts));
            if let Some(c) = st.caret.as_ref().or(caret.ink.as_ref()) {
                e = e.caret_color(color(c.resolve(dark)))
            }
            if let Some(c) = &st.sel {
                e = e.selection_color(color(c.resolve(dark)))
            }
            if p.secure {
                e = e.secure()
            }
            if !p.multiline {
                e = e.single_line()
            } else if p.return_submits {
                // A compose field: Return submits; Shift+Return or Option+Return starts a line.
                e = e.return_inserts_newline(false)
            } else {
                // A multi-line field: Return starts a new line; Command (Ctrl) + Return submits.
                e = e.return_inserts_newline(true)
            }
            e = e.on_edit_opt(rune::edit_access_opt(move |h: &mut Host| h.editors.get_mut(&id))).on_input_change(move |h: &mut Host, _tx: &mut Tx| {
                let Some(v) = h.editors.get(&id).map(|e| e.text.clone()) else { return };
                if let Some(seq) = h.tree.input_edited(id, &v) {
                    emit(Event::Input { id, v, seq })
                }
            });
            if p.listens(listen::SUBMIT) {
                e = e.on_submit(move |h: &mut Host, tx: &mut Tx| {
                    if let (Some(ed), Some(i)) = (h.editors.get(&id), h.tree.inputs.get(&id)) {
                        emit(Event::Submit { id, v: ed.text.clone(), seq: i.seq })
                    }
                    tx.live_only();
                });
            }
            if p.autofocus {
                e = e.autofocus()
            }
            e
        }
    };
    e = e.key(n.key.clone());
    if p.id.is_some() {
        e = e.test_id(n.key.clone())
    }
    // A multi-line field is drawn as a box that scrolls its text inside (multiline_box): the box
    // takes the element's frame, paint and ring, the field inside it the padding and the text.
    let boxed = (n.kind == Kind::Input && p.multiline).then(|| multiline_split(&st));
    match &boxed {
        Some((_, inner)) => e = paint::apply(e, inner, dark).w_full().no_focus_ring(),
        None => e = paint::apply(e, &st, dark),
    }
    // A window's own bar (window.rs): what moves the window, and where its controls go.
    if p.moves_window {
        e = crate::window::mover(e)
    }
    if let Some(c) = p.window_controls {
        e = crate::window::holder(e, id, c.start)
    }
    if let Some(r) = forced_ring.as_ref().filter(|_| boxed.is_none()) {
        // A preview of keyboard focus: the ring drawn as the focus ring is, but always.
        e = e.outline(r.0, r.1, paint::cv(&r.2, dark))
    }
    let mut plan = kit_core::motion::plan(p, &st, flow);
    if row_root {
        // A list's row appears and leaves at once, whatever its classes ask (D62, docs/lists.md).
        plan.enter = None;
        plan.exit = None;
    }
    if boxed.is_some() {
        // The box moves and appears as the element asks; the field inside it only follows the
        // element's own curve for its paint.
        e = motion::apply(e, &kit_core::motion::Plan { change: plan.change, ..Default::default() }, false);
    } else {
        e = motion::apply(e, &plan, p.matched.is_some());
    }
    if let Some(m) = &p.matched {
        e = e.matched(m.clone())
    }
    // UI-thread bindings
    if let Some(binds) = &p.bind {
        let mut sh = shared();
        let mut off: Option<Live<[f32; 2]>> = None;
        for b in binds {
            let k = (id, b.target);
            let cur = sh.values.get(&b.src).copied().unwrap_or(0.0);
            let slot = match sh.targets.get(&k) {
                Some((old, slot)) if old == b => slot.clone(),
                _ => {
                    let slot = if matches!(b.target, BindTarget::X | BindTarget::Y) { Slot::Offset(sh.offset(id)) } else { Slot::Scalar(Live::new(scalar(b, cur))) };
                    sh.targets.insert(k, (b.clone(), slot.clone()));
                    slot
                }
            };
            let smooth = spring(theme::BIND_SMOOTHING);
            match (&slot, b.target) {
                (Slot::Scalar(l), BindTarget::Opacity) => e = e.live_opacity(l.smooth(smooth)),
                (Slot::Scalar(l), BindTarget::Scale) => e = e.live_scale(l.smooth(smooth)),
                (Slot::Scalar(l), BindTarget::Rotate) => e = e.live_rotation(l.smooth(smooth)),
                (Slot::Scalar(l), BindTarget::Blur) => e = e.live_blur(l.smooth(smooth)),
                // A size follows its source exactly: it is laid out again in the frame, with
                // what is drawn beside it (a slider's fill and its knob, docs/drags.md).
                (Slot::Scalar(l), BindTarget::W) => e = e.live_width(l),
                (Slot::Scalar(l), BindTarget::H) => e = e.live_height(l),
                (Slot::Offset(l), _) => off = Some(l.clone()),
                _ => {}
            }
        }
        drop(sh);
        if p.drag.is_none()
            && p.follow.is_none()
            && let Some(l) = off
        {
            e = e.live_offset(l.smooth(spring(theme::BIND_SMOOTHING)))
        }
    }
    if let Some(d) = &p.drag {
        let live = shared().offset(id);
        let back = d.spring.map(|[a, b]| (a, b)).unwrap_or(theme::DRAG_RETURN_SPRING);
        e = e.live_offset(live.smooth(spring(back)));
        let axis = d.axis;
        let name = d.value.clone();
        e = e.on_drag(move |_h: &mut Host, g: &mut rune::Drag, tx: &mut Tx| {
            let (dx, dy) = (if axis == Axis::Y { 0.0 } else { g.dx }, if axis == Axis::X { 0.0 } else { g.dy });
            let mut sh = shared();
            match g.phase {
                Phase::Down | Phase::Move => {
                    live.snap([dx, dy]);
                    if let Some(n) = &name {
                        sh.set_value(n, if axis == Axis::Y { dy } else { dx }, true)
                    }
                }
                Phase::Up => {
                    live.set([0.0, 0.0]);
                    if let Some(n) = &name {
                        sh.set_value(n, 0.0, false)
                    }
                }
            }
            tx.live_only();
        });
    }
    // An element that follows a drag is drawn at its offset from the interface thread
    // (follow.rs); it, its parent and the elements that track the pointer publish their drawn
    // rectangles, read at a press.
    if let Some(f) = &p.follow
        && p.drag.is_none()
    {
        e = crate::follow::element(e, id, &n.key, f, n.parent);
    }
    let parent_of_follower = n.children.iter().any(|c| h.tree.nodes.get(c).is_some_and(|c| c.props.follow.is_some()));
    if p.listens(listen::MEASURE) || p.measure || p.follow.is_some() || parent_of_follower || p.listens(listen::TRACK) {
        let live = shared().rects.entry(id).or_insert_with(|| Live::new([0.0; 4])).clone();
        e = e.drawn_rect_into(&live);
    }
    // Semantics and events
    if let Some(r) = p.role {
        e = e.role(role(r))
    }
    if let Some(l) = &p.label {
        e = e.label(l.clone())
    }
    if p.mixed {
        e = e.checked_mixed()
    } else if let Some(c) = p.checked {
        e = e.checked(c)
    }
    if p.disabled {
        e = e.disabled(true)
    }
    if let Some(kind) = p.popup.as_deref() {
        e = e
            .has_popup(match kind {
                "listbox" => rune::HasPopup::Listbox,
                "dialog" => rune::HasPopup::Dialog,
                "tree" => rune::HasPopup::Tree,
                "grid" => rune::HasPopup::Grid,
                _ => rune::HasPopup::Menu,
            })
            .expanded(p.expanded == Some(true))
    } else if let Some(x) = p.expanded {
        // Collapsed is reported as such; an element that does not expand reports neither.
        e = e.expanded(x)
    }
    if p.invalid {
        e = e.invalid(true)
    }
    if let Some(s) = p.sort {
        e = e.sorted(Some(s == kit_core::props::SortDirection::Ascending))
    }
    if p.multiselectable {
        e = e.multiselectable(true)
    }
    // A list box's chosen option, a selected tab or toolbar button (the selectable roles).
    // An option reports selected or not (Rune otherwise reads an option it cannot focus as a group).
    if p.selected || p.role == Some(kit_core::role::Role::Option) {
        e = e.a11y_selected(p.selected)
    }
    if p.default_action {
        e = e.default_button()
    }
    // Escape presses the cancel button, unless an open popup or a field uses Escape first.
    if p.cancel_action && p.listens(listen::PRESS) && !p.disabled {
        e = e.on_escape(move |_h: &mut Host, tx: &mut Tx| {
            emit(Event::Press { id, mods: Default::default() });
            tx.live_only();
        });
    }
    if p.focus_group {
        e = e.focus_group();
        if p.focus_follows {
            e = e.focus_follows()
        } else {
            e = e.no_focus_follows()
        }
    }
    if let Some(keys) = p.keys.clone().filter(|k| !k.is_empty())
        && p.listens(listen::KEY)
    {
        // A text field handles keys such as Escape itself; its own `keys` come first.
        let handler = move |_h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
            let Some(key) = key_name(&k.key) else { return false };
            // `*` stands for any character typed (type-to-select in a menu or a list).
            let typed = matches!(&k.key, rune::Key::Text(t) if !t.trim().is_empty()) && !k.mods.cmd && !k.mods.ctrl;
            if !keys.iter().any(|x| *x == key || (x == "*" && typed)) {
                return false;
            }
            emit(Event::KeyDown { id, key, shift: k.mods.shift, cmd: k.mods.cmd, alt: k.mods.alt, ctrl: k.mods.ctrl });
            tx.live_only();
            true
        };
        e = if n.kind == Kind::Input { e.on_key_preview(handler) } else { e.on_key(handler) };
    }
    if let Some(f) = p.focusable {
        e = e.focusable(f)
    }
    // The pointer's shape over the element and while a press on it is held (the renderer keeps
    // the pressed element's shape for the whole drag): the platform's own on macOS.
    if let Some(c) = p.cursor {
        e = e.cursor(crate::surface::cursor(c))
    }
    if p.listens(listen::PRESS) {
        // Classic macOS: Return belongs to the window's default button whatever has focus, and
        // Space presses the focused control. Only a link, a menu item or a list option takes
        // Return itself (a field with a submit handler and multi-line text decide in the field).
        if matches!(p.role, Some(Role::Link | Role::MenuItem | Role::Option)) {
            e = e.press_on_return()
        }
        // Pressable things are Tab stops unless the app says otherwise (`focusable: false`: the
        // window controls, a field's clear button; still pressed by pointer and assistive
        // technology).
        if p.focusable != Some(false) {
            e = e.focusable(true)
        }
        e = e.on_press(move |_h: &mut Host, tx: &mut Tx| {
            let m = tx.mods();
            emit(Event::Press { id, mods: kit_core::protocol::PressMods { shift: m.shift, cmd: m.cmd, alt: m.alt, count: tx.press_clicks() } });
            tx.live_only();
        });
    }
    if p.listens(listen::DOUBLE_PRESS) {
        e = e.on_double_press(move |_h: &mut Host, tx: &mut Tx| {
            emit(Event::DoublePress { id });
            tx.live_only();
        });
    }
    if p.listens(listen::FOCUS) {
        e = e.on_focus_change(move |_h: &mut Host, on: bool, _tx: &mut Tx| emit(Event::Focus { id, on }));
    }
    if p.listens(listen::HOVER) {
        e = e.on_hover_change(move |_h: &mut Host, on: bool, tx: &mut Tx| {
            emit(Event::Hover { id, on });
            tx.live_only();
        });
    }
    if p.listens(listen::ZOOM) {
        // Rune's magnify covers trackpad and touchscreen pinches and Control with the wheel.
        e = e.on_magnify(move |_h: &mut Host, m: rune::MagnifyEvent, tx: &mut Tx| {
            let phase = match m.phase {
                rune::GesturePhase::Began => "begin",
                rune::GesturePhase::Ended => "end",
                _ => "change",
            };
            emit(Event::Zoom { id, scale: 1.0 + m.delta, x: m.x, y: m.y, phase, wheel: m.wheel });
            tx.live_only();
            true
        });
    }
    if p.listens(listen::CONTEXT) {
        e = e.on_secondary_press(move |_h: &mut Host, at: rune::PointerPress, tx: &mut Tx| {
            emit(Event::Context { id, x: at.x, y: at.y });
            tx.live_only();
        });
    }
    let follower = if p.listens(listen::TRACK) { crate::follow::ancestor(&h.tree, id) } else { None };
    e = crate::range::range_control(e, id, p, follower);
    e = crate::pointer::pointer_moves(e, id, p);
    // `group-active:`: this element's fill and border while a group around it is pressed
    // (group_press.rs).
    if let Some(g) = st.group_press.as_ref() {
        let pair = |rest: Option<&kit_core::style::ColorValue>, pressed: Option<&kit_core::style::ColorValue>| {
            pressed.map(|c| (rest.map(|r| paint::cv(r, dark)).unwrap_or(rune::Color::TRANSPARENT), paint::cv(c, dark)))
        };
        let fill = pair(st.fill.as_ref(), g.fill.as_ref());
        let border = pair(st.bc.as_ref(), g.bc.as_ref());
        if fill.is_some() || border.is_some() {
            e = crate::group_press::member(e, id, fill, border, p.forced().press);
        }
    }
    // `adjacent-active:`: this element's fill and border while the group just before or just
    // after it among its parent's children is pressed (group_press.rs).
    if let Some(a) = st.adjacent_press.as_ref() {
        let pair = |rest: Option<&kit_core::style::ColorValue>, pressed: Option<&kit_core::style::ColorValue>| {
            pressed.map(|c| (rest.map(|r| paint::cv(r, dark)).unwrap_or(rune::Color::TRANSPARENT), paint::cv(c, dark)))
        };
        let fill = pair(st.fill.as_ref(), a.fill.as_ref());
        let border = pair(st.bc.as_ref(), a.bc.as_ref());
        if (fill.is_some() || border.is_some())
            && let Some(parent) = h.tree.nodes.get(&n.parent)
        {
            let groups: Vec<_> = crate::group_press::neighbours(&parent.children, id, |s| h.tree.nodes.get(&s).is_some_and(is_group))
                .into_iter()
                .map(|s| (s, h.tree.nodes[&s].props.forced().press))
                .collect();
            e = crate::group_press::adjacent(e, id, &groups, fill, border, p.forced().press);
        }
    }
    // `group-focus-visible:`: this element's ring while a group around it has keyboard focus
    // (group_focus.rs).
    if let Some(r) = st.group_focus_visible.as_ref().and_then(|g| g.ring.as_ref()) {
        e = crate::group_focus::member(e, r.0, r.1, paint::cv(&r.2, dark));
    }
    // Shown only with the row around it hovered or keyboard-focused, or only without.
    if let Some(r) = p.reveal {
        e = crate::group_focus::reveal(e, r);
    }
    let group = st.group == Some(true);
    if group {
        e = crate::group_press::group(e, id);
    }
    if matches!(n.kind, Kind::View | Kind::Scroll) {
        let flow = kit_core::motion::flow(&plan, n.children.iter().map(|c| h.tree.nodes.get(c).and_then(own_curve)));
        if group {
            crate::group_press::enter(id, p.forced().press);
            crate::group_focus::enter(&n.key, p.forced().focus, p.focusable == Some(true), p.selected);
        }
        for &c in &n.children {
            e = child(h, e, c, &inh2, env, flow)
        }
        if group {
            crate::group_press::leave();
            crate::group_focus::leave();
        }
    }
    // A scrolling element whose content fits can still stretch under a drag (bounce-always-*);
    // the virtual lists' element is their scroller too.
    if matches!(n.kind, Kind::Scroll | Kind::VList | Kind::TList) {
        if st.bounce_x == Some(true) {
            e = e.always_bounce_x(true)
        }
        if st.bounce_y == Some(true) {
            e = e.always_bounce_y(true)
        }
        // Its content fades toward each end as it asks (scroll-fade-*), before the bar wraps it.
        if let Some(f) = kit_core::scroll_fade::ScrollFade::of(&st) {
            e = crate::scroll_fade::apply(e, &f)
        }
    }
    // Every scrolling element draws the overlay scroll bar unless it says not to; the wrapper
    // takes the element's outer size and place, so it comes last.
    if crate::scroll_bar::wraps(n) {
        e = if n.kind == Kind::Scroll && p.horizontal && p.vertical {
            crate::scroll_bar::attach_xy(e, dark, &st)
        } else {
            crate::scroll_bar::attach(e, dark, n.kind == Kind::Scroll && p.horizontal, &st)
        }
    }
    if let Some((outer, _)) = boxed {
        e = multiline_box(e, &n.key, &outer, forced_ring, &plan, p.matched.is_some(), dark)
    }
    e
}

/// A multi-line field's style, split between its box and the field inside it. The box keeps
/// the frame (size and its bounds, place, margins), the paint (fill, corners, border, shadow,
/// opacity) and the interaction states; the field takes the padding, with the border's widths
/// added since the box's border takes no room (`multiline_box`), and the box's least height, so
/// that at its fewest lines the field fills the box: the field's bounds are the box's, as a
/// single-line field's are.
fn multiline_split(st: &Style) -> (Style, Style) {
    let mut outer = st.clone();
    let bw = st.bws.unwrap_or([st.bw.unwrap_or(0.0); 4]);
    let inner = Style {
        pt: Some(st.pt.unwrap_or(0.0) + bw[0]),
        pr: Some(st.pr.unwrap_or(0.0) + bw[1]),
        pb: Some(st.pb.unwrap_or(0.0) + bw[2]),
        pl: Some(st.pl.unwrap_or(0.0) + bw[3]),
        min_h: st.min_h,
        ..Style::default()
    };
    (outer.pt, outer.pr, outer.pb, outer.pl) = (None, None, None, None);
    (outer, inner)
}

/// The box a multi-line field is drawn in: a scroll viewport as tall as the field's text,
/// between its least and greatest heights, clipping the text to the box and scrolling it inside
/// once the text is taller. The renderer keeps the caret's line in view in this viewport in the
/// frame of each edit; a text input alone neither clips nor scrolls its lines.
///
/// The border is drawn over the box's edge without taking room (`paint::apply_border`), so the
/// field inside spans the whole box and reports the box's bounds; the field's padding includes
/// the border's width. The ring of `focus:` and `focus-visible:` shows while the field inside
/// has focus.
fn multiline_box(field: El, key: &str, st: &Style, forced_ring: Option<kit_core::style::Ring>, plan: &kit_core::motion::Plan, matched: bool, dark: bool) -> El {
    let mut st = st.clone();
    let focus_ring = st.focus.as_mut().and_then(|f| f.ring.take());
    let visible_ring = st.focus_visible.as_mut().and_then(|f| f.ring.take());
    let mut b = col().key(format!("{key}/box")).scroll(ScrollSpec::default());
    b = paint::apply_border(b, &st, dark, false);
    if let Some(r) = focus_ring {
        b = b.focus_within_ring(r.0, r.1, paint::cv(&r.2, dark))
    } else if let Some(r) = visible_ring {
        b = b.focus_visible_within_ring(r.0, r.1, paint::cv(&r.2, dark))
    }
    if let Some(r) = forced_ring {
        b = b.outline(r.0, r.1, paint::cv(&r.2, dark))
    }
    motion::apply(b, plan, matched).child(field)
}

/// Adds node `c` to `parent`: in place, or as an overlay in the window's overlay layer.
fn child(h: &Host, parent: El, c: NodeId, inh: &Inherited, env: Env, flow: Option<Curve>) -> El {
    let built = build(h, c, inh, env, flow);
    match h.tree.nodes.get(&c).and_then(|n| n.props.overlay.as_ref()) {
        Some(o) => overlay::attach(parent, built, o, c),
        None => parent.child(built),
    }
}

pub fn view(h: &Host, cx: &mut Cx<Host>) -> El {
    let t0 = Instant::now();
    h.built.set(0);
    let (width, height) = cx.window_size();
    let env = Env { dark: h.dark_override.unwrap_or_else(|| cx.system_dark()), inactive: h.window_inactive, width, height };
    // Read here, so the view runs again when it changes (rare: a client connects or leaves).
    crate::ASSISTIVE.store(cx.a11y_active(), std::sync::atomic::Ordering::Relaxed);
    h.env.set(Some(env));
    crate::window::before_build(cx);
    let inh = Inherited::default();
    // The window's background lands at once when the appearance changes (motion.rs).
    let mut root = col().key("kit-root").w_full().h_full().min_h(0.0).fill(color(theme::window_background(env.dark))).motion(Spring::NONE)
        // The window's activation: `inactive:` styles follow it, with no JavaScript render.
        .on_window_focus(|h: &mut Host, focused: bool, _tx: &mut Tx| h.window_inactive = !focused);
    let flow = kit_core::motion::flow(&Default::default(), h.tree.root.iter().map(|c| h.tree.nodes.get(c).and_then(own_curve)));
    for &c in &h.tree.root {
        root = child(h, root, c, &inh, env, flow)
    }
    // The overlay layer, above the content (overlay.rs); the busy layer above both.
    root = root.child(overlay::layer());
    if crate::busy::shown() {
        root = root.child(crate::busy::layer(env.dark));
    }
    crate::window::after_build(h, cx);
    let us = t0.elapsed().as_secs_f64() * 1e6;
    let mut s = STATS.lock().unwrap();
    s.views += 1;
    s.view_us += us;
    s.built += h.built.get();
    s.last_view_us = us;
    s.last_built = h.built.get();
    root
}

/// Keys no focused element used go to the client as window-level shortcuts (`Event::Key`).
/// The key is not consumed, so the renderer's own default (scrolling on Page Down) still runs.
pub fn on_key(_h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx) -> bool {
    let Some(key) = key_name(&k.key) else { return false };
    emit(Event::Key { key, shift: k.mods.shift, cmd: k.mods.cmd, alt: k.mods.alt, ctrl: k.mods.ctrl });
    tx.live_only();
    false
}

/// Our name for a key (docs/protocol.md, `key`), or `None` for keys we do not name.
fn key_name(k: &rune::Key) -> Option<String> {
    use rune::Key;
    Some(match k {
        Key::Text(t) => t.clone(),
        Key::Command(c) => c.to_string(),
        Key::Up => "ArrowUp".into(),
        Key::Down => "ArrowDown".into(),
        Key::Left => "ArrowLeft".into(),
        Key::Right => "ArrowRight".into(),
        Key::Enter => "Enter".into(),
        Key::Escape => "Escape".into(),
        Key::Tab => "Tab".into(),
        Key::Backspace => "Backspace".into(),
        Key::Delete => "Delete".into(),
        Key::Home => "Home".into(),
        Key::End => "End".into(),
        Key::PageUp => "PageUp".into(),
        Key::PageDown => "PageDown".into(),
        _ => return None,
    })
}

pub fn poll(_h: &mut Host, _now: f64, _tx: &mut Tx) -> bool {
    false
}
