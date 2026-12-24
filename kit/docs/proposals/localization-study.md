# Localization in the app framework: a proposal

**State: a study** (Q86, 2026-12-15), replaced in part by [localization.md](localization.md) (T165).

> **2026-12-18:** the interface a developer writes, the workflow and the catalog file are now
> proposed in [localization.md](localization.md) (T165), which replaces sections 4 and 10 here
> and changes the catalog of section 3.2. The rest of this study stands as written.

This is the design study for Q86: how the app framework meets D75, "make it easy to have localization, to have multiple languages, multiple internationals, formats, and everything". It is written for a reader who has not seen the conversations behind it. It proposes; it decides nothing. The choices that belong to the owner are listed in section 12, each with a recommendation.

Scope. This study covers the layer above text rendering: messages and their catalogs, formats of dates, numbers and the like, the direction of layout, the component library, the canvas, the runtime, the workflow and the costs. Shaping, bidirectional text inside a paragraph and input methods are the renderer's and were tested earlier (spec 02, section 10). Which languages ship, who translates and what goes into the OS image are the OS's questions (Q153); they come up here only where the framework depends on the answer.

How claims are marked. **(S)** is verified from the source linked next to it, read on 2026-12-15. **(M)** is measured for this study; the conditions are given. **(I)** is inference, the author's judgment. Unmarked statements about our own code were read from the repository at the commit this file was added in.

## Contents

1. The recommendation in short
2. What exists today
3. Message format and catalog
4. How a developer writes a message
5. Formatting
6. Right-to-left layout
7. The component library
8. The canvas
9. Runtime
10. Workflow
11. Costs
12. Choices for the owner
13. A staged plan
14. Sources
15. Appendix: inventory of fixed text and physical directions

---

## 1. The recommendation in short

- **Message syntax:** Unicode MessageFormat 2 (MF2), the Unicode standard that has been stable since CLDR 47 (March 2025). It covers plurals, selection on any value, several selectors in one message, and markup for rich text (`{#link}terms{/link}`).
- **One implementation, in the Rust core, serving both interfaces.** There is no mature MF2 implementation in Rust, so we write one: a parser plus a formatter on top of ICU4X, the Unicode project's Rust internationalization library. The React side calls it through the native module that already links the core. The two interfaces then cannot disagree, because there is only one formatter. The core already formats dates, numbers and plurals for template rows (`crates/core/src/template.rs`); this proposal replaces that English-only code.
- **Messages are written in the code, in English, as MF2 strings:** `t("Save")` in TSX and `t!("Save")` in Rust. The same string literal works in both languages, so porting a component from TSX to Rust keeps its message and its translations. A message's ID is a hash of its text and context. A build step extracts the messages into catalogs and checks them. The editor checks the strings the way the Tailwind language server checks class strings (D57): it completes variables, flags MF2 syntax errors, and makes a wrong argument a type error in TypeScript and a compile error in Rust.
- **`t()` gives a message, not a string.** The message goes to the core as a message ID plus arguments, and the core formats it. A change of language or region therefore re-formats every message and format on screen in one frame, with no JavaScript render. The appearance switch already works this way.
- **Catalogs:** one JSON file per language and per package (`locales/fr.json`), keyed by message ID. Each entry holds the source text, a note for translators, the translation and its state, in the manner of Apple's String Catalogs. The English catalog is generated and never edited by hand.
- **Formats** follow the region, which is set separately from the language. They use the same ICU4X code in the core, reached from TypeScript (`fmt.date(…)`) and from Rust (`fmt::date(…)`), and from inside messages (`{$when :datetime}`).
- **Right-to-left:** components use only logical styling: start and end, never left and right. A check rejects physical directions in component styling. The style resolvers keep logical classes logical. The core gains a direction and passes it to the renderer, which already mirrors layout (`El::dir`). Icons that point along the line carry a mirror flag in the icon set.
- **The canvas** gains a language switch, a forced right-to-left direction, and pseudo-localization (accented, lengthened and bracketed text). It also gets a snapshot matrix and checks that fail on clipped, truncated, overlapping or unlocalized text.

---

## 2. What exists today

Read from the code. These findings shape the proposal.

- **The core already formats text for template rows, in English only.** `crates/core/src/template.rs` has formats `bytes`, `date`, `time`, `datetime`, `number` and `relative`. It also has a `plural` expression whose rule is `n == 1 ? one : other` (line 123). Dates are `YYYY-MM-DD` and times `HH:MM`, both in UTC (lines 189 to 235). Numbers use a comma for thousands and a point for decimals. Byte counts read "980 bytes" and "1.2 KB"; relative times read "now", "5 min", "3 h", "2 d". `<TemplateList>` rows are built by the core with no JavaScript (spec 13, section 4). So **any message or format shown in a template row has to be evaluated in Rust.** This is the strongest constraint on where formatting lives.
- **The React side reaches the core synchronously.** `crates/node-host` exposes `request(json) -> string` through Node-API (`crates/node-host/src/lib.rs`, line 86). A synchronous format call from JavaScript is possible today.
- **The style resolvers turn logical classes into physical ones, or reject them.** The TypeScript resolver is `packages/style/src/resolve.mjs` and the Rust one is `crates/style-resolve/src/lib.rs`.
  - `ps-`/`pe-` and `ms-`/`me-` become `pl`/`pr` and `ml`/`mr`.
  - `start-*`, `end-*`, `inset-s-*` and `inset-e-*` are build errors ("not mapped (use left-*)").
  - `rounded-s/e/ss/se/es/ee` and `border-s/e` are build errors.
  - `text-left` and `text-start` both become `start`; `text-right` and `text-end` both become `end`. That is wrong under right-to-left, where `text-left` must stay physical.
  - The `rtl:` and `ltr:` variants are not mapped (error).
- **The core has no direction.** `Env` (`crates/core/src/style.rs`, line 646) holds `dark`, `width` and `height`. `Style` has only physical fields (`pl`, `pr`, `ml`, `mr`, insets `left`/`right`, corners `tl tr br bl`, borders `t r b l`). `TextAlign` has `Start`, `Center` and `End`, and no physical left or right.
- **The renderer already supports right-to-left layout.** At our pinned commit, Rune's `El::dir(Direction)` lays out a subtree right to left. It mirrors rows, start and end alignment, padding, border sides, corner radii, anchored overlays, horizontal scrolling and the text's paragraph direction. `El::mirror_in_rtl()` flips an icon that points along the line. `El::unmirrored()` keeps an element physical. `Tx::key_direction` tells a key handler the direction. In Rune's model, "left" means start and mirroring swaps it (`crates/rune/src/el/direction.rs` in the fork). Our backend calls none of these.
- **The icon set has no notion of direction.** `packages/icons/manifest.json` lists 2,197 icons with outline and filled forms only.
- **The component library has fixed English text in one component.** The window frame has the accessible names "Window controls", "Close", "Minimise" and "Zoom". It also has seven physical directions in component styling (one of them redundant). Both are listed in the appendix. The tracker row for Q86 says components "use start and end, and carry no fixed text"; at this commit that is not yet true of `fields.tsx`, `toggles.tsx` and `Window.tsx`.

---

## 3. Message format and catalog

### 3.1 The candidates

