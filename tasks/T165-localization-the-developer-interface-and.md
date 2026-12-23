---
id: T165
title: Localization: the developer interface and the tooling, proposed for the owner's review
status: done
owner: localization agent
area: kit
created: 2026-12-18
updated: 2026-12-21T23:29Z
---

## Goal

The owner, 2026-12-18: "For localization, I want to review the API before we ship anything.

I want a devX where we can just specify components directly with an enlish text, and have tooling that can generate the translation files from this, so that agents can then just fill the files with other languages.

Something like: <Tr>Hello</Tr> Or <Tr id=\"hello-message\">Hello</Tr> in cases where an ID makes sense. Similar to how js-lingui works.

I'm not set on component name, so let me know if you have better. And feel free to also review the leading react frameworks. There might be better ways since JS lingui that I don't know about.

I haven't been following the space."

A proposal for the owner to review, and nothing shipped:
- the interface a developer writes (TSX and Rust),
- the tooling that makes the translation files,
- and the files themselves.

## Choice

Localization: the four choices that block the first stage, here in full. The names are already yours (Tr, t, and t! in Rust).
The other choices come to you here the same way, each when its stage needs it.

(1) The syntax of a message in the translation files. Developers do not write it (they write Tr, t and a Plural component); translators and agents read and write it.
(a) MessageFormat 2, the current Unicode standard. A plural reads: .input {$count :number} .match $count one {{{$count} task}} * {{{$count} tasks}}.
Longer, but it carries markup inside a sentence (a bold word, a link) and several choices at once without tricks.
(b) ICU MessageFormat, the older one that Lingui and most tools use. The same plural: {count, plural, one {# task} other {# tasks}}.
Shorter and widely known; markup inside a sentence and several choices at once are awkward.
Recommended: (a). This cannot change later without redoing every id.

(2) Ids. As you described it: an id is generated from the English text (and its context note when there is one), and Tr takes an explicit id where one makes sense.
The detail to confirm: the generated id is 8 characters, and editing the English text makes a new id, so that sentence is translated again.
Recommended: yes.

(3) A computed value inside a message, such as Tr around Total: {a + b}.
(a) A build error that asks for a named value first (const total = a + b), so a translator always sees {total}.
(b) Allowed, and the translator sees a numbered {0}, as Lingui does.
Recommended: (a).

(4) What t gives back.
(a) A message value that is turned into text where it is shown. Text then follows a change of language by itself, and TSX and Rust work the same.
Where plain text is needed at once (a file name, a log line) there is t.string.
(b) A plain string, as Lingui does. Simpler to reason about, but text already on screen does not follow a change of language unless the app redraws it.
Recommended: (a).

1. All four as recommended: 1a, 2 yes, 3a, 4a
2. As recommended, but the older, shorter message syntax (1b)
3. Something else (I'll write it)

Lean: 1

## Answer

- 2026-12-21T04:54Z wrote: 1a. 2. Yes for now. But let's see in use if that works or if we should find a way to generate more stable IDs? And should the actual ID be a short hash maybe so that we don't end up with super long IDs? 3a. 4a.

## Done when

- [x] A survey of the leading ways to localize a React app today (the one the owner names and at least five others, the compile-time ones included), each read from its own documentation and source at a stated version:
  - what a developer writes, how messages are extracted, the file format, plurals and rich text, what it costs at run time, how it is maintained;
  - a table, and what each does better than the owner's sketch
- [x] A proposed interface on the owner's sketch, written as real code for the cases an app meets:
  - plain text, values inside a sentence, components inside a sentence, plurals and choices, dates and numbers, text that is not an element (an accessible name, a menu item, a window title), an explicit id and a note for the translator;
  - in TSX and in Rust, with names proposed for the component and its siblings and the reasons
- [x] The tooling proposed:
  - how messages are found in the source and written to files,
  - how an id is made when none is given,
  - the file format (chosen so that an agent can fill it and a check can prove it complete and well-formed),
  - what happens to a changed or removed message,
  - pseudo-localization,
  - and what runs when the app is built against what runs when it starts
- [x] How it fits what exists: D75's rules, the component library's own strings, start and end in layouts, the style compilers' build step; what would have to change
- [x] The decisions that are the owner's listed as questions with a recommendation each; nothing built beyond a throwaway spike if one is needed to prove a point;
  - the proposal in kit/docs/proposals/ and read by the coordinator

## Log

- 2026-12-18T07:05Z started
- 2026-12-18T07:06Z Read D75, spec 13 (sections 1, 4, 5, 7), component-style.md, the style build step, kit-macros, the library's and the Tasks app's strings.ts.
  - Found an earlier study at kit/docs/proposals/localization.md (2026-12-15, Q86: MF2, one formatter in the core, t() returning a message value).
  - The new proposal builds on it; the earlier study is kept beside it for its RTL, formatting and cost sections. Starting the survey of libraries from their own docs and registries.
- 2026-12-18T07:09Z Branch kit/t165 from origin/main. The 2026-12-15 study moves to kit/docs/proposals/localization-study.md (kept for its RTL, formatting, canvas and cost sections); the new proposal takes its path.
  - Survey running in four parallel parts (Lingui/FormatJS/fbt; i18next/Fluent/next-intl; build-time and machine-translation libraries; file formats and Rust).
- 2026-12-18T07:11Z Survey, three of four parts back:
  - Lingui 6.13.0 (2026-12-11; sha256 of message+context, 6 chars; PO default; precompiled token arrays), react-intl 12.2.3 (sha512 of message+description, 6 chars), fbt archived, i18next 27.2.13 / i18next-cli 1.98.0, Fluent (fluent.js no release since 2025-07),
  - next-intl 4.17.4 (experimental useExtracted, sha512 6 chars), Paraglide 3.5.1 (compiled functions, hand keys, MF2-like variants and markup), General Translation gt-react 12.0.0 (<T> with English inline, hash ids, AI cloud), wuchale 0.26.7, Lingo.dev compiler 0.4.16, Intlayer, Tolgee.
  - A spike of the MF2 reference implementation against the messages the proposal would extract runs in a build machine under build/t165.
- 2026-12-18T07:14Z Survey complete (formats and Rust part back: MF2 stable syntax in CLDR 49 with :datetime and :unit still Draft; ICU4X 2.4 has no message formatter, an unreleased private MF2 parser on main; no mature Rust MF2 crate; Weblate and Crowdin do not support MF2).
  - Spike in a build machine: messageformat 4.1.0 (MF2 reference, Node 24) parses and formats every message the proposal would extract (plain, value, markup, standalone tag, lifted plural, two selectors, Arabic plural categories);
  - values come back bidi-isolated; an unclosed tag is accepted silently (so our check must catch it);
  - :datetime is not among its default functions. Writing the proposal.
- 2026-12-18T07:19Z Pushed kit/t165 (6df2896e, signed; Markdown only, no CI run). kit/docs/proposals/localization.md:
  - survey of ten React libraries and the Rust crates with versions and dates, the interface in TSX (<Tr>, tr, Plural/Select/Ordinal, fmt) and Rust (tr!) for every case in the brief, names weighed, extraction riding on the style plugin's pass,
  - ids (sha256 of message and context, 8 chars; changed English carried as stale), the file format compared on one message in seven formats (proposed: JSON per language, MF2 patterns in pre-made CLDR slots), kit intl extract/check/add/todo, run time, what changes, 16 questions for the owner.
  - The 2026-12-15 study is kept as localization-study.md with a pointer. Ready for the coordinator's reading; Q86's pointer in open-questions.md is the coordinator's to update.
- 2026-12-18T07:19Z checked: A survey of the leading ways to localize a React app today (the one the owner names and at least five others, the compile-time ones included), each read from its own documentation and source at a stated version:
  - what a developer writes, how messages are extracted, the file format, plurals and rich text, what it costs at run time, how it is maintained;
  - a table, and what each does better than the owner's sketch
- 2026-12-18T07:19Z checked: A proposed interface on the owner's sketch, written as real code for the cases an app meets:
  - plain text, values inside a sentence, components inside a sentence, plurals and choices, dates and numbers, text that is not an element (an accessible name, a menu item, a window title), an explicit id and a note for the translator;
  - in TSX and in Rust, with names proposed for the component and its siblings and the reasons
- 2026-12-18T07:19Z checked:
  - The tooling proposed: how messages are found in the source and written to files,
  - how an id is made when none is given,
  - the file format (chosen so that an agent can fill it and a check can prove it complete and well-formed),
  - what happens to a changed or removed message,
  - pseudo-localization,
  - and what runs when the app is built against what runs when it starts
- 2026-12-18T07:19Z checked: How it fits what exists: D75's rules, the component library's own strings, start and end in layouts, the style compilers' build step; what would have to change
- 2026-12-18T07:21Z Proposal read by the coordinator (sections 1 to 8) and landed on main as 9e4a43b1 with the tracker's row for Q86 updated; the first study is now localization-study.md.
  - Nothing built. Next: the owner's review of kit/docs/proposals/localization.md and its sixteen choices (section 8).
- 2026-12-18T07:21Z checked: A survey of the leading ways to localize a React app today (the one the owner names and at least five others, the compile-time ones included), each read from its own documentation and source at a stated version:
  - what a developer writes, how messages are extracted, the file format, plurals and rich text, what it costs at run time, how it is maintained;
  - a table, and what each does better than the owner's sketch
- 2026-12-18T07:21Z checked: A proposed interface on the owner's sketch, written as real code for the cases an app meets:
  - plain text, values inside a sentence, components inside a sentence, plurals and choices, dates and numbers, text that is not an element (an accessible name, a menu item, a window title), an explicit id and a note for the translator;
  - in TSX and in Rust, with names proposed for the component and its siblings and the reasons
- 2026-12-18T07:21Z checked:
  - The tooling proposed: how messages are found in the source and written to files,
  - how an id is made when none is given,
  - the file format (chosen so that an agent can fill it and a check can prove it complete and well-formed),
  - what happens to a changed or removed message,
  - pseudo-localization,
  - and what runs when the app is built against what runs when it starts
- 2026-12-18T07:21Z checked: How it fits what exists: D75's rules, the component library's own strings, start and end in layouts, the style compilers' build step; what would have to change
- 2026-12-18T07:21Z checked: The decisions that are the owner's listed as questions with a recommendation each; nothing built beyond a throwaway spike if one is needed to prove a point;
  - the proposal in kit/docs/proposals/ and read by the coordinator
- 2026-12-18T07:21Z asked: The localization proposal is ready for your review: kit/docs/proposals/localization.md (section 1 is the short version, section 3 the TSX interface case by case, section 8 your sixteen choices with a recommendation each).
  - Nothing is built. Which way on the main ones?
  - (1: Go with the recommendations (Tr / tr / tr!, generated ids, JSON files per language, formatting in the core); 2: I will read it and answer in detail; 3: Use Trans / t as the names, the rest as recommended)
- 2026-12-18T07:24Z The owner, 2026-12-18, on the proposal: "Would it make sense to use actual lingui, or should we just roll our own with the same model? And yeah, Tr/t (for non components) works for me."
  - So the names are settled by the owner: the component is Tr, the function form is t (not tr as proposed). The Rust macro's name follows and is to be confirmed.
  - The question of the library itself is being answered with a spike: what of it works in our renderer and build as it is, and what would be left for us to write, against writing our own on its model.
- 2026-12-18T07:24Z Second part (coordinator's brief after the owner's answer): names Tr/t decided; Lingui itself or our own on its model, with a spike under build/t165/. Branch kit/t165-2 from origin/main.
- 2026-12-18T07:25Z The owner, 2026-12-18: "I'm not sure I love the tr! thing.
  - Is that the accepted main way to do this in Rust?" then "And yeah we would use t!" and "But I want to make sure I understand why that syntax makes sense vs. a normal Tr component."
  - So the Rust macro is t! (decided).
  - The proposal's Rust section is being grounded (what Rust projects and toolkits use, read from their sources) and will open with why Rust has a macro over a string where TSX has a component.
- 2026-12-18T07:26Z The owner, 2026-12-18, on the Rust form after the explanation of a macro over a string against a component with children: "Ok ok. Go for the macro for now."
  - Decided for now: t! as a macro. An element form like TSX's stays possible if the Rust interface gets an element macro.
- 2026-12-18T07:34Z Pushed kit/t165-2 (8e428019, signed, Markdown only): names Tr/t/t! and D95 marked decided; 3.12 the shadowed t (binding resolved, build error);
  - Rust section opens with why a macro, the three forms side by side, what Rust projects use (crates.io 2026-12-18 and each toolkit's source);
  - section 7, Lingui as run: 6.13.0 macro needed (bundle fails without it), Babel and SWC run in our esbuild build in one combined onLoad, Tasks sources 117-170 ms style alone, 264-438 with Babel, 231-297 with SWC;
  - ids reproduced exactly; 126 deps, none copyleft;
  - what we reuse (id scheme, JSX text rules, its test cases, MIT).
  - Section 9, the build plan in eight stages, four choices that block stage 1,
  - the OS coordinator's five needs (a Msg names its domain and crosses processes as JSON; the compiled file carries CLDR plural rules for a small reader; ICU4X data measured 1.31 MB for plurals, decimals, dates, lists and relative time, every compiled locale).
  - Lingui run time in our renderer stopped at D95.
- 2026-12-18T07:35Z The reworked proposal landed on main as a782c892: the owner's decisions marked (D95), why a macro in Rust, what was run of the existing library, the base system's five needs (section 9.3, sent to the OS coordinator), and a build plan in eight stages (section 9).
  - Four choices of the owner's block stage 1 (section 9.1): the message syntax (MessageFormat 2), ids generated from the message and its context, a value that is not a plain name is a build error, and t returns a message value and not a string.
  - Leftovers for the owner to delete or keep: build/t165/ (223 MB, gitignored) and a Cargo target folder inside the build machine, outside the project.
- 2026-12-21T02:07Z reworded: The localization proposal is ready for your review: kit/docs/proposals/localization.md (section 1 is the short version, section 3 the TSX interface case by case, section 8 your sixteen choices with a recommendation each).
  - Nothing is built. Which way on the main ones?
  - (1: Go with the recommendations (Tr / tr / tr!, generated ids, JSON files per language, formatting in the core); 2: I will read it and answer in detail; 3: Use Trans / t as the names, the rest as recommended)
- 2026-12-21T03:06Z answered: Give me the choices directly here, not in a different doc.
- 2026-12-21T03:09Z asked: Localization: the four choices that block the first stage, here in full. The names are already yours (Tr, t, and t! in Rust).
  - The other choices come to you here the same way, each when its stage needs it.
  - (1) The syntax of a message in the translation files.
  - Developers do not write it (they write Tr, t and a Plural component); translators and agents read and write it. (a) MessageFormat 2, the current Unicode standard.
  - A plural reads: .input {$count :number} .match $count one {{{$count} task}} * {{{$count} tasks}}.
  - Longer, but it carries markup inside a sentence (a bold word, a link) and several choices at once without tricks. (b) ICU MessageFormat, the older one that Lingui and most tools use.
  - The same plural: {count, plural, one {# task} other {# tasks}}. Shorter and widely known; markup inside a sentence and several choices at once are awkward.
  - Recommended: (a). This cannot change later without redoing every id.
  - (2) Ids. As you described it: an id is generated from the English text (and its context note when there is one), and Tr takes an explicit id where one makes sense.
  - The detail to confirm: the generated id is 8 characters, and editing the English text makes a new id, so that sentence is translated again. Recommended: yes.
  - (3) A computed value inside a message, such as Tr around Total: {a + b}. (a) A build error that asks for a named value first (const total = a + b), so a translator always sees {total}. (b) Allowed, and the translator sees a numbered {0}, as Lingui does.
  - Recommended: (a).
  - (4) What t gives back. (a) A message value that is turned into text where it is shown. Text then follows a change of language by itself, and TSX and Rust work the same.
  - Where plain text is needed at once (a file name, a log line) there is t.string. (b) A plain string, as Lingui does.
  - Simpler to reason about, but text already on screen does not follow a change of language unless the app redraws it.
  - Recommended: (a). (1: All four as recommended: 1a, 2 yes, 3a, 4a; 2: As recommended, but the older, shorter message syntax (1b); 3: Something else (I'll write it))
- 2026-12-21T03:09Z The owner: 'Give me the choices directly here, not in a different doc.'
  - Asked again with the four choices that block stage 1 written out in the inbox (message syntax, generated ids, computed values, what t returns);
  - the later choices will come the same way, each with its stage.
- 2026-12-21T04:54Z answered: 1a. 2. Yes for now. But let's see in use if that works or if we should find a way to generate more stable IDs? And should the actual ID be a short hash maybe so that we don't end up with super long IDs? 3a. 4a.
- 2026-12-21T04:57Z Owner, 2026-12-21: '1a. 2. Yes for now. But let's see in use if that works or if we should find a way to generate more stable IDs? And should the actual ID be a short hash maybe so that we don't end up with super long IDs? 3a. 4a.'
  - So: MessageFormat 2 in the files; ids generated from the English text, kept under watch in use (more stable ids are an open point); a computed value inside a message is a build error asking for a named value; t gives back a message value.
  - On the id's length: the generated id is already a short hash, 8 characters; to be said to the owner.
- 2026-12-21T23:29Z done

## Result

The owner's four choices are recorded as D217 (2026-12-21): MessageFormat 2; ids generated from the English, 8 characters, for now; a computed value is a build error; t gives a message value, with t.string for plain text.
The owner's question on a short hash is answered in the record: the id is already one. Whether ids should be more stable is looked at again in use.
The first stage's build is T170.
