# kit-intl

Messages in the user's language, for Rust: a system service, a console program, and later the
framework's core. It is stage 3 of [the localization plan](../../docs/proposals/localization.md)
(D95, D217), and the twin of [`packages/intl`](../../packages/intl/README.md): the same message
gives the same id and the same text from both. It needs nothing of the renderer or the core.

What is here is the first of three steps: messages, plurals, numbers and catalogs. Dates, lists,
relative times, durations, percents, currencies and sizes of files come with the second.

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

- A value is a text or a number.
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
- The tool that makes the catalogs is stage 4 of the plan.

## Values are inert

A value may be a name that another program or a person chose, and the text may be a system dialog.

- A value is put in as plain text. It is never read as a message or a tag.
- The characters that open or close a direction (U+202A to U+202E, U+2066 to U+2069) are taken out.
- Where right-to-left text is involved, in the value or in the message's language, each line of the
  value stands in an isolate (U+2068, U+2069), so that it cannot reorder the text around it.
  Elsewhere nothing is added.
- Line breaks and the length are the value's own: a dialog that wants one short line asks for it.
- A domain from another program names a folder of the catalogs, and nothing outside it.

## What comes from ICU4X

Everything particular to a language comes from ICU4X, and only `src/language.rs` names it.

| What | From |
| --- | --- |
| Which plural a number takes, cardinal and ordinal | `icu_plurals` |
| A number's digits, separators and grouping | `icu_decimal` |
| A language's parents (`es-MX`, `es-419`, `es`) | `icu_locale_fallback` |

- Its data comes with its crates and is compiled in: 17 KB of plural rules and number symbols, for
  every language. Nothing of Unicode's is in this repository.
- A program that says something is 197 KB larger with this crate, one that shows it 262 KB; the
  JSON reader is 66 KB of either (arm64, size-optimized, stripped).
- Ours: MF2, ids, the catalogs, the order of languages, the rounding (half away from zero, to three
  digits after the point, as `Intl` does it), and which languages are written right to left.
- No function rests on `icu_experimental` yet. The second step's relative times, units, percents
  and currencies will, and its interface may change at each release: they are listed here then.

Licences: ICU4X's crates and their data are under Unicode-3.0, which asks for its notice in the
product. `sha2`, for the ids, and what it needs are under MIT or Apache-2.0.

## The checks

`cargo test -p kit-intl` runs them. [`tests/cases.json`](tests/cases.json) holds messages with their
canonical text, id, errors and texts in nine languages. `packages/intl/test/cases.test.mjs` runs the
same file with the platform's `Intl`, so a rule changed on one side fails on the other: change the
file first, then both.

`tests/conformance.sh` runs Unicode's own cases, by hand: it fetches them into `build/`, and no run
of the checks does. On 2026-12-23, of the 133 messages that are not MF2 all were refused. Of the
others we read, all gave the same but three kinds, in 18 cases:

- two variants with the same keys are read, and the first is taken;
- a number written in the message is shown as it is written, whatever its function (`{4.20 :integer}`
  gives 4.20), and so is a text given for a number;
- of a number's options only `select` is followed; `minimumFractionDigits` is read and changes nothing.