| | ICU MessageFormat 1 | MessageFormat 2 | Project Fluent | gettext / PO |
| --- | --- | --- | --- | --- |
| Status | De facto standard for a decade; ICU's old API | Unicode standard, stable since CLDR 47 (2025-03-13) **(S)** [1]; current spec is LDML 49, "stable" **(S)** [3] | Mozilla's; Fluent 1.0 syntax; low activity in 2025-2026 **(S)** [9] | GNU; decades of use |
| Plurals | `{n, plural, one {…} other {…}}` | `.input {$n :number}` `.match $n` with `one {{…}}` and `* {{…}}`; exact values (`0`) too **(S)** [3] | Selectors on CLDR categories | `Plural-Forms` header with a C expression; one `msgstr[i]` per form **(S)** [17] |
| Select, gender | `select` | `.match` on `:string`; several selectors in one message **(S)** [3] | Selectors | Only through `msgctxt` or separate messages **(I)** |
| Nested arguments, formats | `{d, date, short}`, limited options | Functions with options: `:number`, `:integer`, `:currency` and `:percent` stable; `:date`, `:time`, `:datetime` and `:unit` still Draft **(S)** [2][3] | `NUMBER()`, `DATETIME()` | None; printf-style |
| Rich text in a message | No markup; libraries invent tags (`<0>…</0>`) | Markup is part of the syntax: `{#link}…{/link}` and standalone `{#img … /}` **(S)** [3] | Not in the syntax; fluent-react overlays elements named in the translation **(S)** [8] | None |
| Bidirectional safety | No | Bidirectional isolation of placeholders is the required default since CLDR 48 **(S)** [2] | Isolates placeables (FSI/PDI) **(I)** | No |
| JavaScript | `intl-messageformat` (BSD-3-Clause), `@messageformat/core` (MIT) **(S)** [4] | `messageformat` 4.1.0, the reference implementation; licence given as Apache-2.0 on npm and MIT on its repository (unresolved) **(S)** [5] | `@fluent/bundle` 0.19.1, Apache-2.0 **(S)** [8] | Many |
| Rust | `formatjs_icu_messageformat` 0.3.4 (first released 2026-08, BSD-3-Clause) **(S)** [4] | No official implementation; ICU4X has none. `mf2` 3.0.0 (one author, three major versions in two weeks, MIT AND Unicode-3.0); others are parsers or days old **(S)** [6] | `fluent-bundle` 0.16.0, Apache-2.0 OR MIT, sparse commits **(S)** [9] | `gettext-rs` (binds GNU gettext) |
| Identical output in JS and Rust | Two unrelated implementations | Only if one implementation serves both (proposed here) | Two implementations, each formatting numbers its own way **(I)** | n/a |
| Translator tooling | Weblate (as a check), Crowdin **(S)** [18] | None found in Weblate, Crowdin or Pontoon **(S)** [18] | Weblate, Crowdin, Pontoon **(S)** [18] | Everything (Poedit, Weblate, Pontoon) |
| Licence | Permissive | Spec is Unicode's; implementations permissive | Permissive | Tools GPL, runtime library LGPL **(S)** [16] |

Platform formats, as prior art:

- **Apple String Catalogs.** One file per project holds every language. Plural variants are added per language (one, few, many, other for Russian), and each string has a state (new, translated) **(S)** [14]. The developer writes `Text("Save")` in Swift and Xcode extracts the text, so the developer never edits the English entries by hand. That is the model proposed here.
- **Android resources.** `<plurals>` with `quantity` items. ICU `MessageFormat` is available from API 24. Styled text inside a translation uses `<annotation>` **(S)** [15].
- **Flutter ARB.** JSON with `@key` metadata (a description, placeholder types) and ICU plural syntax inside. `gen-l10n` generates typed getters and methods **(S)** [15]. It is the closest prior art for "typed generated functions".

### 3.2 Recommendation

**MF2 as the message syntax.** Reasons, in order:

1. **It is the only standard with rich text in the syntax.** A link or a bold run in the middle of a sentence is part of the message (`{#link}…{/link}`). It does not depend on a library's tag convention. Our React elements and Rust elements map onto it the same way.
2. **It is a Unicode standard, it is stable, and it is where ICU, the browsers' `Intl.MessageFormat` proposal (TC39 stage 1) and Mozilla's tooling are going** **(S)** [3][7][9]. ICU MF1 is what it replaces. Fluent informed it, but Fluent's own implementations are slowing down.
3. **It has bidirectional isolation by default** **(S)** [2]. "{$name} replied" with an Arabic name in English text, or the reverse, does not scramble.
4. **Its function and option names map onto ICU4X,** which we use for formats anyway (section 5).

What it costs:

- **We write and maintain an MF2 implementation in Rust.** It consists of a parser, the data model, selection, and the default functions over ICU4X. MF2's grammar is small. The formatting work is ICU4X's; our part is the glue. That is still a component to own, test against the Unicode conformance tests, and keep current as the Draft functions settle. **(I)** The young `mf2` crate could be evaluated as a starting point. Its pace and single author argue against depending on it.
- **The date and unit functions are still Draft in the standard** **(S)** [3]. We implement them as the draft says and follow changes.
- **Translation platforms do not import MF2 yet** **(S)** [18]. Section 10 covers how translators work without one.

**Catalog file: one JSON file per language, per package.** For example `locales/fr.json` next to the package's `package.json` or `Cargo.toml`:

```json
{
  "language": "fr",
  "messages": {
    "Hk3s9QpA": {
      "source": "Save",
      "note": "Saves the open document.",
      "text": "Enregistrer",
      "state": "reviewed",
      "used": ["src/Editor.tsx:42"]
    },
    "q7XcN2bL": {
      "source": ".input {$count :integer}\n.match $count\none {{{$count} file selected}}\n* {{{$count} files selected}}",
      "text": ".input {$count :integer}\n.match $count\none {{{$count} fichier sélectionné}}\n* {{{$count} fichiers sélectionnés}}",
      "state": "draft"
    }
  }
}
```

Why JSON and not a new format:

- Agents and people can edit it.
- Every platform imports JSON.
- One message per key keeps diffs small.
- One file per language keeps merges apart, lets a language load lazily, and lets a third party add a language without touching the others.

Multi-line MF2 inside JSON needs `\n`. That is the price, and it is mostly paid by tools **(I)**. An XLIFF 2 export can follow for professional tools that want it. The English catalog (`locales/en.json`) is generated by the extractor, so the source text has one home: the code.

---

## 4. How a developer writes a message

### 4.1 Three ways, compared

| | Message in source, extracted (Lingui, gettext, Apple) | Key in source, text in catalog (i18next, Fluent) | Typed generated functions (Paraglide, Flutter gen-l10n) |
| --- | --- | --- | --- |
| What the code shows | `t("Save")`: the English text | `t("editor.save")`: a key | `m.editorSave()`: a function |
| Where English lives | In the code; the catalog is generated | In a catalog the developer edits by hand | In a catalog the developer edits by hand |
| Autocomplete | Variables and functions inside the string (language server) | Keys, from generated types **(S)** [12] | Keys and parameters, natively **(S)** [11] |
| Missing message | Cannot happen for the source language | Type error if types are generated **(S)** [12] | Compile error **(S)** [11] |
| Wrong argument | Type error from the string's parsed variables (TS); compile error (Rust macro) | Type-checked interpolation in i18next **(S)** [12] | Compile error |
| Hot reload of a translation | Catalog reload, no rebuild | Catalog reload | The TS module regenerates; in Rust a new or changed message means a rebuild **(I)** |
| Rust macro | `t!("…")` parses the string at compile time, like `format!` | `t!("key")` reads the catalog at compile time (as `fl!` does for Fluent **(S)** [10]) | Generated code, no macro |
| Reading the component | The text is where it is shown | Two files open | Two files open |
| Porting TSX to Rust | Copy the string; same ID, same translations | Same key | Same function, other language's spelling |
| Changing the English wording | Changes the ID unless one is given; translations marked stale | Key stays; translations silently out of date | Same as keys |

