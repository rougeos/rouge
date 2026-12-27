//! The catalogs, as a program that shows messages uses them.

use std::path::PathBuf;

use kit_intl::{Msg, Texts};

/// A folder of catalogs of this test's own: `(domain/language, [(message, text)])`.
fn catalogs(test: &str, files: &[(&str, &[(&Msg, &str)])]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("kit-intl").join(test);
    for (path, messages) in files {
        let path = folder.join(format!("{path}.json"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let messages: serde_json::Map<_, _> = messages.iter().map(|(msg, text)| (msg.id().to_owned(), (*text).into())).collect();
        std::fs::write(path, serde_json::json!({ "language": "any", "messages": messages }).to_string()).unwrap();
    }
    folder
}

/// The message as another process gets it: with no English.
fn received(msg: &Msg) -> Msg {
    serde_json::from_str(&serde_json::to_string(msg).unwrap()).unwrap()
}

fn signed_out() -> Msg {
    Msg::english("accounts", "{$name} is signed out").with("name", "Ada")
}

fn files() -> Msg {
    Msg::english("accounts", ".input {$n :number}\n.match $n\none {{{$n} file}}\n* {{{$n} files}}").with("n", 1234.5)
}

#[test]
fn the_first_language_the_domain_has_then_its_parents_then_english() {
    let (out, open) = (signed_out(), Msg::english("accounts", "Open"));
    let quit = Msg::english("accounts", "Quit");
    let folder = catalogs(
        "languages",
        &[
            ("accounts/fr", &[(&out, "{$name} est déconnecté"), (&open, "Ouvrir")]),
            ("accounts/fr-CA", &[(&open, "Ouvrir (CA)")]),
            ("accounts/de", &[(&out, "{$name} ist abgemeldet"), (&quit, "Beenden")]),
            ("accounts/zh-Hant", &[(&open, "開啟")]),
            ("accounts/en", &[(&out, "{$name} is signed out"), (&open, "Open"), (&quit, "Quit")]),
        ],
    );
    let text = |languages: &[&str], msg: &Msg| Texts::new(languages.iter().copied(), &folder).text(&received(msg));
    assert_eq!(text(&["fr-CH", "en"], &out), "Ada est déconnecté");
    assert_eq!(text(&["fr-CA"], &open), "Ouvrir (CA)");
    assert_eq!(text(&["fr-CA"], &out), "Ada est déconnecté", "the parent's text");
    assert_eq!(text(&["fr", "de"], &quit), "Quit", "one language and English, never two");
    assert_eq!(text(&["hu", "not a language", "de"], &out), "Ada ist abgemeldet");
    assert_eq!(text(&["en-GB", "fr"], &out), "Ada is signed out", "a person who reads English first");
    assert_eq!(text(&["zh-TW"], &open), "開啟");
    assert_eq!(text(&["hu"], &out), "Ada is signed out");
    assert_eq!(text(&[], &out), "Ada is signed out");
}

#[test]
fn a_program_s_own_english_needs_no_file() {
    let texts = Texts::new(["fr", "en"], "/nowhere");
    assert_eq!(texts.text(&signed_out()), "Ada is signed out");
    assert_eq!(texts.text(&files()), "1,234.5 files");
    assert_eq!(files().in_english(), "1,234.5 files");
}

#[test]
fn numbers_follow_the_language_or_the_formats_that_are_asked_for() {
    let folder = catalogs("formats", &[("accounts/fr", &[(&files(), ".input {$n :number}\n.match $n\none {{{$n} fichier}}\n* {{{$n} fichiers}}")])]);
    let texts = |language: &str| Texts::new([language], &folder);
    assert_eq!(texts("fr").text(&files()), "1\u{202F}234,5 fichiers");
    assert_eq!(texts("fr").with_formats("de-CH").text(&files()), "1'234.5 fichiers");
    assert_eq!(texts("en-CH").text(&files()), "1'234.5 files");
    assert_eq!(texts("hu").with_formats("de-DE").text(&files()), "1.234,5 files");
}

#[test]
fn a_message_with_no_text_shows_a_fixed_line() {
    const LINE: &str = "This message cannot be shown.";
    let folder = catalogs("missing", &[("accounts/en", &[(&signed_out(), "{$name} is signed out")])]);
    let texts = Texts::new(["en"], &folder);
    assert_eq!(texts.text(&received(&Msg::english("accounts", "Open"))), LINE, "an id the domain does not have");
    assert_eq!(texts.text(&received(&Msg::english("unknown", "Open"))), LINE, "a domain that is not there");
    // The line itself can be translated, as a message of this crate's.
    let line = Msg::english("kit-intl", LINE);
    let folder = catalogs("missing-fr", &[("kit-intl/fr", &[(&line, "Ce message ne peut pas être affiché.")])]);
    assert_eq!(Texts::new(["fr"], &folder).text(&received(&signed_out())), "Ce message ne peut pas être affiché.");
}

#[test]
fn a_domain_names_a_folder_of_the_catalogs_and_nothing_else() {
    let folder = catalogs("domains/inside", &[("accounts/en", &[(&signed_out(), "inside")])]);
    catalogs("domains", &[("outside/en", &[(&signed_out(), "outside")])]);
    let texts = Texts::new(["en"], &folder);
    let text = |domain: &str| {
        let sent = serde_json::to_string(&signed_out()).unwrap().replace("accounts", domain);
        texts.text(&serde_json::from_str(&sent).unwrap())
    };
    assert_eq!(text("accounts"), "inside");
    for domain in ["../outside", "..", ".", "", "./accounts", "accounts/../../outside", "accounts/", "outside"] {
        assert_eq!(text(domain), "This message cannot be shown.", "{domain}");
    }
    assert_eq!(text(&"a".repeat(5000)), "This message cannot be shown.", "longer than a folder's name can be");
}

#[test]
fn a_catalog_or_a_text_that_cannot_be_read_falls_back() {
    let folder = catalogs("broken", &[("accounts/fr", &[(&signed_out(), "{$name est déconnecté")]), ("accounts/en", &[(&signed_out(), "{$name} is signed out")])]);
    assert_eq!(Texts::new(["fr"], &folder).text(&received(&signed_out())), "Ada is signed out");
    std::fs::write(folder.join("accounts/fr.json"), "not a catalog").unwrap();
    assert_eq!(Texts::new(["fr"], &folder).text(&received(&signed_out())), "Ada is signed out");
}

/// A program that shows other programs' messages must not let one of them fill the journal. The
/// test runs itself as another program, to read what that one says on its error output.
#[test]
fn what_cannot_be_shown_is_told_once_and_a_hundred_times_at_most() {
    const NAME: &str = "what_cannot_be_shown_is_told_once_and_a_hundred_times_at_most";
    let show = |texts: &Texts, domain: &str, id: usize| texts.text(&serde_json::from_str(&format!(r#"{{"domain":"{domain}","id":"{id}"}}"#)).unwrap());
    if let Some(most) = std::env::var_os("KIT_INTL_TEST_MESSAGES") {
        let folder = catalogs("told", &[("accounts/en", &[])]);
        std::fs::create_dir_all(folder.join("broken")).unwrap();
        std::fs::write(folder.join("broken/en.json"), "not a catalog").unwrap();
        let texts = Texts::new(["en"], &folder);
        for id in (0..most.to_str().unwrap().parse().unwrap()).flat_map(|id| [id, id]) {
            assert_eq!(show(&texts, "accounts", id), "This message cannot be shown.");
            show(&texts, "broken", 0);
        }
        return;
    }
    let told = |messages: &str| {
        let ran = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", NAME, "--nocapture"]).env("KIT_INTL_TEST_MESSAGES", messages).output().unwrap();
        assert!(ran.status.success());
        let said = String::from_utf8(ran.stderr).unwrap();
        said.lines().filter(|l| l.starts_with("kit-intl:")).map(str::to_owned).collect::<Vec<_>>()
    };
    let few = told("3");
    assert_eq!(few.len(), 5, "three messages, the broken catalog and its message, each once: {few:?}");
    let many = told("500");
    assert_eq!(many.len(), 101);
    assert_eq!(many.last().unwrap(), "kit-intl: no more of these are told");
}

#[test]
fn it_is_shared_between_threads() {
    fn shared<T: Send + Sync>() {}
    shared::<Texts>();
    shared::<Msg>();
}
