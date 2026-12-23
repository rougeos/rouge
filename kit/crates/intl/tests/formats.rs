//! Dates, lists and the rest, as they come out of the file that `kit-intl-data` makes.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use icu_list::provider::ListAndV1;
use icu_provider::DataMarker;
use kit_intl::{message_id, Clock, FormatData, Msg, Texts, Value};

/// 2026-12-18T14:05:00Z, a Friday.
const NOW: u64 = 1_797_602_700;
const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;

fn at(from_now: i64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(NOW.checked_add_signed(from_now).unwrap())
}

fn data() -> FormatData {
    static DATA: OnceLock<FormatData> = OnceLock::new();
    DATA.get_or_init(|| FormatData::included(kit_intl_data::file(&[]).unwrap().leak()).unwrap()).clone()
}

/// The folder of catalogs for a test, with the domain "app" in the languages given.
fn folder(name: &str, catalogs: &[(&str, &str)]) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("formats").join(name);
    for (file, messages) in catalogs {
        let path = folder.join(format!("{file}.json"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, format!("{{\"messages\":{messages}}}")).unwrap();
    }
    folder
}

/// The texts of a program that is translated into every language here, an hour east of UTC.
fn texts(language: &str) -> Texts {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    let languages = ["ar", "cs", "da", "de", "en", "es", "fa", "fr", "he", "hi", "ja", "ru", "th", "zh-Hant"].map(|l| format!("app/{l}"));
    let folder = FOLDER.get_or_init(|| folder("every", &languages.each_ref().map(|l| (l.as_str(), "{}"))));
    Texts::new([language], folder).with_data(data()).with_clock(Clock::Fixed { now: at(0), minutes_east: 60 })
}