**Recommended: message in source, extracted.** It is the only form where the UI text is in the code, which is the owner's standing preference ("UI in code, no separate DSL files to manage by hand unless they earn it"). The catalog is generated, so nobody manages it by hand. The errors the other two forms give come from checking the string itself, the way class strings are checked today (D57): the string is parsed in the editor and at build time in both languages. What the generated-function form gives that this one does not is a list of all messages to pick from in the editor. Messages are rarely reused across components, so that list is worth little **(I)**. Common words such as "Cancel" and "OK" come from the component library (section 7).

### 4.2 The proposed syntax

A message is an MF2 string written in English. `t` takes the string and an object of arguments in TypeScript. `t!` takes the string and named arguments in Rust, with the same capture rule as `format!`. **The string literal is identical in both languages,** so a port copies it and keeps its ID and translations.

**A plain label.**

```tsx
<Button>{t("Save")}</Button>
<IconButton icon={trash} label={t("Move to Trash")} />
```

```rust
button(t!("Save"))
icon_button(TRASH).label(t!("Move to Trash"))
```

**A sentence with a number and a plural.**

```tsx
<Text>{t(`
  .input {$count :integer}
  .match $count
  0   {{No files selected}}
  one {{{$count} file selected}}
  *   {{{$count} files selected}}
`, { count })}</Text>
```

```rust
text(t!("
  .input {$count :integer}
  .match $count
  0   {{No files selected}}
  one {{{$count} file selected}}
  *   {{{$count} files selected}}
", count))
```

MF2 is verbose for the common plural. The editor inserts this skeleton from a snippet. The extractor normalizes indentation, so the indented form and the flat form are the same message.

**A sentence with a component in the middle.**

```tsx
<Text>{t.rich("Read the {#link}terms{/link} before you continue.", {
  link: (children) => <TextLink onPress={openTerms}>{children}</TextLink>,
})}</Text>
```

```rust
text_flow(t_rich!("Read the {#link}terms{/link} before you continue.",
    link = |children| text_link(children).on_press(open_terms)))
```

The markup names (`link`) are what translators see. They can move the link within the sentence, but they cannot change what it does. Bold and other inline styles use the same mechanism (`{#b}…{/b}` with `b: (c) => <Strong>{c}</Strong>`). The core, which formats the message, returns runs: text, open markup and close markup. Each interface builds its own elements from those runs.

**A message chosen by state.** The default is one message per state, chosen in code:

```tsx
const status = online ? t("Online") : away ? t("Away") : t("Offline");
```

```rust
let status = if online { t!("Online") } else if away { t!("Away") } else { t!("Offline") };
```

Use one message with MF2 selection when the state changes the grammar of a whole sentence, so that a translator can rewrite each variant:

```tsx
t(`
  .input {$kind :string}
  .match $kind
  folder {{{$name} was moved to the Trash. Its contents can be restored.}}
  *      {{{$name} was moved to the Trash.}}
`, { kind, name })
```

The Rust form is the same string with `kind, name`.

**Context and notes.** Two words with the same English text and different meanings need a context ("Open" the verb, "Open" the state). The context is part of the ID: `t("Open", { $context: "verb" })` in TypeScript, `t!("Open"; context = "verb")` in Rust. Keys that begin with `$` are metadata, never MF2 variables. A note for translators is a comment on the line before the call, the same in both languages:

```tsx
// note: Button that saves the open document.
t("Save")
```

**Explicit ID.** `{ $id: "…" }` and `id = "…"` fix the ID for a message whose English wording is expected to change without its meaning changing.

**What is rejected at build time:**

- `t(variable)` and `t(\`…${x}…\`)`. The text must be a literal, or extraction cannot see it. JavaScript interpolation inside the message is also rejected; values go in through MF2 variables.
- A variable in the string that is missing from the arguments, or an argument that is not in the string.
- An MF2 syntax error.
- In the component library, any user-visible string not given through `t`.

### 4.3 How it is checked and typed

- **TypeScript:**
  - The type of `t` parses the string literal's MF2 variables at the type level, with template-literal types. It requires an argument object with exactly those keys. A variable annotated `:integer`, `:number`, `:currency` or `:percent` must be a number, and one annotated `:datetime` must be a date or a timestamp. A misspelled variable is then a type error in the editor with no build step. **(I)** This is feasible for MF2's small grammar. It needs a prototype to confirm the error messages are readable.
  - The build transform, the same Vite step that compiles Tiwi classes, does the full parse. It computes the ID, records the message's location for the extractor, and reports MF2 errors with their position.
- **Rust:** `t!` is a procedural macro.
  - It parses the MF2 string with the same parser the core uses and computes the ID at compile time.
  - It generates a typed argument list, so a missing or extra argument is a compile error and a wrong type fails a trait bound (`impl MsgNumber`).
  - As with `tiwi!`, an error inside the literal is reported against the whole string with the character position in the message, until stable Rust can point inside a literal (spec 13, section 12).
- **Editor:** a small language server, or an extension of the one that checks Tiwi strings, highlights MF2 inside `t(…)` and `t!(…)`. It completes variable names from the argument object and the MF2 function names, and flags syntax errors as one types.
- **The ID** is a short hash of the normalized source text and the context. It is computed by one function in Rust. The TypeScript build calls it through the native module, so the two languages cannot compute different IDs. A shared test pins it, as the two class resolvers are pinned by a shared test today.

### 4.4 What `t()` returns: a message the core formats

`t("Save")` does not return a formatted string. It returns a message value: an ID, the source text and the arguments.

- In TSX it is a React element of a host type of ours, so it is a valid child anywhere: through components and into `<text>`. The reconciler also accepts it as the value of `aria-label`, `placeholder` and the label props of our elements. In each case it sends `{msg: id, src, args}` to the core, and the core formats it for the current language.
- In Rust it is a `Msg` value, accepted wherever text is: `impl Into<Text>`.

What this gives:

- **A language or region change needs no app code and no render.** The core re-formats every message and format on screen and lays out again in the same frame, as it already does for light and dark (`Style` doc comment, `crates/core/src/style.rs`). This meets D70: there is never a frame with half the window in the old language.
- **Template rows get localization for free.** A row's `t("{$count} items", { count: f.items })` becomes a template expression the core evaluates per record, with no JavaScript at scroll time.
- **Where a plain string is needed** (a comparison, a string API, a log line), `t.str(…)` in TypeScript and `.to_string()` in Rust format it at once. Such a string does not follow a later language change unless the component renders again. A lint flags `t.str` inside render.

The risk **(I)**: code that expects `children` to be a string (`typeof children === "string"`, as `Button` does to derive its accessible name) must also accept a message. That is one helper, `isText`, used by our own components.

---

## 5. Formatting

### 5.1 What is needed, and where ICU4X stands

Every one of these must come out identically from both interfaces, for the same input and the same preferences.

| Need | ICU4X 2.4 (Rust) | Node `Intl` |
| --- | --- | --- |
| Dates, times, date and time | `icu::datetime`, stable, semantic skeletons, more than a dozen calendars **(S)** [19] | Yes |
| Numbers, decimal | `icu::decimal`, stable **(S)** [19] | Yes |
| Percent, currency, units | `icu_experimental` (`dimension`), unstable **(S)** [20] | Yes (units since Node 12.11) **(S)** [22] |
| Lists ("a, b and c") | `icu::list`, stable **(S)** [19] | Yes |
| Relative time ("2 days ago") | `icu_experimental`, unstable **(S)** [20] | Yes |
| Durations | `icu_experimental` **(S)** [20] | `Intl.DurationFormat` from Node 23 **(S)** [22]; absent in Node 22 **(M)** |
| Plural rules | `icu::plurals`, stable | Yes |
| Collation, sorting | `icu::collator`, stable | Yes |
| First day of week | `icu::calendar::week`, stable **(S)** [19] | `Intl.Locale#getWeekInfo` from Node 24 **(S)** [22]; absent in Node 22 **(M)** |
| Calendar systems | Gregorian, Buddhist, Japanese, Hijri variants, Hebrew, Chinese, others **(S)** [19] | Yes |
| Region separate from language (`-u-rg-`) | `RegionOverride` preference **(S)** [21] | Ignored by Node 22: `en-US-u-rg-gbzzzz` formats as `en-US` **(M)** |
| Hour cycle, first day, measurement system, numbering system overrides | Preference keywords **(S)** [21] | Partly (`hc`, `fw`, `nu`, `ca`); `ms` and `mu` not documented **(S)** [23] |

