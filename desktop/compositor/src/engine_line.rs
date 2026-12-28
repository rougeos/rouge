//! What is said between the compositor and fcitx5, the program that makes Korean and Chinese out of the
//! keys (T1922, piece 2; docs/proposals/input-methods.md, section 2, "The line inside the compositor").
//! Here it is bytes in and bytes out: the program, its sockets and the clock are engine.rs's.
//!
//! - **fcitx5 speaks D-Bus and looks for a bus.** The compositor answers the few questions that it asks of
//!   one (`is_asked`), and nobody else is on it. It opens two connections, and a third is refused.
//! - **We make eight calls** (`begins`, `makes`, `turns`, `saves`, `asked`), and wait for the answers of three.
//! - **Once it is ready it hears of nothing but the keys that it is asked about,** a switch to another of its
//!   methods, and that it is to save. What else it has to know (that a word is over, that a field is sensitive)
//!   goes with the next key. A word may end by the first key of a password, and that is not told when it is
//!   pressed.
//! - **The words to choose from come before the answer to the key that changed them,** each time. So they are
//!   part of that answer, and never of another key's.
//! - **What it sends is not trusted.** A message's length is judged before anything of that length is
//!   kept, the kind of a value before it is used, and what can't be read ends the program. What nobody
//!   asked for is read and dropped, up to `UNASKED_MAX`.
//! - What is typed is in the bytes that are not sent yet, in a question that waits and in the word that is
//!   shown. None of these types can be written in a log, and no reason for an end holds any of it.

use std::{num::NonZeroU32, ops::Range};

use serde::{Deserialize, Serialize};
use zbus::{
    Message,
    message::Flags,
    zvariant::{DynamicType, Endian, OwnedObjectPath, Signature, Type, Value, serialized::{Context, Data}},
};

use crate::typing::{Answer, Key, Words};

/// The longest message, with its head.
const MESSAGE_MAX: usize = 64 << 10;
/// How much is kept that the program does not take.
const UNSENT_MAX: usize = 64 << 10;
/// The longest text, finished or not: a message to an app holds 4,096 bytes in all.
const TEXT_MAX: usize = 4000;
/// The most words at a time, and the longest one. Pinyin has nine, and the longest seen was 108 bytes.
const ROWS_MAX: usize = 10;
const ROW_MAX: usize = 256;
/// How much it may say with nothing asked of it. One that says more is not a method that types.
const UNASKED_MAX: usize = 1 << 20;
/// The part of a message that every one has: its kind, and how long the rest is.
const HEAD: usize = 16;

/// Our name on the line. The program takes a call about a field only from who made the field.
const US: &str = ":1.0";
/// The names that it takes, each on a connection of its own. It has the second only once there is
/// something to type into, on both.
const NAMES: [&str; 2] = ["org.fcitx.Fcitx5", "org.freedesktop.portal.Fcitx"];

/// How systemd's library, which it uses, signs on: all of it at once, before it hears anything. Who it
/// says that it is does not count, since the kernel says that (engine.rs).
const SIGNS_ON: &[u8] = b"\0AUTH EXTERNAL\r\nDATA\r\nNEGOTIATE_UNIX_FD\r\nBEGIN\r\n";
/// What it hears then: that it is taken, with a number for the bus, and that no file is handed over.
const SIGNED_ON: &[u8] = b"DATA\r\nOK 00000000000000000000000000000001\r\nERROR\r\n";

/// What we say that a field can do: show unfinished text, with its looks, and leave the list to us.
const CAPABLE: u64 = 1 << 1 | 1 << 4 | 1 << 39;
/// And that nothing is to be learned in it.
const SENSITIVE: u64 = 1 << 36;
/// Of the keys' state it needs these two. A key with another one held never comes here.
const SHIFT: u32 = 1 << 0;
const CAPS: u32 = 1 << 1;
/// The look of a part that is marked.
const MARKED: i32 = 1 << 4;

const CONTEXT: &str = "org.fcitx.Fcitx.InputContext1";
/// The part of it that is not a field's.
const CONTROLLER: (&str, &str) = ("/controller", "org.fcitx.Fcitx.Controller1");
const NO_METHOD: &str = "it does not have that method";
const UNREADABLE: &str = "it sent what can't be read";
const TOO_LONG: &str = "it sent more than it may";

type Why = &'static str;

/// A text in parts, each with its look.
type Looks = Vec<(String, i32)>;
/// What a program with a panel of its own draws: the unfinished text with its caret, a line of help above and
/// one below, the words with their numbers, which one is marked, which way they go, and whether there are
/// some before and after them.
type Panel = (Looks, i32, Looks, Looks, Vec<(String, String)>, i32, i32, bool, bool);

/// What comes of what it said.
pub enum Told {
    /// It types from now on.
    Ready,
    Answered(Answer),
}

#[derive(Default)]
struct Conn {
    is_signed_on: bool,
    heard: Vec<u8>,
    unsent: Vec<u8>,
}

struct Question {
    number: u64,
    key: Key,
    is_sensitive: bool,
    /// Its word is over: what it leaves unfinished counts no more.
    is_over: bool,
}

/// How far it is. A number is that of the call whose answer is awaited.
enum At {
    Starts,
    Makes(u32),
    Turns(u32, OwnedObjectPath),
    Ready(OwnedObjectPath),
}

/// One start of the program.
pub struct Line {
    /// What the program calls the method that it is to type with.
    method: &'static str,
    /// The call for that, once it types, whose answer is only looked at for a refusal.
    turns: Option<u32>,
    conns: Vec<Conn>,
    /// Which connection has each of `NAMES`.
    owners: [Option<usize>; Self::CONNECTIONS],
    at: At,
    /// Asked before it was ready.
    waits: Option<Question>,
    /// The question that is open, by the number of its call.
    open: Option<(u32, Question)>,
    /// Whether the field was said to be a sensitive one.
    is_sensitive: bool,
    /// Its word is over, which it has not been told yet.
    is_over: bool,
    /// The word as it is now. It says so only when that changes.
    unfinished: String,
    marked: Option<Range<usize>>,
    words: Words,
    /// What it has said since it was last asked something.
    unasked: usize,
    /// Something did not go to it for want of room: from then on it would answer to half of what is said.
    is_deaf: bool,
}

