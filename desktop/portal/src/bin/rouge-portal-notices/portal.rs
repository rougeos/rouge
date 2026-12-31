//! `org.freedesktop.impl.portal.Notification`, as the portal's front end calls it.
//!
//! An app hears nothing of what comes of a notice: the front end answers it before it calls here.
use std::collections::HashMap;
use std::num::NonZeroU32;

use rouge_bus::{Takes, is_from_bus};
use rouge_portal::text;
use tokio::sync::mpsc;
use zbus::Message;
use zbus::export::async_trait::async_trait;
use zbus::message::Type as Kind;
use zbus::zvariant::{DeserializeDict, Type, Value};

use crate::{Event, rules};

pub const INTERFACE: &str = "org.freedesktop.impl.portal.Notification";
/// Who may call: the portal's front end, and nobody else.
pub const FRONT_END: &str = "org.freedesktop.portal.Desktop";
/// The longest word of an app's for a notice, in bytes.
const LONGEST_ID: usize = 255;

/// What the front end reads as it starts. Its calls do not come here (`FrontEnd`), so whoever else calls
/// is told that there is no such method.
pub struct Portal;

#[zbus::interface(name = "org.freedesktop.impl.portal.Notification")]
impl Portal {
    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        2
    }

    /// Nothing of the second version that an app could ask for.
    #[zbus(property)]
    fn supported_options(&self) -> HashMap<String, Value<'static>> {
        HashMap::new()
    }
}

/// Takes the front end's calls where they are read, in the bus's order, and follows who the front end is.
#[derive(Debug)]
pub struct FrontEnd {
    tell: mpsc::Sender<Event>,
    /// The question to the bus about who has the name, by its number.
    question: NonZeroU32,
    owner: Option<String>,
}

impl FrontEnd {
    /// `question` is the call to the bus that asks who the front end is. It is still to be sent.
    pub fn new(tell: mpsc::Sender<Event>, question: &Message) -> Self {
        Self { tell, question: question.primary_header().serial_num(), owner: None }
    }

    /// Whether it is the bus's word about the front end's name.
    fn hears(&mut self, message: &Message) -> bool {
        if !is_from_bus(message) {
            return false;
        }
        let (header, body) = (message.header(), message.body());
        match message.message_type() {
            Kind::Signal if header.member().is_some_and(|member| member == "NameOwnerChanged") => match body.deserialize::<(&str, &str, &str)>() {
                Ok((FRONT_END, _, owner)) => self.owner = Some(owner.to_owned()).filter(|owner| !owner.is_empty()),
                _ => return false,
            },
            Kind::MethodReturn if header.reply_serial() == Some(self.question) => self.owner = body.deserialize::<String>().ok(),
            // Nobody has it yet.
            Kind::Error if header.reply_serial() == Some(self.question) => self.owner = None,
            _ => return false,
        }
        true
    }

    fn calls(&self, message: &Message) -> bool {
        let header = message.header();
        let sender = header.sender().map(|sender| sender.as_str());
        message.message_type() == Kind::MethodCall && header.interface().is_some_and(|name| name == INTERFACE) && sender.is_some() && sender == self.owner.as_deref()
    }
}

#[async_trait]
impl Takes for FrontEnd {
    async fn take(&mut self, message: &Message) -> bool {
        if self.calls(message) {
            // When nobody takes it the program is ending.
            let _ = self.tell.send(Event::Called(message.clone())).await;
            return true;
        }
        self.hears(message)
    }
}

/// What an app asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    /// None: there is nothing to show.
    Add { app: String, id: String, notice: Option<rules::Notice> },
    TakeBack { app: String, id: String },
}

/// The names of the portal. A key that is not here is not looked at: a sound, a color, buttons, a
/// picture. Nor is `priority`: what is urgent for an app is not for the person.
#[derive(Debug, DeserializeDict, Type)]
#[zvariant(signature = "dict", crate = "zbus::zvariant")]
struct Words {
    title: Option<String>,
    body: Option<String>,
    #[zvariant(rename = "markup-body")]
    markup_body: Option<String>,
    #[zvariant(rename = "display-hint")]
    display_hint: Option<Vec<String>>,
}

/// An error says which rule it breaks, in our words. The front end writes it to its log.
pub fn read(call: &Message, now: u64) -> Result<Asked, &'static str> {
    const WRONG: &str = "it is not as the interface has it, or too long";
    let (header, body) = (call.header(), call.body());
    let asked = match header.member().map(|member| member.as_str()) {
        Some("AddNotification") => {
            let (app, id, words): (String, String, Words) = body.deserialize().map_err(|_| WRONG)?;
            Asked::Add { app, id, notice: notice(words, now) }
        }
        Some("RemoveNotification") => {
            let (app, id) = body.deserialize().map_err(|_| WRONG)?;
            Asked::TakeBack { app, id }
        }
        _ => return Err("there is no such method"),
    };
    let (Asked::Add { id, .. } | Asked::TakeBack { id, .. }) = &asked;
    if id.len() > LONGEST_ID { Err("the notification's id is too long") } else { Ok(asked) }
}