### 5.2 Where formatting runs: the core, for both

**Recommended:** ICU4X in the Rust core does all formatting. The React side calls it through the native module, synchronously, as it calls `request` today. Node's own `Intl` stays available to app code, since npm libraries use it, but the framework and the component library never use it. A lint discourages `toLocaleString` and `new Intl.*` in components.

Why:

1. **Template rows format in the core,** with no JavaScript (section 2). A second formatter in JavaScript would produce a different "2 days ago" in a template row than in the React row next to it.
2. **One implementation cannot disagree with itself.** Two can, even when both are ICU underneath, because CLDR versions and options differ. In a small sample they agreed: German, Egyptian Arabic, Japanese, British English and French, a long date with time, a decimal number and a plural category. Node 22.23 (ICU 78) and ICU4X 2.4 gave the same strings **(M)**. That agreement is not guaranteed across versions.
3. **Language and region must be separate settings** (section 9). In Node 22 the standard way to say "English text, British formats" (`-u-rg-`) is ignored **(M)**. In ICU4X it is a preference **(S)** [21].
4. **First use is faster in ICU4X.**
   - ICU4X: creating a date formatter took 37 to 312 µs, and one format 5 to 11 µs.
   - Node: the first use of six `Intl` formatters took 40 to 106 ms and added about 10.7 MB of resident memory.
   - Both were measured in a Linux VM (section 11) **(M)**.

What it costs:

- The currency, unit, percent, relative-time and duration formatters are experimental in ICU4X (`icu_experimental` 0.7) **(S)** [20]. Their interfaces may change between releases, and we pin the version.
- A synchronous native call per format from JavaScript. Its cost was not measured **(I: microseconds, small next to a render)**.

### 5.3 The interface

The same names in both languages. Each returns a formatted value of the same kind as a message, so it follows language changes.

```tsx
fmt.date(when, { date: "medium", time: "short" })   // 15 Dec 2026, 14:05
fmt.number(1234.5)                                  // 1,234.5 / 1 234,5
fmt.percent(0.42)
fmt.currency(19.9, "EUR")
fmt.unit(50, "kilometer-per-hour", { width: "long" })
fmt.list(names, "and")
fmt.relative(when)                                  // 5 minutes ago
fmt.bytes(1_200_000)                                // 1.2 MB, from number and unit formats
compare(a, b)                                       // collation for sorting
```

```rust
fmt::date(when).date(Medium).time(Short)
fmt::number(1234.5)
fmt::currency(19.9, "EUR")
// … the same set
```

Inside messages, the MF2 functions are used: `{$when :datetime dateStyle=medium}`, `{$price :currency currency=EUR}`, `{$share :percent}`.

**Sorting data from SQLite.** Spec 10 has the database drive the UI, and `ORDER BY name` sorts by bytes. The framework registers a collation named `locale` on every connection it opens. The core's collator implements it, so `ORDER BY name COLLATE locale` sorts as the user's language expects (Swedish puts "ä" after "z", German next to "a"; seen in Node **(M)**). **(I)** The collation must be re-registered, and live queries re-run, when the language changes.

**Time zone.** The template formats use UTC today. Formats take the user's time zone from the OS, like the other preferences.

**Not in the first set:** parsing numbers and dates typed by the user ("1,5" in German), spelled-out numbers, and transliteration.

---

## 6. Right-to-left layout

### 6.1 What Tailwind offers

Tailwind 4.3.5, the latest, has logical forms of every property that has a side **(S)** [24]:

- padding `ps-`, `pe-` (and `pbs-`, `pbe-`)
- margin `ms-`, `me-` (and `mbs-`, `mbe-`)
- insets `inset-s-`, `inset-e-`. `start-*` and `end-*` were deprecated in 4.2 in favour of these.
- radii `rounded-s-`, `rounded-e-`, `rounded-ss-`, `rounded-se-`, `rounded-es-`, `rounded-ee-`
- borders `border-s`, `border-e`
- text `text-start`, `text-end`
- `space-x-*`, which uses inline margins
- variants `rtl:` and `ltr:`, matching `:dir(rtl)` or a `dir` attribute

### 6.2 What our resolver lacks

| Class | Today (both resolvers) | Needed |
| --- | --- | --- |
| `ps-`, `pe-`, `ms-`, `me-` | Compile, but become physical `pl`/`pr`, `ml`/`mr` | Logical fields `ps`, `pe`, `ms`, `me` |
| `inset-s-`, `inset-e-`, `start-`, `end-` | Build error | Logical inset fields |
| `rounded-s-` … `rounded-ee-` | Build error | Logical corners |
| `border-s`, `border-e` | Build error | Logical border sides |
| `text-start`, `text-end` | Compile to start and end | Unchanged |
| `text-left`, `text-right` | Compile to start and end (wrong under right-to-left) | Physical left and right |
| `rtl:`, `ltr:` | "variant not mapped" | A conditional part chosen by direction, as `dark:` is chosen by appearance |
| Transition `push` | "along the reading direction"; the core knows no direction | Reads the direction |

In the core:

- `Env` gains `dir`.
- `Style` gains the logical fields: four paddings and margins that are start and end, inset start and end, corner radii start-start and so on, and border start and end.
- `TextAlign` gains physical `Left` and `Right`.

In the backend, given the renderer's model where left means start and is mirrored (section 2):

- Set `El::dir` from the window's direction.
- Pass logical start and end as Rune's left and right.
- Swap physical left and right in a right-to-left window, so that the mirroring puts them back. Or use `El::unmirrored` for an element placed physically.

**(I)** This is a few dozen lines in each resolver and in the backend, plus the shared resolver test extended to the new classes.

### 6.3 The rule for components

**Components use logical styling only.** A check in the component library's tests runs every Tiwi string and class string in `packages/components/src` (not canvas entries) through the resolver in a strict mode. Any of these fails it:

- `pl-` `pr-` `ml-` `mr-`
- `left-` `right-` `inset-x-` with different values
- `rounded-l/r/tl/tr/bl/br`
- `border-l/r`
- `text-left/right`
- `translate-x-` without a direction reason
- `abs` inline styles with physical edges

The language server shows the same error while typing. Apps may use physical classes, since some layouts are physical by intent, and they get a warning. A component that must stay physical says so in code (`unmirrored`, below) with a comment saying why.

**Keyboard.** Arrow keys in a horizontal focus group (radio group, segmented control, tabs, toolbars) mean previous and next along the line: in right-to-left, Right Arrow goes to the previous item. The backend maps arrow keys to start and end before the core's focus-group logic sees them. Rune gives the direction to key handlers (`Tx::key_direction`).

### 6.4 Icons

