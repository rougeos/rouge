//! Text put into an app's field by the desktop (`zwp_text_input_v3`): which field that is, what the
//! app says of it, and the one way in (T1922, piece 1; docs/proposals/input-methods.md, sections 2, 4
//! and 10). It knows nothing of who puts text in: a typing method will, and the emoji picker (T876;
//! docs/proposals/text-insert.md, sections 3, 4 and 9).
//!
//! Smithay has a handling of its own, which is not used: it does not see a field that becomes a
//! password later, tells no one where the caret is, and leaves out an app that asks once its window
//! already has the keyboard.
//!
//! - **What an app says counts from its `commit`,** as the protocol has it, and only between the
//!   `enter` and the `leave` that it is told. A field enabled just before the keyboard went to another
//!   window of the same app can be taken for that window's until the app has read the `leave`.
//! - **Asked only while somebody wants to know** (`text_ask`), but for an app that leaves its accents to
//!   us (accents.rs), which always is. At any other time an app is told nothing, and what it says is
//!   dropped.
//! - **The text around the caret is dropped as it arrives.** Nothing here keeps a letter of an app's,
//!   nor writes one in the log.
//! - **A password's field, a PIN's or one whose text is hidden gets nothing** (`text_put`) but what the
//!   keys themselves type (`Put::is_typed`), judged as the text is put in and not only as the field is
//!   found.
//! - **What it costs:** `PER_CLIENT` text inputs count for a client, and of each a few numbers are
//!   kept, committed or not. A commit answers nothing, draws nothing and wakes nobody: who puts text in
//!   asks for the field when it needs it. So an app that never commits holds those numbers, and one
//!   that commits without end has each commit read, and no more.

use std::{
    collections::HashMap,
    ops::Range,
    sync::{Mutex, MutexGuard},
};

use smithay::{
    desktop::{PopupManager, WindowSurfaceType, find_popup_root_surface, layer_map_for_output, utils::bbox_from_surface_tree},
    reexports::{
        wayland_protocols::wp::text_input::zv3::server::{
            zwp_text_input_manager_v3::{self as manager, ZwpTextInputManagerV3},
            zwp_text_input_v3::{self as input, ContentHint, ContentPurpose, ZwpTextInputV3},
        },
        wayland_server::{
            Client, DataInit, DisplayHandle, New, Resource, WEnum,
            backend::{ClientId, GlobalId},
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Point, Rectangle},
    wayland::{Dispatch2, GlobalDispatch2, text_input::TextInputSeat},
};

use crate::{app_scale, shape, state::Comp, toolkit};

/// The text inputs of one client that count. It can make more, and those are told nothing.
const PER_CLIENT: usize = 32;
/// The longest text that is sent, in bytes: the protocol's own bound, for a message has one.
pub const TEXT_MAX: usize = 4000;

pub struct TextInputs {
    _global: GlobalId,
    /// Whether the app with the keyboard is asked for its field.
    asks: bool,
    /// The surface that was told `enter`, and whose it is.
    on: Option<(WlSurface, ClientId)>,
    inputs: HashMap<ClientId, Vec<ZwpTextInputV3>>,
    /// The number of the last field enabled.
    last: u64,
}

impl TextInputs {
    pub fn new(dh: &DisplayHandle) -> Self {
        TextInputs { _global: dh.create_global::<Comp, ZwpTextInputManagerV3, _>(2, Manager), asks: false, on: None, inputs: HashMap::new(), last: 0 }
    }

    fn of(&self, client: &ClientId) -> &[ZwpTextInputV3] {
        self.inputs.get(client).map_or(&[], Vec::as_slice)
    }

    /// The text inputs that count, of every client (for the check).
    pub fn count(&self) -> usize {
        self.inputs.values().map(Vec::len).sum()
    }
}

/// The field that text goes to, as its app last said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    /// Another one each time an app enables a field, or makes a password's of it or none any more: who
    /// found this one puts text in it, or nowhere.
    pub number: u64,
    pub kind: Kind,
    /// Where it writes, in our points from the corner of the surface that has the keyboard, and inside
    /// its window. None: the app does not say.
    pub caret: Option<Rectangle<i32, Logical>>,
    /// Its app leaves accents to us (accents.rs).
    pub leaves_accents: bool,
}

/// The caret on the desktop, if its app says where it is, and the window that it is in.
pub type Place = (Option<Rectangle<i32, Logical>>, Rectangle<i32, Logical>);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kind {
    /// A password or a PIN, or its text is hidden.
    pub is_secret: bool,
    /// What is typed in it is not to be kept: nobody learns from it.
    pub is_sensitive: bool,
    pub refuses_emoji: bool,
}

