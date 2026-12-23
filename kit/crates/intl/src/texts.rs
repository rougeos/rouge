//! Messages in the languages of the person at the screen, from the catalogs of the image.
//!
//! A catalog is `<folder>/<domain>/<language>.json`, one language of one domain, each message
//! under its id as MF2; what else the file holds is not read here:
//!
//! ```json
//! { "messages": { "tAGttTWJ": "{$name} est déconnecté" } }
//! ```
//!
//! A language is named by the shortest tag that means it: `pt` for the Portuguese of Brazil,
//! `pt-PT` for that of Portugal, `zh` and `zh-Hant`.

use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Deserialize;

use crate::data::FormatData;
use crate::format::{format, Part};
use crate::formats::Clock;
use crate::language::{with_parents, Rules};
use crate::message::Message;
use crate::msg::{text_of, Msg, Value};

/// The most lines said on the error output of messages that cannot be shown.
const MOST_TOLD: usize = 100;

/// Shows messages in a person's languages. The catalogs of a domain are read at its first
/// message, and kept. When the languages change, make another.
pub struct Texts {
    languages: Vec<String>,
    formats: Option<String>,
    data: Option<FormatData>,
    clock: Clock,
    folder: PathBuf,
    domains: Mutex<HashMap<String, Arc<Domain>>>,
    /// The lines that were said on the error output.
    told: Mutex<HashSet<String>>,
}

/// The catalogs of a domain that messages are looked for in, in order: the language's own, its
/// parents', English's.
struct Domain {
    catalogs: Vec<Catalog>,
    /// For a message's own English, when no catalog has it.
    english: Rules,
}

struct Catalog {
    messages: HashMap<String, String>,
    rules: Rules,
}

impl Texts {
    /// `languages` in the person's order, as BCP 47 tags (`fr-CH`), and the folder of the
    /// catalogs. A tag that is not a language's is passed over; with none left, all is in English.
    pub fn new<L: Into<String>>(languages: impl IntoIterator<Item = L>, folder: impl Into<PathBuf>) -> Texts {
        let languages = languages.into_iter().map(Into::into).collect();
        Texts { languages, formats: None, data: None, clock: Clock::Machine, folder: folder.into(), domains: Mutex::default(), told: Mutex::default() }
    }

    /// With how dates, lists and the rest are written. Without it they have a plain form that is
    /// the same in every language.
    pub fn with_data(mut self, data: FormatData) -> Texts {
        self.data = Some(data);
        self
    }

    /// With another clock than the machine's.
    pub fn with_clock(mut self, clock: Clock) -> Texts {
        self.clock = clock;
        self
    }

    /// Writes numbers as another language's region does (`de-CH`), whatever language the text is
    /// in. Dates and the rest follow that region too, in the words of the text's language. A
    /// setting of the person's is part of the tag: `de-CH-u-hc-h12` has clocks of twelve hours.
    pub fn with_formats(mut self, formats: &str) -> Texts {
        self.formats = Some(formats.to_owned());
        self
    }

    /// The message as text. There is always one: in the first of the person's languages that the
    /// domain has, or that language's parents; else in English; else a fixed line, with the
    /// domain and the id on the error output.
    pub fn text(&self, msg: &Msg) -> String {
        text_of(&self.parts(msg))
    }

    /// The same, with the tags around parts of it.
    pub fn parts(&self, msg: &Msg) -> Vec<Part> {
        let domain = self.domain(msg.domain());
        for catalog in &domain.catalogs {
            let Some(message) = catalog.messages.get(msg.id()) else { continue };
            match msg.parts(message, &catalog.rules) {
                Ok(parts) => return parts,
                Err(e) => self.tell(format!("the message {} of {} cannot be read: {e}", shown(msg.id()), shown(msg.domain()))),
            }
        }
        msg.parts_in_english(&domain.english).unwrap_or_else(|| {
            self.tell(format!("no text for the message {} of {}", shown(msg.id()), shown(msg.domain())));
            self.parts(&Msg::english("kit-intl", "This message cannot be shown."))
        })
    }