- **An icon that points along the line mirrors.** Examples: arrows and chevrons used for back, forward, next and disclosure; list indent and outdent; undo and redo; send; reply and forward; log in and log out; and text alignment start and end. Apple's guidelines and Material agree on the principle: flip what shows direction or progress along the line **(S)** [26][27].
- **How an icon declares it:**
  - The manifest entry gets `"mirror": true`, and `@rouge-kit/icons` exports it with the icon data. `<Icon>` passes it to the core, and the backend calls `El::mirror_in_rtl`.
  - A use can override it (`<Icon icon={arrowRight} mirror={false} />`).
  - Logical aliases (`chevronForward`, `arrowBack`) save developers from thinking in left and right.
  - About 211 of the 2,197 icon names contain a direction or a known directional meaning (`-left`, `-right`, `undo`, `send`, `list-*`, `panel-*` …) **(M: name match)**. Each needs a yes or no from a person; it is not automatic.
- **What does not mirror:**
  - media playback controls and the media progress bar
  - clocks, and circular refresh and history arrows
  - physical objects: keyboards, pens, and things held in the right hand
  - icons with a slash
  - checkmarks and other universal marks
  - logos, photos and artwork
  - the digits inside a number
  - **(S)** [26][27]. On media controls the sources differ (Material's older guidance says not to mirror them; some newer design systems mirror them). Recommended: do not mirror, with Apple's and Material's guidance.
- **Content that stays left to right inside a right-to-left window:** code, paths, URLs, email addresses, phone numbers and shortcut key caps. These are `dir="ltr"` islands. User content whose language is unknown (names, message bodies, titles) is `dir="auto"`, which Rune supports: it takes the direction of the text's first strong character.

### 6.5 Window controls

macOS moves the window's title-bar buttons to the right when the session language is right to left. This follows the system's language, not the app's **(S)** [28]. Our frame puts its controls at the start of a row, so it mirrors once the core passes the direction. The open point is whose direction it follows, the system's or the app's. Recommended: the system's, as macOS does (section 12).

---

## 7. The component library

- **Built-in text is ordinary messages in the library's own catalog.** `@rouge-kit/components` ships `locales/*.json` like any app, so its accessible names ("Close", "Window controls"), default placeholders ("Search") and standard buttons ("Cancel", "OK", "Done", "Don't Save") are translated once for every app. The Rust crate ships the same catalog, since the messages are the same strings.
- **The standard actions are exported** (`std.cancel`, `std.ok` …) so apps use the same words as the system, as macOS apps use the system's "Cancel".
- **An app overrides library text in two ways:**
  - **Per use, through a prop.** Every component with built-in text takes it as a prop with a default: `<WindowFrame closeLabel={t("Close Project")}>`.
  - **Globally, through its own catalog.** An entry with a library message's ID in the app's catalog wins over the library's.
- **Text expansion.** German and Finnish compounds, and short English labels in general, grow a lot. The W3C, citing IBM: 200 to 300% for strings up to 10 characters, about 130% beyond 70 **(S)** [29]. Microsoft's heuristic is 40% **(S)** [30]. Controls keep the fixed height of the control scale (D62 as refined) and never grow taller for text. The rules:
  1. **No fixed widths on controls that hold text.** Buttons, segments and menu items size to their label. A component's tests use the canvas's long pseudo-locale (section 8) to show it.
  2. **Labels in controls are one line and truncate at the end with an ellipsis.** The end is the left in right-to-left. A truncated label shows its full text as a tooltip and keeps it as the accessible name. This is the classic macOS behaviour **(I)**.
  3. **Text in content (settings descriptions, dialogs, alerts) wraps and does not truncate.** A dialog grows in height, never a control.
  4. **Segmented controls with equal segments and toolbars** are where expansion hurts most. They are checked with the long pseudo-locale in the snapshot matrix.
  5. **Taller scripts in a 26 px control.** Thai, Devanagari and Arabic marks reach above and below Latin text, so ink outside the line box must not be clipped by the control. The canvas check in section 8 catches clipped ink. Whether our 13/18 line works for these scripts is to be seen in the canvas **(I)**.
- **The English-only rules belong to the English catalog.** Title case for buttons and settings (D63 as refined) is checked on `en` only. A message's role (`button`, `menu`, `setting`, `sentence`) is given as metadata (`$role`). The extractor records it, and the English check applies title case to the label roles. Other languages follow their own conventions. French and Spanish use sentence case for the same labels, and German capitalizes nouns whatever the role **(I)**. A per-language check can be added when a language's style guide is written.
- **Spelling in exported names stays American (spec 13).** The window frame's `onMinimise` and its "Minimise" label predate that rule. The localization change is the moment to rename them (appendix).

---

## 8. The canvas

New stage controls, in the stage settings and through the agent interface (`kit-canvas stage …`):

- **Language and region.** Any language that has a catalog, plus the pseudo-locales below, with the region chosen separately: `kit-canvas stage --lang de --region CH`. The stage then formats and lays out as an app would, through the same core path.
- **Direction.** Follow the language, or force right-to-left with any language: `--dir rtl`. English text forced right to left shows layout faults clearly, because the text stays readable.
- **Pseudo-localization,** generated at load time from the English catalog, so it needs no translator:
  - `pseudo-long`:
    - Letters accented (`Save` becomes `Šåvé`).
    - Text lengthened by the W3C length table (short strings most) **(S)** [29].
    - Each message bracketed (`⟦Šåvé·····⟧`), so a cut or joined string shows: a missing bracket means truncation, or text built by joining pieces.
    - Placeholders and markup are kept.
    - The same idea as Android's `en-XA` and Microsoft's `qps-ploc` **(S)** [30][31].
  - `pseudo-rtl`: right-to-left direction with the pseudo text mirrored, as Android's `ar-XB` and Microsoft's `qps-plocm` **(S)** [30][31].
- **The snapshot matrix.** `kit-canvas snapshot --locales en,pseudo-long,pseudo-rtl` renders every entry in each locale, in light and dark. An agent reviewing a component looks at three pictures where it looked at one. It is part of the snapshot tests.
- **Checks that fail the matrix.** All are computed from the core's own tree and the renderer's measurements, not from pixels where avoidable:
  1. **Truncated text.** A text element whose natural width exceeds its box in `pseudo-long`. An entry may declare that truncation is intended (a deliberately narrow stage).
  2. **Clipped ink.** Glyph ink outside the element's box or outside a clipping ancestor; diacritics and tall scripts are the usual cause. The canvas already measures ink (`measure --ink`).
  3. **Overlap.** Two text elements whose boxes overlap.
  4. **Unlocalized text.** Under `pseudo-long`, any visible text without the pseudo brackets did not go through `t()`. This finds fixed strings without reading code.
  5. **Not mirrored.** Under `pseudo-rtl`, every element's box should be the left-to-right box reflected in its parent (x' = parent width − x − width), except elements marked `unmirrored` and `dir="ltr"` islands. A mismatch points at a physical class.
- **New core requirements:** a "truncated" flag per text element in the inspect tree, which the backend can compute from the renderer's text layout **(I)**. Ink bounds per text element already exist.

---

## 9. Runtime

### 9.1 The preferences an app receives

- **Languages:** an ordered list (`["fr-CA", "en"]`) for text.
- **Region:** for formats (`CH`).
- **Overrides of the region's defaults:**
  - first day of week
  - hour cycle (12 or 24)
  - measurement system
  - temperature unit
  - numbering system
  - calendar
  - date pattern preferences, if the OS offers them
  - the time zone
- **Direction** is derived from the chosen text language. It is not a preference.

The core combines them into one formatting locale. It is the text language plus Unicode extension keys from UTS 35: `-u-rg-` for the region, plus `fw`, `hc`, `ms`, `mu`, `nu` and `ca` for explicit overrides **(S)** [23]. For example, "English text, Swiss formats, week starting Monday" becomes `en-u-rg-chzzzz-fw-mon` **(I)**.

### 9.2 Where they come from