impl Line {
    /// How many connections it opens.
    pub const CONNECTIONS: usize = NAMES.len();

    pub fn new(method: &'static str) -> Line {
        Line {
            method,
            turns: None,
            conns: Vec::new(),
            owners: [None; 2],
            at: At::Starts,
            waits: None,
            open: None,
            is_sensitive: false,
            is_over: false,
            unfinished: String::new(),
            marked: None,
            words: Words::default(),
            unasked: 0,
            is_deaf: false,
        }
    }

    /// One more connection, by its place. None: it has all that it needs.
    pub fn joins(&mut self) -> Option<usize> {
        let place = self.conns.len();
        (place < Self::CONNECTIONS).then(|| self.conns.push(Conn::default()))?;
        Some(place)
    }

    /// What is to be written to a connection. What was written is taken from its front.
    pub fn unsent(&mut self, conn: usize) -> &mut Vec<u8> {
        &mut self.conns[conn].unsent
    }

    pub fn is_ready(&self) -> bool {
        matches!(self.at, At::Ready(_))
    }

    /// `bytes` came on a connection, and `told` is what they say. Err: the program is to be ended, and why;
    /// what it said before that counts.
    pub fn hears(&mut self, conn: usize, bytes: &[u8], told: &mut Vec<Told>) -> Result<(), Why> {
        self.unasked += bytes.len();
        if self.unasked > UNASKED_MAX {
            return Err(TOO_LONG);
        }
        let its = &mut self.conns[conn];
        its.heard.extend_from_slice(bytes);
        if !its.is_signed_on {
            let n = its.heard.len().min(SIGNS_ON.len());
            if its.heard[..n] != SIGNS_ON[..n] {
                return Err("it signs on in a way that is not known");
            }
            if n < SIGNS_ON.len() {
                return Ok(());
            }
            its.heard.drain(..n);
            its.is_signed_on = true;
            its.unsent.extend_from_slice(SIGNED_ON);
        }
        while let Some(said) = Said::first(&mut self.conns[conn].heard)? {
            match said.kind {
                CALL => self.is_asked(conn, &said)?,
                RETURN | ERROR => told.extend(self.is_answered(conn, &said)?),
                SIGNAL => self.shows(conn, &said)?,
                _ => return Err(UNREADABLE),
            }
        }
        Ok(())
    }

    /// It asks something of the bus.
    fn is_asked(&mut self, conn: usize, said: &Said) -> Result<(), Why> {
        let owner = |name: &str| match NAMES.iter().position(|n| *n == name) {
            Some(i) => self.owners[i].map(|conn| format!(":1.{}", conn + 1)),
            None => (name == US).then(|| US.to_owned()),
        };
        let member = said.member.as_deref().filter(|_| said.interface.as_deref() == Some("org.freedesktop.DBus"));
        match member {
            Some("Hello") => self.answers(conn, said, &format!(":1.{}", conn + 1)),
            Some("RequestName") => {
                let (name, _) = said.body::<(String, u32)>()?;
                // (One on each connection: with both on one, the socket would wait for the other.)
                let has_one = self.owners.contains(&Some(conn));
                let place = NAMES.iter().position(|n| *n == name).filter(|i| self.owners[*i].is_none() && !has_one);
                if let Some(place) = place {
                    self.owners[place] = Some(conn);
                }
                // It is its own now; or another one has it.
                self.answers(conn, said, &if place.is_some() { 1u32 } else { 3 })?;
                if place.is_some() && self.owners.iter().all(Option::is_some) { self.begins() } else { Ok(()) }
            }
            // As it ends: nobody else will have it.
            Some("ReleaseName") => self.answers(conn, said, &1u32),
            Some("AddMatch" | "RemoveMatch") => self.answers(conn, said, &()),
            Some("NameHasOwner") => {
                let has = owner(&said.body::<String>()?).is_some();
                self.answers(conn, said, &has)
            }
            Some("GetNameOwner") => match owner(&said.body::<String>()?) {
                Some(owner) => self.answers(conn, said, &owner),
                None => self.refuses(conn, said, "org.freedesktop.DBus.Error.NameHasNoOwner"),
            },
            _ => self.refuses(conn, said, "org.freedesktop.DBus.Error.UnknownMethod"),
        }
    }

    /// It says a good deal that a program with its own panel would draw. Of that the words count, and only
    /// while it is asked about a key: what it says besides is of a word that is over.
    fn shows(&mut self, conn: usize, said: &Said) -> Result<(), Why> {
        let is_panel = (said.interface.as_deref(), said.member.as_deref()) == (Some(CONTEXT), Some("UpdateClientSideUI"));
        if is_panel && self.open.is_some() && self.owners[0] == Some(conn) {
            self.words = words(said.body()?)?;
        }
        Ok(())
    }

    fn is_answered(&mut self, conn: usize, said: &Said) -> Result<Option<Told>, Why> {
        // Only the connection that we ask on answers us.
        let Some(to) = said.reply_to.filter(|_| self.owners[0] == Some(conn)) else { return Ok(None) };
        let is_error = said.kind == ERROR;
        if self.turns.take_if(|call| *call == to).is_some() && is_error {
            return Err(NO_METHOD);
        }
        match &self.at {
            At::Makes(call) if *call == to => {
                if is_error {
                    return Err("it has nothing to type into");
                }
                let (field, _) = said.body::<(OwnedObjectPath, Vec<u8>)>()?;
                self.makes(field)?;
            }
            At::Turns(call, field) if *call == to => {
                if is_error {
                    return Err(NO_METHOD);
                }
                said.body::<()>()?;
                self.at = At::Ready(field.clone());
                if let Some(question) = self.waits.take() {
                    self.asked(question)?;
                }
                return Ok(Some(Told::Ready));
            }
            _ => {}
        }
        let Some((_, question)) = self.open.take_if(|(call, _)| *call == to) else { return Ok(None) };
        if is_error {
            return Err("it refused a key");
        }
        let (events, is_taken) = said.body::<(Vec<(u32, Value)>, bool)>()?;
        let mut finished = String::new();
        for (kind, value) in events {
            match (kind, value) {
                (0, Value::Str(text)) => finished.push_str(&text),
                (1, value) => (self.unfinished, self.marked) = unfinished(value)?,
                // A key of its own, or text of the app's to be taken away: not said to be possible.
                _ => return Err(UNREADABLE),
            }
            if finished.len().max(self.unfinished.len()) > TEXT_MAX {
                return Err(TOO_LONG);
            }
        }
        let answer = Answer { number: question.number, is_taken, finished, unfinished: self.unfinished.clone(), marked: self.marked.clone(), words: self.words.clone() };
        if question.is_over {
            self.has_nothing_unfinished();
        }
        Ok(Some(Told::Answered(answer)))
    }

