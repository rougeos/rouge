//! `t ...` (test/steps/text_input.py): the text inputs of this client, which say what the check has
//! them say and keep what they are told.
//!
//!   t new N [v1]      N more of them, of the protocol's newest version here or its first: "inputs M", or
//!                     "not offered"
//!   t I WORD ...      the I-th one's requests, in one batch: enable, disable, commit, destroy,
//!                     kind=HINT,PURPOSE (their numbers), caret=X,Y,W,H, around=BYTES (a text that long),
//!                     actions=N,...; and `picture`, the window's surface committed. "ok", or "dead ..."
//!   t flood I N       the I-th one enabled, spoken for and committed N times; `t flood I N never`:
//!                     without the commits
//!   t told            what each was told since the last time: "0:enter:main 0:unfinished:TEXT:B:E
//!                     0:finished:TEXT 0:done:SERIAL 0:leave:other", or "-"
//!   t heard           (test/steps/typing.py) the same, and between it, as it came, what the keyboard
//!                     and the pointer said: "+30 -30" for a key, "press release", and "gone here" as
//!                     the keyboard left a surface and came to one; as a list, for a text has spaces

use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::wp::text_input::zv3::client::{
    zwp_text_input_manager_v3::ZwpTextInputManagerV3,
    zwp_text_input_v3::{ContentHint, ContentPurpose, Event, ZwpTextInputV3},
};

use super::{Ctx, State, Win};

/// One thing that came, in the order in which it did.
pub enum Heard {
    Text(usize, Event),
    Other(String),
}

#[derive(Default)]
pub struct Texts {
    inputs: Vec<ZwpTextInputV3>,
}

impl Texts {
    pub fn command(&mut self, cx: &mut Ctx, main: Option<&Win>, a: &[&str]) -> String {
        match a {
            ["new", n, version @ ..] => {
                let newest = if version == ["v1"] { 1 } else { 2 };
                let Ok(manager) = cx.globals.bind::<ZwpTextInputManagerV3, _, _>(&cx.qh, 1..=newest, ()) else { return "not offered".into() };
                for _ in 0..n.parse().unwrap() {
                    self.inputs.push(manager.get_text_input(cx.state.seat.as_ref().unwrap(), &cx.qh, self.inputs.len()));
                }
                manager.destroy();
                self.ends(cx, format!("inputs {}", self.inputs.len()))
            }
            [how @ ("told" | "heard")] => {
                cx.roundtrip();
                let main = main.map(|w| w.surface.id());
                let told: Vec<String> = std::mem::take(&mut cx.state.heard)
                    .iter()
                    .filter(|heard| *how == "heard" || matches!(heard, Heard::Text(..)))
                    .map(|heard| {
                        let (i, ev) = match heard {
                            Heard::Text(i, ev) => (i, ev),
                            Heard::Other(what) => return what.clone(),
                        };
                        match ev {
                            Event::Enter { surface } | Event::Leave { surface } => {
                                let what = if matches!(ev, Event::Enter { .. }) { "enter" } else { "leave" };
                                format!("{i}:{what}:{}", if Some(surface.id()) == main { "main" } else { "other" })
                            }
                            Event::PreeditString { text, cursor_begin, cursor_end } => format!("{i}:unfinished:{}:{cursor_begin}:{cursor_end}", text.as_deref().unwrap_or("")),
                            Event::CommitString { text } => format!("{i}:finished:{}", text.as_deref().unwrap_or("")),
                            Event::Done { serial } => format!("{i}:done:{serial}"),
                            ev => format!("{i}:{ev:?}"),
                        }
                    })
                    .collect();
                match *how {
                    "heard" => serde_json::json!(told).to_string(),
                    _ if told.is_empty() => "-".into(),
                    _ => told.join(" "),
                }
            }
            ["flood", i, n, how @ ..] => {
                let input = &self.inputs[i.parse::<usize>().unwrap()];
                for k in 0..n.parse::<i32>().unwrap() {
                    input.enable();
                    input.set_surrounding_text("a".repeat(1000), 0, 0);
                    input.set_content_type(ContentHint::None, ContentPurpose::Normal);
                    input.set_cursor_rectangle(k % 100, 0, 2, 16);
                    if how != ["never"] {
                        input.commit();
                    }
                    // (So that they do not wait here in their thousands.)
                    if k % 100 == 99 && cx.queue.roundtrip(&mut cx.state).is_err() {
                        break;
                    }
                }
                self.ends(cx, "ok".into())
            }
            [i, words @ ..] => {
                let input = self.inputs[i.parse::<usize>().unwrap()].clone();
                for word in words {
                    let (what, with) = word.split_once('=').unwrap_or((word, ""));
                    let n: Vec<i32> = with.split(',').filter(|n| !n.is_empty()).map(|n| n.parse().unwrap()).collect();
                    match what {
                        "enable" => input.enable(),
                        "disable" => input.disable(),
                        "commit" => input.commit(),
                        "destroy" => input.destroy(),
                        "kind" => input.set_content_type(ContentHint::from_bits_retain(n[0] as u32), ContentPurpose::try_from(n[1] as u32).unwrap()),
                        "caret" => input.set_cursor_rectangle(n[0], n[1], n[2], n[3]),
                        "around" => input.set_surrounding_text("a".repeat(n[0] as usize), 0, 0),
                        "actions" => input.set_available_actions(n.iter().flat_map(|n| n.to_ne_bytes()).collect()),
                        "picture" => main.unwrap().surface.commit(),
                        _ => return format!("unknown: t {}", a.join(" ")),
                    }
                }
                self.ends(cx, "ok".into())
            }
            _ => format!("unknown: t {}", a.join(" ")),
        }
    }

    /// `said`, once the compositor has read all that was sent, or how the connection ended.
    fn ends(&self, cx: &mut Ctx, said: String) -> String {
        cx.queue.roundtrip(&mut cx.state).map_or_else(|e| format!("dead {e}"), |_| said)
    }
}

impl Dispatch<ZwpTextInputV3, usize> for State {
    fn event(st: &mut Self, _: &ZwpTextInputV3, ev: Event, i: &usize, _: &Connection, _: &QueueHandle<Self>) {
        st.heard.push(Heard::Text(*i, ev));
    }
}
delegate_noop!(State: ZwpTextInputManagerV3);