impl Kind {
    fn of(hint: WEnum<ContentHint>, purpose: WEnum<ContentPurpose>) -> Self {
        // A bit of a later version is let go, and the others with it still count.
        let hint = ContentHint::from_bits_truncate(hint.into());
        Kind {
            is_secret: hint.contains(ContentHint::HiddenText) || matches!(purpose, WEnum::Value(ContentPurpose::Password | ContentPurpose::Pin)),
            is_sensitive: hint.contains(ContentHint::SensitiveData),
            refuses_emoji: hint.contains(ContentHint::NoEmoji),
        }
    }
}

/// One change of a field's text. What was unfinished in it goes, then `finished` is written, then
/// `unfinished` is shown where the caret then is.
#[derive(Default)]
pub struct Put<'a> {
    pub finished: &'a str,
    pub unfinished: &'a str,
    /// The part of `unfinished` that is marked, in bytes, or an empty one for a caret. None: neither.
    pub marked: Option<Range<usize>>,
    /// It is what the person's own keys type, and nobody else's: a hidden field takes it.
    pub is_typed: bool,
    /// T2693, a trial: this many bytes before the caret go first.
    pub delete_before: u32,
}

impl Put<'_> {
    /// Whether the protocol can carry it. (A zero byte would end this program: the library takes a
    /// text for one without.)
    pub fn is_sound(&self) -> bool {
        let is_text = |t: &str| t.len() <= TEXT_MAX && !t.contains('\0');
        is_text(self.finished) && is_text(self.unfinished) && self.marked.as_ref().is_none_or(|m| self.unfinished.get(m.clone()).is_some())
    }
}

/// A rectangle as an app sends it: x, y, width, height.
type Sides = [i32; 4];

/// What an app said of one of its text inputs. It holds no text.
#[derive(Default)]
struct Said {
    /// Between `enter` and `leave`.
    is_asked: bool,
    /// Every commit since it was made: `done` names the last.
    commits: u32,
    /// Sent, and not committed yet.
    sent: Sent,
    field: Option<Kept>,
}

#[derive(Default)]
struct Sent {
    enables: Option<bool>,
    kind: Option<Kind>,
    caret: Option<Sides>,
}

#[derive(Clone, Copy, Default)]
struct Kept {
    number: u64,
    kind: Kind,
    /// All zero: it has not said.
    caret: Sides,
    /// Committed, and to count with the surface's next picture (the protocol's version 2).
    next_caret: Option<Sides>,
}

impl Said {
    /// `is_with_picture`: a caret counts with the surface's next picture. `next`: a new field's number.
    fn hears(&mut self, request: input::Request, is_with_picture: bool, mut next: impl FnMut() -> u64) {
        let is_commit = matches!(request, input::Request::Commit);
        if is_commit {
            self.commits = self.commits.wrapping_add(1);
        }
        if !self.is_asked {
            return;
        }
        match request {
            // Either takes back all that was sent before it.
            input::Request::Enable => self.sent = Sent { enables: Some(true), ..Sent::default() },
            input::Request::Disable => self.sent = Sent { enables: Some(false), ..Sent::default() },
            input::Request::SetContentType { hint, purpose } => self.sent.kind = Some(Kind::of(hint, purpose)),
            input::Request::SetCursorRectangle { x, y, width, height } => self.sent.caret = Some([x, y, width, height]),
            _ => {}
        }
        if !is_commit {
            return;
        }
        let sent = std::mem::take(&mut self.sent);
        match sent.enables {
            Some(true) => self.field = Some(Kept { number: next(), kind: sent.kind.unwrap_or_default(), ..Kept::default() }),
            Some(false) => self.field = None,
            None => {}
        }
        let Some(field) = &mut self.field else { return };
        let was = field.kind;
        field.kind = sent.kind.unwrap_or(was);
        if was.is_secret != field.kind.is_secret {
            field.number = next();
        }
        if is_with_picture {
            field.next_caret = sent.caret.or(field.next_caret);
        } else {
            field.caret = sent.caret.unwrap_or(field.caret);
        }
    }

    /// `enter` or `leave`: all it said before is void.
    fn begins(&mut self, is_asked: bool) {
        *self = Said { is_asked, commits: self.commits, ..Said::default() };
    }
}