    /// Both its names are there: it is asked for a field to type into.
    fn begins(&mut self) -> Result<(), Why> {
        let program = vec![("program", "rouge-compositor")];
        self.at = At::Makes(self.calls("/org/freedesktop/portal/inputmethod", "org.fcitx.Fcitx.InputMethod1", "CreateInputContext", &program, true)?);
        Ok(())
    }

    /// The field is there: what it can do, that it has the keyboard, and the method.
    fn makes(&mut self, field: OwnedObjectPath) -> Result<(), Why> {
        self.calls(&field, CONTEXT, "SetCapability", &CAPABLE, false)?;
        self.calls(&field, CONTEXT, "FocusIn", &(), false)?;
        let method = self.method;
        let call = self.calls(CONTROLLER.0, CONTROLLER.1, "SetCurrentIM", &method, true)?;
        self.at = At::Turns(call, field);
        Ok(())
    }

    /// It types with another of its methods from the next key on. The word before was forgotten
    /// (`forgets`), or it would finish that by itself.
    pub fn turns(&mut self, method: &'static str) -> Result<(), Why> {
        self.method = method;
        match &self.at {
            At::Starts | At::Makes(_) => Ok(()),
            At::Turns(_, field) => {
                let field = field.clone();
                let call = self.calls(CONTROLLER.0, CONTROLLER.1, "SetCurrentIM", &method, true)?;
                self.at = At::Turns(call, field);
                Ok(())
            }
            At::Ready(field) => {
                let field = field.clone();
                self.is_told_over(&field)?;
                self.turns = Some(self.calls(CONTROLLER.0, CONTROLLER.1, "SetCurrentIM", &method, true)?);
                Ok(())
            }
        }
    }

    /// It writes down what it has learned. By itself it does so every half hour.
    pub fn saves(&mut self) -> Result<(), Why> {
        if self.is_ready() {
            self.calls(CONTROLLER.0, CONTROLLER.1, "Save", &(), false)?;
        }
        Ok(())
    }

    fn is_told_over(&mut self, field: &OwnedObjectPath) -> Result<(), Why> {
        if std::mem::take(&mut self.is_over) {
            self.calls(field, CONTEXT, "Reset", &(), false)?;
        }
        Ok(())
    }

    /// A key, with its question's number. One is asked at a time. Before it is ready that waits.
    pub fn asks(&mut self, number: u64, key: Key, is_sensitive: bool) -> Result<(), Why> {
        self.asked(Question { number, key, is_sensitive, is_over: false })
    }

    fn asked(&mut self, question: Question) -> Result<(), Why> {
        let At::Ready(field) = &self.at else {
            self.waits = Some(question);
            return Ok(());
        };
        let field = field.clone();
        self.unasked = 0;
        self.is_told_over(&field)?;
        self.is_over = question.is_over;
        if question.is_sensitive != self.is_sensitive {
            self.is_sensitive = question.is_sensitive;
            let capable = CAPABLE | if self.is_sensitive { SENSITIVE } else { 0 };
            self.calls(&field, CONTEXT, "SetCapability", &capable, false)?;
        }
        let key = question.key;
        let state = (u32::from(key.is_shifted) * SHIFT) | (u32::from(key.is_caps) * CAPS);
        let asked = (key.sym.raw(), key.code.raw(), state, false, key.time.millis());
        let call = self.calls(&field, CONTEXT, "ProcessKeyEventBatch", &asked, true)?;
        self.open = Some((call, question));
        Ok(())
    }

    /// The word is over, and finished without it: nothing of it is to come any more.
    pub fn forgets(&mut self) {
        self.has_nothing_unfinished();
        self.is_over = true;
        if let Some(question) = self.waits.as_mut().or(self.open.as_mut().map(|(_, q)| q)) {
            question.is_over = true;
        }
    }

    fn has_nothing_unfinished(&mut self) {
        self.unfinished.clear();
        self.marked = None;
        self.words = Words::default();
    }

    /// Calls the program, by the number that its answer will have.
    fn calls(&mut self, path: &str, interface: &str, member: &str, body: &(impl Serialize + DynamicType), is_awaited: bool) -> Result<u32, Why> {
        let Some(conn) = self.owners[0] else { return Err("it has no name") };
        let call = || {
            let call = Message::method_call(path, member)?.interface(interface)?.sender(US)?.destination(format!(":1.{}", conn + 1))?;
            if is_awaited { call.build(body) } else { call.with_flags(Flags::NoReplyExpected)?.build(body) }
        };
        let call = call().map_err(|_| "a call to it can't be written")?;
        self.sends(conn, &call)?;
        Ok(call.primary_header().serial_num().get())
    }

    fn answers(&mut self, conn: usize, to: &Said, body: &(impl Serialize + DynamicType)) -> Result<(), Why> {
        self.replies(conn, to, |asked| Message::method_return(&asked.header())?.build(body))
    }

    fn refuses(&mut self, conn: usize, to: &Said, name: &str) -> Result<(), Why> {
        self.replies(conn, to, |asked| Message::error(&asked.header(), name)?.build(&"not here"))
    }

