---
id: T165
title: Localization: the developer interface and the tooling, proposed for the owner's review
status: in-progress
owner: localization agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:14Z
---

## Goal

The owner, 2026-12-18: "For localization, I want to review the API before we ship anything. I want a devX where we can just specify components directly with an enlish text, and have tooling that can generate the translation files from this, so that agents can then just fill the files with other languages. Something like: <Tr>Hello</Tr> Or <Tr id=\"hello-message\">Hello</Tr> in cases where an ID makes sense. Similar to how js-lingui works. I'm not set on component name, so let me know if you have better. And feel free to also review the leading react frameworks. There might be better ways since JS lingui that I don't know about. I haven't been following the space." A proposal for the owner to review, and nothing shipped: the interface a developer writes (TSX and Rust), the tooling that makes the translation files, and the files themselves.

## Done when

- [ ] A survey of the leading ways to localize a React app today (the one the owner names and at least five others, the compile-time ones included), each read from its own documentation and source at a stated version: what a developer writes, how messages are extracted, the file format, plurals and rich text, what it costs at run time, how it is maintained; a table, and what each does better than the owner's sketch
- [ ] A proposed interface on the owner's sketch, written as real code for the cases an app meets: plain text, values inside a sentence, components inside a sentence, plurals and choices, dates and numbers, text that is not an element (an accessible name, a menu item, a window title), an explicit id and a note for the translator; in TSX and in Rust, with names proposed for the component and its siblings and the reasons
- [ ] The tooling proposed: how messages are found in the source and written to files, how an id is made when none is given, the file format (chosen so that an agent can fill it and a check can prove it complete and well-formed), what happens to a changed or removed message, pseudo-localization, and what runs when the app is built against what runs when it starts
- [ ] How it fits what exists: D75's rules, the component library's own strings, start and end in layouts, the style compilers' build step; what would have to change
- [ ] The decisions that are the owner's listed as questions with a recommendation each; nothing built beyond a throwaway spike if one is needed to prove a point; the proposal in kit/docs/proposals/ and read by the coordinator

## Log

- 2026-12-18T07:05Z started
- 2026-12-18T07:06Z Read D75, spec 13 (sections 1, 4, 5, 7), component-style.md, the style build step, kit-macros, the library's and the Tasks app's strings.ts. Found an earlier study at kit/docs/proposals/localization.md (2026-12-15, Q86: MF2, one formatter in the core, t() returning a message value). The new proposal builds on it; the earlier study is kept beside it for its RTL, formatting and cost sections. Starting the survey of libraries from their own docs and registries.
- 2026-12-18T07:09Z Branch kit/t165 from origin/main. The 2026-12-15 study moves to kit/docs/proposals/localization-study.md (kept for its RTL, formatting, canvas and cost sections); the new proposal takes its path. Survey running in four parallel parts (Lingui/FormatJS/fbt; i18next/Fluent/next-intl; build-time and machine-translation libraries; file formats and Rust).
- 2026-12-18T07:11Z Survey, three of four parts back: Lingui 6.13.0 (2026-12-11; sha256 of message+context, 6 chars; PO default; precompiled token arrays), react-intl 12.2.3 (sha512 of message+description, 6 chars), fbt archived, i18next 27.2.13 / i18next-cli 1.98.0, Fluent (fluent.js no release since 2025-07), next-intl 4.17.4 (experimental useExtracted, sha512 6 chars), Paraglide 3.5.1 (compiled functions, hand keys, MF2-like variants and markup), General Translation gt-react 12.0.0 (<T> with English inline, hash ids, AI cloud), wuchale 0.26.7, Lingo.dev compiler 0.4.16, Intlayer, Tolgee. A spike of the MF2 reference implementation against the messages the proposal would extract runs in a build machine under build/t165.
- 2026-12-18T07:14Z Survey complete (formats and Rust part back: MF2 stable syntax in CLDR 49 with :datetime and :unit still Draft; ICU4X 2.4 has no message formatter, an unreleased private MF2 parser on main; no mature Rust MF2 crate; Weblate and Crowdin do not support MF2). Spike in a build machine: messageformat 4.1.0 (MF2 reference, Node 24) parses and formats every message the proposal would extract (plain, value, markup, standalone tag, lifted plural, two selectors, Arabic plural categories); values come back bidi-isolated; an unclosed tag is accepted silently (so our check must catch it); :datetime is not among its default functions. Writing the proposal.
