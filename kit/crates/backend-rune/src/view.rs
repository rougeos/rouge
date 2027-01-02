//! The view that turns the core's tree into Rune elements. The app state it reads is in host.rs.

use std::borrow::Cow;
use std::time::Instant;

use kit_core::NodeId;
use kit_core::props::{Axis, BindTarget};
use kit_core::protocol::{Event, Kind, PressMods, listen};
use kit_core::role::Role;
use kit_core::style::{Direction, Env, Inherited, Length, Style, single_line_input_padding};
use kit_core::theme;
use kit_core::tree::{Node, Tree};
use rune::{Cx, El, Live, Phase, ScrollSpec, Spring, TextEdit, Tx, col, el, row, text, text_input};

use crate::icons;
use crate::live::{Slot, scalar, shared};
use crate::material::Ground;
use crate::motion;
use crate::overlay;
use kit_core::motion::Curve;
use crate::paint::{self, color, spring};
use crate::{STATS, emit};
use crate::field_edits::Off;

pub use crate::host::Host;
pub use crate::keys::on_key;
use crate::keys::key_name;
use crate::multiline::{multiline_box, multiline_split};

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
pub(crate) fn own_curve(n: &kit_core::tree::Node) -> Option<Curve> {
    let p = &n.props;
    let mut st = Style::default();
    for s in [&p.tw, &p.style].into_iter().flatten() {
        st.motion = s.motion.or(st.motion);
    }
    kit_core::motion::own_curve(p, &st)
}

/// Whether the press being told is the one that a group whose choice follows the focus makes as an
/// arrow key, Home or End moves in it.
fn is_by_arrow(tx: &Tx) -> bool {
    use rune::PhysicalKeyCode as Code;
    matches!(tx.physical_key(), Some(Code::ArrowLeft | Code::ArrowRight | Code::ArrowUp | Code::ArrowDown | Code::Home | Code::End))
}

/// What is told of a press beside its element: the keys held with it, its place in a run of quick presses
/// (`presses`, 0 for a key and for assistive technology), and whether it came too early (signals.rs).
pub(crate) fn press_mods(h: &Host, tx: &Tx, presses: u32) -> PressMods {
    let m = tx.mods();
    // A shell surface is no window that a press brings forward.
    let activating = crate::signals::is_activating(tx) && !crate::shell::active();
    PressMods { shift: m.shift, cmd: m.cmd, alt: m.alt, count: presses, early: crate::signals::early(h, tx, presses), activating, began: crate::signals::began(h, tx, presses), repeat: tx.key_repeat(), arrow: is_by_arrow(tx) }
}