    fn replies(&mut self, conn: usize, to: &Said, reply: impl Fn(&Message) -> zbus::Result<Message>) -> Result<(), Why> {
        if to.is_silent {
            return Ok(());
        }
        // The library writes an answer to a message, and what we have is that message's number.
        let asked = || Message::method_call("/", "Asked")?.serial(to.serial).build(&());
        let reply = asked().and_then(|asked| reply(&asked)).map_err(|_| "an answer to it can't be written")?;
        self.sends(conn, &reply)
    }

    fn sends(&mut self, conn: usize, message: &Message) -> Result<(), Why> {
        let kept: usize = self.conns.iter().map(|conn| conn.unsent.len()).sum();
        self.is_deaf |= kept + message.data().len() > UNSENT_MAX;
        if self.is_deaf {
            return Err("it does not take what it is sent");
        }
        self.conns[conn].unsent.extend_from_slice(message.data());
        Ok(())
    }
}

/// The unfinished text, and its mark as fcitx5 shows it by itself: from the caret to the end of the one
/// part that looks marked, if that begins there. With no caret, one at the end.
fn unfinished(value: Value) -> Result<(String, Option<Range<usize>>), Why> {
    type Parts = (Looks, i32);
    // (The library takes it for granted that a value has as many parts as are asked for, and panics.)
    if value.value_signature() != Parts::SIGNATURE {
        return Err(UNREADABLE);
    }
    let (parts, caret) = Parts::try_from(value).map_err(|_| UNREADABLE)?;
    let mut text = String::new();
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (part, look) in parts {
        let begin = text.len();
        text.push_str(&part);
        if look & MARKED != 0 && !part.is_empty() {
            match runs.last_mut().filter(|run| run.end == begin) {
                Some(run) => run.end = text.len(),
                None => runs.push(begin..text.len()),
            }
        }
    }
    let caret = usize::try_from(caret).unwrap_or(text.len());
    let end = match &runs[..] {
        [run] if run.start == caret => run.end,
        _ => caret,
    };
    Ok((text, Some(caret..end)))
}

/// The words of a panel. Their numbers are their places, and its lines of help are never shown.
fn words(panel: Panel) -> Result<Words, Why> {
    let (.., rows, marked, _, has_before, has_after) = panel;
    if rows.len() > ROWS_MAX || rows.iter().any(|(_, word)| word.len() > ROW_MAX) {
        return Err(TOO_LONG);
    }
    let marked = usize::try_from(marked).ok().filter(|at| *at < rows.len());
    Ok(Words { rows: rows.into_iter().map(|(_, word)| word).collect(), marked, has_before, has_after })
}

// The kinds of message.
const CALL: u8 = 1;
const RETURN: u8 = 2;
const ERROR: u8 = 3;
const SIGNAL: u8 = 4;

/// One message, as far as it is looked at.
struct Said {
    kind: u8,
    /// No answer is wanted.
    is_silent: bool,
    serial: NonZeroU32,
    reply_to: Option<u32>,
    interface: Option<String>,
    member: Option<String>,
    signature: Signature,
    body: Data<'static, 'static>,
}

impl Said {
    /// The first message of `heard`, which is taken from there. None: it is not whole yet.
    fn first(heard: &mut Vec<u8>) -> Result<Option<Said>, Why> {
        let Some(head) = heard.first_chunk::<HEAD>() else { return Ok(None) };
        let number = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
        let [order, kind, flags, version, ..] = *head;
        // Both our processors are little-endian, and it runs on the same one.
        if (order, version) != (b'l', 1) {
            return Err(UNREADABLE);
        }
        let serial = NonZeroU32::new(number(8)).ok_or(UNREADABLE)?;
        let begins = (HEAD as u64 + u64::from(number(12))).next_multiple_of(8);
        let ends = begins + u64::from(number(4));
        if ends > MESSAGE_MAX as u64 {
            return Err(TOO_LONG);
        }
        let (begins, ends) = (begins as usize, ends as usize);
        if heard.len() < ends {
            return Ok(None);
        }
        let whole = Data::new(heard.drain(..ends).collect::<Vec<u8>>(), Context::new_dbus(Endian::Little, 0));
        let mut said = Said {
            kind,
            is_silent: flags & Flags::NoReplyExpected as u8 != 0,
            serial,
            reply_to: None,
            interface: None,
            member: None,
            signature: Signature::Unit,
            body: whole.slice(begins..),
        };
        // They begin with their own length, the head's last number.
        let fields = whole.slice(HEAD - 4..begins);
        let (fields, _) = fields.deserialize::<Vec<(u8, Value)>>().map_err(|_| UNREADABLE)?;
        for field in fields {
            match field {
                (2, Value::Str(name)) => said.interface = Some(name.into()),
                (3, Value::Str(name)) => said.member = Some(name.into()),
                (5, Value::U32(to)) => said.reply_to = Some(to),
                (8, Value::Signature(signature)) => said.signature = signature,
                // One that is of another kind than it has to be.
                (2 | 3 | 5 | 8, _) => return Err(UNREADABLE),
                _ => {}
            }
        }
        Ok(Some(said))
    }

    /// What it holds, if that is of this kind and nothing besides.
    fn body<'a, T: Deserialize<'a> + Type>(&'a self) -> Result<T, Why> {
        if self.signature != *T::SIGNATURE {
            return Err(UNREADABLE);
        }
        let (body, len) = self.body.deserialize::<T>().map_err(|_| UNREADABLE)?;
        if len == self.body.len() { Ok(body) } else { Err(UNREADABLE) }
    }
}

#[cfg(test)]
mod tests {
    use smithay::{
        backend::input::InputTime,
        input::keyboard::{Keycode, Keysym},
    };

    use super::*;

    impl Line {
        fn told(&mut self, conn: usize, bytes: &[u8]) -> Result<Vec<Told>, Why> {
            let mut told = Vec::new();
            self.hears(conn, bytes, &mut told).map(|()| told)
        }
    }

    fn key(letter: char) -> Key {
        Key { code: Keycode::new(38), sym: Keysym::from_char(letter), time: InputTime::from_millis(7), is_shifted: letter.is_uppercase(), is_caps: false, is_of_list: false }
    }

