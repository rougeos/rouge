# @rouge-kit/intl

Text written in English where it is shown, as messages that can be translated. The design is
[docs/proposals/localization.md](../../docs/proposals/localization.md); what is decided of it is
D95 (the names `Tr`, `t` and `t!`, and an implementation of our own) and D217 (MessageFormat 2,
ids made from the English, named values only, and a message value from `t`). Of its build plan
(section 9.2) these are stages 1 and 4: English, the translations an app starts with, and a
pseudo-language made from the English.

```tsx
<Title><Tr>Welcome back</Tr></Title>
<Status><Tr>Last synced by {name}</Tr></Status>
<Hint><Tr><Plural value={count} _0="No tasks" one="# task" other="# tasks" /> in this list</Tr></Hint>
<SearchField placeholder={t`Search tasks`} />
clipboard.write(t.string`Copied from ${source}`);
```

- `<Tr>` for the text of a text element; `` t`…` `` for a prop, a default or a constant: both give
  a message value (`Msg`), formatted where it is shown. `` t.string`…` `` gives text at once, for
  code that is not ours; it does not follow a later change of language.
- `Plural`, `Ordinal` and `Select` inside `<Tr>`, and their function forms `plural`, `ordinal`
  and `select` inside `t`. `#` is the number. `_0` is exactly zero; `other` is always required.
- `id`, `context` and `note` (`<Tr context="verb">`, `` t({ context: "verb" })`Open` ``): an id
  of your own, a context that tells two equal English texts apart (part of the id), a note for
  the translator (not part of the id).
