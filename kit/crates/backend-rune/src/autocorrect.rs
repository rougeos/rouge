//! Autocorrect in the fields that ask for it (`Spelling::Correct`, D216; T343): the renderer's
//! edit model asks, when a word ends, the corrector installed here; it answers with
//! `kit-autocorrect`'s rule, asking the renderer's checker which words its loaded dictionaries
//! accept.
//!
//! Everything here answers at once on the thread that handles the key: the word lists load on
//! their own thread (`kit_autocorrect::Library`), the checker's languages are read once on
//! another, and the checker is asked without waiting for its lock (`rune::spell::accepted_in`).
//! Until each is ready, nothing is corrected, and a word left alone then is never corrected
//! later. So that the first word typed is corrected, the first keyboard focus of a field that
//! corrects starts that thread, which also has the checker load its dictionaries (one check of a
//! word) and, on Linux, the library its lists: a window whose fields are never used pays nothing.
//! Where the checker cannot answer that way (macOS, which asks the system's checker), nothing is
//! corrected, unless the canvas's dev stand-in is on (`kit_autocorrect::set_dev_stand_in`, T343):
//! then the English word list stands in for the dictionary there.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, Once, OnceLock};

/// The edit models of the fields that correct, by `TextEdit::model_id`.
static CORRECTING: Mutex<Option<HashSet<u64>>> = Mutex::new(None);

/// The checker's languages (tags such as `en-US`), read once off the key's thread, with their
/// dictionaries and lists loaded there.
static LANGUAGES: OnceLock<Vec<String>> = OnceLock::new();

static INSTALL: Once = Once::new();
static WARM: Once = Once::new();

/// Whether the field whose edit model is `model` corrects. Called by the view for each field it
/// draws; the corrector is installed with the first field that corrects.
pub fn set_correcting(model: u64, is_correcting: bool) {
    if is_correcting {
        INSTALL.call_once(|| rune::edit::set_spelling_corrector(Some(Arc::new(correct))));
    }
    let Ok(mut set) = CORRECTING.lock() else { return };
    let set = set.get_or_insert_with(HashSet::new);
    if is_correcting {
        set.insert(model);
    } else {
        set.remove(&model);
    }
}

/// A field that corrects has the keyboard focus: the languages, the checker's dictionaries and
/// the lists start loading, once, on a thread of their own.
pub fn focused() {
    WARM.call_once(|| {
        let _ = std::thread::Builder::new().name("kit-autocorrect-languages".into()).spawn(|| {
            let languages = rune::spell::languages();
            // The checker loads the active languages' dictionaries on its first check.
            let _ = rune::spell::misspelled_at("the", 0);
            // The lists only where the checker can be asked which words it accepts (Linux; on
            // macOS `accepted_in` answers nothing, and the stand-in loads its own).
            if cfg!(target_os = "linux") {
                let library = kit_autocorrect::Library::global();
                for l in &languages {
                    let _ = library.words(l);
                }
            }
            let _ = LANGUAGES.set(languages);
        });
    });
}

fn correct(model: u64, word: &str) -> Option<String> {
    let is_correcting = CORRECTING.try_lock().ok().is_some_and(|s| s.as_ref().is_some_and(|s| s.contains(&model)));
    if !is_correcting {
        return None;
    }
    let library = kit_autocorrect::Library::global();
    let variant = kit_autocorrect::variant();
    // Dev (T343): on a platform whose checker cannot be asked, the canvas may stand the English
    // list in for the dictionary (such a checker names no languages either: macOS finds each
    // text's own); on our OS the dictionary is always the real one.
    if !cfg!(target_os = "linux") && kit_autocorrect::dev_stand_in() {
        let stand_in = |l: &str, asked: &[&str]| library.words(l).map(|w| asked.iter().map(|a| w.dev_stand_in_accepts(a)).collect());
        return kit_autocorrect::correction_in(&["en-US"], word, variant, |l| library.words(l), stand_in);
    }
    let languages: Vec<&str> = LANGUAGES.get()?.iter().map(String::as_str).collect();
    kit_autocorrect::correction_in(&languages, word, variant, |l| library.words(l), rune::spell::accepted_in)
}