/// A value alone, without the isolates that stand around it in a right-to-left language.
fn shown(language: &str, value: Value, function: &str) -> String {
    texts(language).value("app", value, function).replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn each_language_writes_them_its_own_way() {
    let names = || Value::from(vec!["Ada", "Grace", "Linus"]);
    let cases: Vec<(&str, Value, &str, &str)> = vec![
        ("en", at(0).into(), ":date", "Dec 18, 2026"),
        ("en", at(0).into(), ":date length=short", "12/18/26"),
        ("en", at(0).into(), ":date fields=year-month-day-weekday length=long", "Friday, December 18, 2026"),
        ("en", at(0).into(), ":date fields=month-day", "Dec 18"),
        ("en", at(0).into(), ":date fields=year-month length=long", "December 2026"),
        ("en", at(0).into(), ":date fields=weekday length=long", "Friday"),
        ("en", at(0).into(), ":time", "3:05\u{202F}PM"),
        ("en", at(7).into(), ":time precision=second", "3:05:07\u{202F}PM"),
        ("en", at(0).into(), ":datetime", "Dec 18, 2026, 3:05\u{202F}PM"),
        ("en-GB", at(0).into(), ":datetime dateFields=month-day dateLength=long", "18 December at 15:05"),
        ("fr", at(0).into(), ":date length=long", "18 décembre 2026"),
        ("de-CH", at(0).into(), ":datetime", "18.12.2026, 15:05"),
        ("ja", at(0).into(), ":date length=long", "2026年12月18日"),
        // The calendar and the digits of a region, and a person's own setting.
        ("th", at(0).into(), ":date", "18 ธ.ค. 2569"),
        ("fa", at(0).into(), ":date length=long", "۲۷ آذر ۱۴۰۵"),
        ("ar-EG", at(0).into(), ":time", "٣:٠٥ م"),
        ("en-US-u-hc-h23", at(0).into(), ":time", "15:05"),
        ("en", names(), ":kit:list", "Ada, Grace, and Linus"),
        ("en-GB", names(), ":kit:list", "Ada, Grace and Linus"),
        ("en-GB", names(), ":kit:list type=or", "Ada, Grace or Linus"),
        ("es", Value::from(vec!["Ada", "Iris"]), ":kit:list", "Ada e Iris"),
        ("en", 3900.into(), ":kit:duration", "1 hr, 5 min"),
        ("en", 3900.into(), ":kit:duration style=long", "1 hour, 5 minutes"),
        // The short units of some languages stand in another list than the long ones.
        ("cs", 3900.into(), ":kit:duration", "1\u{A0}h, 5\u{A0}min"),
        ("cs", 3900.into(), ":kit:duration style=long", "1\u{A0}hodina a 5\u{A0}minut"),
        ("ru", 183_725.into(), ":kit:duration style=long", "2 дня 3 часа"),
        ("en", Duration::from_millis(59_900).into(), ":kit:duration", "59 sec"),
        ("en", 0.into(), ":kit:duration", "0 sec"),
        ("en", 86_460.into(), ":kit:duration", "1 day"),
        ("en", 151.into(), ":kit:duration style=clock", "2:31"),
        ("da", 3723.into(), ":kit:duration style=clock", "1.02.03"),
        ("en", 0.425.into(), ":percent", "43%"),
        ("fr", 0.285.into(), ":percent", "29\u{A0}%"),
        ("en", (-1234.5).into(), ":currency currency=EUR", "-€1,234.50"),
        ("fr", 1234.5.into(), ":currency currency=EUR", "1\u{202F}234,50\u{A0}€"),
        ("ja", 1234.5.into(), ":currency currency=JPY", "￥1,235"),
        ("en", 1.into(), ":kit:bytes", "1 byte"),
        ("en", 980.into(), ":kit:bytes", "980 bytes"),
        ("en", 1234.into(), ":kit:bytes", "1.2 KB"),
        ("fr", 1_234_567.into(), ":kit:bytes", "1,2 MB"),
        ("en", 34_100_000.into(), ":kit:bytes", "34 MB"),
        ("en", 999_600.into(), ":kit:bytes", "1 MB"),
    ];
    let wrong: Vec<String> = cases
        .into_iter()
        .filter_map(|(language, value, function, text)| {
            let shown = shown(language, value, function);
            (shown != text).then(|| format!("{language} {function}: {shown:?}, not {text:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_relative_time_counts_days_by_the_calendar() {
    let cases = [
        (0, "now"),
        (-59, "now"),
        (-60, "1 minute ago"),
        (-HOUR + 1, "59 minutes ago"),
        (-DAY + 1, "23 hours ago"),
        (3 * HOUR, "in 3 hours"),
        (-DAY, "yesterday"),
        (DAY, "tomorrow"),
        // It is 15:05 on the wall: 40 hours ago was yesterday still, or the day before.
        (-39 * HOUR, "yesterday"),
        (-40 * HOUR, "2 days ago"),
        (-7 * DAY, "1 week ago"),
        (-35 * DAY, "1 month ago"),
        (-364 * DAY, "11 months ago"),
        (-365 * DAY, "1 year ago"),
        (-800 * DAY, "2 years ago"),
    ];
    for (from_now, text) in cases {
        assert_eq!(shown("en", at(from_now).into(), ":kit:relative"), text, "{from_now}");
    }
    assert_eq!(shown("en", at(-125).into(), ":kit:relative style=short"), "2 min. ago");
}

#[test]
fn a_message_holds_them_as_it_holds_any_value() {
    let folder = folder("message", &[("app/fr", "{}"), ("app/en", "{}"), ("app/ar", "{}")]);
    let texts = |language: &str| Texts::new([language], &folder).with_data(data()).with_clock(Clock::Fixed { now: at(0), minutes_east: 0 });
    let msg = Msg::english("app", ".input {$when :kit:relative style=short}\n{{Updated {$when} by {$editors :kit:list}}}");
    let msg = msg.with("when", at(-125)).with("editors", vec!["Ada", "Grace"]);
    assert_eq!(texts("en").text(&msg), "Updated 2 min. ago by Ada and Grace");
    // What crosses to another process, and back.
    let sent = serde_json::to_string(&Msg::english("app", "{$a}{$b}").with("a", at(0)).with("b", vec!["Ada"])).unwrap();
    assert!(sent.ends_with(r#""args":{"a":{"time":"2026-12-18T14:05:00Z"},"b":["Ada"]}}"#), "{sent}");
    let received: Msg = serde_json::from_str(&sent).unwrap();
    assert_eq!(serde_json::to_string(&received).unwrap(), sent);
    // With no function a time and a list have the format of their kind; a value of another kind
    // than its function's is shown as it is.
    assert_eq!(texts("en").text(&Msg::english("app", "{$a} {$b :date}").with("a", at(0)).with("b", "Ada")), "Dec 18, 2026, 2:05\u{202F}PM Ada");
    // Each name of a list stands in an isolate of its own, so that none reorders another.
    let names = Msg::english("app", "{$names}").with("names", vec!["Ada", "עדה"]);
    assert_eq!(texts("en").text(&names), "Ada and \u{2068}עדה\u{2069}");
}

#[test]
fn a_region_gives_the_formats_and_the_text_s_language_the_words() {
    let megabytes = format!("{{\"{}\":\"{{$count}} Mo\"}}", message_id("{$count} MB", ""));
    let folder = folder("region", &[("app/fr", "{}"), ("kit-intl/fr", &megabytes)]);
    let texts = Texts::new(["fr"], folder).with_formats("de-CH-u-hc-h23").with_data(data()).with_clock(Clock::Fixed { now: at(0), minutes_east: 0 });
    assert_eq!(texts.value("app", at(0), ":date length=long"), "18 décembre 2026");
    assert_eq!(texts.value("app", at(0), ":date length=short"), "18.12.26");
    assert_eq!(texts.value("app", 1234.5, ":number"), "1'234.5");
    assert_eq!(texts.value("app", 1_234_567, ":kit:bytes"), "1.2 Mo");
}

#[test]
fn without_the_file_they_are_in_their_plain_form() {
    let texts = Texts::new(["en"], "/nowhere").with_clock(Clock::Fixed { now: at(0), minutes_east: 0 });
    let plain = |value: Value, function: &str| texts.value("app", value, function);
    assert_eq!(plain(at(0).into(), ":date length=long"), "2026-12-18");
    assert_eq!(plain(at(0).into(), ":time precision=second"), "14:05:00");
    assert_eq!(plain(at(0).into(), ":kit:relative"), "2026-12-18 14:05");
    assert_eq!(plain(vec!["Ada", "Grace"].into(), ":kit:list"), "Ada, Grace");
    assert_eq!(plain(3900.into(), ":kit:duration style=long"), "1 h 5 min");
    assert_eq!(plain(3723.into(), ":kit:duration style=clock"), "1:02:03");
    assert_eq!(plain(0.425.into(), ":percent"), "43%");
    assert_eq!(plain(12.5.into(), ":currency currency=EUR"), "EUR 12.5");
    assert_eq!(plain(1234.into(), ":kit:bytes"), "1.2 KB");
}

#[test]
fn the_file_is_mapped_and_another_release_s_is_refused() {
    let folder = folder("file", &[("app/fr", "{}")]);
    let of = |name: &str, bytes: &[u8]| {
        std::fs::write(folder.join(name), bytes).unwrap();
        FormatData::open(folder.join(name))
    };
    let french = kit_intl_data::file(&["fr"]).unwrap();
    let whole = kit_intl_data::file(&[]).unwrap();
    println!("the file: {} bytes for every language, {} for French", whole.len(), french.len());
    let data = of("fr", &french).unwrap();
    let duration = |language: &str| Texts::new([language], &folder).with_data(data.clone()).value("app", 3900, ":kit:duration style=long");
    assert_eq!(duration("fr"), "1\u{A0}heure et 5 minutes");
    assert_eq!(duration("en"), "1 hour, 5 minutes", "English is in every file: texts fall back to it");
    assert!(of("empty", b"").is_err());
    assert!(of("half", &french[..french.len() / 2]).is_err());
    assert!(of("other", b"not such a file at all, and longer than its first field").is_err());
    assert!(FormatData::open(folder.join("missing")).is_err());
    // Another release's file is a file like this one, whose kinds of data have other names.
    let name = ListAndV1::INFO.id.hashed().to_bytes();
    let at = french.windows(4).position(|bytes| bytes == name).unwrap();
    let mut renamed = french.clone();
    renamed[at] ^= 1;
    assert!(of("renamed", &renamed).is_err());
}

/// The machine's zone, in a process of its own whose zone is set.
#[test]
fn the_machine_s_clock_is_in_its_zone() {
    const NAME: &str = "the_machine_s_clock_is_in_its_zone";
    if std::env::var_os("KIT_INTL_TEST_ZONE").is_some() {
        let texts = Texts::new(["en"], "/nowhere");
        // Summer and winter: the offset is that of the moment shown, not of today.
        println!("shown {}", texts.value("app", at(0), ":datetime"));
        println!("shown {}", texts.value("app", at(-180 * DAY), ":datetime"));
        return;
    }
    let of_zone = |zone: &str| {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--nocapture"])
            .env("KIT_INTL_TEST_ZONE", "1")
            .env("TZ", zone)
            .output()
            .unwrap();
        let out = String::from_utf8(out.stdout).unwrap();
        out.lines().filter_map(|l| l.split_once("shown ")).map(|(_, text)| text.to_owned()).collect::<Vec<_>>()
    };
    // A zone in POSIX's form needs no list of zones on the machine.
    assert_eq!(of_zone("CET-1CEST,M3.5.0,M10.5.0/3"), ["2026-12-18 15:05", "2026-06-21 16:05"]);
    assert_eq!(of_zone("IST-5:30"), ["2026-12-18 19:35", "2026-06-21 19:35"]);
}

/// Every format in fourteen languages against the platform's `Intl`, by hand
/// (`tests/against-intl.sh`).
#[test]
#[ignore = "run by tests/against-intl.sh"]
fn as_the_platform_s_intl_has_them() {
    #[derive(serde::Deserialize)]
    struct Case {
        language: String,
        value: Value,
        function: String,
        text: String,
    }
    let cases: Vec<Case> = serde_json::from_str(&std::fs::read_to_string(std::env::var("KIT_INTL_CASES").unwrap()).unwrap()).unwrap();
    let mut different = 0;
    for Case { language, value, function, text } in &cases {
        let shown = shown(language, value.clone(), function);
        if shown != *text {
            different += 1;
            println!("{language} {function}: {shown:?}, Intl {text:?}");
        }
    }
    println!("{} cases, {different} differ", cases.len());
}