/// `caret` brought inside `within`: one outside stands at the nearest edge.
fn cut(caret: Rectangle<i32, Logical>, within: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    let side = |at: i32, len: i32, from: i32, size: i32| {
        let end = from.saturating_add(size);
        let start = at.clamp(from, end);
        (start, at.saturating_add(len).clamp(from, end) - start)
    };
    let (x, w) = side(caret.loc.x, caret.size.w, within.loc.x, within.size.w);
    let (y, h) = side(caret.loc.y, caret.size.h, within.loc.y, within.size.h);
    Rectangle::new((x, y).into(), (w, h).into())
}

fn said(input: &ZwpTextInputV3) -> MutexGuard<'_, Said> {
    input.data::<Input>().unwrap().0.lock().unwrap()
}

impl Comp {
    /// Whether the app with the keyboard is asked for its field, from now on.
    pub fn text_ask(&mut self, asks: bool) {
        if asks != self.text.asks {
            self.text.asks = asks;
            // One that leaves its accents to us is asked all the time: it is told nothing, and its field stays.
            if !self.text.on.as_ref().is_some_and(|(s, _)| toolkit::leaves_accents(s)) {
                self.text_moves();
            }
        }
    }

    /// The keyboard has come to a surface (`focus_changed`) or gone from all (`give_keyboard`). It may
    /// have come to the one it had just left: that app was told both, and is told both here.
    pub fn text_moves(&mut self) {
        if let Some((surface, client)) = self.text.on.take() {
            for input in self.text.of(&client) {
                said(input).begins(false);
                // (One that is gone can't be named.)
                if surface.is_alive() {
                    input.leave(&surface);
                }
            }
        }
        let focus = self.seat.text_input().focus().filter(|s| self.text.asks || toolkit::leaves_accents(s));
        self.text.on = focus.and_then(|s| s.client().map(|c| (s, c.id())));
        if let Some((surface, client)) = &self.text.on {
            for input in self.text.of(client) {
                said(input).begins(true);
                input.enter(surface);
            }
        }
    }

    /// The one field enabled in the app with the keyboard, with its text input and the commits of that.
    /// None too when the app has two: nobody guesses between them.
    fn text_in_use(&self) -> Option<(&WlSurface, &ZwpTextInputV3, u32, Kept)> {
        let (surface, client) = self.text.on.as_ref()?;
        // (A menu's grab, which is the library's, may take the keyboard from all without a word.)
        if self.seat.text_input().focus().as_ref() != Some(surface) {
            return None;
        }
        let mut enabled = self.text.of(client).iter().filter_map(|i| {
            let said = said(i);
            Some((surface, i, said.commits, said.field?))
        });
        enabled.next().filter(|_| enabled.next().is_none())
    }

    pub fn text_field(&self) -> Option<Field> {
        let (surface, _, _, kept) = self.text_in_use()?;
        let [x, y, w, h] = kept.caret;
        let caret = (w >= 0 && h >= 0 && (w > 0 || h > 0)).then(|| {
            let caret = shape::sane_rect(Rectangle::new((x, y).into(), (w, h).into()));
            // An app that is shown smaller speaks in points of its own (app_scale.rs).
            let k = app_scale::of(surface);
            match self.window_for_surface(surface) {
                Some(w) => cut(app_scale::rect_holding(caret, shape::sane_rect(w.geometry()).loc, k), shape::geometry(&w)),
                None => cut(app_scale::rect_holding(caret, (0, 0).into(), k), app_scale::rect(shape::sane_rect(bbox_from_surface_tree(surface, (0, 0))), k)),
            }
        });
        Some(Field { number: kept.number, kind: kept.kind, caret, leaves_accents: toolkit::leaves_accents(surface) })
    }

    /// Where that field is.
    pub fn text_place(&self) -> Option<Place> {
        let (surface, _) = self.text.on.as_ref()?;
        let (window, corner) = self.text_window(surface)?;
        Some((self.text_field()?.caret.map(|c| Rectangle::new(c.loc + corner, c.size)), window))
    }