- **On our OS, from the system settings.** The framework needs the OS to provide:
  - a session service readable from inside an app's sandbox that returns the preferences above
  - a signal when any of them changes
  - a per-app language, stored by the OS and set either by its settings app or by the app's own language picker (as on macOS and Android)
  This study does not design the OS side. Today the freedesktop settings portal standardizes only appearance keys (`color-scheme`, `accent-color`, `contrast`, `reduced-motion`, `button-placement`), with no locale **(S)** [32]. `org.freedesktop.locale1` is system-wide and needs privilege to change **(S)** [33]. So this is new interface work for the shell or a portal of ours (spec 02).
  When the service is absent (a plain Linux session), the framework reads `LANG`, `LANGUAGE` and `LC_*` at start **(I)**.
- **On macOS,** from the host's locale APIs: preferred languages, the current locale's region and overrides, and the per-app language default. It listens for the system's locale-change notification. **On Windows,** from the user's preferred UI languages and locale, and the settings-change message. **(I: not checked against Apple or Microsoft documentation for this study.)**

### 9.3 Choosing the language, and fallback

- **Negotiation:** the user's languages, in order, against the languages the app's catalogs have. The first match wins, comparing by CLDR parent (fr-CA matches fr). ICU4X's locale fallbacker gives the parent chain **(S)** [19].
- **Per message:** if the chosen language lacks a message, take the language's parents (fr-CA, then fr), then the source text. Recommended: not the user's second language, so that one screen does not mix three languages. This is an owner choice (section 12).
- **A missing translation shows the source (English) text.** It never shows an ID or an empty string. In development, each missing message is logged once and marked in the canvas.
- **Per-app override:** `app.setLanguage("de")` and `app.setRegion(…)` in both interfaces. On our OS it is stored by the OS; elsewhere, by the framework in the app's settings.

### 9.4 Changes while running

- **Language, region or an override changes.** The core:
  1. loads the new catalog if needed
  2. updates `Env`, including the direction
  3. re-formats every message and format in the tree
  4. re-runs layout
  This happens in one frame, without restarting the app and without running its code (section 4.4).
- **Code that reads the locale** (`useLocale()` in React, `use_locale()` in Rust) re-renders as on any other change of state.
- **SQLite queries that sort by `COLLATE locale` re-run.**

### 9.5 Loading

- English, the source language, is in the code, so nothing loads for it.
- Another language's catalog is read once, on first need, by the core, and kept for the process's life. It is compiled at build time from JSON into a compact form (pre-parsed MF2) **(I)**.
- Locale data for formats comes from ICU4X, compiled into the core (section 11). On our OS it could instead be one data file in the image, shared by every app.

---

## 10. Workflow

### 10.1 Extraction and catalogs

- `kit intl extract` runs as part of the dev server and the build, so nobody runs it by hand. It reads TSX and Rust sources: the TypeScript transform's records, and a `syn` pass over Rust files for `t!`.
- It writes `locales/en.json`, generated in full, and updates each other language's file:
  - A new message: added with state `new`.
  - A message whose source text changed (new ID): added as `new`, with the old translation kept as a suggestion when the old source is close (`stale`).
  - A removed message: dropped at the next release, kept until then as `obsolete`.
- **States:** `new` (untranslated), `draft` (translated by a machine or an agent, not reviewed), `reviewed`, `stale`, `obsolete`. What may ship in each state is a policy for Q153. Recommended: `draft` ships in development builds only.
- Catalogs are files in the repository, reviewed in pull requests like code.

### 10.2 Translators

- **People** edit JSON directly, or use a platform. No platform imports MF2 yet **(S)** [18]. Until one does, the framework can:
  - export and import XLIFF 2 or the platform's JSON with the MF2 text as an opaque string, with checks done by our CI
  - or convert to Fluent or ICU MF1 for the platform, as the `messageformat` project's converters do **(S)** [5]
  This is a tooling task, not a design constraint.
- **Agents** use `kit intl draft fr`. It writes `draft` translations for `new` and `stale` entries. For each message it gives the agent the source text, the note, the role, the variables, the plural categories the target language needs, and a picture of each canvas entry where the message appears. The canvas can produce these pictures because it knows which messages each entry shows. A person, or a reviewing agent, promotes `draft` to `reviewed`. Who may review is Q153's.

### 10.3 Checks in CI, per language

| Check | Fails the build |
| --- | --- |
| MF2 syntax valid | Yes |
| Same variables as the source (none missing, none added) | Yes |
| Same markup names, balanced | Yes |
| Plural variants cover the categories the language needs (Arabic: zero, one, two, few, many, other) | Yes |
| A `.match` keeps a `*` variant | Yes |
| Missing translations | No, reported per language; yes for languages marked as shipping |
| Stale or obsolete entries | Reported; fails a release build for shipping languages |
| English: title case for label roles | Yes |
| No dynamic `t(variable)`; no unlocalized text in the component library | Yes |
| Unused messages in the source catalog | Cannot happen: it is generated |

### 10.4 What a third-party developer does to add a language

If the app writes its text with `t()` from the start, no setup is needed. There is no provider, no configuration and no registration. The framework finds `locales/` next to the package and negotiates the language itself. A lint keeps literal text out of `<text>` and label props, so the app stays localizable as it grows.

Adding French:

1. `kit intl add fr` creates `locales/fr.json` with every message `new`.
2. Translate. Edit the file, use a platform, or run `kit intl draft fr` and review.
3. Look. Run `kit-canvas snapshot --locales fr,pseudo-long` and fix what the checks report.
4. Build. French ships, and users whose languages include French get it.

Four steps, and none of them touches code.

---

## 11. Costs

| Cost | Number | How known |
| --- | --- | --- |
| ICU4X in a binary: date and time formatter (any calendar), decimal formatter and plural rules, compiled data | +1.31 MB (stripped release, arm64 Linux): 1,644,216 bytes against 333,496 for an empty program | **(M)** ICU4X 2.4, scratch crate |
| ICU4X compiled data covers | The recommended set of locales; only data the program uses is linked | **(S)** [19]; locale count not checked |
| ICU4X trimmed to one locale and to what a binary uses (`--markers-for-bin`) | 19 KB of data for `ja`, against about 5 MB with every marker | **(S)** [25] |
| Creating an ICU4X date formatter | 37 to 312 µs (the first in the process is the slowest) | **(M)** |
| One date format, ICU4X | 5 to 11 µs | **(M)** |
| Node's ICU data (full ICU 78) | 33,107,232 bytes as a separate file in the Fedora build; official Node builds embed full ICU in the binary | **(M)** file size; **(S)** [22] for the build modes |
| First use of six `Intl` formatters in Node 22 (date, number, plural, relative time, list, collator) | 40 to 106 ms, +10.7 MB resident; 840 ms on a cold disk cache | **(M)**; noisy, see below |
| A second `Intl.DateTimeFormat` with the same options | 0.2 to 3.9 ms | **(M)** |
| `messageformat` (MF2 in JavaScript), if used at all | 172 KB unpacked on npm | **(S)** npm registry; not needed under this proposal |
| A catalog | About 100 to 200 bytes per message per language in JSON; 1,000 messages ≈ 150 KB per language | **(I)** |
| Message formatting per call from JavaScript (native call) | Not measured | Microseconds expected **(I)** |
| Memory of loaded catalogs and of ICU4X compiled data | Not measured; compiled data is read-only pages of the binary, shared between processes mapping the same file **(I)** | |
| Re-format and layout of a whole window on a language change | Not measured | |

Conditions of the measurements:

- An OrbStack Linux VM (arm64, 9 cores), with Node 22.23.4 (ICU 78.3, CLDR 48) as packaged by Fedora and ICU4X 2.4.0.
- The VM was under load from other work (load average 12.5) during the Node measurements, so the Node times are an upper range.
- Each Node figure is a fresh process.

