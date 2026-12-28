# kit-intl

Messages in the user's language, for Rust: a system service, a console program, and later the
framework's core. It is stage 3 of [the localization plan](../../docs/proposals/localization.md)
(D95, D217), and the twin of [`packages/intl`](../../packages/intl/README.md): the same message
gives the same id and the same text from both. It needs nothing of the renderer or the core.

It has messages, plurals, numbers and catalogs, and dates, times, relative times, lists,
durations, percents, currencies and sizes of files. The TypeScript package has the first half; it
gets the second from this crate, through the core (stage 5 of the plan).

## A program that says something

```rust
use kit_intl::Msg;

let msg = Msg::english("accounts", "{$name} is signed out").with("name", name);
send(serde_json::to_string(&msg)?);   // to the program that shows it
eprintln!("{}", msg.in_english());    // to the journal
```

- `accounts` is the **domain**: the service or package whose catalogs hold the message.
- The English is MessageFormat 2 (MF2), and the id is made from it. `t!` will write both when the
  program is compiled (stage 7 of the plan). Until then a message is written as above.
- `Msg::in_context("accounts", "verb", "Open")` tells two equal English texts apart.
- A plural is a choice. An exact number comes before its category, and `*` takes the rest:

  ```rust
  const READY: &str = ".input {$count :integer}
  .match $count
  one {{{$count} update is ready}}
  * {{{$count} updates are ready}}";
  Msg::english("updates", READY).with("count", 3)
  ```

- A value is a text, a number, a list of texts (`vec!["Ada", "Grace"]`), a time (`SystemTime`) or a
  duration (`Duration`, which is a number of seconds).
- **The English never leaves the program.** Only this does:

  ```json
  {"domain":"accounts","id":"tAGttTWJ","args":{"name":"Ada"}}
  ```

- `in_english()` reads no file, so it works before the desktop is there.

A message that is not MF2 stops a debug build, so any test that makes it finds it. A release build
shows it as it is written.

## A program that shows it

```rust
use kit_intl::Texts;

let texts = Texts::new(["fr-CH", "en"], "/usr/share/kit/messages").with_formats("de-CH");
label.set(texts.text(&serde_json::from_str(received)?));
```

- The languages are the person's, in their order, as BCP 47 tags. `with_formats` is for numbers
  written another way than the text's language does.
- `text` gives text; `parts` gives the text and the tags (`{#link}…{/link}`) around parts of it.
- **There is always a text.** A domain is shown in the first of the person's languages that it has
  a catalog for. A message that catalog lacks is looked for in the language's parents (`fr-CA`,
  then `fr`), then in English. It is never shown in the person's second language: one window does
  not mix two.
- With no text at all, the person sees "This message cannot be shown." That line can be translated
  too, in the domain `kit-intl`.
- The domain and the id then go to the error output, each once. After a hundred lines one more says
  that no more are told, so another program's messages cannot fill the journal.
- When the languages change, make another `Texts`.

## Catalogs

A catalog is one language of one domain, `<folder>/<domain>/<language>.json`, each message under
its id as MF2:

```json
{ "messages": { "tAGttTWJ": "{$name} est déconnecté" } }
```

- Other fields are allowed and not read.
- A language is named by the shortest tag that means it: `pt` for the Portuguese of Brazil, `pt-PT`
  for that of Portugal, `zh` and `zh-Hant`.
- The English of a domain (`en.json`) is needed only where another program shows its messages.
- `kit-react intl` makes the translation files, and a build compiles them to this form, one file a
  language ([making-an-app.md](../../docs/making-an-app.md), "Languages"). No Rust program reads
  an app's yet.

## Dates, lists and the rest

A message says how a value is written with a function, on the value or in its `.input`:

```text
Updated {$when :kit:relative} by {$editors :kit:list}
```

| Function | Its options, the default first | In English |
| --- | --- | --- |
| `:date` | `fields=` `year-month-day`, `year-month-day-weekday`, `month-day`, `month-day-weekday`, `year-month`, `weekday`; `length=` `medium`, `long`, `short` | Dec 18, 2026 |
| `:time` | `precision=` `minute`, `second` | 3:05 PM |
| `:datetime` | `dateFields=`, `dateLength=`, `timePrecision=`, as the two above | Dec 18, 2026, 3:05 PM |
| `:kit:relative` | `style=` `long`, `short` | 2 minutes ago |
| `:kit:list` | `type=` `and`, `or` | Ada, Grace, and Linus |
| `:kit:duration` | `style=` `short`, `long`, `clock` | 1 hr, 5 min; 1:05:00 |
| `:percent` | none; 0.42 is 42% | 42% |
| `:currency` | `currency=EUR`, always given | €1,234.50 |
| `:kit:bytes` | none | 1.2 MB |

- The names and options without `kit:` are MF2's own. Any other option is an error.
- A value alone, with no words around it: `texts.value("updates", time, ":date length=long")`. It is
  in the language that the domain's messages are in.
- The words are in the language of the text. The region of `with_formats` gives the order, the
  calendar and the clock; a person's own setting is part of its tag (`de-CH-u-hc-h12`).
- "Yesterday" is a day of the calendar, from 24 hours on. Before that a time is so many hours ago.
- Times are shown in the machine's zone. `with_clock` fixes the moment and the zone, for pictures
  and tests.