fn notice(words: Words, posted: u64) -> Option<rules::Notice> {
    let title = text::title(&words.title.unwrap_or_default());
    let body = match (words.markup_body, words.body) {
        (Some(marked), _) => text::body(&text::unmarked(&marked)),
        (None, plain) => text::body(&plain.unwrap_or_default()),
    };
    if title.is_empty() && body.is_empty() {
        return None;
    }
    let hints = words.display_hint.unwrap_or_default();
    let has = |hint: &str| hints.iter().any(|its| its == hint);
    Some(rules::Notice { title, body, posted, is_transient: has("transient"), is_quiet: has("tray") })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(member: &str, body: &(impl serde::Serialize + zbus::zvariant::DynamicType)) -> Message {
        Message::method_call("/a", member).expect("a call").interface(INTERFACE).expect("a name").build(body).expect("a message")
    }

    fn add(id: &str, words: &[(&str, Value<'_>)]) -> Result<Asked, &'static str> {
        let words: HashMap<&str, &Value<'_>> = words.iter().map(|(key, value)| (*key, value)).collect();
        read(&call("AddNotification", &("org.example.Chat", id, words)), 7)
    }

    fn shown(words: &[(&str, Value<'_>)]) -> Option<rules::Notice> {
        match add("a", words) {
            Ok(Asked::Add { notice, .. }) => notice,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_notice_is_its_title_and_its_text() {
        let every = [
            ("title", "T".into()), ("body", "B".into()), ("priority", "urgent".into()), ("default-action", "app.open".into()), ("default-action-target", 3_u32.into()),
            ("category", "im.received".into()), ("sound", "silent".into()), ("buttons", vec![1_u32].into()), ("unheard-of", 1.5_f64.into()),
        ];
        let expected = rules::Notice { title: "T".into(), body: "B".into(), posted: 7, is_transient: false, is_quiet: false };
        assert_eq!(shown(&every), Some(expected.clone()));
        assert_eq!(shown(&[("title", "T".into())]), Some(rules::Notice { body: String::new(), ..expected.clone() }));
        assert_eq!(shown(&[("body", "B".into())]), Some(rules::Notice { title: String::new(), ..expected.clone() }));
        for (hints, is_transient, is_quiet) in [(vec!["transient"], true, false), (vec!["tray", "persistent"], false, true), (vec![], false, false)] {
            assert_eq!(shown(&[("title", "T".into()), ("body", "B".into()), ("display-hint", hints.into())]), Some(rules::Notice { is_transient, is_quiet, ..expected.clone() }));
        }
    }

    #[test]
    fn markup_goes_before_the_plain_text() {
        let words = [("title", "<b>T</b>".into()), ("body", "plain".into()), ("markup-body", "<b>a &amp; b</b>".into())];
        let notice = shown(&words).expect("a notice");
        assert_eq!((notice.title.as_str(), notice.body.as_str()), ("<b>T</b>", "a & b"));
    }

    #[test]
    fn one_with_nothing_to_see_is_none() {
        for words in [vec![], vec![("title", " \n\u{200b}".into())], vec![("priority", "high".into())], vec![("title", "".into()), ("markup-body", "<b></b>".into())]] {
            assert_eq!(shown(&words), None);
        }
    }

    #[test]
    fn what_breaks_a_rule_is_an_error_in_our_words() {
        let title = || vec![("title", Value::from("secret"))];
        assert!(add(&"i".repeat(255), &title()).is_ok());
        assert!(add("", &title()).is_ok());
        let errors = [
            add(&"i".repeat(256), &title()),
            add("a", &[("title", 3_u32.into())]),
            add("a", &[("title", "secret".into()), ("display-hint", "secret".into())]),
            read(&call("AddNotification", &("a.b", "a")), 0),
            read(&call("RemoveNotification", &("a.b", "i".repeat(256))), 0),
            read(&call("RemoveNotification", &("a.b",)), 0),
            read(&call("secret", &()), 0),
        ];
        for error in errors {
            assert!(!error.expect_err("an error").contains("secret"));
        }
        assert_eq!(read(&call("RemoveNotification", &("a.b", "x")), 0), Ok(Asked::TakeBack { app: "a.b".into(), id: "x".into() }));
    }
}