---

## 12. Choices for the owner

1. **Message syntax.** Recommended: MF2. The alternatives are Fluent, mature in both languages but slowing and with no markup in its syntax, and ICU MF1, the older standard with no rich text.
2. **Where messages are written.** Recommended: in the code as English MF2 strings, extracted into generated catalogs. The alternatives are keys with hand-edited catalogs, or typed generated functions.
3. **Where formatting runs.** Recommended: one implementation in the Rust core for both interfaces, including an MF2 implementation of ours. This accepts the cost of owning it. The alternative is Node `Intl` for React and ICU4X for Rust, two implementations that can disagree, where template rows still need the Rust one.
4. **Text is a message value that the core formats.** This gives language changes with no render and localized template rows, at the price of `t.str()` where a plain string is needed. Recommended. The alternative is `t()` returning a string, with a re-render of the app on change.
5. **Catalog file.** Recommended: one JSON file per language and package, generated for English.
6. **Per-message fallback.** Recommended: the chosen language's parents, then English. The alternative is the user's next languages before English.
7. **Window controls in right-to-left.** Recommended: they move to the right when the system's language is right to left, as on macOS.
8. **Media controls in right-to-left.** Recommended: do not mirror, as Apple and Material advise.
9. **Unlocalized text in Rust.** Should `text("literal")` be a compile error? It would accept only messages, owned strings (data) and an explicit `verbatim("…")`. Recommended: yes for the component library, a lint for apps.
10. **The canvas's own interface.** Localize it, or keep it an English developer tool. Recommended: English for now. It is a tool for us, and localizing it later costs the same.
11. **Renames that come with this work:** `onMinimise` to `onMinimize` and "Minimise" to "Minimize" in the window frame, under the American-spelling rule. Recommended: yes, now.

---

## 13. A staged plan

### Do now: the smallest set so that nothing built from here has to be redone

1. **The interfaces, with a minimal inside.** Add `t`, `t.rich` and `fmt` in TypeScript, and `t!`, `t_rich!` and `fmt` in Rust, with the final signatures.
   - First implementation: English only. It parses MF2 variables, `.match` with plural rules from ICU4X (`icu::plurals`, already stable), and markup.
   - The message value goes to the core.
   - Every component and app written from now on uses these calls. Later stages change what is behind them, not the call sites.
2. **The component library carries no fixed text.** Change the window frame's four strings to messages with override props, and rename `onMinimise`. Add the "unlocalized text" lint for `packages/components`.
3. **Logical styling, end to end.**
   - Logical classes become logical fields in both resolvers, with the shared test extended.
   - Physical classes are rejected in components.
   - `text-left` and `text-right` become physical.
   - `rtl:` and `ltr:` are added as variants.
   - `Env.dir` in the core; the backend sets `El::dir` and swaps physical sides.
   - Change the seven physical uses in components (appendix).
4. **Icon direction.** Add the `mirror` field in the manifest and `mirror_in_rtl` in the backend. Mark the chevrons and arrows the components use now. The full review of the 211 candidates can wait.
5. **Canvas: forced right-to-left and `pseudo-long`.** Both are cheap once 1 and 3 exist. They catch layout faults while components are being written.
6. **Template formats through one module.** Move `crates/core/src/template.rs`'s formats and its `n == 1` plural onto the same `fmt` and plural code as item 1, still English. Template rows then follow when languages arrive.

### Can wait

- The full MF2 implementation: all default functions, conformance tests, bidirectional isolation, the Draft functions.
- Catalogs for other languages, the extractor's stale matching, `kit intl add/draft`, the CI checks beyond syntax and variables.
- The editor language server for MF2 strings. The TypeScript type-level checking of variables can come first.
- Region preferences and overrides, the formatting locale, the OS service (spec 02), the macOS and Windows sources, the per-app language.
- `COLLATE locale` for SQLite.
- `pseudo-rtl`, the snapshot matrix, and the five checks of section 8.
- ICU4X data packaging on our OS: a shared data file against compiled data.
- XLIFF export, a translation platform, and agent drafting with pictures.
- Parsing of user input, and calendars beyond Gregorian in the components (date picker).

---

## 14. Sources

1. Unicode blog, CLDR 47 release, MessageFormat 2 stable: https://blog.unicode.org/2025/03/unicode-cldr-47-release-messageformat-2.html
2. CLDR 48 release notes (`:offset` stable, date functions reworked, bidirectional isolation default): https://cldr.unicode.org/downloads/cldr-48 ; CLDR 49: https://cldr.unicode.org/downloads/cldr-49
3. LDML part 9, MessageFormat (syntax, `.match`, markup, function status): https://www.unicode.org/reports/tr35/tr35-messageFormat.html
4. FormatJS `intl-messageformat` (npm) and Rust `formatjs_icu_messageformat` (crates.io): https://www.npmjs.com/package/intl-messageformat , https://crates.io/crates/formatjs_icu_messageformat
5. `messageformat` (MF2 for JavaScript) and its converters: https://messageformat.github.io/modules/messageformat.html , https://github.com/messageformat/messageformat
6. Rust MF2 crates: https://crates.io/crates/mf2 , https://docs.rs/crate/mf2/latest
7. TC39 `Intl.MessageFormat` proposal (stage 1): https://github.com/tc39/proposal-intl-messageformat ; MF2 site: https://messageformat.unicode.org/
8. Fluent `Localized` with elements: https://github.com/projectfluent/fluent.js/wiki/Localized
9. Fluent and ICU MessageFormat: https://github.com/projectfluent/fluent/wiki/Fluent-and-ICU-MessageFormat ; discussion of Fluent's activity: https://discourse.mozilla.org/t/institutional-support-icu4x-unicode-messageformat-2-0/142297
10. `i18n-embed-fl` (`fl!` checked at compile time): https://docs.rs/i18n-embed-fl/latest/i18n_embed_fl/
11. Paraglide JS: https://paraglidejs.com/ ; Lingui macros and IDs: https://lingui.dev/ref/macro , https://lingui.dev/guides/explicit-vs-generated-ids , https://lingui.dev/ref/catalog-formats
12. i18next with TypeScript: https://www.i18next.com/overview/typescript ; `Trans`: https://www.i18next.com/react/latest/trans-component
13. `rust-i18n`: https://github.com/longbridge/rust-i18n
14. Apple, localizing with a String Catalog: https://developer.apple.com/documentation/xcode/localizing-and-varying-text-with-a-string-catalog
15. Android string resources: https://developer.android.com/guide/topics/resources/string-resource ; Flutter internationalization: https://docs.flutter.dev/ui/internationalization
16. GNU gettext licences: https://www.gnu.org/software/gettext/manual/html_node/Licenses.html
17. GNU gettext plural forms: https://www.gnu.org/software/gettext/manual/html_node/Plural-forms.html
18. Formats supported by translation platforms: https://docs.weblate.org/en/latest/formats.html , https://docs.weblate.org/en/latest/user/checks.html , https://store.crowdin.com/ftl , https://store.crowdin.com/arb , https://store.crowdin.com/string_catalog
19. ICU4X 2.4 (`icu` crate) components and compiled data: https://docs.rs/icu/latest/icu/ ; datetime: https://docs.rs/icu/latest/icu/datetime/index.html ; releases: https://github.com/unicode-org/icu4x/releases ; licence: https://raw.githubusercontent.com/unicode-org/icu4x/main/LICENSE (Unicode-3.0, OSI-approved, permissive)
20. `icu_experimental` 0.7: https://docs.rs/icu_experimental/latest/icu_experimental/
21. ICU4X preference keywords (region override, first day, hour cycle, measurement system …): https://docs.rs/icu/latest/icu/locale/preferences/extensions/unicode/keywords/index.html
22. Node.js internationalization (ICU build modes): https://nodejs.org/api/intl.html ; first Node versions of Intl features, from MDN's compatibility data: https://github.com/mdn/browser-compat-data
23. UTS 35, Unicode locale extension keys: https://unicode.org/reports/tr35/ ; `Intl.Locale` options: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/Locale/Locale
24. Tailwind CSS: https://tailwindcss.com/docs/padding , https://tailwindcss.com/docs/margin , https://tailwindcss.com/docs/top-right-bottom-left , https://tailwindcss.com/docs/border-radius , https://tailwindcss.com/docs/border-width , https://tailwindcss.com/docs/text-align , https://tailwindcss.com/docs/hover-focus-and-other-states
25. ICU4X data management tutorial (datagen, sizes for one locale): https://icu4x.unicode.org/2_1/tutorials/data-management/
26. Apple Human Interface Guidelines, right to left: https://developer.apple.com/design/human-interface-guidelines/right-to-left
27. Material Design (version 1), bidirectionality: https://m1.material.io/usability/bidirectionality.html
28. Apple developer forums, title-bar buttons in right-to-left languages: https://developer.apple.com/forums/thread/769174
29. W3C, text size in translation: https://www.w3.org/International/articles/article-text-size.en
30. Microsoft, pseudo-localization: https://learn.microsoft.com/en-us/globalization/methodology/pseudolocalization
31. Android pseudo-locales: https://developer.android.com/guide/topics/resources/pseudolocales
32. Freedesktop settings portal: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html
33. `org.freedesktop.locale1`: https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.locale1.html

