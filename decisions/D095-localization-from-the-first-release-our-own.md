---
id: D95
title: "Localization ships with the first release, on an implementation of our own: English written in the code with Tr, t and t!"
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D217, D262]
specs:
  - specs/13-app-framework.md
---

# D95: Localization ships with the first release, on an implementation of our own: English written in the code with Tr, t and t!

The first release is localized: the framework, its component library and the apps built on it ship with localization working, not added later. A developer writes the English text where it is shown, `<Tr>Hello</Tr>` for text in an element and `` t`Hello` `` for text that is not an element, `t!("Hello")` in Rust, and tooling makes the translation files from the code, for agents to fill. The implementation is our own, on the model of the Lingui library, not that library itself.

**Status:** decided on 2026-12-18 by the owner. Nothing is built yet. The rest of the design (the message syntax, the file format, where formatting runs) is still open under Q86, in `kit/docs/proposals/localization.md`.

## Context

Localization has been a design goal of the framework since D75 (2026-12-15), with a first study written that day. On 2026-12-18 the owner asked to see the interface before anything was built, and sketched it:

> "For localization, I want to review the API before we ship anything. I want a devX where we can just specify components directly with an enlish text, and have tooling that can generate the translation files from this, so that agents can then just fill the files with other languages. Something like: `<Tr>Hello</Tr>` Or `<Tr id="hello-message">Hello</Tr>` in cases where an ID makes sense. Similar to how js-lingui works. I'm not set on component name, so let me know if you have better. And feel free to also review the leading react frameworks."

A survey of ten libraries for React and of the Rust crates followed (task T165). It found that the owner's sketch is the leading model for text written in the code: Lingui is exactly it, and newer libraries have moved toward it. The proposal written from the survey kept the sketch and added a function form for text that is not an element (an accessible name, a title, a menu item), which every such library has.

The owner then decided four things, in this order.

## The decisions

1. **The names in TypeScript: `Tr` and `t`.** "Tr/t (for non components) works for me." The proposal had suggested `tr` for the function form.
2. **The name in Rust: `t!`.** "And yeah we would use t!"
3. **The form in Rust: a macro over a string, for now.** The owner was not sure of it ("I'm not sure I love the tr! thing. Is that the accepted main way to do this in Rust?" and "I want to make sure I understand why that syntax makes sense vs. a normal Tr component."). The coordinator's explanation: in TSX the children of `<Tr>` are syntax that the build reads whole, so it can make one sentence of them for the translator; in Rust a component is a builder call whose pieces are ordinary values, which the build cannot put back into one sentence, cannot name for the translator and cannot check; text with named holes in a string is Rust's own idiom (`format!`). The owner: "Ok ok. Go for the macro for now." If the Rust interface later gets an element macro, `<Tr>` can be written there as in TSX; that choice is open.
4. **Our own implementation, in time for the first release.** The owner asked "Would it make sense to use actual lingui, or should we just roll our own with the same model?" and, after the coordinator's recommendation, decided: "I want to have localization from day one of release, so building and integrating the custom framework will be key."

## Options considered

- **The library itself, whole, on the TypeScript side.** Its macro, its extractor, its catalogs and its run time.
- **The library's macro and extractor, with a run time and files of our own.**
- **An implementation of our own on the same model** (chosen), reusing what can be reused without depending on it: its scheme for ids, its rules for normalizing text in JSX, its cases as a list to conform to.

## Why this option

The coordinator recommended it and the owner chose it. The reasons given, none of them yet measured:

- The Rust interface must produce the same messages, ids and files as the TypeScript one (D75: one catalog for both). The library has nothing for Rust, so that half would be written anyway and would have to agree exactly with code we do not control.
- The proposal formats messages in the framework's core, so that a change of language redraws a window in one pass (D76) and rows drawn from a template, which run no JavaScript, are translated. The library formats in JavaScript and redraws through React.
- What a developer imports should be ours (the framework's standing rule: we own everything a developer writes against).
- Several things the proposal wants are not in the library: plural forms made ready per language so that an agent fills in plain text, a check of tags and values, and keeping a translation, marked stale, when the English changes.

A test of the library in our renderer and build had been started to check these reasons when the owner decided; what it finds is recorded in the proposal. The decision is a bet that our own costs less over time than fitting the library to two languages and a core it was not made for.

That localization ships with the first release is the owner's requirement, stated as such.

## Costs and consequences accepted

- More to build before the first release: the transform for TSX, the Rust macro, the extraction and checking tool, the formatter in the core, and the conversion of the component library and of every app.
- The edge cases that the library has met over years are ours to find again; its cases are used as a list to conform to.
- Text with an element inside a sentence (a link, a bold word) needs inline runs in a text element, which the renderer does not have yet.
- Every component and app written from now on is written localized, so that nothing has to be converted at the end.
- `t` is a common name for a local variable; the build reports a use where a local hides it.

## Links

- [D75](D075-localization-is-a-design-goal-of-the-app-framework.md): localization as a design goal of the framework, which this carries out.
- `kit/docs/proposals/localization.md`: the survey, the interface case by case, the tooling and the choices still open (Q86).
- `kit/docs/proposals/localization-study.md`: the first study (formatting in the core, right-to-left, the canvas).
- [specs/13-app-framework.md](../specs/13-app-framework.md).