- `useLocale()` gives the language and the direction. The language is chosen when the app
  starts ("Translations", below), and `setLanguage` changes it while it runs ("Changing the
  language", below): `KIT_LANG=pseudo-long` shows every message accented, lengthened and bracketed,
  `⟦Šåvé····⟧`, so that text that was never wrapped is the text without brackets.
- The text engine is told a language too: the renderer sends it before the first commit and again
  with each change (`onLanguageChange`; the protocol's `language` request). It shapes and falls back
  in it: Han takes the forms of that language (Japanese, Simplified or Traditional Chinese,
  Korean), and its fonts. It is the app's language if that is Japanese, Chinese or Korean; else the
  first of those the person has, so that their own files and names keep their forms in an app that
  is not translated; else the app's language. The field menu's words stay the app's.
- Two settings, each for one thing. The words follow `LANGUAGE`, else the locale. The shapes follow
  `PANGO_LANGUAGE`, the list of all the languages the person reads, which the base system sets and GTK
  apps read too; where it is not set, they follow the words' setting. So an English desktop can draw
  the characters of a file's name as Japanese writes them.

The build turns each `<Tr>` and `t` into a message value with its id and named values; where the
build did not run, they draw the English as written.

## Dates and times

`formatDate(date, { weekday: "short", month: "short", day: "numeric" })` and `formatTime(date)` give
text, in the session's time zone or the one passed. The words and their order are the app's
language's; the region and the 12- or 24-hour clock are those of the person's formats (`LC_ALL`,
`LC_TIME`, `LANG`), so English with German formats reads "Thu 15 Jan" and "16:40". English is written
without commas, but for the one the language puts before a year: "Thu Jan 15", "Thu Jan 15, 2026". No table of names and no "AM" or "PM" is written in an app's own code.

## Comparing text in a search

`searchKey(text, language?)` gives the form a search compares text in: composed (NFC) and lower-cased by
the app's language, so that a name whose accents are stored apart is found by typing it. Bring both
the text and the query to it. Accents stay: one who searches without them does not find them. In a `useMemo` put `useLocale().language` among its dependencies.

## Translations

How a language is added to a package is in [making-an-app.md](../../docs/making-an-app.md),
"Languages". At run time:

- The language is chosen at the first message: `KIT_LANG`, else the session's, and the session's
  only from those the app declares. The bundle reads one file, `app.locales/<language>.json`.
- Plurals and numbers of a translation are that language's (the platform's `Intl`; the image's
  Node has ICU's full data). A text with no translation is English, with English's rules.
- A file or an entry that is wrong (not JSON, too large, not a message, naming a value or a tag
  the English does not have) is English, and the app goes on.

**Messages are formatted in JavaScript,** not by `kit-intl` through the native module (T1921),
until the core formats them (stage 5); every one goes through `Msg.parts()`, so no call site
changes then. Measured on an Apple M5 under load, Node 26, 2026-12-27:

| What | Time |
| --- | --- |
| 10,000 messages with a plural | 10 ms |
| 10,000 messages with one value | 2 ms |
| A second language's `Intl` objects, after English's | 0.1 ms |
| Reading a catalog of 600 messages (36 KB), once | 0.3 ms |

The native side was not measured: `kit-intl` has no call from JavaScript yet.

## Changing the language

`setLanguage("de")`, where a person has just chosen it, changes the running program. All that is
drawn follows in one batch: text, plurals, dates, numbers and sizes, the names assistive technology
hears, list, table, sidebar and grid rows, menus, the window's title and the text engine's tag. The
elements stay the same ones, so the focus, what was typed and chosen, the place a list is scrolled to
and every component's state stay. It returns the language now in use: `en` where there is no
translation for the one asked, or its file is wrong. Two calls in one turn end in the second.

A program can show only the languages its bundle has: those its packages have a `locales/` file for,
the libraries' among them. A declared language (`kit.languages`) needs a translation in every
package, or the build fails.

**Do not keep text as a string.** These stay in the language they were made in:

- a module's constant holding `` t.string`…` ``, `formatDate`, `formatTime`, `formatSize`,
  `currentLanguage()`, `languageTag(…)` or an `Intl` formatter made with it (keep `` t`…` `` there,
  which is a message; make formatters where they are used, or by language);
- text in state (keep what it is made of, and make the text in the render);
- a `useMemo` that makes text, without `useLocale().language` among its dependencies;
- text a program has handed to the system once: a notification already sent, a file it wrote.

Not done here: a right-to-left language is not mirrored yet, so choosing one changes the words and
leaves the layout as it is. Neither is the choice saved, or told to the system or to programs the app
starts: that is the app's part. The region of dates stays that of the person's formats (below).

How: the renderer marks each element so that React renders every component again, `memo`'s too, on
the elements there are (`redrawAll`, `packages/react/src/reconciler.ts`). Checked by
`packages/react/test/live-language.test.mjs` and `packages/components/test/language.py`.

## Forms of address

Each language speaks to the person in one way (T2519): **as macOS does in that language**, since our
behaviour follows it. Read on a Mac with macOS 27 on 29 December 2026, from the system's own strings
(sign-in window, Finder, Control Center, Notification Center and others): the form below in every
string that had one, and none of the other. Only counts of the words were taken.

| Language | Form | How often, and the other |
| --- | --- | --- |
| German (`de`) | du | 569 strings; "Sie" 0 |
| Spanish (`es`) | tú | 163; "usted" 0 |
| French (`fr`) | vous | 876; "tu" 0 |
| Italian (`it`) | tu | 80; "Lei" 0 |
| Portuguese (`pt-BR`) | você | 518; "tu" 0 |
| Korean (`ko`) | the formal 하십시오 style | 358; 세요 0 |
| Simplified Chinese (`zh-Hans`) | 你 | 498; 您 0 |

Where a sentence can say it as well without either form, it does ("Erneut versuchen"). The check is
`test/address.test.mjs`: it knows only the words that nothing else can be, so it does not see a verb
alone that is in the wrong form. The drafts stay drafts until a person who speaks the language has
read them.

## The part of MessageFormat 2 that is supported

The Rust side, [`crates/intl`](../../crates/intl/README.md), reads and formats the same: both run
the cases of `crates/intl/tests/cases.json`.

Messages are Unicode MessageFormat 2 (MF2). Developers do not write it: the build writes it from
`<Tr>` and `t`, and translators and agents read and fill it. This implementation is our own
(D95), and reads and writes this subset:

**Supported**

- Text, with `\\`, `\{`, `\}` and `\|` as escapes.
- A value, `{$name}`, and a literal, `{|text|}` or `{42}`.
- Three functions: `:integer` and `:number` (with `select=plural`, the default, `select=ordinal`
  or `select=exact`) and `:string`.
- Markup: `{#name}…{/name}` around words, and `{#name/}` standing alone. Tags must open and close
  in order; an unclosed tag is an error, though MF2 allows it.
- A choice: `.input {$name :function}` declarations, then `.match` on one or more of them, with
  one variant per line, `key key {{pattern}}`. A key is a number (an exact value), a name (a
  plural category or a case) or `*`, and a variant whose keys are all `*` is required. An exact
  value is preferred over its plural category, as MF2 selects.
- A pattern quoted as `{{…}}` in a message with no choice.
- The canonical form, from which ids are made: a plain pattern as it is (quoted only when it
  would read as a declaration); otherwise `.input` lines, a `.match` line and one line per
  variant, each separated by one space.
- A language's plural rules and number formatting (CLDR's, through the platform's `Intl`), and the
  pseudo-language.
- Values are inert: a text is put in as it is, never read as a message or a tag. The characters that
  open or close a direction are taken out of it, and where right-to-left text is involved each of
  its lines stands in an isolate (U+2068, U+2069).
- A value that is missing shows as `{$name}`, and a choice on it takes the `*` variant, as MF2's
  fallback has it.

**Not supported** (each an error that names it)

- `.local` declarations.
- Any other function: `:date`, `:time`, `:datetime`, `:currency`, `:percent`, `:unit`, custom
  ones (`:kit:relative` and its siblings come with formatting in the core, stage 3).
- A function with no value before it (`{:integer}`).
- Any other option of a function (`{$n :number minimumFractionDigits=2}`), so that none is read and
  then not followed.
- An option whose value is a variable (`{$n :number select=$kind}`).
- Options on markup, and attributes (`@name=value`) anywhere.
- Dates, lists and the rest in a translation (with formatting in the core).