/// The environment a node resolves in and the curve its size and place follow, as `build` works
/// them out on its way down to it.
pub(crate) fn way_down(h: &Host, id: NodeId, mut env: Env) -> (Env, Option<Curve>) {
    let tree = h.tree();
    let follow = |plan: &kit_core::motion::Plan, children: &[NodeId]| kit_core::motion::flow(plan, children.iter().map(|c| tree.nodes.get(c).and_then(|n| own_curve(n))));
    let (mut above, mut at) = (Vec::new(), id);
    while let Some(n) = tree.nodes.get(&at) {
        above.push((at, n));
        at = n.parent;
    }
    let top: Vec<NodeId> = tree.drawn_in(h.root).collect();
    let mut flow = follow(&Default::default(), &top);
    while let Some((at, n)) = above.pop() {
        env = env.within(&n.props);
        if at != id {
            let (st, _) = h.overrides().effective_style(&tree, at, &env);
            flow = follow(&kit_core::motion::plan(&n.props, &st, flow), &n.children);
        }
    }
    (env, flow)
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

/// The key of the member of focus group `group` that is chosen: a selected node, or a checked
/// radio (another checked node, such as a switch among a group's tiles, is on, not chosen).
/// The members of a focus group inside it are that group's.
fn chosen_member(tree: &kit_core::tree::Tree, group: NodeId) -> Option<String> {
    tree.nodes.get(&group)?.children.iter().find_map(|id| {
        let n = tree.nodes.get(id)?;
        if n.props.selected || (n.props.role == Some(Role::Radio) && n.props.checked == Some(true)) {
            return Some(n.key.clone());
        }
        if n.props.focus_group { None } else { chosen_member(tree, *id) }
    })
}

/// `flow`: the curve this node's size and place follow when it has none of its own.
pub(crate) fn build(h: &Host, id: NodeId, inh: &Inherited, env: Env, flow: Option<Curve>) -> El {
    // Taken first, so a cached subtree cannot leave it set for the next element.
    let row_root = crate::rows::take_row_root();
    let tree = h.tree();
    let Some(n) = tree.nodes.get(&id) else { return el() };
    // A subtree with no text input and no virtual list is reused while its version, the
    // breakpoint, the appearance, what it inherits and the curve it follows are unchanged. (An
    // input's editor lives outside the tree's versions, so subtrees with inputs are rebuilt.)
    if n.inputs_below == 0 && !matches!(n.kind, Kind::VList | Kind::TList | Kind::Surface | Kind::Terminal) {
        let mut ver = mix(mix(mix(n.ver, env.bucket()), inh.hash()), curve_hash(flow));
        // A surface's popup, cursor and caret are element properties its producer changes
        // outside the tree; any such change invalidates what was built (they are rare).
        ver = mix(ver, crate::surface::revision());
        // A terminal's screen changes outside the tree too.
        ver = mix(ver, crate::terminal::revision());
        // A scene element is an effect slot or its plain form, by whether scenes are drawn (scene.rs).
        ver = mix(ver, crate::scene::revision());
        // A zoomed content's box is laid out again (zoom_view.rs).
        ver = mix(ver, crate::zoom_view::revision());
        // A picture settled or was asked for again (image.rs).
        ver = mix(ver, crate::image::revision());
        // A list's rows are being dragged (reorder.rs).
        ver = mix(ver, crate::reorder::revision());
        // What was drawn unseen under Reduce Motion has been let in (motion_reduced.rs).
        ver = mix(ver, crate::motion_reduced::revision(h));
        // Something in it landed in a frame that moves (at_once.rs).
        ver = mix(ver, crate::at_once::version(h, id));
        ver = mix(ver, row_root as u64);
        // What keeps the keyboard while it is switched off changes with no change of the tree: it,
        // what is around it and what is switched off with it are built again (field_edits.rs).
        ver = mix(ver, h.keyboard_mark(id));
        // What a menu in a popup paints (popups.rs, `blur_behind`).
        #[cfg(feature = "overlay-surfaces")]
        {
            ver = mix(ver, crate::popups::is_blurred() as u64);
        }
        // An element beside groups starts as their forced press says (a preview's pressed
        // neighbour), which its own version does not see.
        if follows_neighbours(n)
            && let Some(parent) = tree.nodes.get(&n.parent)
        {
            for s in crate::group_press::neighbours(&parent.children, id, |s| tree.nodes.get(&s).is_some_and(|n| is_group(n))) {
                ver = mix(ver, tree.nodes[&s].props.forced().press as u64 + 1);
            }
        }
        // Whether a dialog is told as modal is said by what it stands on.
        if n.props.role == Some(Role::Dialog) {
            ver = mix(ver, tree.is_dialog_ground(n.parent) as u64);
        }
        // What was left out of the window's shape is wanted in it now (shape.rs).
        ver = mix(ver, crate::shape::generation(h.slot));
        // What stands around a scrolling element inside (corners.rs).
        ver = mix(ver, crate::corners::hash());
        // What the window's own controls take, for the element that holds them (window.rs).
        ver = mix(ver, crate::window::version(h.slot));
        // Window-relative lengths depend on the exact size, not only on the breakpoint.
        if tree.window_relative {
            ver = mix(ver, (env.width.to_bits() as u64) << 32 | env.height.to_bits() as u64);
        }
        // The memo's id becomes the element's key, so it is the node's own key; for a scroll area
        // that draws a scroll bar, the key of the area the bar wraps it in (scroll_bar.rs), so the
        // node's key still names the scrolling element.
        let key = if crate::scroll_bar::wraps(n) {
            crate::scroll_bar::area_key(&n.key)
        } else if n.kind == Kind::Scroll && n.props.end_strips.is_some() {
            // And for a menu's list, the key of what masks its ends (`mask_ends`).
            format!("{}-ends", n.key)
        } else {
            n.key.clone()
        };
        rune::memo::memo_with_hash(key, ver, || build_inner(h, id, inh, env, flow, row_root))
    } else {
        build_inner(h, id, inh, env, flow, row_root)
    }
}

/// Whether node `id` is a default button, and whether Return can press it now: it takes a press and
/// is not switched off or inert. What the renderer is told and what a popup asks (popups.rs), so
/// that the two cannot differ.
pub(crate) fn default_button(h: &Host, id: NodeId, p: &kit_core::props::Props) -> Option<bool> {
    p.default_action.then(|| p.listens(listen::PRESS) && !p.inert && matches!(h.off(id), Off::No))
}

/// `row_root`: the element is the root of a list's row (rows::row_root).
fn build_inner(h: &Host, id: NodeId, inh: &Inherited, env: Env, flow: Option<Curve>, row_root: bool) -> El {
    h.built.set(h.built.get() + 1);
    let tree = h.tree();
    let n = &tree.nodes[&id];
    let p = &n.props;
    // An element marked inactive draws itself and its subtree as in an inactive window, and one
    // that names an appearance in it (overlays opened from inside included: they are built here).
    let env = env.within(p);
    // tw, then style, resolved for the environment and states, with the forced interaction
    // states (the `force` prop and review requests, joined in the core) painted in.
    let (mut st, forced_ring) = h.overrides().effective_style(&tree, id, &env);
    let off = h.off(id);
    // What keeps the keyboard while it is switched off (field_edits.rs): no ring, no look of a
    // hover or a press.
    let is_kept = h.field_edits.kept == Some(id);
    if is_kept {
        (st.hover, st.press, st.focus, st.focus_visible, st.group_focus_visible) = (None, None, None, None, None);
    }
    let inh2 = inh.with(&st);
    let ts = inh2.text_style();
    // A box that clips its children and casts a shadow holds them in a box of their own (clip_box.rs).
    let held = (n.kind == Kind::View).then(|| crate::clip_box::split(&mut st)).flatten();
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
        // A window's content fills it.
        Kind::Window => {
            let e = if st.dir == Some(Direction::Row) { row() } else { col() };
            e.w_full().h_full().min_h(0.0)
        }
        Kind::ShellSurface => crate::shell::element(id, p.shell.as_ref(), st.dir == Some(Direction::Row)),
        Kind::Image => crate::image::element(id, &n.key, p.image.as_ref(), p.ev, st.dir == Some(Direction::Row), st.radius.unwrap_or(0.0)),
        Kind::Scroll => {
            let s = match (p.horizontal, p.vertical) {
                // Both ways: a trackpad gesture moves its dominant axis, or with `panning="free"`
                // both at once.
                (true, true) => col().scroll_xy().free_pan(p.panning == kit_core::props::Panning::Free),
                (true, false) => row().scroll_x(),
                _ => col().scroll(ScrollSpec::default()),
            };
            let mut s = reports_scroll(s.min_h(0.0), id, p);
            if let Some(strip) = p.end_strips {
                // A menu's list: nothing bounces or goes on to what is under it, and a row brought
                // into view stands clear of the arrows' room (`mask_ends`).
                s = s.overscroll_behavior(rune::OverscrollBehavior::None).scroll_margin(strip);
                // At rest both ends stand on a whole row.
                let snap = rune::ScrollSnapType::Mandatory(rune::ScrollSnapAxis::Y);
                s = s.scroll_snap_type(snap).scroll_padding_sides([strip, 0.0, strip, 0.0]);
            }
            s
        }
        Kind::VList => {
            let count = p.count.unwrap_or(0);
            let est = p.estimate.unwrap_or(theme::VLIST_DEFAULT_ESTIMATE);
            let inh3 = inh2.clone();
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
                    move |h: &Host, i| {
                        let row = h.tree().row(id, i);
                        match row {
                            Some(c) => {
                                crate::rows::built(id, i, false);
                                crate::rows::row_root();
                                build(h, c, &inh3, env, None)
                            }
                            None => crate::rows::missing(h, id, i, count, est, &inh3, env),
                        }
                    },
                )
                // The list's own id too: a list made anew at the same element has other keys.
                .virtual_rows_version((id, tree.row_keys_version(id)));
            let list = crate::rows::anchoring(list, id);
            let list_key = n.key.clone();
            shared().scrolls.entry(id).or_insert([0.0, 0.0]);
            col()
                .scroll(ScrollSpec::default())
                .min_h(0.0)
                .on_scroll_offset(move |pos| {
                    shared().scrolls.insert(id, pos.offset);
                    crate::rows::scrolled(id, &list_key, pos.offset[1], pos.viewport[1], est, None, count);
                    crate::rows::report_range(id, pos.offset[1], pos.viewport[1], est, None, count);
                })
                .child(list)
        }
        Kind::Surface => crate::surface::element(id, &n.key, p.source.as_deref().unwrap_or(""), st.bws.unwrap_or([st.bw.unwrap_or(0.0); 4]), h.program.overlays.borrow().is_any_open()),
        Kind::Terminal => crate::terminal::element(id, &n.key, p.source.as_deref().unwrap_or(""), p.text_size, env.dark, h.scale.get(), h.window_in_use),
        Kind::Scene => crate::scene::element(id, p.scene.as_deref(), p.params.as_ref(), p.shape.as_deref()),
        Kind::TList => crate::template::list(h, id, n.ver, &n.key, st.pl.unwrap_or(0.0) + st.pr.unwrap_or(0.0), &inh2, env),
        // A text with runs inside: one paragraph (paragraph.rs). Its runs are drawn by it and
        // never built on their own.
        Kind::Text if kit_core::paragraph::Paragraph::is_paragraph(&tree, id) => {
            let e = crate::paragraph::element(h, id, &inh2, &ts, env);
            paint::apply_text(e, &st, &inh2, dark)
        }
        Kind::Text | Kind::Raw => {
            // A recovery key is drawn from the framework's own store, which the tree does not have
            // (kit_core::recovery_keys), and is not selected, whatever its classes say.
            let t = match p.recovery_key {
                Some(key) => {
                    st.select = None;
                    kit_core::recovery_keys::text(key).map_or_else(String::new, |k| k.as_str().to_owned())
                }
                None => p.text.clone().unwrap_or_default(),
            };
            crate::script_fonts::prepare(&t);
            let mut e = text(t.clone()).font(paint::text_style(&ts));
            // An underlined text: the underline in its own colour, under all of it.
            if inh2.ul == Some(true) && !t.is_empty() {
                let ink = inh2.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::text(dark));
                e = e.spans(vec![rune::Span::new(0, t.len()).underline(color(ink))]);
            }
            if p.recovery_key.is_some() {
                // A screen reader says it letter by letter, in its groups.
                e = e.label(kit_core::recovery_keys::spelled(&t).to_string()).description(kit_core::recovery_keys::MARK.to_owned());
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
            if let Some(share) = st.arc {
                let stroke = p.stroke.unwrap_or(2.0);
                crate::arc::element(id, share, &mut st, size, stroke, color(c))
            } else {
            crate::arc::saw_icon(id, &st);
            match &p.glyph {
                Some(g) => rune::icon(icons::drawing(g, p.stroke.unwrap_or(2.0), p.filled), size).color(color(c)),
                // No glyph: its room alone. A reader is told nothing of it: VoiceOver reads a row by the
                // first thing in it, and said nothing for a sidebar's row without an icon.
                None => el().size(size, size).role(role(Role::None)),
            }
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
            // A secure field draws dots, but one that shows its letters.
            if !p.secure || p.revealed {
                crate::script_fonts::prepare(&edit.text);
            }
            // What an input method is composing is drawn before it is part of the text.
            if let Some((composed, _)) = edit.preedit() {
                crate::script_fonts::prepare(composed);
            }
            let style = if p.document { crate::document::text_style(&ts, edit.text.is_empty()) } else { paint::text_style(&ts) };
            let mut e = text_input(edit, style);
            e = paint::apply_text(e, &st, &inh2, dark);
            if p.document {
                let ink = color(inh2.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(theme::text(dark)));
                e = e
                    .rich_style(crate::document::rich_style(style.size, ink, dark))
                    .on_input_press(move |h: &mut Host, press: &rune::InputPress, _tx: &mut Tx| press.task().is_some_and(|line| h.press_task(id, line)))
                    .on_input_copy(move |h: &mut Host, _is_cut, _tx: &mut Tx| h.copied_document(id));
            }
            if let Some(ph) = &p.placeholder {
                crate::script_fonts::prepare(ph);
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
                e = e.secure();
                // The editor hears of a change after the tree does, and a frame may be drawn between the
                // two: where the tree says dots, none draws letters.
                if !p.revealed {
                    e = e.revealed(false)
                }
            }
            // Spelling: only when asked, and never in a secure field (the core's rule, T317).
            // `Correct` also corrects a slip when its word ends (autocorrect.rs; T343, D216).
            let spelling = p.effective_spelling();
            if spelling != kit_core::props::Spelling::Off {
                e = e.spellcheck(true)
            }
            if let Some(edit) = h.editors.get(&id) {
                crate::autocorrect::set_correcting(edit.model_id(), spelling == kit_core::props::Spelling::Correct);
            }
            // A word wider than a text area is cut where its line ends, as in a wrapping text: it
            // ran past the edge, where it could not be read.
            if p.multiline {
                e = e.wrap_anywhere()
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
            // The renderer moves the focus itself on Control+Tab, by the order Tab goes in.
            if p.inserts_tab {
                e = e.tab_inserts(true)
            }
            e = e.on_edit_opt(rune::edit_access_opt(move |h: &mut Host| h.editors.get_mut(&id))).on_input_change(move |h: &mut Host, _tx: &mut Tx| h.tell_text(id));
            if p.password.is_some() {
                e = e.on_input_paste(move |h: &mut Host, content, _tx| !crate::password::admits(h, id, content.text()));
            }
            if p.listens(listen::SUBMIT) {
                e = e.on_submit(move |h: &mut Host, tx: &mut Tx| {
                    let told = h.tree().inputs.get(&id).map(|i| (i.seq, i.document.then(|| i.value.clone())));
                    if let (Some(ed), Some((seq, document))) = (h.editors.get(&id), told) {
                        let v = if h.is_password(id) { String::new() } else { document.unwrap_or_else(|| ed.text.clone()) };
                        emit(Event::Submit { id, v, seq, early: crate::signals::early(h, tx, 0) })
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
    // An element a scene takes the shape of: its instances carry a mark the scene finds.
    if let Some(mark) = crate::scene::shape_mark(&n.key) {
        e = e.mark(mark);
    }
    if p.id.is_some() {
        e = e.test_id(n.key.clone())
    }
    // A multi-line field is drawn as a box that scrolls its text inside (multiline_box): the box
    // takes the element's frame, paint and ring, the field inside it the padding and the text.
    let boxed = (n.kind == Kind::Input && p.multiline).then(|| multiline_split(&st));
    // The window's material where our compositor paints its background (material.rs): its shadow is
    // kept out from under it, as its own background would.
    if p.is_window_material && env.material_filled {
        st.fill = None;
        if st.shadow.is_some() {
            e = e.shadow_outside();
        }
    }
    match &boxed {
        Some((_, inner)) => e = paint::apply(e, inner, dark).w_full().no_focus_ring(),
        None if n.kind == Kind::Image => e = crate::image::paint(e, &st, dark),
        None => e = paint::apply(e, &st, dark),
    }
    // `select-text` on an element that holds texts: its selectable texts are one selection, as the
    // paragraphs of a page are (T2575). On a text it makes that text selectable (paint::apply_text).
    if n.kind == Kind::View && st.select == Some(true) {
        e = e.selection_group(true)
    }
    // What a surface shows has a focus of its own (a web page its caret and links), so it draws no
    // ring that the app did not give it: the renderer's default went around the whole page.
    if matches!(n.kind, Kind::Surface | Kind::Terminal) && st.focus.is_none() && st.focus_visible.is_none() {
        e = e.no_focus_ring()
    }
    // A window's own bar (window.rs): what moves the window, and where its controls go.
    if p.moves_window {
        e = crate::window::mover(e)
    }
    // In a shell surface whose pointer is by regions: this box takes the pointer (shell.rs).
    if p.takes_pointer {
        e = e.hit()
    }
    // A panel beside the work: only an element with a press of its own stops one (`hit` alone does
    // not), and a press on what takes no focus would otherwise clear it.
    if p.floating_panel {
        e = e.hit().focusable(false).preserve_focus_on_press(true).on_press(|_h: &mut Host, tx: &mut Tx| tx.live_only())
    }
    if let Some(c) = p.window_controls {
        e = crate::window::holder(e, h.slot, id, c.start)
    }
    if p.needs_window_controls {
        e = crate::window::with_controls(e, h.slot)
    }
    // Its part in the window's shape on our compositor (shape.rs): what moves the window, what
    // keeps its presses there, where the controls go.
    let bar = crate::scroll_bar::wraps(n).then_some(p.horizontal && !p.vertical);
    e = crate::shape::element(e, h, n, id, &st, bar);
    // The window's content, whose size the window may first be shown at (content_size.rs).
    e = crate::content_size::element(e, n, id, h.slot);
    if let Some(r) = forced_ring.as_ref().filter(|_| boxed.is_none()) {
        // A preview of keyboard focus: the ring drawn as the focus ring is, but always.
        e = e.outline(r.0, r.1, paint::cv(&r.2, dark))
    }
    let mut plan = kit_core::motion::plan(p, &st, flow).with_text_size(inh2.size.unwrap_or(kit_core::style::DEFAULT_TEXT_SIZE));
    plan = crate::at_once::plan(h, id, plan);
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
    e = crate::motion_reduced::element(h, id, &st, &plan, e);
    e = crate::at_once::element(h, id, e);
    if let Some(m) = &p.matched {
        e = e.matched(m.clone())
    }
    // Its part in the material of its window or shell surface on our compositor (material.rs).
    e = crate::material::element(e, h.slot, n, id, plan.layout.is_none() && p.matched.is_none());
    #[cfg(target_os = "linux")]
    {
        e = crate::window_pictures::element(e, h.slot, n, id, plan.layout.is_none() && p.matched.is_none());
    }
    // A password field stays out of captures (capture.rs).
    e = crate::capture::element(e, h.slot, n, id);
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
                    // A new binding starts at its source's current value, as if it had been there
                    // when the source last moved: an element bound to a value set before it was
                    // built is drawn there from its first frame, not at its place and then moved.
                    let slot = if matches!(b.target, BindTarget::X | BindTarget::Y) {
                        let l = sh.offset(id);
                        if sh.values.contains_key(&b.src) {
                            let out = kit_core::bindings::interpolate(b, cur);
                            let c = l.get();
                            l.snap(if b.target == BindTarget::X { [out, c[1]] } else { [c[0], out] });
                        }
                        Slot::Offset(l)
                    } else {
                        Slot::Scalar(Live::new(scalar(b, cur)))
                    };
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
            && p.draggable.is_none()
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
    // An element that the user drags is drawn at its offset from the interface thread
    // (draggable.rs); it, its parent and its handle publish their drawn rectangles, read at a
    // press.
    if p.draggable.is_some()
        && let Some(offset) = crate::draggable::built(h.slot, id, n.parent)
    {
        e = e.live_offset(&offset);
    }
    if p.inert {
        e = e.inert();
    }
    let is_parent_of_dragged = n.children.iter().any(|c| tree.nodes.get(c).is_some_and(|c| c.props.draggable.is_some()));
    if p.listens(listen::MEASURE) || p.measure || p.zoomable.is_some() || p.draggable.is_some() || is_parent_of_dragged || p.handle_of.is_some() {
        let live = shared().rects.entry(id).or_insert_with(|| Live::new([0.0; 4])).clone();
        e = e.drawn_rect_into(&live);
    }
    if p.follows_size {
        e = crate::view_size::followed(e, n, id, h.slot);
    }
    // Semantics and events
    // On macOS a select's list is told as a menu, its chosen option as the item with the check, and
    // any other list as an outline, whose rows say their label alone.
    let told = if cfg!(target_os = "macos") { tree.mac_role(id) } else { p.role };
    let is_menu_choice = told == Some(Role::MenuItem) && p.role == Some(Role::Option);
    // The renderer tells a modal box without a role as a dialog: what a dialog stands on would be a
    // second one around it, without a name. It is left out, and the dialog is told as modal instead.
    if tree.is_dialog_ground(id) {
        e = e.role(role(Role::None))
    } else if let Some(r) = told {
        e = e.role(role(r))
    }
    if p.role == Some(Role::Dialog) && tree.is_dialog_ground(n.parent) {
        e = e.a11y_modal()
    }
    if p.assistive_hidden || (cfg!(target_os = "macos") && tree.is_in_mac_row(id)) {
        e = e.a11y_hidden()
    }
    if let Some(l) = &p.label {
        e = e.label(l.clone())
    }
    // A recovery key's description is the framework's own mark, which nothing takes the place of.
    if let Some(d) = &p.description
        && p.recovery_key.is_none()
    {
        e = e.description(d.clone())
    }
    if p.mixed {
        e = e.checked_mixed()
    } else if let Some(c) = p.checked.or(is_menu_choice.then_some(p.selected)) {
        e = e.checked(c)
    }
    match off {
        Off::No => {}
        Off::Fully => e = e.disabled(true),
        Off::Around => e = e.aria_disabled(true),
    }
    if is_kept {
        // The renderer's own ring, which an element that asks for none has too.
        e = e.no_focus_ring()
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
            // A menu is about what has the focus: a press on what opens it leaves the focus there.
            .preserve_focus_on_press(kind == "menu")
            .expanded(p.expanded == Some(true))
    } else if let Some(x) = p.expanded {
        // Collapsed is reported as such; an element that does not expand reports neither.
        e = e.expanded(x)
    }
    if let Some(key) = &p.active_descendant {
        e = e.active_descendant(key.as_str())
    }
    if p.reader_focus {
        e = e.a11y_focused()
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
    // So does what a press only selects, a table's row.
    if !is_menu_choice && (p.selected || p.press_selects || p.role == Some(Role::Option)) {
        e = e.a11y_selected(p.selected)
    }
    // The renderer turns a client's request to take an element out of the selection into a press,
    // which here would select it alone. With no press offered the request is refused. The pointer's
    // press stays, and so do the named actions, and its menu (T2195).
    if p.press_selects && p.selected {
        e = e.a11y_actions(&[rune::a11y::Action::ShowContextMenu])
    }
    // Asked for here, answered by the element around that refuses, which says why.
    let refusal = tree.refusal_around(id);
    let is_refused = refusal.is_some();
    if is_refused && (n.takes_focus() || p.listens(listen::PRESS)) {
        e = e.a11y_actions(&[rune::a11y::Action::Click, rune::a11y::Action::Focus])
    }
    // An overlay is drawn in a layer of its own, where what is asked does not reach the element around it.
    if let Some(words) = p.assistive_refusal.as_ref().or(refusal.filter(|_| p.overlay.is_some())).cloned() {
        e = e.on_a11y_action(move |h: &mut Host, _, _, tx: &mut Tx| {
            // What it has heard: a frame late at most, and only the sentence hangs on it.
            let words = if h.window_in_use { &words.with_keyboard } else { &words.without };
            tx.announce(words.clone(), rune::LiveRegion::Assertive);
            tx.live_only();
            true
        });
    }
    for (n, name) in p.actions.iter().enumerate().filter(|_| !is_refused).filter_map(|(n, name)| Some((n, name.as_ref()?))) {
        e = e.a11y_action(n.to_string(), name.clone(), move |h: &mut Host, tx: &mut Tx| {
            emit(Event::Action { id, n, early: crate::signals::early(h, tx, 0) });
            tx.live_only();
        });
    }
    if default_button(h, id, p).is_some() {
        e = e.default_button()
    }
    if let Some(seconds) = p.press_hold {
        e = e.press_hold(seconds)
    }
    // Escape presses the cancel button, unless an open popup or a field uses Escape first.
    if p.cancel_action && p.listens(listen::PRESS) && !p.disabled {
        e = e.on_escape(move |h: &mut Host, tx: &mut Tx| {
            emit(Event::Press { id, mods: PressMods { early: crate::signals::early(h, tx, 0), began: crate::signals::key_began(tx), repeat: tx.key_repeat(), ..Default::default() } });
            tx.live_only();
        });
    }
    if p.focus_group {
        e = e.focus_group();
        // Where Tab enters. Not `focus_selected` on the chosen member: in a group whose choice
        // follows the focus, the renderer moves the focus back to the member so marked, and an
        // arrow key pressed before the app has answered the one before it would be lost (T915).
        if let Some(key) = chosen_member(&h.tree(), id) {
            e = e.focus_group_active(key)
        }
        if p.focus_follows {
            e = e.focus_follows()
        } else {
            e = e.no_focus_follows()
        }
    }
    let keys = p.keys.clone().filter(|k| !k.is_empty() && p.listens(listen::KEY));
    let is_password = n.kind == Kind::Input && p.password.is_some();
    if is_kept {
        // Nothing typed reaches this element, what is around it, the default button or the window.
        let swallow = |_: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
            tx.live_only();
            !crate::field_edits::passes_on(k)
        };
        e = if n.kind == Kind::Input { e.on_key_preview(swallow) } else { e.on_key(swallow) };
    } else if keys.is_some() || is_password {
        let keys = keys.unwrap_or_default();
        // A text field handles keys such as Escape itself; its own `keys` come first.
        let handler = move |h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
            if is_password && crate::password::on_key(h, id, k) {
                tx.live_only();
                return true;
            }
            if (is_password || crate::password::has_keyboard(h)) && !crate::password::may_tell(k) {
                return false;
            }
            let Some(key) = key_name(k) else { return false };
            // `*` stands for any character typed (type-to-select in a menu or a list).
            let typed = matches!(&k.key, rune::Key::Text(t) if !t.trim().is_empty()) && !k.mods.cmd && !k.mods.ctrl && !k.mods.logo;
            // A chord the element does not name goes on to the window (`claims_key`).
            if !kit_core::props::claims_key(&keys, &key, k.mods.cmd, k.mods.ctrl, typed) {
                return false;
            }
            let early = crate::signals::early(h, tx, 0);
            emit(Event::KeyDown { id, key, shift: k.mods.shift, cmd: k.mods.cmd, alt: k.mods.alt, ctrl: k.mods.ctrl, repeat: tx.key_repeat(), early, began: crate::signals::key_began(tx) });
            tx.live_only();
            true
        };
        e = if n.kind == Kind::Input { e.on_key_preview(handler) } else { e.on_key(handler) };
    }
    // Pressable things are Tab stops unless the app says otherwise (the core's rule, which
    // `focusFirst` answers by).
    if let Some(f) = p.focusable() {
        e = e.focusable(f)
    }
    if is_kept {
        e = e.focusable(true)
    }
    // The pointer's shape over the element and while a press on it is held (the renderer keeps
    // the pressed element's shape for the whole drag): the platform's own on macOS. An element
    // that names none has the nearest ancestor's, by the renderer's own rule.
    if let Some(c) = st.cursor {
        e = e.cursor(crate::surface::cursor(c))
    }
    if p.listens(listen::PRESS) {
        // Classic macOS: Return belongs to the window's default button whatever has focus, and
        // Space presses the focused control. Only a link, a menu item or a list option takes
        // Return itself (a field with a submit handler and multi-line text decide in the field).
        if matches!(p.role, Some(Role::Link | Role::MenuItem | Role::Option)) {
            e = e.press_on_return()
        }
        e = e.on_press(move |h: &mut Host, tx: &mut Tx| {
            emit(Event::Press { id, mods: press_mods(h, tx, tx.press_clicks()) });
            tx.live_only();
        });
    }
    if p.listens(listen::DOUBLE_PRESS) {
        e = e.on_double_press(move |h: &mut Host, tx: &mut Tx| {
            emit(Event::DoublePress { id, early: crate::signals::early(h, tx, 2) });
            tx.live_only();
        });
    }
    // A press held still for half a second, the renderer's own time, with at most 4 pt of movement
    // from a mouse. The press ends there, so nothing else follows when it lifts, and a scroll under
    // it ends both.
    if p.listens(listen::LONG_PRESS) {
        e = e.on_long_press(move |h: &mut Host, _at, tx: &mut Tx| {
            emit(Event::LongPress { id, mods: press_mods(h, tx, 1) });
            tx.live_only();
        });
    }
    // A field that corrects starts autocorrect's loads at its first focus (autocorrect.rs).
    let is_correcting = n.kind == Kind::Input && p.effective_spelling() == kit_core::props::Spelling::Correct;
    let listens_focus = p.listens(listen::FOCUS);
    // A modifier pressed by itself is no key press: it is heard as hardware input, by what has the focus.
    // (No focus handler beside it: one that asks for the host panics in the runtime a popup is measured in.)
    if p.listens(listen::ALT_KEY) {
        e = e.on_physical_input(move |_: &mut Host, input: &rune::PhysicalInput, tx: &mut Tx| {
            let held = match input {
                rune::PhysicalInput::Modifiers(mods) => mods.alt,
                rune::PhysicalInput::FocusLost => false,
                rune::PhysicalInput::Key { .. } => return false,
            };
            emit(Event::AltKey { id, held });
            tx.live_only();
            false
        });
    }
    // An input's initial selection is spent at its first focus, however it comes (host.rs, T639).
    let selects_initially = n.kind == Kind::Input && p.initial_selection.is_some();
    if listens_focus || n.kind == Kind::Input || is_kept {
        e = e.on_focus_change(move |h: &mut Host, on: bool, tx: &mut Tx| {
            #[cfg(feature = "overlay-surfaces")]
            if !crate::popups::is_focus_told(h, id, false, on) {
                return;
            }
            h.focus_moved(tx);
            // Once the keyboard has left it, it is switched off as any other.
            if !on && h.field_edits.kept == Some(id) {
                h.field_edits.kept = None;
            }
            if on && selects_initially {
                h.initial_selections.remove(&id);
            }
            if on && is_correcting {
                crate::autocorrect::focused();
            }
            if listens_focus {
                emit(Event::Focus { id, on, keyboard: on && tx.focus_visible() })
            }
        });
    }
    // A field that asks for the focus may be out of sight in a dialog that scrolls: the renderer
    // brings what Tab reaches into view, but not what a modal opens on (T860).
    let is_dialog = p.overlay.as_ref().is_some_and(|o| o.modal && o.anchor.is_none() && o.at.is_none());
    let listens_within = p.listens(listen::FOCUS_WITHIN);
    let is_menu = crate::field_edits::takes_focus(p);
    if is_menu {
        // The first menu has the focus for its submenus, which take none: a press in one leaves it there.
        e = e.preserve_focus_on_press(true);
    }
    if listens_within || is_dialog || is_menu {
        e = e.on_focus_within_change(move |h: &mut Host, on: bool, tx: &mut Tx| {
            #[cfg(feature = "overlay-surfaces")]
            if !crate::popups::is_focus_told(h, id, true, on) {
                return;
            }
            if is_menu {
                h.focus_moved(tx);
            }
            if on
                && is_dialog
                && let Some(key) = tx.focused().map(str::to_string)
                && h.tree().find_key_in(h.root, &key).is_some_and(|id| h.tree().nodes[&id].props.autofocus)
            {
                tx.scroll_into_view(key);
            }
            if listens_within {
                emit(Event::FocusWithin { id, on })
            }
        });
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
            if !crate::signals::is_secondary_taken(tx, [at.x, at.y]) {
                emit(Event::Context { id, x: at.x, y: at.y });
            }
            tx.live_only();
        });
    }
    if !p.disabled {
        e = crate::carried::offered(e, id, p);
        e = crate::carried::taken(e, id, p);
    }
    e = crate::range::range_control(e, id, p);
    e = crate::swipe::swiped(e, id, p);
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
            && let Some(parent) = tree.nodes.get(&n.parent)
        {
            let groups: Vec<_> = crate::group_press::neighbours(&parent.children, id, |s| tree.nodes.get(&s).is_some_and(|n| is_group(n)))
                .into_iter()
                .map(|s| (s, tree.nodes[&s].props.forced().press))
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
    // What such a list comes to rest on: any of its rows and headings.
    if p.role != Some(Role::Separator) && tree.nodes.get(&n.parent).is_some_and(|p| p.props.end_strips.is_some()) {
        e = e.scroll_snap_align(rune::ScrollSnapAlign::Start);
    }
    if matches!(n.kind, Kind::View | Kind::Scroll | Kind::ShellSurface | Kind::Window | Kind::Image) {
        let flow = kit_core::motion::flow(&plan, n.children.iter().map(|c| tree.nodes.get(c).and_then(|n| crate::at_once::curve(h, *c, n))));
        if group {
            crate::group_press::enter(id, p.forced().press);
            crate::group_focus::enter(&n.key, p.forced().focus, p.focusable == Some(true), p.selected);
        }
        let mark = crate::corners::mark();
        crate::corners::enter(&tree, n, &st);
        if let Some(is) = p.zoomable.as_ref().filter(|_| n.kind == Kind::Scroll) {
            let content = crate::zoom_view::content(id, n, is);
            let content = n.children.iter().fold(content, |e, &c| {
                crate::corners::reach(c);
                child(h, e, c, &inh2, env, flow)
            });
            e = crate::zoom_view::view(e, id, content);
        } else {
            let mut holder = held.map(|st| crate::clip_box::holder(&n.key, &st, flow, dark));
            for &c in &n.children {
                crate::corners::reach(c);
                // What opens over the window is placed against the element, not against its holder.
                let is_overlay = tree.nodes.get(&c).is_some_and(|n| n.props.overlay.is_some());
                match holder.take_if(|_| !is_overlay) {
                    Some(inside) => holder = Some(child(h, inside, c, &inh2, env, flow)),
                    None => e = child(h, e, c, &inh2, env, flow),
                }
            }
            if let Some(holder) = holder {
                e = e.child(holder)
            }
        }
        crate::corners::leave(mark);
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
        // What is brought into view keeps the content's padding in sight, as it keeps clear of
        // the fade: the larger of the two. The renderer takes one number for all four edges, and
        // no more of it than the element leaves room for.
        let fade = kit_core::scroll_fade::ScrollFade::of(&st).map_or(0.0, |f| f.clearance());
        let room = fade.max(content_padding(h, n, &st, env));
        if room > 0.0 {
            e = e.scroll_margin(room)
        }
    } else if let Some(f) = kit_core::edge_fade::EdgeFade::of(&st) {
        // Any other element's content fades toward the edges it asks (edge-fade-*): a soft clip
        // of what it contains (a text's glyphs, a box's children).
        e = crate::edge_fade::apply(e, &f)
    }
    // Every scrolling element draws the overlay scroll bar unless it says not to; the wrapper
    // takes the element's outer size and place, so it comes last.
    if crate::scroll_bar::wraps(n) {
        e = if n.kind == Kind::Scroll && p.horizontal && p.vertical {
            crate::scroll_bar::attach_xy(e, &n.key, dark, &st)
        } else {
            crate::scroll_bar::attach(e, &n.key, dark, n.kind == Kind::Scroll && p.horizontal, &st)
        };
        if p.zoomable.is_some() && n.kind == Kind::Scroll {
            e = crate::zoom_view::follow_drawn(e, id);
        }
        e = motion::presence_timing(e, &plan)
    }
    if n.kind == Kind::TList {
        e = crate::template::draggable_rows(h, e, crate::scroll_bar::wraps(n), id, &inh2, env);
    }
    if let Some((outer, _)) = boxed {
        let scroller = multiline_box(e, &n.key, &outer, forced_ring, &plan, p.matched.is_some(), dark).children(crate::place::finder(h, id, &n.key));
        e = reports_scroll(crate::at_once::element(h, id, scroller), id, p);
        // The box is what scrolls, so the bar goes around it, as around a scroll area: after what
        // the box itself is given, which the bar's wrapper does not take. A press on the bar
        // leaves the field its focus, caret and selection.
        if !p.no_scroll_bar {
            e = crate::scroll_bar::attach(e, &crate::multiline::box_key(&n.key), dark, false, &st).preserve_focus_on_press(true);
            e = motion::presence_timing(e, &plan)
        }
    }
    // The press that brings a window forward moves no caret, drops no selection and destroys
    // nothing (D213); the renderer keeps it from all of those, on this element and inside it. What a
    // surface does with a press is not ours to know, so it gets none (surface.rs).
    let is_text = matches!(n.kind, Kind::Text | Kind::Raw) && st.select == Some(true);
    if (matches!(n.kind, Kind::Input | Kind::Surface | Kind::Terminal) || is_text || p.is_destructive) && !crate::shell::active() {
        e = e.waits_on_activating_press(true)
    }
    if n.kind == Kind::Scroll
        && let Some(strip) = p.end_strips
    {
        e = mask_ends(e, id, strip)
    }
    e
}


/// The most padding at an end of what scrolling element `n` scrolls, along the ways it scrolls:
/// its own `st`, and that of the one element that holds its content, if one does.
fn content_padding(h: &Host, n: &kit_core::tree::Node, st: &kit_core::style::Style, env: Env) -> f32 {
    let tree = h.tree();
    let is_sideways = n.kind == Kind::Scroll && n.props.horizontal;
    let is_down = !is_sideways || n.props.vertical;
    let most = |st: &kit_core::style::Style| {
        let down = if is_down { [st.pt, st.pb] } else { [None, None] };
        let across = if is_sideways { [st.pl, st.pr] } else { [None, None] };
        down.into_iter().chain(across).flatten().fold(0.0, f32::max)
    };
    let held = match n.children[..] {
        [only] => tree.nodes.get(&only).map_or(0.0, |c| most(&h.overrides().effective_style(&tree, only, &env.within(&c.props)).0)),
        _ => 0.0,
    };
    most(st) + held
}

/// A menu's list with its ends masked: at an end with more, the rows in the arrow's room, `strip`
/// points from the list's edge, are erased, so that the menu's own material is what is under the
/// arrow. Each mask is that room's size in every frame and comes in by its opacity alone, as the
/// arrow does (`reports_scroll`). Not the renderer's scroll fade: a hard-edged one has no partial
/// strength, it hid more than a row and a half until the list was a row from the end.
fn mask_ends(list: El, id: NodeId, strip: f32) -> El {
    let [above, below] = shared().erasers(id);
    // The static opacity is the Live's own: the renderer draws a new binding at the element's
    // static value until the source next changes, and an end's may not (a popup's top, at 0).
    let eraser = |opacity: &Live<f32>, top: Option<f32>, bottom: Option<f32>| {
        let e = el().pin(Some(0.0), top, Some(0.0), bottom).h(strip).fill(rune::Color::srgba_u8(0, 0, 0, 255));
        e.blend_mode(rune::BlendMode::DstOut).opacity(opacity.get()).live_opacity(opacity).inert()
    };
    // The list and its masks are drawn together and then over the menu, or the masks would erase
    // the menu's ground with the rows. A layer's own opacity is what asks for that here; one that
    // rounds to whole is drawn without it. A screen reader is told nothing of it: the rows stay the
    // menu's own (T535).
    let group = col().role(role(Role::None)).shrink().min_h(0.0).layer_opacity(0.999).child(list);
    group.child(eraser(&above, Some(0.0), None)).child(eraser(&below, None, Some(0.0)))
}

/// A scrolling element whose offset the app follows: told as it scrolls (`onScroll`), published as
/// a shared value (`scroll_value`), and kept for the `scroll` request.
fn reports_scroll(e: El, id: NodeId, p: &kit_core::props::Props) -> El {
    let report = p.listens(listen::SCROLL);
    let strip = p.end_strips;
    if p.scroll_value.is_none() && !report {
        return e;
    }
    let name = p.scroll_value.clone();
    // Answers the `scroll` request with the top before the first scroll.
    shared().scrolls.entry(id).or_insert([0.0, 0.0]);
    e.on_scroll_offset(move |pos| {
        let mut sh = shared();
        let was = sh.scrolls.insert(id, pos.offset);
        // A menu's list says nothing until it moves. A press is held while the app has an event to
        // answer, so one sent as a menu opens lets a press beside the menu arrive after the menu
        // has closed, on what was under it.
        let is_moved = strip.is_none() || (sh.strips.contains_key(&id) && was != Some(pos.offset));
        if let Some(name) = &name {
            sh.set_value(name, pos.offset[1], true);
            if let Some(strip) = strip {
                let [above, below] = sh.erasers(id);
                above.snap((pos.offset[1] / strip).clamp(0.0, 1.0));
                below.snap(((pos.max[1] - pos.offset[1]) / strip).clamp(0.0, 1.0));
                sh.strips.insert(id, name.clone());
                sh.set_value(&format!("{name}.above"), pos.offset[1], true);
                sh.set_value(&format!("{name}.below"), pos.max[1] - pos.offset[1], true);
            }
        }
        drop(sh);
        if report && is_moved {
            emit(Event::Scroll { id, x: pos.offset[0], y: pos.offset[1] })
        }
    })
}

/// After a frame was drawn: the recovery keys that it shows whole count as read from here on
/// (kit_core::recovery_keys). Asked of what the frame's own elements showed, so a key that its element was
/// only given since does not, and neither does one that is cut, scrolled or clipped in any part.
pub(crate) fn keys_drawn(rt: &rune::Runtime<Host>) {
    if !kit_core::recovery_keys::any_undrawn() {
        return;
    }
    for e in rt.elements() {
        let Some(shown) = &e.text else { continue };
        if !e.exiting && e.opacity * e.layer_opacity > 0.0 && is_whole(&e) {
            kit_core::recovery_keys::drawn(shown);
        }
    }
}

/// Whether all of the element's box is inside its clips, and all of its text inside the box. A number that
/// is none says no.
fn is_whole(e: &rune::ElementInfo) -> bool {
    // Half a point, for what layout and clips round apart.
    const SLACK: f32 = 0.5;
    let [x, y, w, h] = e.rect;
    let [vx, vy, vw, vh] = e.visible;
    let [left, top, right, bottom] = e.inset;
    w >= 1.0
        && h >= 1.0
        && vx <= x + SLACK
        && vy <= y + SLACK
        && vx + vw >= x + w - SLACK
        && vy + vh >= y + h - SLACK
        && !e.text_cut
        && e.text_size.is_some_and(|[tw, th]| tw <= w - left - right + SLACK && th <= h - top - bottom + SLACK)
}

/// Adds node `c` to `parent`: in place, or as an overlay in the window's overlay layer.
fn child(h: &Host, parent: El, c: NodeId, inh: &Inherited, env: Env, flow: Option<Curve>) -> El {
    let tree = h.tree();
    let node = tree.nodes.get(&c);
    let overlay = node.and_then(|n| n.props.overlay.as_ref());
    // The overlays inside this one (a submenu in its menu) know what they are inside.
    #[cfg(feature = "overlay-surfaces")]
    crate::popups::enter(h, c, overlay, &env);
    let mark = crate::corners::mark();
    if overlay.is_some() {
        crate::corners::cut();
    }
    let built = build(h, c, inh, env, flow);
    crate::corners::leave(mark);
    #[cfg(feature = "overlay-surfaces")]
    crate::popups::leave(overlay);
    match overlay {
        Some(o) => {
            let place = h.program.overlays.borrow().place(c);
            // A menu or a select's list is never longer than the window leaves it; what is in it
            // then scrolls. In a surface of its own the screen is its room instead (popups.rs).
            let list = node
                .filter(|n| matches!(n.props.role, Some(Role::Menu | Role::ListBox)))
                .map(|n| (env.height - 2.0 * o.margin, list_step(&tree, n)));
            overlay::attach(parent, built, o, c, h.field_under(c), place, node.is_some_and(|n| n.props.listens(listen::DISMISS)), list)
        }
        None => parent.child(built),
    }
}

/// What a menu or a select's list keeps above and below its rows (`py-1`, menuList.tsx).
const LIST_EDGE: f32 = 4.0;

/// The heights the menu `menu` may be shortened to, `[fixed, step]`: its padding and its border,
/// and whole rows. Its scroll area, a child's child, says the height of a row by the strip it
/// keeps at an end. A scroll area a point short of its rows is one no key's reveal lands in: the
/// renderer then takes the snap point at the far end.
fn list_step(tree: &Tree, menu: &Node) -> [f32; 2] {
    let frames = menu.children.iter().filter_map(|c| tree.nodes.get(c));
    let strip = frames.flat_map(|frame| &frame.children).find_map(|c| tree.nodes.get(c)?.props.end_strips);
    // The hairline (`border-hairline`, half a point) is laid out as whole pixels, one at least.
    let pixel = crate::zoom_view::pixel();
    let border = (0.5 / pixel).round().max(1.0) * pixel;
    strip.map_or([0.0; 2], |row| [2.0 * (LIST_EDGE + border), row])
}

/// Adds to `parent` what the root this state draws holds (`Tree::drawn_in`).
fn content(h: &Host, mut parent: El, env: Env) -> El {
    let tree = h.tree();
    let inh = Inherited::default();
    let flow = kit_core::motion::flow(&Default::default(), tree.drawn_in(h.root).map(|c| tree.nodes.get(&c).and_then(|n| crate::at_once::curve(h, c, n))));
    for c in tree.drawn_in(h.root) {
        parent = child(h, parent, c, &inh, env, flow)
    }
    parent
}

pub fn view(h: &Host, cx: &mut Cx<Host>) -> El {
    // Before the time of the view is counted: the app may answer here (docs/threads.md).
    crate::display_scale::seen(h, cx.env().scale);
    crate::zoom_view::at_scale(cx.env().scale);
    let t0 = Instant::now();
    h.built.set(0);
    crate::accent::before_view(h);
    // A test's stand-in for the system's reduced-motion setting (inspect `reduced_motion`): the
    // renderer then drops travel and keeps a short fade, as it does for the real setting.
    if let Some(on) = h.program.reduced_motion_override.get() {
        cx.reduced_motion(on);
    }
    // A button with a label of its own still has its other words read: a select's value, the text
    // of a row. Upstream drops them unless a view asks, on every run.
    cx.labelled_buttons_keep_text();
    let (width, height) = cx.window_size();
    if h.root != kit_core::NOWHERE {
        crate::live::shared().windows.insert(h.root, [width, height]);
    }
    if !crate::shell::active() {
        crate::resized::seen(h.slot, cx, (width, height));
        crate::app_size::seen(h.slot, cx);
    }
    let mut env = Env {
        dark: h.program.dark_override.get().unwrap_or_else(|| cx.system_dark()),
        inactive: h.window_inactive,
        translucent: false,
        material_filled: false,
        width,
        height,
    };
    // What our compositor draws of its material, and where the window's own background goes.
    let ground = crate::material::before_build(h, cx, &mut env);
    crate::capture::before_build(h, &env);
    #[cfg(target_os = "linux")]
    crate::window_pictures::before_build(h, cx, &env);
    // The checks' own clock (inspect `motion_scale`, T2600): every motion of the window, and the
    // waits before one, take 1 / scale times as long.
    // Said at every run: the renderer keeps the last value it was given.
    #[cfg(feature = "test-hooks")]
    cx.time_scale(h.program.motion_scale.get().unwrap_or(1.0));
    // Read here, so the view runs again when it changes.
    crate::paint::set_reduced_motion(cx.is_reduced_motion());
    crate::motion_reduced::before_view(h, cx.is_reduced_motion());
    // Read here, so the view runs again when it changes (rare: a client connects or leaves).
    crate::ASSISTIVE.store(cx.a11y_active(), std::sync::atomic::Ordering::Relaxed);
    h.env.set(Some(env));
    h.scale.set(cx.env().scale);
    h.program.last_env.set(Some(env));
    // A maximized window of macOS's keeps its corners.
    crate::corners::begin(cx.is_full_screen() || (cx.is_maximized() && !cfg!(target_os = "macos")));
    crate::window::before_build(h.slot, cx);
    crate::window::read_parent(h);
    #[cfg(feature = "overlay-surfaces")]
    crate::popups::before_build(h);
    // The window's background lands at once when the appearance changes (motion.rs).
    let mut root = if crate::shell::active() {
        // A shell surface: transparent, and as large as the surface's element on the axes the
        // display does not decide (shell.rs).
        crate::shell::root(h)
    } else {
        let root = col().key("kit-root").w_full().h_full().min_h(0.0);
        let background = color(theme::window_background(env.dark));
        match ground {
            Ground::Whole => root.fill(background),
            // Beside the window's material, which lies over the compositor's blur (material.rs).
            Ground::Beside(rects) => rects.into_iter().enumerate().fold(root, |root, (i, [x, y, w, h])| {
                let part = el().key(format!("kit-ground-{i}")).pin(Some(x as f32), Some(y as f32), None, None);
                root.child(part.w(w as f32).h(h as f32).fill(background))
            }),
        }
    }
    .motion(Spring::NONE)
        // The window's activation: `inactive:` styles follow it, with no JavaScript render; and
        // leaving the window closes what a press outside would close (activation.rs, T560).
        .on_window_focus(crate::activation::keyboard);
    root = crate::signals::notes_pointer(crate::signals::notes_presses(crate::pointer::back_and_forward(root), true));
    root = crate::signals::notes_keys(root);
    root = content(h, root, env);
    // The window's edge, over the content and under what opens over it (shape.rs).
    let is_busy = crate::busy::shown();
    crate::shape::drawn_in(h.slot, env.dark, is_busy);
    if let Some(rim) = crate::shape::rim(h.slot, cx, env.dark) {
        root = root.child(rim)
    }
    // The overlay layer, above the content (overlay.rs); the busy layer above both.
    root = root.child(overlay::window_layer(h));
    if is_busy {
        root = root.child(crate::busy::layer());
    }
    crate::window::after_build(h, cx);
    #[cfg(feature = "overlay-surfaces")]
    {
        root = crate::popups::after_build(h, cx, root);
    }
    crate::motion_reduced::after_view(h);
    crate::image::prune(h);
    crate::document::tell(h);
    crate::caret::tell(h);
    crate::field_edits::tell(h);
    let us = t0.elapsed().as_secs_f64() * 1e6;
    let mut s = STATS.lock().unwrap();
    s.views += 1;
    s.view_us += us;
    s.built += h.built.get();
    s.last_view_us = us;
    s.last_built = h.built.get();
    drop(s);
    crate::rows::note_view(h.slot, us, h.built.get());
    root
}


/// The view of an off-screen picture (picture.rs): the tree alone, on a transparent root, with
/// none of the window's own layers or bookkeeping (no window background, overlay or busy layer,
/// no window hooks, no pruning of the window's pictures, no stats).
pub(crate) fn picture_view(h: &Host, cx: &mut Cx<Host>) -> El {
    let (width, height) = cx.window_size();
    let env = Env { dark: h.program.dark_override.get().unwrap_or(false), inactive: h.window_inactive, translucent: false, material_filled: false, width, height };
    h.scale.set(cx.env().scale);
    content(h, col().key("kit-picture").w_full().h_full().min_h(0.0).motion(Spring::NONE), env)
}

pub fn poll(h: &mut Host, now: f64, tx: &mut Tx) -> bool {
    let changed = crate::app_size::poll(h, now, tx);
    crate::surface_glide::poll(h, now, tx);
    #[cfg(feature = "overlay-surfaces")]
    return crate::popups::poll(h, tx) || changed;
    #[cfg(not(feature = "overlay-surfaces"))]
    changed
}

#[cfg(test)]
mod whole_tests {
    use super::is_whole;
    use rune::ElementInfo;

    /// A box of 100 by 20 with 2 points of inset at each side, all of it seen, and its text inside.
    fn seen() -> ElementInfo {
        ElementInfo {
            rect: [10.0, 10.0, 100.0, 20.0],
            visible: [10.0, 10.0, 100.0, 20.0],
            inset: [2.0; 4],
            text_size: Some([96.0, 16.0]),
            ..ElementInfo::default()
        }
    }

    #[test]
    fn a_text_is_whole_with_all_of_its_box_seen_and_all_of_it_in_the_box() {
        assert!(is_whole(&seen()));
        for (how, e) in [
            ("cut off", ElementInfo { text_cut: true, ..seen() }),
            ("wider than its box", ElementInfo { text_size: Some([97.0, 16.0]), ..seen() }),
            ("taller than its box", ElementInfo { text_size: Some([96.0, 17.0]), ..seen() }),
            ("of no measure", ElementInfo { text_size: None, ..seen() }),
            ("a box of no size", ElementInfo { rect: [10.0, 10.0, 0.0, 20.0], ..seen() }),
            ("clipped at the left", ElementInfo { visible: [11.0, 10.0, 99.0, 20.0], ..seen() }),
            ("clipped at the top", ElementInfo { visible: [10.0, 11.0, 100.0, 19.0], ..seen() }),
            ("clipped at the right", ElementInfo { visible: [10.0, 10.0, 99.0, 20.0], ..seen() }),
            ("clipped at the foot", ElementInfo { visible: [10.0, 10.0, 100.0, 19.0], ..seen() }),
            ("a number that is none", ElementInfo { visible: [10.0, 10.0, f32::NAN, 20.0], ..seen() }),
        ] {
            assert!(!is_whole(&e), "{how}");
        }
    }
}

#[cfg(test)]
mod scroll_tests {
    use super::Host;
    use rune::{App, AppSpec, Env, GesturePhase, Runtime, TouchPhase, WheelEvent};

    /// Where the accessibility tree puts the top of an element: its box, moved by its own
    /// transform and by that of every node above it.
    fn told(rt: &Runtime<Host>, id: &str) -> f32 {
        let tree = rt.accessibility_tree();
        let (mut at, mut rect) = tree.nodes.iter().find(|(_, n)| n.author_id() == Some(id)).map(|(at, n)| (*at, n.bounds().unwrap())).unwrap();
        loop {
            let node = &tree.nodes.iter().find(|(i, _)| *i == at).unwrap().1;
            if let Some(t) = node.transform() {
                rect = t.transform_rect_bbox(rect);
            }
            match tree.nodes.iter().find(|(_, n)| n.children().contains(&at)) {
                Some((parent, _)) => at = *parent,
                None => return rect.y0 as f32,
            }
        }
    }

    /// Where an element is drawn, and a note in `wrong` when the tree puts it elsewhere.
    fn drawn(rt: &Runtime<Host>, id: &str, when: &str, wrong: &mut Vec<String>) -> f32 {
        let y = rt.presented(id).unwrap().0[1];
        let said = told(rt, id);
        if (said - y).abs() > 0.5 {
            wrong.push(format!("{when}: `{id}` drawn at {y}, told at {said}"));
        }
        y
    }

    fn open(batch: serde_json::Value) -> Runtime<Host> {
        let size = (200.0, 300.0);
        let spec = AppSpec::<Host>::new("scroll", size, Host::default, super::view);
        let mut rt = App::new(spec).presence_opt_in(true).headless_runtime(size, Env::new(false, 1.0));
        rt.update(move |h, _| h.program.apply(kit_core::protocol::decode_batch(&batch.to_string()).unwrap().ops));
        rt.set_trackpad_momentum(true);
        rt.frame(0.0);
        rt
    }

    /// A surface's producer that adds up the momentum it is given, up and down.
    #[cfg(not(target_os = "macos"))]
    #[derive(Default)]
    struct Momentum(std::sync::Mutex<f32>);

    #[cfg(not(target_os = "macos"))]
    impl kit_core::surface::SurfaceClient for Momentum {
        fn resized(&self, _size: kit_core::surface::SurfaceSize) {}
        fn input(&self, input: kit_core::surface::Input) {
            use kit_core::surface::{Input, WheelPhase};
            if let Input::Wheel { dy, phase: WheelPhase::MomentumBegan | WheelPhase::Momentum, .. } = input {
                *self.0.lock().unwrap() += dy;
            }
        }
    }

    /// The glide that the kit makes for a surface goes as far as a list's does after the same stroke
    /// (surface_glide.rs).
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_surface_glides_as_far_as_a_list_after_the_same_stroke() {
        use kit_core::surface::SurfaceHost;
        let client = std::sync::Arc::new(Momentum::default());
        let _hold = crate::surface::get("beside-a-list").attach(client.clone());
        let size = (400.0, 300.0);
        let spec = AppSpec::<Host> { poll: Some(super::poll), ..AppSpec::new("glides", size, Host::default, super::view) };
        let mut rt = App::new(spec).presence_opt_in(true).headless_runtime(size, Env::new(false, 1.0));
        let batch = serde_json::json!({"ops":[
            ["c",4,"view",{"id":"both","tw":{"dir":"row","w":400,"h":300}}],
            ["c",1,"scroll",area("area", 300, false, false)], ["c",2,"view",block("content", 20000)],
            ["c",3,"surface",{"source":"beside-a-list","tw":{"w":200,"h":300,"shrink":0}}],
            ["a",1,2,0], ["a",4,1,0], ["a",4,3,0], ["a",0,4,0]
        ]});
        rt.update(move |h, _| h.program.apply(kit_core::protocol::decode_batch(&batch.to_string()).unwrap().ops));
        rt.set_trackpad_momentum(true);
        rt.frame(0.0);
        let top = |rt: &Runtime<Host>| rt.presented("content").unwrap().0[1];
        for (i, step) in [3.0f32, 8.0, 20.0].into_iter().enumerate() {
            let mut went = [0.0f32; 2];
            for (over, x) in [(0, 50.0), (1, 300.0)] {
                let before = top(&rt);
                *client.0.lock().unwrap() = 0.0;
                rt.pointer_move(x, 150.0);
                for n in 0..=6 {
                    let (phase, dy) = match n {
                        0 => (GesturePhase::Began, 0.0),
                        6 => (GesturePhase::Ended, 0.0),
                        _ => (GesturePhase::Moved, -step),
                    };
                    rt.wheel_event(WheelEvent::new(0.0, dy).at(x, 150.0).phase(phase).precise(true));
                    rt.frame(0.016);
                }
                for _ in 0..600 {
                    rt.frame(0.016);
                }
                went[over] = if over == 0 { before - top(&rt) - 5.0 * step } else { -*client.0.lock().unwrap() };
            }
            let [list, surface] = went;
            println!("stroke {i}: after the lift, the list went {list} and the surface's page {surface}");
            assert!(list > 20.0 && (surface / list - 1.0).abs() < 0.03, "stroke {i}: the list {list}, the page {surface}");
        }
    }

    /// Move a finger up from `y`, hold and release, and call `look` after every frame.
    fn swipe(rt: &mut Runtime<Host>, is_touch: bool, y: f32, by: f32, mut look: impl FnMut(&Runtime<Host>, &str)) {
        rt.pointer_move(100.0, y);
        for i in 0..=5 {
            if is_touch {
                let phase = if i == 0 { TouchPhase::Started } else { TouchPhase::Moved };
                rt.touch(1, phase, 100.0, y - i as f32 * by / 5.0, i as f64 * 0.016);
            } else {
                let (phase, dy) = if i == 0 { (GesturePhase::Began, 0.0) } else { (GesturePhase::Moved, -by / 5.0) };
                rt.wheel_event(WheelEvent::new(0.0, dy).at(100.0, y).phase(phase).precise(true));
            }
            rt.frame(0.016);
            look(rt, "moving");
        }
        // Lift at rest, so only a stretched area moves after the lift.
        for _ in 0..19 {
            rt.frame(0.016);
        }
        look(rt, "held");
        if is_touch {
            rt.touch(1, TouchPhase::Ended, 100.0, y - by, 0.4);
        } else {
            rt.wheel_event(WheelEvent::new(0.0, 0.0).at(100.0, y).phase(GesturePhase::Ended).precise(true));
        }
        for i in 0..100 {
            rt.frame(0.016);
            look(rt, if i < 99 { "returning" } else { "released" });
        }
    }

    fn area(id: &str, h: u32, is_bouncing: bool, is_presentational: bool) -> serde_json::Value {
        let mut scroll = serde_json::json!({"id":id, "tw":{"w":200, "h":h, "shrink":0, "bounce_y":is_bouncing}});
        if is_presentational {
            scroll["role"] = "none".into();
        }
        scroll
    }

    fn block(id: &str, h: u32) -> serde_json::Value {
        serde_json::json!({"id":id, "role":"status", "tw":{"h":h, "shrink":0}})
    }

    /// Move a finger up 100 points, hold and release. Read where the content is drawn, even
    /// when the scroll area itself is left out of the accessibility tree (T2792), and where the
    /// tree puts it (T2801).
    fn drag(is_touch: bool, is_short: bool, is_presentational: bool, wrong: &mut Vec<String>) -> (f32, f32) {
        let height = if is_short { 100 } else { 900 };
        let mut rt = open(serde_json::json!({"ops":[
            ["c",1,"scroll",area("area", 300, is_short, is_presentational)], ["c",2,"view",block("content", height)],
            ["a",1,2,0], ["a",0,1,0]
        ]}));
        let tree = rt.accessibility_tree();
        let includes = |id| tree.nodes.iter().any(|(_, n)| n.author_id() == Some(id));
        assert_eq!(includes("area"), !is_presentational);
        assert!(includes("content"));

        let case = format!("touch={is_touch}, short={is_short}, none={is_presentational}");
        let start = drawn(&rt, "content", &case, wrong);
        let (mut moved, mut released) = (0.0, 0.0);
        swipe(&mut rt, is_touch, 200.0, 100.0, |rt, when| {
            let at = start - drawn(rt, "content", &format!("{case}, {when}"), wrong);
            match when {
                "moving" => moved = at,
                "released" => released = at,
                _ => {}
            }
        });
        (moved, released)
    }

    #[test]
    fn scroll_with_role_none() {
        rune::credentials::scoped_headless(|| {
            let mut wrong = Vec::new();
            for is_touch in [false, true] {
                for is_short in [false, true] {
                    let plain = drag(is_touch, is_short, false, &mut wrong);
                    let none = drag(is_touch, is_short, true, &mut wrong);
                    let (held, released) = plain;
                    assert!(held > 0.0, "touch={is_touch}, short={is_short}, held={held}");
                    assert_eq!(released, if is_short { 0.0 } else { held }, "touch={is_touch}, short={is_short}");
                    assert_eq!(none, plain, "touch={is_touch}, short={is_short}");
                }
            }
            assert!(wrong.is_empty(), "{} places told wrong:\n{}", wrong.len(), wrong.join("\n"));
        });
    }

    /// An area in an area, each scrolled by its own swipe: the tree counts each offset once,
    /// whichever of the two is presentational (T2801).
    #[test]
    fn nested_scrolls_tell_each_offset_once() {
        rune::credentials::scoped_headless(|| {
            let mut wrong = Vec::new();
            for is_touch in [false, true] {
                for outer in [false, true] {
                    for inner in [false, true] {
                        let mut rt = open(serde_json::json!({"ops":[
                            ["c",1,"scroll",area("outer", 300, false, outer)], ["c",2,"scroll",area("inner", 150, false, inner)],
                            ["c",3,"view",block("content", 400)], ["c",4,"view",block("after", 600)],
                            ["a",2,3,0], ["a",1,2,0], ["a",1,4,0], ["a",0,1,0]
                        ]}));
                        let case = format!("touch={is_touch}, outer none={outer}, inner none={inner}");
                        // The inner area under the first swipe, the outer alone under the second.
                        for (y, by) in [(100.0, 40.0), (250.0, 60.0)] {
                            swipe(&mut rt, is_touch, y, by, |rt, when| {
                                for id in ["content", "after"] {
                                    drawn(rt, id, &format!("{case}, {when}"), &mut wrong);
                                }
                            });
                        }
                        let at = |id| rt.presented(id).unwrap().0[1];
                        assert_eq!((at("content"), at("after")), (-100.0, 90.0), "{case}");
                    }
                }
            }
            assert!(wrong.is_empty(), "{} places told wrong:\n{}", wrong.len(), wrong.join("\n"));
        });
    }
}

/// A window that has committed elements and has not drawn them yet: a new one, or a covered one
/// that was rebuilt. There is no box to read for them (kit/patches/rune, `undrawn-window-tree`).
#[cfg(test)]
mod undrawn_tests {
    use rune::a11y::{Action, ActionData, ActionRequest, Role, SemanticActionFence, TextPosition, TextSelection, TreeId};
    use rune::{Cx, El, Env, Runtime, TextEdit, TextStyle, col, el, text_input};

    struct State {
        edit: TextEdit,
        rows: usize,
    }

    fn view(s: &State, _cx: &mut Cx<State>) -> El {
        let rows = (0..s.rows).map(|i| el().key(format!("row{i}")).size(10.0, 2.0));
        let field = text_input(&s.edit, TextStyle::new(13.0, 400.0)).key("field").on_edit_opt(rune::edit_access_opt(|s: &mut State| Some(&mut s.edit)));
        col().children(rows).child(field)
    }

    fn open() -> Runtime<State> {
        Runtime::new(State { edit: TextEdit::new("hello"), rows: 1 }, view, (200.0, 300.0), Env::new(false, 1.0))
    }

    fn commit(rt: &mut Runtime<State>) {
        let tx = rt.transaction();
        rt.commit(&tx);
    }

    #[test]
    fn a_window_not_drawn_yet_has_no_tree() {
        rune::credentials::scoped_headless(|| {
            let mut rt = open();
            commit(&mut rt);
            assert!(rt.accessibility_tree().nodes.is_empty());
            rt.frame(0.0);
            assert!(!rt.accessibility_tree().nodes.is_empty());
        });
    }

    #[test]
    fn a_selection_asked_of_a_field_moved_and_not_drawn_does_not_end_the_app() {
        rune::credentials::scoped_headless(|| {
            let mut rt = open();
            rt.frame(0.0);
            let mut client = rune_runtime::runtime::semantic::AccessibilityLink::new();
            client.activate();
            let sent = client.service(&mut rt, "undrawn").expect("the first tree");
            let line = sent.nodes.iter().find(|(_, n)| n.role() == Role::TextRun).expect("the field's line").0;
            let field = sent.nodes.iter().find(|(_, n)| n.children().contains(&line)).expect("the field").0;
            // The field moves past the boxes of the last frame.
            rt.update(|s, _| s.rows = 50);
            commit(&mut rt);
            let at = |character_index| TextPosition { node: line, character_index };
            let request = ActionRequest {
                action: Action::SetTextSelection,
                target_tree: TreeId::ROOT,
                target_node: field,
                data: Some(ActionData::SetTextSelection(TextSelection { anchor: at(0), focus: at(2) })),
            };
            // A node keeps its place in the tree as others are added, so this one still has a box.
            let _ = rt.a11y_action_fenced(&request, SemanticActionFence::Unfenced);
        });
    }
}