    /// The window that `surface` is of, or the piece of the desktop, and where the surface's own corner is.
    fn text_window(&self, surface: &WlSurface) -> Option<(Rectangle<i32, Logical>, Point<i32, Logical>)> {
        if let Some(window) = self.window_for_surface(surface) {
            let shown = shape::geometry(&window);
            let at = self.space.element_location(&window)?;
            return Some((Rectangle::new(at, shown.size), at - shown.loc));
        }
        if let Some(popup) = self.popups.find_popup(surface) {
            let root = find_popup_root_surface(&popup).ok()?;
            let (window, _) = self.text_window(&root)?;
            let (_, at) = PopupManager::popups_for_surface(&root).find(|(p, _)| p.wl_surface() == surface)?;
            let from_there = shape::sane_rect(Rectangle::new(at - popup.geometry().loc, (0, 0).into()));
            return Some((window, window.loc + app_scale::rect(from_there, app_scale::of(surface)).loc));
        }
        let screen = self.surface_screen(surface);
        let map = layer_map_for_output(&self.screens[screen].output);
        let mut shown = map.layer_geometry(map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)?)?;
        shown.loc += self.output_rect(screen).loc;
        Some((shown, shown.loc))
    }

    /// Puts text in the field of this number. False, and nothing is sent: that field is not in use any
    /// more, it takes text from nobody but the keyboard, or the protocol can't carry the text.
    pub fn text_put(&self, field: u64, put: &Put) -> bool {
        let Some((_, input, commits, _)) = self.text_in_use().filter(|(.., now)| now.number == field && (put.is_typed || !now.kind.is_secret) && put.is_sound()) else {
            return false;
        };
        if put.delete_before > 0 {
            input.delete_surrounding_text(put.delete_before, 0);
        }
        if !put.finished.is_empty() {
            input.commit_string(Some(put.finished.into()));
        }
        if !put.unfinished.is_empty() {
            let (begin, end) = put.marked.as_ref().map_or((-1, -1), |m| (m.start as i32, m.end as i32));
            input.preedit_string(Some(put.unfinished.into()), begin, end);
        }
        input.done(commits);
        true
    }

    /// The surface shows its next picture, and a caret that waited for it counts.
    pub fn text_drawn(&self, surface: &WlSurface) {
        let Some((_, client)) = self.text.on.as_ref().filter(|(on, _)| on == surface) else { return };
        for input in self.text.of(client) {
            if let Some(field) = &mut said(input).field
                && let Some(caret) = field.next_caret.take()
            {
                field.caret = caret;
            }
        }
    }
}

struct Manager;
#[derive(Default)]
struct Input(Mutex<Said>);

impl GlobalDispatch2<ZwpTextInputManagerV3, Comp> for Manager {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<ZwpTextInputManagerV3>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Manager);
    }
}

impl Dispatch2<ZwpTextInputManagerV3, Comp> for Manager {
    fn request(
        &self, state: &mut Comp, client: &Client, _: &ZwpTextInputManagerV3, req: manager::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>,
    ) {
        let manager::Request::GetTextInput { id, .. } = req else { return };
        let input = init.init(id, Input::default());
        let its = state.text.inputs.entry(client.id()).or_default();
        if its.len() >= PER_CLIENT {
            return;
        }
        its.push(input.clone());
        // One made while its window has the keyboard counts from then on. (Asked of the seat too, as in
        // `text_in_use`.)
        let focus = state.seat.text_input().focus();
        if let Some((surface, _)) = state.text.on.as_ref().filter(|(s, c)| *c == client.id() && s.is_alive() && focus.as_ref() == Some(s)) {
            said(&input).begins(true);
            input.enter(surface);
        }
    }
}

impl Dispatch2<ZwpTextInputV3, Comp> for Input {
    fn request(&self, state: &mut Comp, _: &Client, res: &ZwpTextInputV3, req: input::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        self.0.lock().unwrap().hears(req, res.version() >= 2, || {
            state.text.last += 1;
            state.text.last
        });
    }