    /// A call of the program's, as bytes.
    fn call(serial: u32, member: &str, body: &(impl Serialize + DynamicType)) -> Vec<u8> {
        let call = Message::method_call("/org/freedesktop/DBus", member).unwrap().interface("org.freedesktop.DBus").unwrap();
        call.serial(NonZeroU32::new(serial).unwrap()).build(body).unwrap().data().to_vec()
    }

    /// The program's answer to the call of that number.
    fn answer(to: u32, body: &(impl Serialize + DynamicType)) -> Vec<u8> {
        let asked = Message::method_call("/", "Asked").unwrap().serial(NonZeroU32::new(to).unwrap()).build(&()).unwrap();
        Message::method_return(&asked.header()).unwrap().build(body).unwrap().data().to_vec()
    }

    fn error(to: u32) -> Vec<u8> {
        let asked = Message::method_call("/", "Asked").unwrap().serial(NonZeroU32::new(to).unwrap()).build(&()).unwrap();
        Message::error(&asked.header(), "a.b").unwrap().build(&"no").unwrap().data().to_vec()
    }

    fn signal(body: &(impl Serialize + DynamicType)) -> Vec<u8> {
        Message::signal("/a", CONTEXT, "UpdateClientSideUI").unwrap().build(body).unwrap().data().to_vec()
    }

    /// What was written to the program on a connection, which has taken it.
    fn taken(line: &mut Line, conn: usize) -> Vec<Said> {
        let unsent = line.unsent(conn);
        if unsent.starts_with(SIGNED_ON) {
            unsent.drain(..SIGNED_ON.len());
        }
        let all = std::iter::from_fn(|| Said::first(unsent).unwrap()).collect();
        assert!(unsent.is_empty());
        all
    }

    fn names(all: &[Said]) -> Vec<&str> {
        all.iter().map(|said| said.member.as_deref().unwrap_or("")).collect()
    }

    /// One whose program has its names, and was asked for a field.
    fn named() -> (Line, u32) {
        let mut line = Line::new("hangul");
        for (conn, name) in NAMES.into_iter().enumerate() {
            assert_eq!(line.joins(), Some(conn));
            for said in [SIGNS_ON.to_vec(), call(1, "Hello", &()), call(2, "RequestName", &(name, 3u32))] {
                assert!(line.told(conn, &said).unwrap().is_empty());
            }
        }
        let asked = taken(&mut line, 0);
        assert_eq!(names(&asked), ["", "", "CreateInputContext"]);
        assert_eq!(asked[2].body::<Vec<(String, String)>>().unwrap().len(), 1);
        (line, asked[2].serial.get())
    }

    /// One that was given its field, and was asked for the method.
    fn turning() -> (Line, u32) {
        let (mut line, call) = named();
        let field = (OwnedObjectPath::try_from("/field/1").unwrap(), vec![7u8; 16]);
        assert!(line.told(0, &answer(call, &field)).unwrap().is_empty());
        let asked = taken(&mut line, 0);
        assert_eq!(names(&asked), ["SetCapability", "FocusIn", "SetCurrentIM"]);
        assert_eq!((asked[0].body::<u64>(), asked[2].body::<String>()), (Ok(CAPABLE), Ok("hangul".to_owned())));
        assert!(asked[0].is_silent && asked[1].is_silent && !asked[2].is_silent && !line.is_ready());
        (line, asked[2].serial.get())
    }

    fn ready() -> Line {
        let (mut line, call) = turning();
        assert!(matches!(line.told(0, &answer(call, &())).unwrap()[..], [Told::Ready]) && line.is_ready());
        line
    }

    /// Asks about a key; the number of that call.
    fn asks(line: &mut Line, number: u64, letter: char) -> u32 {
        line.asks(number, key(letter), false).unwrap();
        taken(line, 0).last().unwrap().serial.get()
    }

    /// An answer about a key: what was finished, what is unfinished, whether the key was taken.
    fn typed(to: u32, finished: &str, unfinished: Option<(Vec<(&'static str, i32)>, i32)>, is_taken: bool) -> Vec<u8> {
        let mut events = vec![(0u32, Value::from(finished))];
        events.extend(unfinished.map(|parts| (1, Value::from(parts))));
        answer(to, &(events, is_taken))
    }

    /// The panel with these words, the second marked.
    fn panel(words: &[&str]) -> Vec<u8> {
        let none = Vec::<(&str, i32)>::new;
        let rows: Vec<(String, &str)> = words.iter().enumerate().map(|(i, word)| (format!("{}. ", i + 1), *word)).collect();
        signal(&(none(), -1i32, none(), vec![("help", 0i32)], rows, 1i32, 0i32, false, true))
    }

    fn answered(told: Vec<Told>) -> Answer {
        match told.into_iter().next() {
            Some(Told::Answered(answer)) => answer,
            _ => panic!("no answer"),
        }
    }

    fn texts(answer: &Answer) -> (&str, &str, Option<Range<usize>>, bool) {
        (&answer.finished, &answer.unfinished, answer.marked.clone(), answer.is_taken)
    }

    /// Numbers that look random, the same ones each time.
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n as u64) as usize
        }