**The data is one file.** The image's programs map it, so that they share its memory; a sandboxed
app carries the same file with `include_bytes!`:

```rust
let data = FormatData::open("/usr/share/kit/formats")?;   // once, for the life of the program
let texts = Texts::new(languages, "/usr/share/kit/messages").with_data(data);
```

- `cargo run -p kit-intl-data -- FILE [LANGUAGE ...]` makes it, for the languages named and English, or
  for all.
- A file made for another release of ICU4X is refused when it is opened.
- With no file, and in `in_english()`, each has a plain form: `2026-12-18 14:05`, `1 h 5 min`,
  `EUR 12.5`.

## Values are inert

A value may be a name that another program or a person chose, and the text may be a system dialog.

- A value is put in as plain text. It is never read as a message or a tag.
- The characters that open or close a direction (U+202A to U+202E, U+2066 to U+2069) are taken out.
- Where right-to-left text is involved, in the value or in the message's language, each line of the
  value stands in an isolate (U+2068, U+2069), so that it cannot reorder the text around it.
  Elsewhere nothing is added.
- Each text of a list is a value of its own: isolated by itself, so that it cannot reorder the others.
- Line breaks and the length are the value's own: a dialog that wants one short line asks for it.
- A domain from another program names a folder of the catalogs, and nothing outside it.

## What comes from ICU4X

Everything particular to a language comes from ICU4X, and only `src/language.rs` and
`src/data.rs` know it.

| What | From |
| --- | --- |
| Which plural a number takes, cardinal and ordinal | `icu_plurals` |
| A number's digits, separators and grouping | `icu_decimal` |
| A language's parents (`es-MX`, `es-419`, `es`) | `icu_locale_fallback` |
| Dates, times, their calendars | `icu_datetime`, `icu_calendar` |
| Lists | `icu_list` |
| **Relative times, the units of a duration, percents, currencies** | **`icu_experimental`** |

- The data of the first three comes with their crates and is compiled in: 17 KB of plural rules and
  number symbols, for every language. That of the rest is only in the file, which leaves those out.
  Nothing of Unicode's is in this repository.

What it costs, size-optimized and stripped (2026-12-23):

| | arm64 | x86_64 |
| --- | --- | --- |
| A program that says something is larger by | 197 KB | 214 KB |
| One that shows it | 262 KB | 295 KB |
| One that shows it with dates, lists and the rest | 459 KB | 479 KB |

- The file is 927 KB with every language, 231 KB of it when compressed (zstd), and 180 KB with
  sixteen. Nine formats out of it take 32 KB of a program's own memory; the rest is the file's,
  shared.
- A program that opens no file carries no formatter. It is still built with the crates they are in:
  74 instead of 47, 10 s more from nothing on four processors.
- A number takes 0.8 µs, a list 1.1 µs, a date 5 µs and a relative time 6 µs. So nothing is kept
  from one to the next.

What is whose:

- Ours: MF2, ids, the catalogs, the order of languages, the rounding (half away from zero, to three
  digits after the point, as `Intl` does it), and which languages are written right to left. Also
  which units a duration and a relative time are told in, and the sizes of files, which are messages
  of the domain `kit-intl` because ICU4X has no such units.
- `icu_experimental`'s interface may change at each release, so a move of its version is work on
  `:kit:relative`, `:kit:duration`, `:percent` and `:currency` (`src/data.rs`), and on the list of
  what the file holds (`data/src/lib.rs`).

Licences: ICU4X's crates and their data are under Unicode-3.0, which asks for its notice in the
product. `sha2`, for the ids, and what the others need are under MIT or Apache-2.0, but
`calendrical_calculations`, under the calendars, which is under Apache-2.0 alone.

## The checks

`cargo test -p kit-intl` runs them. [`tests/cases.json`](tests/cases.json) holds messages with their
canonical text, id, errors and texts in nine languages. `packages/intl/test/cases.test.mjs` runs the
same file with the platform's `Intl`, so a rule changed on one side fails on the other: change the
file first, then both.

`tests/formats.rs` checks the formats, from a file that it makes. `tests/against-intl.sh` compares
327 of them in fourteen languages with what the `Intl` of the Node at hand says, by hand, since
another release of Unicode's data writes some another way. On 2026-12-23 (CLDR 48.0) 310 were the
same. The others:

- in twelve a space, a comma or a hyphen is another, or a word (`den` before a Danish date);
- in one the order: a long date with its weekday in Persian is day, month, year here, and year, month,
  day there;
- **the percent sign in Arabic and Persian digits is `%`, where it should be `٪`**: a fault of
  `icu_experimental`, on [the list](../../../os/docs/upstream.md) of what could be reported;
- a short date in the Thai calendar has the whole year, and a currency in Swiss German its sign
  (`€-1'234.50`) where `Intl` writes its code.

`tests/conformance.sh` runs Unicode's own cases, by hand: it fetches them into `build/`, and no run
of the checks does. On 2026-12-23, of the 133 messages that are not MF2 all were refused. Of the
others we read, all gave the same but two kinds, in 19 cases:

- two variants with the same keys are read, and the first is taken;
- a value written in the message is shown as it is written, whatever its function (`{4.20 :integer}`
  gives 4.20), and so is a text given for a number or a time.