    /// A value alone, written as the messages of `domain` write it: `texts.value("updates",
    /// time, ":date length=long")`. The function and its options are those of a message.
    pub fn value(&self, domain: &str, value: impl Into<Value>, function: &str) -> String {
        let value = value.into();
        let message = Message::parse(&format!("{{$value {function}}}"));
        debug_assert!(message.is_ok(), "{function:?}: {}", message.unwrap_err());
        let Ok(message) = message else { return value.as_text().into_owned() };
        let domain = self.domain(domain);
        let rules = domain.catalogs.first().map_or(&domain.english, |catalog| &catalog.rules);
        text_of(&format(&message, &[("value".to_owned(), value)].into(), rules))
    }

    /// Says a line on the error output, once. Another process may send any number of messages that
    /// have no text, so after a hundred lines the last one says that no more are told.
    fn tell(&self, line: String) {
        let mut told = locked(&self.told);
        if told.len() > MOST_TOLD || told.contains(&line) {
            return;
        }
        if told.len() == MOST_TOLD {
            eprintln!("kit-intl: no more of these are told");
        } else {
            eprintln!("kit-intl: {line}");
        }
        told.insert(line);
    }

    fn domain(&self, name: &str) -> Arc<Domain> {
        if let Some(domain) = locked(&self.domains).get(name) {
            return domain.clone();
        }
        let domain = Arc::new(self.read_domain(name));
        // A name with no catalog is not kept: another process may send any number of them.
        if !domain.catalogs.is_empty() {
            locked(&self.domains).insert(name.to_owned(), domain.clone());
        }
        domain
    }

    fn read_domain(&self, name: &str) -> Domain {
        let rules = |language: &str, formats: &str| {
            let mut rules = Rules::new(language, self.formats.as_deref().unwrap_or(formats));
            (rules.formats.data, rules.formats.clock) = (self.data.clone(), self.clock);
            // A message that a language's catalog lacks is its parent's.
            let own = with_parents(language).into_iter().rev().filter_map(|tag| self.read_catalog("kit-intl", &tag));
            rules.own = own.flatten().collect();
            rules
        };
        let read = |language: &str, formats: &str| Some(Catalog { messages: self.read_catalog(name, language)?, rules: rules(language, formats) });
        for wanted in &self.languages {
            let tags = with_parents(wanted);
            let mut catalogs: Vec<Catalog> = tags.iter().filter_map(|tag| read(tag, wanted)).collect();
            // English needs no catalog: the messages themselves are written in it.
            if tags.iter().any(|tag| tag == "en") {
                return Domain { catalogs, english: rules("en", wanted) };
            }
            if !catalogs.is_empty() {
                catalogs.extend(read("en", "en"));
                return Domain { catalogs, english: rules("en", "en") };
            }
        }
        Domain { catalogs: read("en", "en").into_iter().collect(), english: rules("en", "en") }
    }

    fn read_catalog(&self, domain: &str, language: &str) -> Option<HashMap<String, String>> {
        #[derive(Deserialize)]
        struct File {
            messages: HashMap<String, String>,
        }
        // The name may be another process's: it names a folder of ours and nothing else.
        if !domain.starts_with(|c: char| c.is_ascii_alphanumeric()) || !domain.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) {
            return None;
        }
        let path = self.folder.join(domain).join(format!("{language}.json"));
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return None,
            Err(e) => {
                self.tell(format!("the catalog {language} of {} cannot be read: {e}", shown(domain)));
                return None;
            }
        };
        match serde_json::from_str::<File>(&text) {
            Ok(file) => Some(file.messages),
            Err(e) => {
                self.tell(format!("the catalog {language} of {} is not one: {e}", shown(domain)));
                None
            }
        }
    }
}

fn locked<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A name another process may have sent, short and on one line.
fn shown(name: &str) -> String {
    format!("{:?}", name.chars().take(64).collect::<String>())
}