        /// `bytes` with a few of them changed, cut or doubled.
        fn change(&mut self, bytes: &[u8]) -> Vec<u8> {
            let mut bytes = bytes.to_vec();
            for _ in 0..1 + self.below(6) {
                let at = self.below(bytes.len());
                match self.below(8) {
                    0 => bytes.truncate(at + 1),
                    1 => bytes.insert(at, self.below(256) as u8),
                    2 => drop(bytes.remove(at)),
                    3 => bytes[at] ^= 1 << self.below(8),
                    // The letters that kinds are written with.
                    4 | 5 => bytes[at] = b"ybnqiuxtdsogavh(){}m\0"[self.below(21)],
                    6 => bytes[at] = [0, 1, 4, 0x7f, 0x80, 0xff][self.below(6)],
                    _ => bytes[at] = self.below(256) as u8,
                }
                if bytes.is_empty() {
                    bytes.push(0);
                }
            }
            bytes
        }
    }

    #[test]
    fn a_word_is_typed() {
        let mut line = ready();
        line.asks(1, key('G'), false).unwrap();
        let asked = taken(&mut line, 0);
        assert_eq!(names(&asked), ["ProcessKeyEventBatch"]);
        assert_eq!(asked[0].body::<(u32, u32, u32, bool, u32)>(), Ok((u32::from('G'), 38, SHIFT, false, 7)));
        let told = line.told(0, &typed(asked[0].serial.get(), "", Some((vec![("\u{314e}", MARKED)], 3)), true)).unwrap();
        assert_eq!(texts(&answered(told)), ("", "\u{314e}", Some(3..3), true));
        // It says nothing of what did not change.
        let call = asks(&mut line, 2, 'x');
        let told = answered(line.told(0, &typed(call, "", None, true)).unwrap());
        assert_eq!((told.number, texts(&told)), (2, ("", "\u{314e}", Some(3..3), true)));
        let call = asks(&mut line, 3, ' ');
        let told = line.told(0, &typed(call, "\u{314e}", Some((vec![], -1)), false)).unwrap();
        assert_eq!(texts(&answered(told)), ("\u{314e}", "", Some(0..0), false));
    }

    /// They are part of the next answer, stay until it says others, and go with their word.
    #[test]
    fn words_come_with_the_answer() {
        let mut line = ready();
        let two = || Words { rows: vec!["ab".into(), "c".into()], marked: Some(1), has_before: false, has_after: true };
        let nihao = || Some((vec![("ni", 8)], 2));
        // Of no key.
        assert!(line.told(0, &panel(&["ab"])).unwrap().is_empty());
        let call = asks(&mut line, 1, 'n');
        // Not on the line that we ask on.
        line.told(1, &panel(&["ab"])).unwrap();
        assert!(line.told(0, &panel(&["ab", "c"])).unwrap().is_empty());
        assert!(answered(line.told(0, &typed(call, "", nihao(), true)).unwrap()).words == two());
        let call = asks(&mut line, 2, 'i');
        assert!(answered(line.told(0, &typed(call, "", None, true)).unwrap()).words == two());
        let call = asks(&mut line, 3, '2');
        line.told(0, &panel(&[])).unwrap();
        assert!(answered(line.told(0, &typed(call, "c", Some((vec![], 0)), true)).unwrap()).words == Words { has_after: true, ..Words::default() });
        // The word ends while the question is open.
        let call = asks(&mut line, 4, 'n');
        line.forgets();
        line.told(0, &panel(&["ab", "c"])).unwrap();
        line.told(0, &typed(call, "", nihao(), true)).unwrap();
        let call = asks(&mut line, 5, 'n');
        assert!(answered(line.told(0, &typed(call, "", None, false)).unwrap()).words == Words::default());
    }

    #[test]
    fn a_list_has_a_longest() {
        let long = "x".repeat(ROW_MAX + 1);
        for (words, is_taken) in [(vec!["a"; ROWS_MAX], true), (vec!["a"; ROWS_MAX + 1], false), (vec![&long[1..]], true), (vec![&long[..]], false)] {
            let mut line = ready();
            asks(&mut line, 1, 'n');
            assert_eq!(line.told(0, &panel(&words)).is_ok(), is_taken);
        }
    }

    /// Another method is told at once, and whenever that is, it is the last one that it types with.
    #[test]
    fn it_turns_to_another_method() {
        let turned = |line: &mut Line| {
            let asked = taken(line, 0);
            let methods = asked.iter().filter(|said| said.member.as_deref() == Some("SetCurrentIM")).map(|said| said.body::<String>().unwrap()).collect::<Vec<_>>();
            (names(&asked).join(" "), methods, asked.last().map_or(0, |said| said.serial.get()))
        };
        let (mut line, call) = named();
        line.turns("pinyin").unwrap();
        let field = (OwnedObjectPath::try_from("/field/1").unwrap(), vec![7u8; 16]);
        line.told(0, &answer(call, &field)).unwrap();
        assert_eq!(turned(&mut line).1, ["pinyin"]);

        let (mut line, first) = turning();
        line.turns("pinyin").unwrap();
        let (_, methods, second) = turned(&mut line);
        assert_eq!(methods, ["pinyin"]);
        assert!(line.told(0, &answer(first, &())).unwrap().is_empty() && !line.is_ready());
        assert!(matches!(line.told(0, &answer(second, &())).unwrap()[..], [Told::Ready]));

        // Once it types nobody waits for that, and the word before is over first.
        let call = asks(&mut line, 1, 'n');
        line.told(0, &typed(call, "", Some((vec![("n", 8)], 1)), true)).unwrap();
        line.forgets();
        line.turns("hangul").unwrap();
        let (said, methods, call) = turned(&mut line);
        assert_eq!((said.as_str(), &methods[..]), ("Reset SetCurrentIM", &["hangul".to_owned()][..]));
        line.asks(2, key('g'), false).unwrap();
        assert_eq!(turned(&mut line).0, "ProcessKeyEventBatch");
        assert!(line.told(0, &error(call)).is_err());
    }

    #[test]
    fn a_mark_is_one_part_that_begins_at_the_caret() {
        let marked = |parts: Vec<(&'static str, i32)>, caret: i32| unfinished(Value::from((parts, caret))).unwrap().1.unwrap();
        assert_eq!(marked(vec![("ab", MARKED), ("c", MARKED | 8), ("d", 8)], 0), 0..3);
        assert_eq!(marked(vec![("ab", 8), ("cd", MARKED)], 2), 2..4);
        assert_eq!(marked(vec![("ab", 8), ("cd", MARKED)], 4), 4..4);
        assert_eq!(marked(vec![("a", MARKED), ("b", 0), ("c", MARKED)], 0), 0..0);
        assert_eq!(marked(vec![("ab", 0)], -1), 2..2);
    }

    /// The names that it asks after, and what it is not told.
    #[test]
    fn it_is_answered_as_by_a_bus() {
        let mut line = ready();
        let mut asks = |member: &str, name: &str| {
            line.told(1, &call(9, member, &name)).unwrap();
            taken(&mut line, 1).pop().unwrap()
        };
        assert_eq!(asks("GetNameOwner", US).body::<String>(), Ok(US.to_owned()));
        assert_eq!(asks("GetNameOwner", NAMES[0]).body::<String>(), Ok(":1.1".to_owned()));
        assert_eq!(asks("NameHasOwner", NAMES[1]).body::<bool>(), Ok(true));
        assert_eq!(asks("NameHasOwner", "org.freedesktop.portal.Desktop").body::<bool>(), Ok(false));
        assert_eq!((asks("GetNameOwner", "a.b").kind, asks("ListNames", "").kind), (ERROR, ERROR));
        assert_eq!((asks("AddMatch", "type='signal'").kind, asks("AddMatch", "").reply_to), (RETURN, Some(9)));
        line.told(1, &call(3, "RequestName", &(NAMES[0], 0u32))).unwrap();
        assert_eq!(taken(&mut line, 1).pop().unwrap().body::<u32>(), Ok(3));
        assert_eq!(line.joins(), None);
    }

    /// Whatever comes in one piece can come in two.
    #[test]
    fn a_message_is_cut_at_every_byte() {
        let first = [SIGNS_ON.to_vec(), call(1, "Hello", &())].concat();
        for cut in 0..=first.len() {
            let mut line = Line::new("hangul");
            line.joins();
            line.told(0, &first[..cut]).unwrap();
            line.told(0, &first[cut..]).unwrap();
            assert_eq!(taken(&mut line, 0).pop().unwrap().body::<String>(), Ok(":1.1".to_owned()));
        }
        let mut line = ready();
        for cut in 0.. {
            let call = asks(&mut line, cut as u64, 'g');
            let said = typed(call, "a", Some((vec![("\u{314e}", MARKED)], 3)), true);
            if cut == said.len() {
                break;
            }
            assert!(line.told(0, &said[..cut]).unwrap().is_empty());
            assert_eq!(answered(line.told(0, &said[cut..]).unwrap()).number, cut as u64);
        }
    }

    #[test]
    fn a_length_is_judged_before_anything_of_it_is_kept() {
        for at in [4, 12] {
            for length in [MESSAGE_MAX as u32, u32::MAX - 7, u32::MAX] {
                let mut head = call(1, "Hello", &())[..HEAD].to_vec();
                head[at..at + 4].copy_from_slice(&length.to_le_bytes());
                assert_eq!(Said::first(&mut head).err(), Some(TOO_LONG));
            }
        }
        // The longest one that is waited for.
        let mut head = call(1, "Hello", &())[..HEAD].to_vec();
        head[4..8].copy_from_slice(&(MESSAGE_MAX as u32 - 16).to_le_bytes());
        head[12..16].copy_from_slice(&0u32.to_le_bytes());
        assert!(matches!(Said::first(&mut head), Ok(None)));
    }

    #[test]
    fn a_text_has_a_longest() {
        for (len, is_taken) in [(TEXT_MAX, true), (TEXT_MAX + 1, false)] {
            let text: &'static str = "x".repeat(len).leak();
            let mut line = ready();
            let call = asks(&mut line, 1, 'g');
            assert_eq!(line.told(0, &typed(call, text, None, true)).is_ok(), is_taken);
            let mut line = ready();
            let call = asks(&mut line, 1, 'g');
            assert_eq!(line.told(0, &typed(call, "", Some((vec![(text, 0)], 0)), true)).is_ok(), is_taken);
        }
    }

    #[test]
    fn what_it_does_not_take_is_kept_up_to_a_bound() {
        let mut line = ready();
        let sent = (0..10_000).take_while(|n| line.asks(*n, key('g'), false).is_ok()).count();
        assert!(sent > 100 && line.unsent(0).len() <= UNSENT_MAX && line.unsent(0).len() > UNSENT_MAX - 512);
        // What did not go is not made up for by what goes later.
        line.unsent(0).clear();
        assert!(line.asks(1, key('g'), false).is_err());
    }

    #[test]
    fn what_nobody_asked_for_is_dropped_up_to_a_bound() {
        let noise = signal(&"x".repeat(1000));
        let mut line = ready();
        let says = |line: &mut Line| (0..).take_while(|_| line.told(0, &noise).is_ok_and(|told| told.is_empty())).take(5000).count();
        let first = says(&mut line);
        assert!(first * noise.len() <= UNASKED_MAX && (first + 2) * noise.len() + 2000 > UNASKED_MAX);
        // A question begins it again.
        let mut line = ready();
        for _ in 0..3 {
            for _ in 0..UNASKED_MAX / noise.len() / 2 {
                assert!(line.told(0, &noise).unwrap().is_empty());
            }
            let call = asks(&mut line, 1, 'g');
            line.told(0, &typed(call, "", None, true)).unwrap();
        }
    }

    /// What it said counts up to what can't be read, however the bytes come.
    #[test]
    fn an_answer_before_the_end_counts() {
        let mut line = ready();
        let call = asks(&mut line, 1, 'g');
        let mut bytes = typed(call, "", Some((vec![("\u{314e}", MARKED)], 3)), true);
        bytes.extend([7; HEAD]);
        let mut told = Vec::new();
        assert!(line.hears(0, &bytes, &mut told).is_err());
        assert_eq!(texts(&answered(told)), ("", "\u{314e}", Some(3..3), true));
    }

    /// Its socket goes with its second connection, so that has to come: one can't have both names.
    #[test]
    fn a_connection_has_one_name() {
        let mut line = Line::new("hangul");
        line.joins();
        line.told(0, SIGNS_ON).unwrap();
        for (serial, name) in (1..).zip(NAMES) {
            line.told(0, &call(serial, "RequestName", &(name, 3u32))).unwrap();
        }
        let said: Vec<u32> = taken(&mut line, 0).iter().map(|said| said.body().unwrap()).collect();
        assert_eq!(said, [1, 3]);
    }

    /// The word that was forgotten with its question still open is in no later answer.
    #[test]
    fn a_word_that_is_over_stays_over() {
        let mut line = ready();
        let call = asks(&mut line, 1, 'g');
        line.forgets();
        // It hears of that with the next key, and of nothing before.
        assert!(line.unsent(0).is_empty());
        line.told(0, &typed(call, "", Some((vec![("\u{314e}", MARKED)], 3)), true)).unwrap();
        assert!(line.unsent(0).is_empty());
        line.asks(2, key('k'), false).unwrap();
        let asked = taken(&mut line, 0);
        assert_eq!(names(&asked), ["Reset", "ProcessKeyEventBatch"]);
        let call = asked[1].serial.get();
        assert_eq!(texts(&answered(line.told(0, &typed(call, "", None, false)).unwrap())), ("", "", None, false));
    }

    /// A key asked about before it is ready is asked about then, and forgotten then if its word is over.
    #[test]
    fn a_question_waits_for_the_start() {
        for is_over in [false, true] {
            let (mut line, call) = turning();
            line.asks(5, key('g'), false).unwrap();
            if is_over {
                line.forgets();
            }
            assert!(line.unsent(0).is_empty());
            assert!(matches!(line.told(0, &answer(call, &())).unwrap()[..], [Told::Ready]));
            let asked = taken(&mut line, 0);
            let last = asked.last().unwrap();
            assert_eq!(answered(line.told(0, &typed(last.serial.get(), "", None, true)).unwrap()).number, 5);
            // Its word is over for the next key.
            line.asks(6, key('g'), false).unwrap();
            assert_eq!(names(&taken(&mut line, 0)), ["Reset", "ProcessKeyEventBatch"][usize::from(!is_over)..]);
        }
    }

    #[test]
    fn a_sensitive_field_is_said_to_be_one() {
        let mut line = ready();
        let mut asks = |is_sensitive: bool| {
            line.asks(1, key('g'), is_sensitive).unwrap();
            let asked = taken(&mut line, 0);
            asked.iter().find(|said| said.member.as_deref() == Some("SetCapability")).map(|said| said.body::<u64>().unwrap())
        };
        assert_eq!([asks(false), asks(true), asks(true), asks(false)], [None, Some(CAPABLE | SENSITIVE), None, Some(CAPABLE)]);
    }

    /// Each ends the program: a refusal where it has to answer, and an answer of another kind.
    #[test]
    fn what_cannot_be_used_ends_it() {
        let (mut line, call) = named();
        assert!(line.told(0, &error(call)).is_err());
        let (mut line, call) = named();
        assert!(line.told(0, &answer(call, &"/field/1")).is_err());
        let (mut line, call) = turning();
        assert!(line.told(0, &error(call)).is_err());
        let events = |kind: u32, value: Value<'static>| (vec![(kind, value)], true);
        for body in [
            events(0, Value::from(7u32)),
            events(1, Value::from("text")),
            // With fewer parts than are read, and with none that is a text.
            events(1, Value::from((vec![("a", 0i32)],))),
            events(1, Value::from((1i32, 1i32))),
            events(1, Value::from((vec![("a",)], 1i32))),
            events(2, Value::from((1u32, 1u32, false))),
            events(3, Value::from((-1i32, 1u32))),
            events(9, Value::from("text")),
        ] {
            let mut line = ready();
            let call = asks(&mut line, 1, 'g');
            assert!(line.told(0, &answer(call, &body)).is_err());
        }
        let mut line = ready();
        let call = asks(&mut line, 1, 'g');
        assert!(line.told(0, &error(call)).is_err());
        let mut line = Line::new("hangul");
        line.joins();
        assert!(line.told(0, b"\0AUTH ANONYMOUS\r\n").is_err());
    }

    /// An answer to nothing that was asked, or on the other connection, is nobody's.
    #[test]
    fn an_answer_is_to_a_question() {
        let mut line = ready();
        let call = asks(&mut line, 1, 'g');
        assert!(line.told(0, &typed(call + 1000, "a", None, true)).unwrap().is_empty());
        assert!(line.told(1, &typed(call, "a", None, true)).unwrap().is_empty());
        assert_eq!(answered(line.told(0, &typed(call, "a", None, true)).unwrap()).finished, "a");
        assert!(line.told(0, &typed(call, "a", None, true)).unwrap().is_empty());
    }

    /// Nothing that it can send makes this program end: every kind of message, changed at random.
    #[test]
    fn no_bytes_end_this_program() {
        let mut dice = Dice(0x2545_f491_4f6c_dd1d);
        let word = |to| typed(to, "\u{d55c}", Some((vec![("\u{ae00}", MARKED), ("ab", 8)], 3)), true);
        let whole = [
            call(1, "RequestName", &(NAMES[0], 3u32)),
            call(1, "AddMatch", &"type='signal'"),
            answer(5, &(OwnedObjectPath::try_from("/field/1").unwrap(), vec![7u8; 16])),
            word(5),
            error(5),
            panel(&["\u{4f60}\u{597d}", "b", "c"]),
        ];
        for _ in 0..400_000 {
            let mut heard = dice.change(&whole[dice.0 as usize % whole.len()]);
            while let Ok(Some(said)) = Said::first(&mut heard) {
                let _ = said.body::<(String, u32)>();
                let _ = said.body::<String>();
                let _ = said.body::<(OwnedObjectPath, Vec<u8>)>();
                let _ = said.body().map(words);
                for (_, value) in said.body::<(Vec<(u32, Value)>, bool)>().map(|(events, _)| events).unwrap_or_default() {
                    let _ = unfinished(value);
                }
            }
        }
        // And in its place, with a question open.
        for _ in 0..20_000 {
            let mut line = ready();
            let call = asks(&mut line, 1, 'g');
            let conn = dice.below(2);
            let _ = line.told(conn, &dice.change(&word(call)));
            let _ = line.told(conn, &dice.change(&whole[dice.0 as usize % whole.len()]));
        }
    }
}