    fn destroyed(&self, state: &mut Comp, client: ClientId, res: &ZwpTextInputV3) {
        if let Some(its) = state.text.inputs.get_mut(&client) {
            its.retain(|i| i != res);
            if its.is_empty() {
                state.text.inputs.remove(&client);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use input::Request::{Commit, Disable, Enable};

    fn kind(hint: ContentHint, purpose: ContentPurpose) -> input::Request {
        input::Request::SetContentType { hint: WEnum::Value(hint), purpose: WEnum::Value(purpose) }
    }

    fn caret(x: i32, y: i32, width: i32, height: i32) -> input::Request {
        input::Request::SetCursorRectangle { x, y, width, height }
    }

    /// One that is asked, after each of `requests`; the fields are numbered from 1.
    fn after(is_with_picture: bool, requests: impl IntoIterator<Item = input::Request>) -> Said {
        let (mut said, mut last) = (Said::default(), 0);
        said.begins(true);
        for request in requests {
            said.hears(request, is_with_picture, || {
                last += 1;
                last
            });
        }
        said
    }

    #[test]
    fn what_an_app_sends_counts_from_its_commit() {
        assert!(after(false, [Enable]).field.is_none());
        let said = after(false, [Enable, caret(1, 2, 3, 4), Commit, kind(ContentHint::None, ContentPurpose::Password), caret(5, 6, 7, 8)]);
        assert!(said.field.is_some_and(|f| !f.kind.is_secret && f.caret == [1, 2, 3, 4]));
        // A field that becomes a password's is one from that commit on, and another field; and once more
        // as it is none any more.
        let said = after(false, [Enable, Commit, kind(ContentHint::None, ContentPurpose::Password), Commit]);
        assert!(said.field.is_some_and(|f| f.kind.is_secret && f.number == 2));
        let said = after(false, [Enable, Commit, kind(ContentHint::HiddenText, ContentPurpose::Normal), Commit, Commit, kind(ContentHint::NoEmoji, ContentPurpose::Normal), Commit]);
        assert!(said.field.is_some_and(|f| !f.kind.is_secret && f.number == 3));
        assert_eq!(said.commits, 4);
    }

    #[test]
    fn enable_and_disable_take_back_what_was_sent_before() {
        let said = after(false, [Enable, kind(ContentHint::HiddenText, ContentPurpose::Normal), caret(1, 2, 3, 4), Commit, caret(9, 9, 9, 9), Enable, Commit]);
        assert!(said.field.is_some_and(|f| f.kind == Kind::default() && f.caret == [0; 4] && f.number == 2));
        assert!(after(false, [Enable, Commit, Disable, Commit]).field.is_none());
        assert!(after(false, [Enable, Disable, Commit]).field.is_none());
        // Nothing is said of a field that was never enabled.
        assert!(after(false, [caret(1, 2, 3, 4), Commit]).field.is_none());
    }

    #[test]
    fn a_caret_of_the_second_version_waits_for_the_picture() {
        let said = after(true, [Enable, caret(1, 2, 3, 4), Commit, Commit]);
        assert!(said.field.is_some_and(|f| f.caret == [0; 4] && f.next_caret == Some([1, 2, 3, 4])));
    }

    #[test]
    fn nothing_is_heard_of_one_that_is_not_asked_but_its_commits() {
        let mut said = after(false, [Enable, Commit]);
        said.begins(false);
        said.hears(Enable, false, || 7);
        said.hears(Commit, false, || 7);
        assert!(said.field.is_none() && said.commits == 2);
        said.begins(true);
        said.hears(Commit, false, || 7);
        assert!(said.field.is_none() && said.commits == 3);
        said.commits = u32::MAX;
        said.hears(Commit, false, || 7);
        assert_eq!(said.commits, 0);
    }

    #[test]
    fn a_kind_with_something_unknown_in_it_still_says_what_is_known() {
        let of = |hint: u32, purpose| Kind::of(WEnum::Unknown(hint), purpose);
        assert!(of(1 << 20 | 0x40, WEnum::Unknown(99)).is_secret);
        assert!(of(0, WEnum::Value(ContentPurpose::Pin)).is_secret);
        assert_eq!(of(0x880, WEnum::Value(ContentPurpose::Terminal)), Kind { is_secret: false, is_sensitive: true, refuses_emoji: true });
        assert_eq!(of(1 << 20, WEnum::Unknown(99)), Kind::default());
    }

    #[test]
    fn a_caret_stays_in_its_window() {
        let r = |x, y, w, h| Rectangle::<i32, Logical>::new((x, y).into(), (w, h).into());
        let window = r(10, 10, 300, 200);
        assert_eq!(cut(r(50, 60, 2, 16), window), r(50, 60, 2, 16));
        assert_eq!(cut(r(0, 0, 20, 400), window), r(10, 10, 10, 200));
        // Outside: at the nearest edge.
        assert_eq!(cut(r(5000, -70, 2, 16), window), r(310, 10, 0, 0));
        assert_eq!(cut(r(i32::MIN, i32::MAX, i32::MAX, i32::MAX), window), r(10, 210, 0, 0));
        assert_eq!(cut(r(5, 5, 5, 5), r(0, 0, 0, 0)), r(0, 0, 0, 0));
    }

    #[test]
    fn a_text_that_the_protocol_cannot_carry_is_refused() {
        let put = |finished, unfinished, marked| Put { finished, unfinished, marked, ..Put::default() }.is_sound();
        assert!(put("한", "글", Some(0..3)) && put("", "", None) && put("", "글", Some(3..3)));
        assert!(!put("a\0", "", None) && !put("", "\0", None));
        assert!(!put("", "글", Some(1..3)) && !put("", "글", Some(0..4)));
        let long = "a".repeat(TEXT_MAX + 1);
        assert!(put(&long[1..], &long[1..], None) && !put(&long, "", None) && !put("", &long, None));
    }
}
