# Localization: the interface, the tooling and the files (a proposal)

**State: partly built** (T165; decided in D95 and D217). Built: the TSX side
([packages/intl](../../packages/intl/README.md)) and the start of the Rust side
([crates/intl](../../crates/intl/README.md), T171), and the translation files, their tool and an
app that starts in its language (stage 4, T1921; formatted in JavaScript until stage 5). Where the
built files differ from section 6, [making-an-app.md](../making-an-app.md), "Languages", says how
they are.

Written for the owner's review on 2026-12-18. It answers the owner's request:

> "I want a devX where we can just specify components directly with an english text, and have
> tooling that can generate the translation files from this, so that agents can then just fill
> the files with other languages. Something like: `<Tr>Hello</Tr>` Or `<Tr id="hello-message">Hello</Tr>`
> in cases where an ID makes sense. Similar to how js-lingui works."

It builds on the first study, [localization-study.md](localization-study.md) (2026-12-15, Q86).
That study still holds for what is not repeated here: formatting in the Rust core on ICU4X (its
section 5), right-to-left layout (6), the canvas (8), the OS preferences (9) and the costs (11).
This proposal replaces its sections 4 (how a developer writes a message) and 10 (the workflow),
and changes its catalog file (3.2).

**Decided by the owner on 2026-12-18 (D95).** The names `Tr` and `t` ("Tr/t (for non components)
works for me"); `t!` in Rust ("And yeah we would use t!"), as a macro over a string for now
("Ok ok. Go for the macro for now."); and an implementation of our own on Lingui's model, shipping
with the first release ("I want to have localization from day one of release, so building and
integrating the custom framework will be key."). Everything else here is still a proposal under
Q86: the choices left are in section 10, and the build plan is section 9.

Marks: **(S)** read from the library's own documentation, source or registry on 2026-12-17;
**(M)** measured or run for this proposal; **(I)** my judgment. Section 11 lists what I could not
verify.

## Contents

1. In short
2. The survey
3. The interface in TSX
4. The interface in Rust
5. The names
6. The tooling
7. Lingui itself: what was run, and what we reuse
8. How it fits what exists
9. The build plan
10. The owner's decisions
11. What I could not verify
12. Sources

---

## 1. In short

```tsx
const Hint = tiwi.text`
  text-xs
  text-secondary
`;

<Hint>
  <Tr>{name} shared <Plural value={count} one="# file" other="# files" /> with you. <Link onPress={open}>Open</Link></Tr>
</Hint>

<SearchField label={t`Search`} />
<WindowFrame title={t`${doc.name} — Edited`}>…</WindowFrame>
```

```rust
Hint::new().text(t!("{name} shared {files} with you. <Link>Open</Link>",
    files = plural(count, one = "# file", other = "# files"),
    Link = link().on_press(open)))
```

- **You write English where it is shown.** `<Tr>` for text inside a text element, `` t`…` ``
  for text handed to a prop or an API, `t!` in Rust. That is the owner's sketch, and it is
  Lingui's model, which is still the leading one for English-in-the-code (section 2).
- **The build turns each into a message** in Unicode MessageFormat 2 (MF2), the stable Unicode
  standard, with an id made from the English. The three forms produce the same message and the
  same id, so a component ported from TSX to Rust keeps its translations.
- **`kit intl extract` writes the catalogs:** one JSON file per language, `locales/fr.json`, each
  entry holding the English, a note, the translation and its state. Plural forms come pre-filled
  with the slots the target language needs, so an agent fills in strings and never writes syntax.
- **`kit intl check` proves a language complete and well-formed:** every message present, every
  value and tag of the English present in the translation, the right plural forms. Malformed is
  always a build error; missing is one for the languages an app ships.
- **At run time a message is a value the core formats,** so switching language redraws the
  window in one frame without running the app's code, and template rows are translated with no
  JavaScript (as the first study proposed).
- **The names, decided (D95):** `Tr`, `t` and `t!`.
- **Our own implementation, decided (D95),** on Lingui's model, reusing its id scheme, its rules
  for text in JSX and its test cases (section 7), and shipping with the first release.

---

## 2. The survey

Read on 2026-12-17 from each library's documentation, its repository and the npm or crates.io
registry. Ten libraries for React, four for Rust, then the file formats in section 6.3.

### 2.1 What a developer writes, and how text reaches the files

| Library (version, date) | What you write | Source to files | File | Ids |
| --- | --- | --- | --- | --- |
| **Lingui** 6.13.0, 2026-12-11 | `<Trans>Hello {name}</Trans>`, `` t`…` ``, `<Plural>`, `<Select>` | A macro (Babel or SWC) at build; `lingui extract` | PO by default; JSON, CSV | sha256 of text and context, 6 chars; or `id` |
| **react-intl** (FormatJS) 12.2.3, 2026-12-01 | `<FormattedMessage defaultMessage="Hello {name}" />` | `formatjs extract`; a plugin writes the id | JSON keyed by id | sha512 of text and description, 6 chars; or `id` |
| **i18next** 27.2.13 / react-i18next 18.0.3 | `t('greeting')`, `<Trans i18nKey>` | Keys by hand; `i18next-cli extract` | i18next JSON | Hand keys (or the text, for a keyless `<Trans>`) |
| **next-intl** 4.17.4, 2026-12-17 | `t('About.title')`; experimental `useExtracted`: `t('Hello')` | Keys by hand; experimental extraction (Next.js 16) | JSON or PO | Hand keys; sha512 of text, 6 chars (extraction) |
| **Fluent** (@fluent/react 0.15.2, 2023-08) | `<Localized id="hello"><p>Hello</p></Localized>` | Hand-written | FTL | Hand ids |
| **Paraglide JS** 3.5.1, 2026-12-09 | `m.greeting({ name })` | Hand-written; compiled to functions | inlang JSON (MF2-like variants) | Hand keys |
| **General Translation** gt-react 12.0.0, 2026-12-18 | `<T>Hello <Var>{name}</Var></T>`, `` useGT()`…` `` | `gt generate` (offline) or their AI cloud | JSON keyed by hash | 16-hex hash of content and context; or `id` |
| **wuchale** 0.26.7, 2026-09-19 | Nothing: `<p>Hello</p>` | A Vite plugin guesses what is text | PO | The English is the id |
| **Lingo.dev compiler** 0.4.16, 2026-12-02 | Nothing: `<p>Hello</p>` | Build plugin; an LLM translates | Hash-keyed JSON cache | MD5 of text, component and file, 12 chars |
| **fbt** (Meta) 1.0.2, 2024-04 | `<fbt desc="…">Hello</fbt>` | Babel plugin | Own JSON | Hash of text and description |

### 2.2 What it can say, what it costs, how alive it is

| Library | Plural, choice, rich text | Dates, numbers, lists | At run time | Build needs | Licence | Alive |
| --- | --- | --- | --- | --- | --- | --- |
| Lingui | ICU MF1; numbered tags `<0>` (named by config) | `Intl` directly (v6 dropped its own) | Precompiled token arrays, no parser; ~2 kB core (their figure) | Babel or SWC plugin, CLI | MIT | Very: 98 commits by 35 people in 3 months |
| react-intl | ICU MF1; named tags `<link>` | `FormattedDate/Number/List/RelativeTime` (Intl) | Parses at run time unless compiled to AST; 15.2 kB gz (bundlephobia) | Optional plugin, CLI | BSD-3 / MIT | Very; 3 people and bots |
| i18next | Key suffixes `_one`, `_other`; context suffixes; `<Trans>` tags | `{{val, number}}` etc. (Intl) | Regex interpolation at run time | None (CLI optional) | MIT | Very; run by a translation-platform company |
| next-intl | ICU MF1; `t.rich` with named tags | `useFormatter` (Intl) | Parses at run time; experimental precompile | Next plugin for extraction | MIT | Very; one maintainer |
| Fluent | Selectors, terms, attributes; tags only through React overlays | NUMBER, DATETIME (Intl); Rust has NUMBER only | Parses FTL at load | None | Apache-2.0 | Low: fluent.js no release since 2025-07 |
| Paraglide | MF2-like variants; `{#link}` markup | number, datetime, relativetime | Compiled functions, tree-shaken, no parser | Vite plugin or CLI | MIT | Very; now maintained by General Translation |
| General Translation | `<Plural>`, `<Select>`, JSX inside the sentence | `<Num>`, `<Currency>`, `<DateTime>`, `<RelativeTime>` | No parser; 35 kB gz first load in Next.js (their figure) | CLI, optional compiler | MIT (SDK); paid cloud | Very; a venture-backed company; v11 to v12 needed a migration tool |
| wuchale | Plurals split from the sentence; ICU by plug-in | None | Index lookup, tiny | Vite plugin | MIT | One person; no release since 2026-09 |
| Lingo.dev | An LLM guesses plurals | None documented | Hash lookup | Build plugin | ISC / Apache-2.0 | Active company; "early alpha" |
| fbt | `<fbt:plural>`, `<fbt:param>` | None | — | Babel plugin | MIT | **Archived** |

Downloads a week (npm, 10 to 16 December 2026), for scale: @lingui/react 2.43M,
@inlang/paraglide-js 1.45M, gt-react 668k, gt-next 376k, @tolgee/react 137k, react-intlayer 108k,
wuchale 23k. (Tolgee and Intlayer are a translation platform and a content-file system; neither
puts English in the code. Not in the tables.)

### 2.3 One hard sentence in each

"Ada shared 3 files with you. Open", with a value, a plural and a link, written as each library's
documentation has it. None of these was run; the Lingui and GT forms are composed from their
documented parts (section 11).

```tsx
// Lingui
<Trans>{name} shared <Plural value={count} one="# file" other="# files" /> with you. <a href={url}>Open</a></Trans>
// catalog: "{name} shared {count, plural, one {# file} other {# files}} with you. <0>Open</0>"

// react-intl
<FormattedMessage
  description="Toast after a share"
  defaultMessage="{name} shared {count, plural, one {# file} other {# files}} with you. <link>Open</link>"
  values={{ name, count, link: (chunks) => <a href={url}>{chunks}</a> }}
/>

// i18next: two keys in the file, "shared_one" and "shared_other", each a whole sentence
<Trans i18nKey="shared" count={count} values={{ name }} components={{ link: <a href={url} /> }} />

// next-intl
t.rich("shared", { name, count, link: (chunks) => <a href={url}>{chunks}</a> })

// Fluent: the message lives in the FTL file, by hand
<Localized id="shared-files" vars={{ name, count }} elems={{ link: <a href={url} /> }}>
  <p>{"{$name} shared {$count} files with you. <link>Open</link>"}</p>
</Localized>

// Paraglide: the message lives in messages/en.json, as variants with {#link}…{/link}
<ParaglideMessage message={m.shared} inputs={{ name, count }} markup={{ link: ({ children }) => <a href={url}>{children}</a> }} />

// General Translation
<T>
  <Var>{name}</Var> shared <Plural n={count} one={<><Num>{count}</Num> file</>}><Num>{count}</Num> files</Plural> with you. <a href={url}>Open</a>
</T>
```

### 2.4 Each, against the owner's sketch

- **Lingui.** The sketch *is* Lingui: `<Trans>` with English inside, generated ids, `id` when
  wanted, `context` and `comment` props, `<Plural>` and `<Select>` in JSX, and a `` t`…` ``
  function for strings. **Better than a naive sketch:** compiled catalogs with no parser at run
  time; the comment is not part of the id, so editing a note keeps translations; an ESLint rule
  can require one id style. **Worse:** ICU MF1 nests a plural inside the sentence
  (`{count, plural, one {# file} other {# files}}`), which translators get wrong; tags are numbered
  (`<0>Open</0>`) unless configured; when the English changes the translation is orphaned, not
  carried. Its catalogs are PO, where markup and ICU are opaque text. Lingui is on version 6
  (ESM only, its own plural data removed in favour of `Intl`), very active, and ships agent
  skills for coding agents, not machine translation.
- **react-intl.** English inline only as a `defaultMessage` string prop, so the text is not JSX.
  **Better:** named tags; `--flatten` hoists selectors so each variant is a whole sentence, which
  is what MF2 does by design. **Worse:** the description is hashed into the id, so fixing a note
  loses translations; it parses at run time unless set up otherwise; its own docs recommend
  against explicit ids.
- **i18next.** The most used and most active, but key-first: the developer names every string.
  Plurals are separate keys per category, which is easy to fill and hard to keep consistent.
  **Better:** `i18next-cli` has `lint` (placeholder checks) and `status`. **Worse:** hand keys,
  run-time interpolation, tags numbered unless they are basic HTML.
- **next-intl.** Plain ICU and good formatters. In November 2025 it added experimental
  `useExtracted` (English inline, sha512 ids, PO or JSON) **(S)**, a sign the field is moving
  toward the owner's model. Tied to Next.js 16 for now.
- **Fluent.** The richest format for translators (terms, attributes, per-language variants the
  English does not have). **Worse:** no extraction (ids by hand), no markup in the syntax, and
  little activity; Mozilla's standards work has moved to MF2, which Fluent informed **(S)**.
- **Paraglide JS.** The leading build-time library: every message becomes a typed function, only
  the used ones ship, no parser. Its message format is MF2-like (variants on declared selectors,
  `{#link}…{/link}` markup), which is the syntax proposed here. **Worse:** keys by hand and English
  in a separate file, the opposite of the sketch.
- **General Translation.** The closest to the sketch among the new ones: `<T>` with English and
  real JSX inside, `<Plural>` and `<Select>` as JSX, `context` and `maxChars` for its AI
  translator, and it fills the extra plural categories a language needs. **Worse:** its default
  flow is its paid cloud (offline files work but are secondary), its files carry structural noise
  (`{"t":"h1","i":1,"c":"Search docs"}`), and the interface moves fast. Since 2026 it also
  maintains Paraglide **(S)**.
- **wuchale and Lingo.dev.** Nothing to write: the build guesses what is text, and Lingo.dev lets
  an LLM guess the plurals. Tempting, but what is text is a heuristic, a plural splits the
  sentence (wuchale) or is guessed (Lingo.dev), and an accessible name or a log line cannot be
  told apart from data. Not for a framework whose library must be exact.
- **fbt.** Archived. Mentioned because `<fbt>` was the first JSX-with-English design.

**Rust**, for the `t!` side:

| Crate (version, date) | What you write | What the compiler checks | Licence |
| --- | --- | --- | --- |
| `tr` 0.1.11, 2025-06 | `tr!("Hello {}", name)`, `tr!("{} file" \| "{} files" % n)` | The English format string; extraction by `xtr` (AGPL-3.0, a tool, not linked) | MIT |
| `i18n-embed-fl` 0.10.1, 2026-07 | `fl!(loader, "hello-arg", name = …)` | The id and arguments against the fallback FTL | MIT |
| `rust-i18n` 4.2.4, 2026-09 | `t!("messages.hello", name = "world")` | Nothing; no CLDR plurals | MIT |
| `es-fluent` 0.23.0, 2026-12 | `#[derive(EsFluent)]` on types | Ids from types | MIT / Apache-2.0 |
| ICU4X `icu` 2.4.0, 2026-10-22 | — | **No message formatter.** Plurals, lists, decimals, dates stable; relative time experimental; a private MF2 parser on `main`, unreleased | Unicode-3.0 |
| MF2 crates | `mf2` 3.0.0 (one author, three majors in two weeks), `mf2-rs` 1.0.1 (a week old) | — | MIT; `mf2_parser` is **GPL-3.0** |

So for Rust nothing does the sketch with MF2 today. `tr` is the precedent for the shape (English
inline, a macro, extraction), and the formatter is ours to write on ICU4X, as the first study
proposed.

### 2.5 What the survey changes in the first study

- **Keep:** messages written in English in the code, extracted; MF2 as the message syntax; one
  formatter in the core.
- **Change:** the developer writes JSX, not MF2 strings. The first study had `t(".input {$count
  :integer} .match …")` in the code; every library that puts English in the code (Lingui, GT,
  next-intl's extraction) lets the developer write plain text with values and components in it,
  and generates the syntax. MF2 becomes what the build writes and translators read.
- **Change:** values are expressions in code (`{name}`), so TypeScript checks them for free. The
  first study needed type-level parsing of MF2 strings for that.

---

## 3. The interface in TSX

The package is `@rouge-kit/intl` (the crate `kit-intl`). Every example follows the component
rules: looks are Tiwi components declared in the Style section, no class strings in JSX.

### 3.1 Plain text

```tsx
const Title = tiwi.text`
  text-lg
  font-semibold
`;

<Title><Tr>Welcome back</Tr></Title>
```

Message: `Welcome back`. `<Tr>` renders no element and has no style. It is the text content of
the text element, where a string would be, and belongs inside one as a string does.

### 3.2 A value in the text

```tsx
<Status><Tr>Last synced by {user.name} at {fmt.time(syncedAt)}</Tr></Status>
```

Message: `Last synced by {$name} at {$syncedAt :time}`.

- A value is any expression in braces, so TypeScript checks it as code.
- Its name in the message comes from the expression: an identifier gives its own name
  (`count`), a property its last part (`user.name` gives `name`), a formatter its argument
  (`fmt.time(syncedAt)` gives `syncedAt`). The name is what the translator sees.
- Anything else (`a + b`, `items.length`, a call) is a build error that asks for a local with a
  name: `const total = a + b;`. Two values with the same name are an error too.

### 3.3 An element in the text: a bold word, a link, an icon

```tsx
const Key = tiwi.text`
  font-semibold
`;

<Hint>
  <Tr>Press <Key>Return</Key> to save, or <Link onPress={openHelp}>read the help</Link>.</Tr>
</Hint>

<Hint><Tr>Tap <Icon icon={share} /> to share.</Tr></Hint>
```

Messages:

```
Press {#key}Return{/key} to save, or {#link}read the help{/link}.
Tap {#icon/} to share.
```

- The tag is the component's name in lower case; a second `Link` in one message is `link2`.
- The translator can move the tags and change the words inside them. What `Key` looks like and
  what `Link` does stay in the code: they are never in the catalog.
- An element with no children (an icon) is a standalone tag.
- What can sit inside a sentence is what a paragraph can hold: styled text runs, links and inline
  icons. A `view` inside `<Tr>` is a build error.
- **Needs a renderer feature:** a text element today holds one string (spec 13 lists rich text
  among the gaps). Elements inside a message need inline runs in the core. That is the one new
  renderer capability this design depends on.

### 3.4 A plural

```tsx
<Tr>{count} <Plural value={count} one="file" other="files" /> selected</Tr>
<Tr><Plural value={count} _0="No files selected" one="# file selected" other="# files selected" /></Tr>
```

- `#` is the number, formatted for the language. `_0` is exactly zero (Lingui's spelling: `0`
  cannot be a prop's name). `one`, `few`, `many` and `other` are CLDR's categories; English uses
  `one` and `other`, and `other` is required.
- The build writes whole sentences. MF2 has the choice at the top of the message, so the build
  lifts the `<Plural>` out and repeats the sentence for each form. Translators never see a
  half-sentence. The second example becomes:

```
.input {$count :integer}
.match $count
0   {{No files selected}}
one {{{$count} file selected}}
*   {{{$count} files selected}}
```

The developer never writes this. Translators and agents see it in the catalog as separate
strings (section 6.3).

`<Ordinal value={place} one="#st" two="#nd" few="#rd" other="#th" />` is the ordinal sibling.

### 3.5 A choice: a state, a grammatical gender

```tsx
<Tr>
  <Select
    value={status}
    online={<>{name} is online</>}
    away={<>{name} is away</>}
    other={<>{name} is offline</>}
  />
</Tr>
```

- `Select` is typed by its value. With `status: "online" | "away" | "offline"`, a misspelt case is
  a type error. `other` is always required, because another language may need a fallback that
  English does not.
- Gender is the same component on a value the app holds: `value={person.pronoun}`, with cases
  `she`, `he`, `other`.
- When each state is just a different word, three plain messages chosen in code are simpler and
  better: `{isOnline ? <Tr>Online</Tr> : <Tr>Offline</Tr>}`. `Select` is for a sentence whose
  grammar changes with the state, so the translator can rewrite each variant.

### 3.6 Nested

```tsx
<Tr>
  <Select
    value={owner.pronoun}
    she={<>{name} shared <Plural value={count} one="# file" other="# files" /> with you. <Link onPress={open}>Open</Link></>}
    other={<>{name} shared <Plural value={count} one="# file" other="# files" /> with you. <Link onPress={open}>Open</Link></>}
  />
</Tr>
```

The props of `Plural` and `Select` take a string or a fragment, so a variant holds values,
elements and further choices. The build multiplies the variants out into one `.match` with two
selectors (four whole sentences here). Run through the MF2 reference implementation, this
message formats as expected **(M)**.

### 3.7 Dates, times, numbers, sizes, lists, relative times

```tsx
<Meta>{fmt.date(task.created)}</Meta>                                   // Dec 17, 2026
<Meta>{fmt.time(task.created)}</Meta>                                   // 2:05 PM
<Meta>{fmt.dateTime(task.created, { date: "medium", time: "short" })}</Meta>
<Meta>{fmt.number(downloads)}</Meta>                                    // 1,234,567
<Meta>{fmt.percent(progress)}</Meta>                                    // 42%
<Meta>{fmt.currency(price, "EUR")}</Meta>
<Meta>{fmt.bytes(file.size)}</Meta>                                     // 1.2 MB
<Meta>{fmt.list(names)}</Meta>                                          // Ada, Grace and Linus
<Meta>{fmt.list(names, "or")}</Meta>                                    // Ada, Grace or Linus
<Meta>{fmt.relative(task.updated)}</Meta>                               // 2 minutes ago
<Meta>{fmt.duration(elapsed)}</Meta>                                    // 1 hr, 5 min

<Tr>Updated {fmt.relative(updated)} by {fmt.list(editors)}</Tr>
```

- One set of functions, used alone or inside `<Tr>`. Alone, each returns a value the core
  formats, like a message, so it follows a change of language or region. Inside `<Tr>`, each
  becomes a typed placeholder the translator sees: `Updated {$updated :relative} by
  {$editors :list}`.
- They follow the user's region, set apart from the language (the first study, section 9).
- The formatting is ICU4X's, in the core, for both interfaces (the first study, section 5).
  `:relative`, `:list`, `:bytes` and `:duration` are not MF2 default functions; they are ours,
  under a namespace in the stored message (`:kit:relative`), as MF2 asks of custom functions.
  `:date` and `:time` are still Draft in the standard **(S)**, and the reference implementation
  does not offer them by default **(M)**.
- A relative time is refreshed by the core as it ages ("just now", then "1 minute ago"), with no
  app code. Today's template rows already compute relative times against the clock in the core.

### 3.8 Text that is not an element

```tsx
<IconButton icon={trash} label={t`Move to Trash`} onPress={remove} />   // accessible name and tooltip
<SearchField placeholder={t`Search tasks`} />                           // placeholder
<WindowFrame title={t`${doc.name} — Edited`}>…</WindowFrame>            // window title
<Dialog title={t`Delete Tasks?`}                                         // a fixed title (T286);
  description={t`${count} ${plural(count, { one: "task", other: "tasks" })} will be deleted.`} />  // the count in the description

const ENTRIES: MenuEntry[] = [                                           // menu items, as data
  { value: "duplicate", label: t`Duplicate`, shortcut: "Mod+D" },
  { value: "open", label: t({ context: "verb" })`Open` },
];

clipboard.write(t.string`Copied from ${source}`);                       // a non-React API
log.info(`synced ${n} files`);                                           // not translated: a log
```

(Prop names as the library has them today; the clipboard and the log are placeholders for any
API that is not ours.)

- **`` t`…` `` returns a message** (type `Msg`), the same value `<Tr>` makes. Every prop of
  ours that shows text takes `string | Msg`, and the core formats it, so it follows a language
  change. Values go in with `${…}`, named by the same rule as in JSX; `plural`, `select` and
  `ordinal` are the function forms of the components.
- **`` t.string`…` `` returns a string now,** in the current language, for an API that wants a
  string (the clipboard, a notification library, a file name). It does not follow a later
  change of language. A lint flags it inside a component's render, where `` t`…` `` is right.
- **When to use which:** `<Tr>` for text that is children of a text element; `` t`…` `` for a
  prop, a default value, a constant at module level (it is lazy: nothing is formatted until it
  is shown); `` t.string`…` `` only at the edge, toward code that is not ours.
- **Messages in data:** a menu's entries declared once, as above, are fine: `t` at module level
  records the message, and the label is formatted where it is shown.
- **Code of ours that compares text** (a menu's type-ahead matches `label.toLowerCase()`, a list
  filters and sorts by name) formats the message at that moment with `String(label)`: a `Msg`
  formats itself in the current language when made a string. Our components are changed where
  they do this; a `typeof label === "string"` test becomes a helper that accepts both.
- Logs and errors meant for developers stay English and are not wrapped.

### 3.9 An explicit id, a context, a note for the translator

```tsx
<Tr id="sync-status">Last synced by {name}</Tr>

<Button><Tr context="verb">Open</Tr></Button>                    // "Ouvrir"
<Badge><Tr context="state">Open</Tr></Badge>                     // "Ouvert"

<Tr note="Shown under the toolbar after a sync; {name} is a person.">Last synced by {name}</Tr>

t({ context: "verb", note: "The File menu's item." })`Open`
```

- `id` replaces the generated id. `context` tells two identical English texts apart and is part
  of the generated id. `note` is for the translator only and is not part of the id, so fixing a
  note keeps the translations (react-intl hashes its description, and loses them).
- A note is worth writing when the English is ambiguous out of context: a single word, a
  fragment, a value whose kind is not obvious.

### 3.10 Inside a styled text element

```tsx
//
// Style.
//

const Subtitle = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

const Strong = tiwi.text`
  font-semibold
  text-primary
`;

//
// Component.
//

export const FolderSubtitle: FC<FolderSubtitleProps> = props => {
  const { count, folder } = props;

  return (
    <Subtitle>
      <Tr><Plural value={count} one="# task" other="# tasks" /> in <Strong>{folder}</Strong></Tr>
    </Subtitle>
  );
};
```

The look stays in the Style section; `<Tr>` adds no element and no class; an element inside the
sentence is itself a Tiwi text component. Nothing in the component rules changes.

### 3.11 In a template row

```tsx
<TemplateList items={files} keyField="id" row={(f) => (
  <Row>
    <Name>{f.name}</Name>
    <Meta><Tr>{fmt.bytes(f.size)}, modified {fmt.relative(f.modified)}</Tr></Meta>
  </Row>
)} />
```

The row is captured once. The message becomes a template expression (a message id with fields as
its values), and the core formats it for each record as it scrolls, with no JavaScript. This
replaces the English-only `plural()` and formats of `template.ts` and `crates/core/src/template.rs`.

### 3.12 The name `t`, and a local that hides it

`t` is a common name for a local: the Tasks app alone names a task `t` (`details.tsx`), a timer
`t` (`main.tsx`) and a label `t` (`choice.tsx`), and `items.map(t => …)` is everywhere. The transform does not look for the letters `t`; it resolves the binding, as
Lingui's macro does (`referencesImport`, read in its source). So:

```tsx
import { t } from "@rouge-kit/intl";
import { t as tl } from "@rouge-kit/intl";   // an alias works: the binding is what counts

tasks.map(t => <Row key={t.id} label={t.title} />);              // fine: the local is a task

tasks.map(t => <Row key={t.id} label={t`Untitled`} />);
// error src/taskList.tsx:42:40: `t` here is the local declared at 42:11 (a parameter), not the
//   translation function imported at 3:10. The text "Untitled" would not be translated.
//   Rename the local, or import the function under another name.
```

- **A build error** when `t` is used as a tag or called where the name resolves to anything but
  our import, in a file that imports it. Lingui leaves such a call alone (it is not its macro),
  so the mistake surfaces at run time or never; we make it a build error because a missed
  translation is otherwise silent.
- **A lint warning** for declaring a local named `t` in a file that imports `t`, so the
  shadowing is seen before it bites.
- The same holds for `plural`, `select` and `fmt` inside a message.

---

## 4. The interface in Rust

**Decided for now (D95, 2026-12-18): the `t!` macro over a string.** The owner: "And yeah we
would use t!", then, after asking why a macro and not a component, "Ok ok. Go for the macro for
now." Nothing of the Rust interface beyond `tiwi!` is built (`crates/kit-macros`).

### 4.1 Why a macro over a string in Rust, where TSX has a component

- **In TSX, the children of `<Tr>` are syntax.** The build reads `Press <Key>Return</Key> to
  save` whole, before it runs: it sees one sentence with an element in it, names the parts, makes
  the id and checks it. JSX is what makes that possible.
- **In Rust, a component is a builder call, and its pieces are ordinary values.** A `Tr`
  component taking children would get a `Vec` of already-built values at run time. The build
  cannot put them back into one sentence, cannot name them for the translator and cannot check
  them; there is no id at compile time; and each piece would be translated alone, which is the
  mistake localization exists to avoid ("Press" and "to save" translated apart cannot be
  reordered).
- **Text with named holes in a string is Rust's own idiom** (`format!("{name} shared")`), and a
  macro is how Rust reads a string at compile time. `t!` is `format!` that also extracts, checks
  and translates.
- **If the Rust interface gets an element macro** (spec 13 section 5 leaves the element form
  open), `<Tr>` can be written inside it exactly as in TSX, and the macro reads it whole. That
  choice is still open; `t!` stays for text that is not an element either way.

One sentence, with a value and a link, three ways:

```tsx
// TSX: the build reads the children whole.
<Hint><Tr>{name} shared a file. <Link onPress={open}>Open</Link></Tr></Hint>
```

```rust
// Rust, decided: one string, the macro reads it whole at compile time.
Hint::new().text(t!("{name} shared a file. <Link>Open</Link>", Link = link().on_press(open)))

// Rust, a component written as builder calls: what breaks.
Hint::new().child(Tr::new().child(name).child(" shared a file. ").child(link("Open").on_press(open)))
//   the sentence is three values made at run time: no single message, no id at compile time,
//   no name for `name` in the catalog, no check that the link is closed; "Open" translated alone.

// Rust, if an element macro is adopted later (open): reads as TSX.
ui! { <Hint><Tr>{name} shared a file. <Link on_press={open}>Open</Link></Tr></Hint> }
```

### 4.2 What Rust projects use (read 2026-12-18)

Recent downloads are crates.io's last 90 days, read 2026-12-18 07:26 UTC **(S)**.

| Crate | Recent downloads | Text in the code | Form |
| --- | --- | --- | --- |
| `fluent-bundle` / `fluent` | 11.2 M / 8.7 M (much of it pulled in by the crates below) | A key | Functions |
| `i18n-embed-fl` (`fl!`) | 6.0 M | A key, checked against the English `.ftl` | Macro |
| `rust-i18n` (`t!`) | 3.1 M | A key in its examples; English also allowed | Macro |
| `gettext-rs` | 850 K | The English | Function `gettext("…")` |
| `fluent-templates` | 423 K | A key | Function |
| `tr` (`tr!`) | 252 K | The English | Macro |
| `leptos_i18n` (`t!`) | 50 K | A key (an identifier, checked) | Macro |
| `dioxus-i18n` (`t!`) | 31 K | A key, on Fluent | Macro |

What the interface toolkits and desktops do **(S, each from its own source)**:

- **Slint:** English in a language marker, `@tr("Hello, {}", name)`, extracted to gettext.
- **COSMIC** (libcosmic and its apps, on iced): a key in a macro, `fl!("recents")`, Fluent files.
- **GTK apps in Rust** (Fractal, Shortwave, Podcasts, Amberol): English in a function,
  `gettext("Session not found")`.
- **Leptos:** `t!(i18n, click_to_inc)`, a key. **Dioxus:** `t!("hello", name: "World")`, a key.
- **GPUI's component library:** `rust-i18n` with keys in YAML. **egui, iced:** no official way.
  **Tauri apps:** localized in their JavaScript front end (i18next in the two read).

**So:** writing the English in the call is a real camp in Rust (gettext, GNOME's apps, Slint's
`@tr`, the `tr` crate) but not the larger one: by downloads and in the newer toolkits (COSMIC,
Leptos, Dioxus), Rust code mostly writes keys. A macro, whatever its name, is the accepted form:
nearly every library since 2020 offers one, so that the text and its values are checked at compile
time and found by a tool. Our reason for English over keys is the one catalog shared with TSX,
where English in the code is decided: a key-first Rust side would need its own keys for messages
the TSX side identifies by their English.

**Considered, and not chosen:** `tr!` (the owner chose `t!`, parallel to TypeScript's `t`); a
plain function or method (`t("…")`, `"…".tr()`), which loses the compile-time check of values and
tags, named values, and reliable extraction (a function's argument may be any expression); and
key-first as Fluent does (`fl!("shared-files", count = n)`), which does not fit a catalog whose
TSX half is keyed by English.

### 4.3 The cases

```rust
// Plain text, a value.
Title::new().text(t!("Welcome back"))
Status::new().text(t!("Last synced by {name} at {time}", time = fmt::time(synced_at)))

// Elements in the text: a tag per element, written as in JSX, bound by name.
Hint::new().text(t!("Press <Key>Return</Key> to save, or <Link>read the help</Link>.",
    Key = Key::new(),
    Link = link().on_press(open_help)))
Hint::new().text(t!("Tap <Icon/> to share.", Icon = icon(SHARE)))

// A plural, a choice.
t!("{count} {files} selected", files = plural(count, one = "file", other = "files"))
t!("{status}", status = select(status,
    Status::Online => "{name} is online",
    Status::Away => "{name} is away",
    _ => "{name} is offline"))

// Formats.
Meta::new().text(fmt::relative(task.updated))
fmt::bytes(file.size); fmt::list(&names); fmt::date(created).date(Medium).time(Short)

// Not an element.
icon_button(TRASH).label(t!("Move to Trash"))
window.set_title(t!("{name} — Edited", name = doc.name));
clipboard.write(t!("Copied from {source}").to_string());

// Id, context, note: after a semicolon, so they never clash with a value named `id`.
t!("Last synced by {name}"; id = "sync-status")
t!("Open"; context = "verb", note = "The File menu's item.")
```

- **The same message.** The macro turns `{name}` into `{$name}`, `<Link>…</Link>` into
  `{#link}…{/link}`, and lifts `plural` and `select` to the top, exactly as the TSX build does.
  The tag's name is the bound name in lower case, as the TSX tag is the component's name in
  lower case. So `<Tr>Press <Key>Return</Key> to save</Tr>` and `t!("Press <Key>Return</Key> to
  save", Key = …)` are one message with one id and one translation.
- **Values** use `format!`'s capture rule: `{name}` takes the local `name`, or a named argument.
- **What the compiler checks** (in the macro, at compile time): the text parses; every `{value}`
  has a binding and every binding is used; every tag is bound and closed; `plural` has `other`
  and only CLDR categories; a `select` over an enum becomes a `match`, so a wrong variant is a
  compile error and `_` (the `other` case) is required. Type checks come from Rust: a plural's
  value must be a number, `fmt::date` takes a time.
- **What `t!` returns** is a `Msg`, accepted wherever text is (`impl Into<Text>`), formatted by
  the core. `Display` formats it now, so `.to_string()` is the Rust form of `t.string`.
- **As `tiwi!`, an error inside the string** is reported on the whole literal with the position
  in the message, until stable Rust can point inside a literal (spec 13, section 12).
- **Rust's component structure** is unchanged: the styled elements are the `tiwi!` block;
  `t!` sits where a string would.

---

## 5. The names

| Role | TSX / TypeScript | Rust |
| --- | --- | --- |
| Text in a text element | `<Tr>` | `t!` |
| A message as a value | `` t`…` `` → `Msg` | `t!(…)` → `Msg` |
| A string now | `` t.string`…` `` | `t!(…).to_string()` |
| Plural, ordinal, choice | `<Plural>`, `<Ordinal>`, `<Select>`; `plural()`, `ordinal()`, `select()` | `plural()`, `ordinal()`, `select()` inside `t!` |
| Formats | `fmt.date`, `.time`, `.dateTime`, `.number`, `.percent`, `.currency`, `.bytes`, `.list`, `.relative`, `.duration` | `fmt::date` … the same set |
| The current language, region, direction | `useLocale()` | `use_locale()` |

**Decided by the owner on 2026-12-18 (D95):** "Tr/t (for non components) works for me" and, for
Rust, "And yeah we would use t!". The alternatives that were weighed: `Trans` (Lingui, i18next;
the most familiar to agents), `T` (General Translation; one letter, unsearchable), `Msg` or
`Message` as the component (`Message` is a model in every chat app; `Msg` stays the value's type),
`Localized` (Fluent; long), and `tr` for the function (the earlier draft of this proposal).

**Does `<Tr>` render an element or a string?** Neither: it is a message, the text content of the
text element around it, formatted by the core. It adds no node to the tree the developer sees
in the inspector beyond the text itself, and no style.

---

## 6. The tooling

### 6.1 Extraction

- **TSX:** the build step that compiles Tiwi classes (`styleCompiler` in
  `@rouge-kit/style/plugins`, for Vite, esbuild and Bun) already parses every module once.
  Localization rides on the same pass **(I)**: it rewrites each `<Tr>`, `` t`…` ``, `plural`,
  `select` and `fmt` inside a message into a call with the id, the English and the values
  (`msg("Hk3s9QpA", "Last synced by {$name}", { name: user.name })`), and reports errors at file,
  line and column, as class errors are. The plugin is renamed or a sibling is added; one parse
  either way.
- **Rust:** the `t!` macro does the same at compile time, in `kit-macros` beside `tiwi!`.
- **Writing the files is a separate command,** `kit intl extract`, because a build sees only the
  modules it loads and a proc macro must not write files (it is not re-run when nothing changed).
  It reads the whole package: TSX and TS with the same parser as the plugin, Rust with `syn`
  (as `xtr` does for the `tr` crate). The dev server and the build run it too, so nobody has to.
- **The message rules in both languages, pinned by one list of cases:** normalizing, lifting
  plurals, the id. The TSX transform has them in JavaScript (on the style pass's parse), the Rust
  macro in Rust, and a shared conformance list (seeded from Lingui's cases, section 7.2) runs
  through both, as the two style resolvers are pinned today. This lets the TSX side land first,
  with no native module at build time (section 9). The alternative, one Rust implementation that
  the TypeScript build calls through the native module, stays open if the two drift.
- **What is written:** each language's `locales/<lang>.json`, next to the package's
  `package.json` or `Cargo.toml`. There is no English file: the code is the English. The
  component library has its own `locales/`, shared by its TSX and Rust halves.

### 6.2 Ids

- **Generated by default:** the first 8 characters of base64url(sha256(the normalized MF2 message
  + U+001F + context)). Lingui's scheme with 8 characters instead of 6 (48 bits; a collision is
  an extraction error, never silent). The note is not hashed.
- **When the English changes, the id changes.** Extraction then finds the old entry for the
  same place (the same file and component, the same position among its messages) and carries
  the old translation to the new id, marked `stale`, with the previous English beside it. The
  check lists it; an agent or a person compares the two English texts and confirms or fixes the
  translation. This is gettext's "fuzzy" with the previous text, which Lingui and react-intl
  do not do (they orphan the translation) **(S)**.
- **A removed message** is deleted from every catalog by the next extraction. History is in git.
- **An explicit id is better** when the English will change and the meaning will not (long help
  text, legal text), when something outside the code refers to the message (a test, a document),
  or when a message must keep its translations through a rewording that the location match
  could miss. With an explicit id, a changed English marks the translation `stale` the same way.

### 6.3 The file format

The test: an agent fills in a file without breaking it, and a check proves the language complete
and well-formed. Here is one message, "{name} shared {count} files with you. Open", with a plural
and a link, in each candidate.

**gettext PO**, classic plurals:

```po
#. {name} is the person who shared.
msgctxt "share"
msgid "{name} shared {count} file with you. <link>Open</link>"
msgid_plural "{name} shared {count} files with you. <link>Open</link>"
msgstr[0] ""
msgstr[1] ""
```

Plural forms come from a C expression in the file's header, not from CLDR. `msgfmt --check`
caught a missing plural form and an unknown brace placeholder, but not a dropped `{count}` in
one form, and not a broken `<link>` tag (it exited 0) **(S, run by the survey)**.

**PO with an ICU message inside** (Lingui's default):

```po
msgid "{name} shared {count, plural, one {# file} other {# files}} with you. <0>Open</0>"
msgstr ""
```

The translator must write ICU syntax, add the language's extra categories by hand, and keep the
braces balanced. Only an ICU parser can check it.

**ICU MessageFormat 1 in JSON** (react-intl, next-intl): the same string as a JSON value, the same
risks.

**MF2 as text:**

```
.input {$count :integer}
.match $count
one {{{$name} shared {$count} file with you. {#link}Open{/link}}}
*   {{{$name} shared {$count} files with you. {#link}Open{/link}}}
```

The easiest to check, because values, functions and tags are all explicit. Hard to fill: a
translator who adds `few` and `many` must write the syntax, and models have seen far more ICU
than MF2 **(I)**. The reference implementation accepts an unclosed tag without complaint **(M)**,
so a check of our own is needed whatever the file.

**Fluent:**

```ftl
shared-files = { $count ->
    [one] { $name } shared { $count } file with you. <link>Open</link>
   *[other] { $name } shared { $count } files with you. <link>Open</link>
}
```

No markup in the syntax; a dropped value is not an error.

**XLIFF 2.2** (plurals are a 2025 module, a Committee Specification):

```xml
<unit id="share" pgs:switch="plural:count">
  <segment pgs:case="one"><source><ph id="1" disp="{name}"/> shared <ph id="2" disp="{count}"/> file with you. <pc id="3">Open</pc></source><target/></segment>
  <segment pgs:case="other"><source>…</source><target/></segment>
</unit>
```

Placeholders and tags are structural, the best for proof; the most XML for an agent to edit,
and mapping two English forms to four Czech ones is the part the spec itself calls hard.

**Apple's String Catalog** (`.xcstrings`): JSON, one entry per string with a state per language
and plural variations as separate fields. The model is right; printf placeholders (`%@`) are not
ours. (Read from secondary sources; Apple's page did not load.)

**Proposed: a JSON catalog, Apple's shape, MF2 patterns in the slots.**

```json
{
  "language": "fr",
  "messages": {
    "Qm3x9aLk": {
      "source": {
        "plural": "count",
        "one":   "{$name} shared {$count} file with you. {#link}Open{/link}",
        "other": "{$name} shared {$count} files with you. {#link}Open{/link}"
      },
      "note": "Shown after someone shares files; {$name} is a person.",
      "where": ["src/ShareToast.tsx:14"],
      "state": "new",
      "translation": {
        "plural": "count",
        "one":   "",
        "many":  "",
        "other": ""
      }
    }
  }
}
```

- **Every slot is one line of plain text** with `{$value}` and `{#tag}…{/tag}`. Nothing else to
  write: the tool creates the slots, including the ones the language needs that English does not
  (French `many`, for "1 000 000 de fichiers"; Arabic's six), so an agent cannot forget one.
- **A plain message is just a string:** `"source": "Welcome back"`, `"translation": ""`. A
  message with two selectors has `"match": ["pronoun", "count"]` and keys such as `"she one"` and
  `"* other"`.
- **A translation may take a different shape when its language needs one** (a gender agreement
  English lacks): it is then written as a whole MF2 message, and the check parses it.
- **States:** `new` (empty), `draft` (written by an agent or a machine, not reviewed),
  `translated` (reviewed), `stale` (the English changed; `previous` holds the old English).
- **The whole message is MF2,** stored in parts: the file converts to MF2 text, to PO or to
  XLIFF without loss **(I)**, for a translation platform when one is wanted. Neither Weblate nor
  Crowdin supports MF2 today **(S)**.
- **Why JSON and not PO:** one parser on both sides (serde, `JSON.parse`), plural slots by CLDR
  rather than a C expression, states and notes as fields, and a file an agent edits with an
  ordinary JSON tool. PO's strength is its tooling, and that tooling checks neither tags nor CLDR
  plurals. PO export is easy if a translator asks for it.

### 6.4 The check and the workflow

```
$ kit intl extract
  src/ShareToast.tsx:14   new message Qm3x9aLk "{$name} shared {$count} file(s) with you…"
  src/Toolbar.tsx:31      changed: "Sync now" → "Sync Now"; 3 translations kept, marked stale
  2 removed. 14 languages updated.

$ kit intl check
  fr  ok        212 messages
  de  missing   Qm3x9aLk  src/ShareToast.tsx:14
  de  stale     Hk3s9QpA  src/Toolbar.tsx:31  English was "Sync now", now "Sync Now"
  ar  plural    Qm3x9aLk  Arabic needs zero, one, two, few, many, other; "two" is empty
  ja  value     Zp0aQ1wE  {$name} is in the English and not in the translation
  ja  tag       Zp0aQ1wE  {#link} is opened and never closed
  pl  syntax    Rt5bN2xC  line 1, column 18: expected "}"
  Fails: ar, ja, pl (malformed). de is not a shipping language: reported only.

$ kit intl add pt-BR             # a new file, every message "new", slots per Portuguese plurals
$ kit intl todo fr --json        # what is left in French, with notes and places, for an agent
$ kit intl check fr              # the agent's last step
```

- **What is checked, per language:** the JSON is valid; every message of the code is present;
  every slot parses; every value and tag of the English appears in each slot (a value may be left
  out of a plural form, as `{$count}` often is in `one`, only where the English leaves it out too);
  tags open and close and nest as in the English; the plural slots are exactly the language's
  CLDR categories (and exact values such as `0` are optional); no `{$x}` the English does not have.
- **What fails a build:** a malformed translation, always, in every language. A missing or stale
  translation fails a release build only for the languages the app declares as shipping
  (`"languages": ["en", "fr", "de"]` in its package file); otherwise it is reported. In
  development, a missing message shows the English and is logged once.
- **For an agent filling a language,** the loop is: `kit intl todo fr --json`, write the slots,
  set `draft`, `kit intl check fr`. `todo` gives each message's English, note, places and the
  slots to fill. Later, `todo` can attach the canvas's picture of each entry that shows the
  message, so the agent sees the length it has (the first study, 10.2).
- **Pseudo-localization,** made from the English at load time, no file: `pseudo-long` (accented,
  lengthened by the W3C table, bracketed: `⟦Šåvé·····⟧`) and `pseudo-rtl`. In the canvas
  (`kit-canvas stage --lang pseudo-long`) and in an app (`KIT_LANG=pseudo-long`). Text with no
  brackets was never wrapped; a cut bracket is truncation. The checks that run on it are the first
  study's section 8.

### 6.5 Run time

- **What is loaded when.** English costs nothing: each message's English is in the code beside
  its id. Another language's catalog is read once by the core when that language is first
  needed, from a compact form made at build time (pre-parsed MF2), and kept. The component
  library's catalog and the app's are both loaded; an app's entry with a library message's id
  wins, so an app can override the library's wording.
- **Fallback.** The user's languages, in order, against the languages the app has; then, per
  message: the language (fr-CA), its parents (fr), the English. A missing message shows English,
  never an id or an empty string.
- **Changing the language while the app runs.** The core loads the catalog, sets the direction,
  re-formats every message and format on screen and lays out again, between two frames. No app
  code runs, so the window changes in one pass (D76) even while the app's JavaScript is busy on
  its worker. Code that reads the locale (`useLocale()`) re-renders as on any change of state,
  in one commit.
- **Cost per render** **(I; not measured):** `<Tr>` compiles to a small object (an id, the
  English, the values). The reconciler sends it only when its values changed, as it compares
  other props. The core formats it: a hash lookup and MF2's evaluation, microseconds. A render
  with a hundred labels does a hundred of those. Nothing is parsed at run time.
- **Messages with elements** are the delicate part **(I)**. React renders each element of the
  sentence once (`Key`, `Link`), as an inline run with its style and its handlers and an empty
  slot for its words; the core formats the message and fills the slots with the words of the
  current language. A language change then needs no React render either. It depends on inline
  runs in the core (3.3) and needs a prototype. The fallback, if it proves awkward, is that only
  messages with elements re-render through React on a language change, in the same commit.

---

## 7. Lingui itself: what was run, and what we reuse

**Decided (D95, 2026-12-18):** our own implementation on Lingui's model, not Lingui. The owner:
"I want to have localization from day one of release, so building and integrating the custom
framework will be key." A spike had started to test the library in our build when the decision
came; what it ran is kept here as evidence, and the parts that only served a comparison
(Lingui's run time in our renderer, its custom catalog formatter) were stopped.

### 7.1 What was run (M)

In a Linux build machine (arm64), Node 24.22.3, Lingui 6.13.0 (`@lingui/core`, `react`, `cli`,
`babel-plugin-lingui-macro`) and `@lingui/swc-plugin` 6.8.0, `@babel/core` 8.1.8, `@swc/core`
1.16.31, esbuild 0.28.2, with the framework's own build (the bundle `kit-react build` makes, with
the style compiler), under the gitignored `build/t165/`.

- **The macro is not optional.** Without its transform the bundle fails: `Could not resolve
  "babel-plugin-macros"` (the macro modules exist only to be compiled away).
- **Babel and SWC both run in our esbuild build,** but only inside one combined `onLoad`: esbuild
  runs the first plugin's `onLoad` for a file, so the style compiler and the macro cannot be two
  plugins. The macro ran first (Babel or SWC, keeping TSX), then our style pass on its output.
- **What it adds to build time,** on the Tasks app's sources (14 modules, 2,241 lines, three runs
  of the whole bundle): our style pass alone 117 to 170 ms; with Babel 264 to 438 ms; with SWC
  231 to 297 ms. The Tasks app has no macros yet, so this is mostly a second parse of every file.
  Our own transform rides on the style pass's parse (oxc) and adds no second parse (I).
- **Vite and Bun were not run.** Bun is not installed in the build machines. Vite chains
  plugins' transforms, so the combined-loader problem is esbuild's and Bun's (I).
- **Extraction** (`lingui extract`, PO): a value that is not a plain name (`r.count`) became
  `{0}` with a comment `placeholder {0}: r.count`; an element became `<0>Return</0>`. `lingui
  compile` gave token arrays (`["Bon retour"]`, `["Élément numéro ",["i"]]`), with the element
  left as text (`"Appuyez sur <0>Entrée</0>…"`) to be split at run time.
- **Its ids are reproducible exactly.** base64url(sha256(message + U+001F + context)), first 6
  characters, computed with Node's own crypto, gave the four ids of the spike's catalog
  (`Welcome back` → `9eF5oV`, `Last synced by {name}` → `hlGkh-`, …), and the library's own
  `generateMessageId` agreed.
- **Its licence and its dependencies:** Lingui is MIT. The spike's whole install (the CLI, the
  macro, Babel and SWC) was 126 packages: 112 MIT, 6 ISC, 4 Apache-2.0, 2 BSD-3-Clause, 1
  "Apache-2.0 AND MIT", and `caniuse-lite` under CC-BY-4.0 (data). Nothing copyleft.

Read in its source, not run: the macro recognizes its components by the resolved import
(`referencesImport(module, "Trans")`), from modules listed in its configuration
(`macro.jsxPackage`, `macro.corePackage`), but the exported names are fixed (`Trans`, `Plural`,
`Select`, `SelectOrdinal`, `t`, `msg`): `import { Tr } from "@rouge-kit/intl"` would not be
recognized; `import { Trans as Tr }` would.

### 7.2 What we take from it, without depending on it

All MIT, from `github.com/lingui/js-lingui`; a copied test case keeps Lingui's copyright notice
in the file it lands in.

- **The id scheme:** sha256 of the message and the context joined by U+001F, base64url, cut
  (`packages/message-utils/src/generateMessageId.ts`). Ours hashes the MF2 message rather than
  ICU, so our ids differ from Lingui's for the same English; the scheme is the same.
- **The rules for text in JSX:** how lines, indentation and spaces between elements collapse into
  the message (`cleanJSXElementLiteralChild` and the tokenizer in
  `packages/babel-plugin-lingui-macro/src/macroJsx.ts` and `utils`), which follow React's own
  rules for JSX text. A `<Tr>` written over several lines then gives the message a reader expects.
- **Its cases, as a list ours must pass:** `packages/babel-plugin-lingui-macro/test/`
  (`jsx-trans`, `jsx-plural`, `jsx-select`, `jsx-selectOrdinal`, `jsx-placeholder`, `js-t`,
  `js-plural`, `js-select`, and `macroJsx.test.ts` beside the source). Each input becomes a case
  of ours with our expected MF2 output; where we differ on purpose (named values, named tags,
  lifted plurals), the case says so. The same list pins the Rust macro to the TSX transform.
- **Its behaviour as a reference** for cases nobody listed: when ours and Lingui's disagree on a
  message, the difference is looked at, not assumed.

---

## 8. How it fits what exists

- **D75.** One catalog for both interfaces (one message, one id, one file); plurals and choices
  in the message; formats by region; checked while writing and building; the canvas in any
  language. All met by this design. Right-to-left and start and end are unchanged from the first
  study (section 6 there): components use logical classes only, and the resolvers are being
  changed to keep them logical.
- **The component library's strings** (`packages/components/src/strings.ts`). Today a table of
  English defaults that components take as props (`closeLabel = strings.close`), with sentences
  built by `{name}` replacement (`"Expand {name}"`) and key names for shortcut hints. It becomes:
  - each string a `t` at its use, as the prop's default: `` closeLabel = t`Close` ``,
    `` t`Expand ${name}` ``, and the key names with a context: `` t({ context: "key" })`Space` ``;
  - the override props stay (per use), and an app's catalog can override any library message
    (globally);
  - `strings.ts` and its export are removed; the library ships `locales/` instead.
- **The Tasks app**, the first user (`tools/tasks/src/strings.ts`, 95 lines, and `format.ts`).
  What it does by hand today is exactly what this replaces: `` count: (n) => `${n} ${n === 1 ?
  "task" : "tasks"}` `` (an English plural), `rowLabel(…)` (a sentence joined from seven pieces,
  which no translator can reorder), `minutesAgo`, an English clock and month table in
  `format.ts`. Each becomes `<Tr>` or `t` at its place, `Plural`, and `fmt.relative` /
  `fmt.date`. It has about 70 strings, plurals, relative times and a template list: a complete
  first test, and a pseudo-language run of its canvas entries is the proof.
- **The style build step.** Localization shares its pass (6.1); the class rules are untouched.
- **The canvas.** A language and pseudo-language switch on the stage, as the first study
  proposed (section 8 there).

**What would have to change, as a list** (ordered into stages in section 9):

1. A crate `kit-intl`: MF2 parse and normalize, lifting, the id; the catalog reader and the
   compact form; the formatter on ICU4X, with our functions (`relative`, `list`, `bytes`,
   `duration`). It replaces `template.rs`'s English formats and its `n == 1` plural.
2. `t!` in `kit-macros`, beside `tiwi!`.
3. The TSX transform in the build plugin's pass; the package `@rouge-kit/intl` (`Tr`, `t`,
   `Plural`, `Select`, `Ordinal`, `fmt`, `useLocale`).
4. The reconciler: text children and text props accept `Msg`; the protocol carries a message
   (id, values) where it carries a string; template capture turns a message into a template
   expression.
5. The core: the language, region and direction in its environment; catalogs; formatting of
   messages and formats; re-formatting on a change; **inline runs in a text element** (rich
   text, already a listed gap).
6. The command `kit intl` (`extract`, `check`, `add`, `todo`) and its run from the dev server and
   the build.
7. A lint: literal text in a text element or a text prop without `<Tr>` or `t` (an error in the
   component library, a warning in apps); `t.string` inside a render.
8. The component library: `strings.ts` replaced as above; its props typed `string | Msg`.
9. The canvas: language, pseudo-language and direction on the stage.
10. The Tasks app converted, as the first user.
11. Spec 13 and Q86 updated with whatever the owner decides; the first study's sections 4 and 10
    marked as replaced.

---

## 9. The build plan

Localization ships with the first release (D95). The plan is in stages, each landing on `main`
alone with its checks, each leaving everything working. The order puts first what lets text be
written localized from now on: the names and the transform, with the simplest run time that
works, so that no code written in the meantime has to be converted later. The Tasks app is the
first user, the component library the second.

### 9.1 The choices that block stage 1

Only these must be answered before stage 1 starts, because stage 1 fixes what call sites and
ids look like. Everything else in section 10 can wait for the stage that needs it.

1. **The message syntax: MF2** (10.5). Stage 1's transform writes the message, and the id is a hash of
   it, so the syntax fixes every id. Recommended: MF2 (section 6.3), the stable Unicode
   standard, with markup in it.
2. **Ids generated by default** (10.3), from the message and its context, as Lingui does, cut to 8
   characters, the note not hashed. Recommended: yes. Changing the rule later changes every id
   and orphans every translation.
3. **A value that is not a plain name is a build error** (10.13; `{a + b}` asks for a named local) rather
   than a numbered `{0}`. Recommended: the error, so translators always see a name. It decides
   what developers write from day one.
4. **`t` returns a message value, not a string** (10.17; `Msg`, formatted where it is shown; `t.string`
   for a string now). Recommended: yes. Props of ours are typed `string | Msg` from stage 1, so
   that moving formatting into the core (stage 5) changes no call site.

### 9.2 The stages

| Stage | What it contains | Depends on | Owner's choices it needs | Proven by | Waits on T169 |
| --- | --- | --- | --- | --- | --- |
| **1. Write localized** | `@rouge-kit/intl` (`Tr`, `t`, `t.string`, `Plural`, `Select`, `Ordinal`, `Msg`, a stub `useLocale`); the transform in the build plugin's pass (ids, MF2, named values, errors, the shadowed `t`); the reconciler and our props accept `Msg`; an English-only run time in JavaScript (CLDR plural rules for English, values filled in); a pseudo-language (`KIT_LANG=pseudo-long`) made from the English at run time; the **Tasks app** converted (its `strings.ts` and English plurals gone) | — | 9.1 | Transform cases (the conformance list from Lingui's, section 7.2); the Tasks app's unit and behaviour checks and pictures unchanged; a pseudo-language run of its canvas entries with every visible text bracketed | No: an element inside `<Tr>` is accepted and drawn as the text element's children are today, in English order |
| **2. The component library** | `strings.ts` replaced by `t` defaults; props typed `string \| Msg`; text comparisons (type-ahead, filters) through `String(msg)`; the "unwrapped text" check as an error in the library | 1 | 14 (unwrapped text) | The library's pictures unchanged; behaviour shards; a pseudo run of every canvas entry | No |
| **3. `kit-intl`, the core crate** | MF2 parse and format; CLDR plural rules; the `fmt` functions on ICU4X (`relative`, `list`, `bytes`, `duration` ours); the catalog reader and its compact form; the serialized `Msg` (9.3); **no dependency on the renderer or the core's drawing** | — (parallel with 1) | 8 (build time and run time) | Unit tests; the MF2 conformance tests that apply; the spike's messages; formats checked against ICU4X's own output | No |
| **4. Catalogs and the tool** | `kit intl extract`, `check`, `add`, `todo` over TSX; the JSON files of 6.3 with plural slots per language; stale carrying; the run time loads the chosen language's catalog at start and formats through `kit-intl` (the native module, a synchronous call); a first language for the Tasks app and the library, filled by an agent | 1, 3 | 4, 6, 7, 10, 11, 12, 15 | `kit intl check` clean; the Tasks app in that language in pictures; a broken file per kind of error (missing, stale, plural, value, tag, syntax) fails as 6.4 shows | No |
| **5. Formatting in the core; a live change** | `Msg` crosses the protocol as id and values; the core formats texts and props; a change of language redraws in one pass; template rows translated; `fmt.*` as values; the language from the OS (9.3) | 3, 4 | 9 (core against React) | A language switch while the Tasks app runs, checked on drawn frames (no frame in two languages); template rows in the new language with no JavaScript | No |
| **6. Sentences with elements** | Tags as inline runs: React renders each tag once as a run with an empty slot, the core fills the words and their order per language | 5, **T169** | — | Canvas entries with a link and a bold word in English, pseudo and a right-to-left pseudo; a translation that moves the link | **Yes** |
| **7. Rust** | `t!` in its own small proc-macro crate (`kit-intl-macros`, so OS services need nothing of the renderer); extraction of Rust sources (`syn`) in `kit/`, apps and `os/`; the shared cases run through it | 3, 4 | — | The shared cases give the same message and id as TSX; a Rust test program and one OS service formatting through it | No (its element form waits on the Rust interface) |
| **8. The canvas** | A language, pseudo-language and direction switch on the stage; the snapshot matrix; the checks of the first study's section 8 | 4 (5 for a live switch) | First study, choice 10 | The matrix over every entry | Partly (sentences with elements) |

**Parallel work.** Stage 3 needs nothing from the others and can start beside stage 1, with a
second agent. Stage 2 starts as soon as stage 1's package is on `main`. Stage 7 can run beside
stage 5. T169 runs throughout; only stage 6 waits on it.

**The smallest first stage worth landing: stage 1.** From the day it lands, every new string is
written as `<Tr>` or `t`, and the Tasks app shows that it works and that nothing was missed (the
pseudo run). It deliberately leaves out: other languages and the catalog files (stage 4), the
core formatter and `fmt` (stages 3 and 5), a live language change (5), sentences laid out as one
paragraph with their elements (6), Rust (7) and the canvas switch (8). Its run time is the
simplest that works, a few dozen lines of JavaScript, replaced in stage 4 without touching a call
site.

### 9.3 What the base system needs (from the OS coordinator)

1. **Usable without the renderer.** The OS's own services (account errors, "in use by" messages,
   the memory guard's dialog, update and recovery notices) are Rust programs that are not
   framework apps; they send a message id with its values and the shell shows the text. Met by
   stage 3 (`kit-intl` depends on nothing of the renderer) and stage 7 (`t!` in its own small
   crate; extraction scans `os/` too). **This changes the design in two ways:**
   - **A message names its catalog.** A `Msg` carries a domain (the package or service whose
     catalog holds it) beside its id, since the shell formats messages from many services.
   - **A message crosses a process boundary as data.** Its serialized form:
     `{"domain":"accounts","id":"Qm3x9aLk","args":{"name":"Ada","count":3,"when":{"time":"2026-12-18T14:05:00Z"}}}`,
     values typed (a string, a number, a time, a list), no English prose. The catalog that
     formats it lives in the image with the service, at a path known by domain, compiled with the
     English included, and the shell (the receiver) formats it in the user's language. A message
     whose catalog is missing shows its English from the compiled catalog's source, never an id.
2. **One place the language comes from.** The framework wants: the user's languages as an
   ordered list, the region, and the region's overrides (first study, 9.1), separately. At start
   it reads the environment (`LANGUAGE` for the list, `LC_*`/`LANG` for the region); for the live
   value, a namespace in the settings portal (`languages` as a list of strings, `region` as a
   string, `formats` as a map of overrides), which crosses the sandbox. A change arrives as the
   portal's change signal and applies in place (stage 5): the core loads the catalog, re-formats
   and lays out, with no sign-out. Before stage 5, an app picks up a change when it is restarted.
3. **Screens before sign-in** (sign-in, first start, the installer, recovery) take their
   language from a machine setting and their catalogs from the image. Catalogs are compiled per
   domain and per language (stage 4); a domain marked as pre-sign-in keeps every language it has
   if catalogs are ever split per language.
4. **Text before the desktop exists** (disk unlock, update progress at start-up, the emergency
   screen). The minimum reader is a JSON parser, a lookup by id, the replacement of `{$name}`
   with a value, and the choice of a plural slot. For the last, each compiled per-language file
   carries its language's plural rules in CLDR's own short syntax (`"one": "i = 1 and v = 0"`),
   so a small program needs no ICU data, only an evaluator of that syntax (a few hundred lines in
   any language; `icu_plurals` in Rust). **A small change to the file format:** the rules are
   added to the compiled form. A domain marked as early-boot is checked to hold only plain text,
   values and plurals: no tags and no dates, which a small reader cannot draw.
5. **Formatting data.** Measured (M) in a build machine (arm64, ICU4X `icu` 2.4.0 and
   `icu_experimental` 0.7.0, release build, LTO, stripped, size optimized): a program using plural
   rules, decimals, dates and times, lists and relative time, with ICU4X's compiled data for every
   locale it carries, is **1.31 MB** larger than an empty program (1,578,560 against 267,840
   bytes). It formatted French, Arabic, Japanese and Swiss German correctly. For a chosen set of
   languages, ICU4X's tools trim data to the locales and the functions a program uses: their own
   tutorial gives 19 KB for Japanese alone (published, not measured here). So the framework's
   formatting data is in the low megabytes against glibc's 235 MB of locales. Compiled into each
   program, it is paid per binary; one shared data file in the image, read by every app, is the
   alternative (ICU4X supports both), to be chosen with the OS coordinator at stage 3.

Which languages, in which order and who translates stays the owner's (Q153).

### 9.4 Added after the OS coordinator read 9.3 (2026-12-18)

Accepted as requirements; none blocks stage 1. Each names the stage that must meet it.

1. **Values are inert** (stage 3, with a test). A service passes text that an app or a user
   chose (an app's name, a file name, an account name). The receiver inserts a value as plain
   text only: it is never parsed as a tag or as message syntax, and it is wrapped in bidi
   isolates, so that a name holding markup or direction-override characters cannot restyle or
   reorder a system dialog. This is a stated property of the format.
2. **A whole domain missing at the receiver** (stage 3). It should not happen for the image's own
   services, which ship with their catalogs and change together; it can for a sandboxed app
   talking to an older shell. The sender never carries English across the boundary: the receiver
   shows a fixed generic line and logs the domain and the id. (This replaces "shows its English
   from the compiled catalog's source" in 9.3 for the case where there is no catalog at all.)
3. **English with no catalog on disk** (stages 3 and 7). A program formats its own messages in
   English from what is compiled into it: for the journal, a console, an error before the
   desktop exists.
4. **Rust sources are extracted and checked by a Rust program with no JavaScript toolchain**
   (stage 7), so that the check for `os/` runs in a workflow that has Rust only.
5. **One mapping between the framework's language, region and `formats` and the session's
   `LANGUAGE`, `LANG` and `LC_*`**, written once and owned with the OS coordinator (stage 5).
   `LANG` always names a locale the C library has; "English text with Swiss formats" is `LANG`
   plus `LC_*` overrides. A user's language is stored only in their encrypted folder, so the
   sign-in screen uses the machine's language until the folder is open. Open: which program backs
   the settings portal's namespace (the image ships the portal with no backend today).
6. **Before the desktop, drawing is the harder half** (stage 4). The OS side may render an
   early-boot domain's strings to pictures when the image is built. It needs what is already
   promised (catalogs as plain files at build time; early-boot domains limited to text, values
   and plurals); a value is then drawn separately, so early-boot messages keep values to numbers
   and short ASCII where they can.
7. **Formatting data** (stage 3). The OS coordinator's lean: one shared data file in the image
   for the image's own programs, and compiled in for sandboxed apps unless a runtime of ours
   carries the file. The C library's locales stay in the image whatever is chosen here, because
   other toolkits' apps need them; what trims them is the list of languages (Q153).

---

## 10. The owner's decisions

**Decided on 2026-12-18 (D95):**

- **The names:** `Tr` and `t` ("Tr/t (for non components) works for me"), `t!` in Rust ("And
  yeah we would use t!"), with `Plural`, `Select`, `Ordinal` and `fmt` as proposed.
- **A component and a function:** `<Tr>` for text in an element, `` t`…` `` for the rest.
- **Rust:** a macro over a string, for now ("Ok ok. Go for the macro for now."); `<Tr>` in an
  element macro stays possible if the Rust interface gets one.
- **Our own implementation, in the first release** ("I want to have localization from day one of
  release, so building and integrating the custom framework will be key.").

**Still open,** numbered as the build plan refers to them; the four marked **stage 1** are the
ones in 9.1, and the rest can wait for the stage that needs them.

3. **Ids generated or explicit by default** (stage 1). Recommended: generated from the message
   and its context, 8 characters, with `id` when wanted.
4. **A changed English text.** Recommended: the old translation is carried to the new id and
   marked stale, not dropped, so a typo fix costs a review and not a retranslation.
5. **The message syntax inside the files** (stage 1). Recommended: MF2, the stable Unicode
   standard with markup in it; no translation platform reads it yet.
6. **The file format.** Recommended: JSON per language, Apple's shape, MF2 patterns in pre-made
   slots (6.3); the compiled form adds the language's plural rules (9.3). The alternative is PO,
   with better outside tools and weaker checks.
7. **Where the files live.** Recommended: `locales/<lang>.json` next to each package's
   `package.json` or `Cargo.toml`, the library's shipping with it, no English file in the source.
8. **Build time against run time.** Recommended: ids, messages and checks at build time;
   catalogs compiled at build time; formatting in the core at run time.
9. **How a language change reaches the screen.** Recommended: the core re-formats with no app
   code (one pass, template rows included). The alternative, a React re-render of every text, is
   simpler to build and needs JavaScript to be free.
10. **What a missing translation shows.** Recommended: the English, logged once in development.
11. **What a stale translation shows.** Recommended: the old translation until it is reviewed.
12. **What fails a build.** Recommended: a malformed translation, always; a missing or stale one
    only in a release build and only for the languages an app declares as shipping.
13. **A value that is not a plain name** (stage 1). Recommended: a build error asking for a named
    local.
14. **Unwrapped text.** Recommended: an error in the component library, a warning in apps.
15. **Agent and machine translations.** Recommended: they enter as `draft`; whether `draft` may
    ship is Q153's.
16. **Carried from the first study:** whether the window controls move in right-to-left; whether
    the canvas's own interface is localized (its section 12).
17. **`t` returns a message value, not a string** (stage 1). Recommended: yes, so that moving the
    formatting into the core changes no call site.

---

## 11. What I could not verify

- **Rich text in the core.** The design depends on inline runs inside a text element, which do
  not exist. How React renders a sentence's elements into run templates (6.5) is a sketch, not
  a prototype.
- **The cost per render and of a language switch** are estimates; nothing was built to measure
  them.
- **Lingui's extracted text for a plural inside `<Trans>`** is extrapolated from its test
  fixture, not run. None of the survey's "hard examples" were run, except the MF2 messages below.
- **Apple's String Catalog** was read from secondary sources (Apple's page did not load); the
  Android lint checks were not read.
- **The location match** that carries a translation to a changed id (6.2) is a design; how often
  it guesses wrong is unknown.
- **That the TypeScript build can call the Rust id function** through the native module at build
  time on every platform we build on is assumed.
- **MF2's date and unit functions** are Draft in the standard and may still change.

- **Lingui's run time in our renderer** (part of the comparison) was stopped when D95 was
  decided: not run. Nor were Vite and Bun with its macro.
- **Which locales ICU4X's compiled data carries** was not counted; the 1.31 MB covers whatever
  set the `icu` 2.4.0 crate compiles in.
- **The settings portal namespace** for the language (9.3) is a proposal; no portal has it.
- **The Rust survey** read crates.io and each project's source; egui's, iced's and Zed's absence
  of an official way and two Tauri apps were partly from search summaries.

**What the spike proved (M).** In a Linux build machine, Node 24.22.3 with `messageformat` 4.1.0
(the MF2 reference implementation, Apache-2.0), under the gitignored `build/t165/`: every message
this proposal says the build would extract parses and formats as expected: plain text, a value,
tags around words, a standalone tag, a lifted plural with an exact `0`, a message with two
selectors (pronoun and count) and a link, and Arabic's six plural categories (0 zero, 1 one, 2 two,
3 few, 11 many, 100 other). Tags come back as open, close and standalone parts, which is what
inline runs need. Values come back isolated for bidirectional text (U+2068 … U+2069), MF2's
default. An unclosed tag is accepted silently, so our check must catch it. `:datetime` is not
among the default functions (`Unknown function :datetime`), as its Draft status suggests.

---

## 12. Sources

Read on 2026-12-17.

- Lingui: https://lingui.dev/ref/macro , https://lingui.dev/guides/explicit-vs-generated-ids ,
  https://lingui.dev/ref/catalog-formats , https://lingui.dev/ref/cli , https://lingui.dev/ref/core ,
  https://lingui.dev/releases/migration-6 , https://lingui.dev/guides/translator-friendly-messages ,
  https://lingui.dev/ai-tools ; ids: `packages/message-utils/src/generateMessageId.ts` in
  https://github.com/lingui/js-lingui
- FormatJS: https://formatjs.github.io/docs/react-intl/components ,
  https://formatjs.github.io/docs/getting-started/message-extraction ,
  https://formatjs.github.io/docs/tooling/cli , https://formatjs.github.io/docs/guides/advanced-usage ,
  https://formatjs.github.io/docs/tooling/babel-plugin ; ids: `packages/babel-plugin-formatjs/utils.ts`
  in https://github.com/formatjs/formatjs
- fbt: https://github.com/facebook/fbt (archived), https://meta.github.io/fbt/
- i18next: https://www.i18next.com/react/latest/trans-component , https://www.i18next.com/cli ,
  https://www.i18next.com/misc/json-format , https://www.i18next.com/translation-function/plurals ,
  https://www.i18next.com/typescript/selector-api , https://github.com/i18next/i18next-parser
  (deprecated)
- next-intl: https://next-intl.dev/blog/use-extracted , https://next-intl.dev/docs/usage/extraction ;
  ids: `packages/swc-plugin-extractor/src/key_generator.rs` in https://github.com/amannn/next-intl
- Fluent: https://github.com/projectfluent/fluent.js/wiki/Localized ,
  https://projectfluent.org/fluent/guide/selectors.html ,
  https://blog.mozilla.org/l10n/2024/01/18/advancing-mozillas-mission-through-our-work-on-localization-standards/ ,
  https://docs.rs/i18n-embed-fl/latest/i18n_embed_fl/macro.fl.html
- Paraglide JS: https://github.com/generaltranslation/paraglide-js (docs/markup.md, docs/variants.md,
  docs/formatting.md, CHANGELOG.md)
- General Translation: https://generaltranslation.com/en-US/docs/react/v12/guides/translating-jsx.mdx ,
  https://generaltranslation.com/en-US/docs/react/v12/guides/handling-plurals-and-branches.mdx ,
  https://generaltranslation.com/en-US/docs/react/v12/guides/storing-translations.mdx ,
  https://generaltranslation.com/en-US/blog/v12-release
- wuchale: https://wuchale.dev/guides/rules/ , https://wuchale.dev/guides/plurals-l10n/ ,
  https://wuchale.dev/intro/howitworks/
- Lingo.dev: https://github.com/lingodotdev/lingo.dev (`packages/new-compiler/src/utils/hash.ts`)
- Registries for every version and date: https://registry.npmjs.org/ , https://crates.io/api/v1/crates/
- MF2: https://www.unicode.org/reports/tr35/tr35-messageFormat.html (CLDR 49),
  https://blog.unicode.org/2025/03/unicode-cldr-47-release-messageformat-2.html ,
  https://github.com/tc39/proposals/blob/main/ecma402/README.md (Intl.MessageFormat, stage 1),
  https://unicode-org.github.io/icu/download/79.html
- ICU4X: https://docs.rs/icu/latest/icu/ , https://docs.rs/icu_experimental/latest/icu_experimental/
- Rust: https://crates.io/crates/tr , https://crates.io/crates/xtr , https://crates.io/crates/rust-i18n ,
  https://crates.io/crates/es-fluent , https://crates.io/crates/mf2 , https://crates.io/crates/mf2_parser
- Formats: https://www.gnu.org/software/gettext/manual/html_node/Plural-forms.html ,
  https://docs.oasis-open.org/xliff/xliff-core/v2.2/xliff-extended-v2.2-part2.html ,
  https://github.com/google/app-resource-bundle/wiki/ApplicationResourceBundleSpecification ,
  https://docs.weblate.org/en/latest/formats.html , https://docs.weblate.org/en/latest/user/checks.html ,
  https://support.crowdin.com/supported-formats/
- Rust survey (2026-12-18): https://crates.io/api/v1/crates/ (fluent-bundle, fluent,
  i18n-embed-fl, rust-i18n, gettext-rs, fluent-templates, tr, leptos_i18n, dioxus-i18n);
  Slint: https://github.com/slint-ui/slint (docs/astro/src/content/docs/guide/development/translations.mdx);
  libcosmic: https://github.com/pop-os/libcosmic (src/localize.rs); cosmic-files:
  https://github.com/pop-os/cosmic-files (src/app.rs); Fractal: https://gitlab.gnome.org/World/fractal ;
  Amberol: https://gitlab.gnome.org/World/amberol (src/i18n.rs); leptos_i18n:
  https://github.com/Baptistemontan/leptos_i18n ; dioxus-i18n: https://github.com/dioxus-community/dioxus-i18n
- Lingui's cases and rules: https://github.com/lingui/js-lingui (packages/babel-plugin-lingui-macro/src
  and test, packages/message-utils/src/generateMessageId.ts), MIT