---

## 15. Appendix: inventory

Scope:

- Covered: `kit/packages/components/src` (excluding `*.canvas.tsx` entries), the framework's own packages and crates where they put text on screen, and `kit/apps/canvas/src` (the canvas's own interface).
- Excluded, as the brief asks: canvas entries and the demo apps (`apps/demo`, `apps/web-demo`).

### (a) User-visible fixed text

**The component library.**

| File:line | Text | Where it shows | Proposed |
| --- | --- | --- | --- |
| `packages/components/src/Window.tsx:69` | "Window controls" | Accessible name of the controls' group | Library message |
| `packages/components/src/Window.tsx:70` | "Close" | Accessible name of the close control | Library message, `closeLabel` prop |
| `packages/components/src/Window.tsx:71` | "Minimise" | Accessible name; British spelling, against the American-spelling rule | "Minimize", library message, `minimizeLabel` prop; rename `onMinimise` and the `minimise` variant |
| `packages/components/src/Window.tsx:72` | "Zoom" | Accessible name | Library message, `zoomLabel` prop |
| `packages/components/src/shortcut-notation.ts:10` | "Space" (macOS notation) | Shortcut text and key caps | Library message (macOS localizes key names **(I)**) |
| `packages/components/src/shortcut-notation.ts:11` | "Ctrl", "Super", "Esc" (other platforms) | Shortcut text and key caps | Library messages; German keyboards print "Strg" and "Entf" **(I)** |
| `packages/components/src/shortcut-notation.ts:21` | Other key names passed through as written ("Enter", "Tab", "Delete", "Home" …) | Shortcut text | Library messages for named keys; letters stay |

**The framework, outside the component library.**

| File:line | Text | Proposed |
| --- | --- | --- |
| `packages/react/src/WebView.tsx:89` | "Web page" (default accessible name of the web view) | Library message |
| `crates/core/src/template.rs:123` | Plural rule `n == 1` (English only) | ICU4X plural rules |
| `crates/core/src/template.rs:189-235` | "bytes", "KB" to "PB", "now", "min", "h", "d"; dates `YYYY-MM-DD` and times `HH:MM` in UTC; "," grouping and "." decimal | The `fmt` module (section 5), user's time zone |
| `crates/backend-rune/src/view.rs:544-552` | Key names "ArrowLeft", "Enter" … | Not user-visible (event names); no change |

**The canvas's own interface** (`kit/apps/canvas/src`). Its localization is owner choice 10, so these are listed only:

- `canvasToolbar.tsx`: the stage-size names "Entry's", "Free", "Content", "Popup", "Phone" and the background names "Window", "Sunken", "Checker", "Image".
- `canvasSidebar.tsx`: "Filter entries", "Filter".
- `canvasSidebar.tsx`: "Loading entries…", "{n} of {m} entries".
- `canvasSidebar.tsx`: "Entries".
- `canvasToolbar.tsx`: "Appearance", "Light", "Dark", "Stage size", "Background", "Scale · …".
- `canvasToolbar.tsx`: the two keyboard hints.
- `canvasToolbar.tsx`: "No entries".
- `canvas.tsx`: "free", " at ".
- `canvas.tsx`: "… failed to load".
- `canvas.tsx`: "Loading entries…", "No entries found. Add a file named *.canvas.tsx."
- `errorView.tsx`: "This entry failed".
- `entryHost.tsx`: "This entry's fixture failed" (the fixture is made synchronously; there is no "Preparing the fixture…" text any more).

About 35 strings in all.

**Count:**

- Component library: 4 strings, plus the shortcut key names (2 fixed names and the pass-through set).
- Framework: 1 string, plus the core's template formats (about 10 English fragments and the English plural rule).
- Canvas interface: about 35.

### (b) Physical directions in styling

| File:line | Class or style | What it does | Logical equivalent | In our resolver today |
| --- | --- | --- | --- | --- |
| `packages/components/src/fields.tsx:29` | `pl-7` (variant `lead`) | Room for a leading icon in a text field | `ps-7` | Compiles, but becomes physical `pl` (does not mirror) |
| `packages/components/src/fields.tsx:30` | `pr-7` (variant `trail`) | Room for a trailing control | `pe-7` | Same as above (`pr`) |
| `packages/components/src/fields.tsx:63` | `left-2` (slot `leading`) | Places the leading icon | `inset-s-2` | Build error ("inline-start insets … not mapped") |
| `packages/components/src/fields.tsx:63` | `right-0.75` (slot `trailing`) | Places the trailing control | `inset-e-0.75` | Build error |
| `packages/components/src/fields.tsx:111` | `pr-2` (after `px-2`, redundant) | Text area padding | Remove; `px-2` is symmetric | n/a |
| `packages/components/src/toggles.tsx:45` | `left-0.5` | Switch thumb, off position | `inset-s-0.5` | Build error |
| `packages/components/src/toggles.tsx:46` | `left-3.5` (variant `on`) | Switch thumb, on position | `inset-s-3.5` | Build error |
| `apps/canvas/src/entryRow.tsx` | `pl-5 pr-2` (twice, in a ternary) | Entry row indent in the sidebar | `ps-5 pe-2` | Compiles, physical |
| `apps/canvas/src/frame.tsx` | Inline style `pt pr pb pl` (equal values) | Stage padding | Symmetric; no change | n/a |
| `apps/canvas/src/checker.tsx`, `backdrop.tsx` | Inline `abs: [x, y]` | Checker and backdrop pictures | Decorative, physical by intent | n/a |

Not physical, and correct once the core passes the direction:

- The window frame places its controls at the start of a row, so they move with the row (section 6.5).
- Its centring spacers are symmetric.
- `Row`, `Column`, `items-start` and `justify-start` are logical in flex layout already.
- `text-left` and `text-right` are not used in components. Their mapping is nonetheless wrong for right-to-left and is fixed in step 3 of section 13.

**Count:** 7 physical uses in the component library, in 2 files. One of them is redundant; 4 are build errors today once written logically, because `inset-s-` and `inset-e-` are not mapped; 2 compile, but to physical fields. There are 2 more in the canvas's own interface.
