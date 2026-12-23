---
id: D217
title: "Localization's first four choices: MessageFormat 2, ids generated from the English, named values only, and a message value from t"
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D95]
specs:
  - kit/docs/proposals/localization.md
  - specs/13-app-framework.md
---

# D217: Localization's first four choices

Translation files are written in MessageFormat 2. A message's id is generated from its English
text, with an explicit id where one makes sense. A computed value inside a message is a build
error that asks for a named value. `t` gives back a message value that becomes text where it is
shown, with `t.string` for the places that need plain text at once.

**Status:** decided on 2026-12-21 by the owner, answering the four choices that blocked the first
stage of the build (task T165). It refines [D95](D095-localization-from-the-first-release-our-own.md),
which set the developer's side (`<Tr>`, `t`, `t!` in Rust) and that the implementation is our own.
The second choice is decided "for now": see below.

## Context

D95 decided that localization ships with the first release, on an implementation of our own, and
how a developer writes a text. The proposal (`kit/docs/proposals/localization.md`) then listed
the choices that remained. Four of them had to be made before the first stage could be built,
because they cannot change later without rewriting every message or every id. They were put to
the owner together, each with a recommendation.

## Options considered, and the choice for each

1. **The syntax of a message in the translation files** (read and written by translators and
   agents, never by developers).
   - (a) MessageFormat 2, the current Unicode standard: longer, but it carries markup inside a
     sentence and several choices at once.
   - (b) ICU MessageFormat, the older syntax most tools use: shorter and widely known; markup
     inside a sentence and several choices at once are awkward.
   - Chosen: (a).
2. **Ids.** An id is generated from the English text (and its context note when there is one),
   8 characters long, and `Tr` takes an explicit id where one makes sense. Editing the English
   text makes a new id, so that sentence is translated again.
   - Chosen: yes, for now.
3. **A computed value inside a message**, such as `Total: {a + b}`.
   - (a) A build error that asks for a named value first, so that a translator always sees a
     name such as `{total}`.
   - (b) Allowed, and the translator sees a numbered `{0}`.
   - Chosen: (a).
4. **What `t` gives back.**
   - (a) A message value, turned into text where it is shown: text on screen follows a change of
     language by itself, and TSX and Rust work the same. `t.string` gives plain text at once
     where that is needed (a file name, a log line).
   - (b) A plain string: simpler, but text already on screen does not follow a change of
     language unless the app draws it again.
   - Chosen: (a).

## The decision, in the owner's words

"1a. 2. Yes for now. But let's see in use if that works or if we should find a way to generate
more stable IDs? And should the actual ID be a short hash maybe so that we don't end up with super
long IDs? 3a. 4a."

## Why

All four are the options the proposal recommended, and the owner took them without giving
further reasons. The proposal's reasons, which are the coordinator's and the proposing agent's
and not the owner's: the newer syntax handles a bold word or a link inside a sentence and two
plurals in one sentence without tricks; a named value is the only thing a translator can
understand; and a message value is what lets one design serve TSX and Rust and lets a language
change reach text that is already on screen.

On the owner's question about a short hash: the generated id is already that, 8 characters made
from a hash of the text and its context note, whatever the length of the sentence.

## What it costs, and what is accepted

- MessageFormat 2 is younger than ICU MessageFormat: fewer existing tools read it, and
  translators and agents know it less. We write our own parser and formatter either way (D95).
- A generated id changes when the English changes, even by a comma, and the sentence is then
  translated again in every language. The owner accepted this for now and wants it watched in
  use: whether ids should be made more stable is open, and is looked at again once real apps
  have gone through a few rounds of edits.
- A developer who writes an expression inside a message gets a build error and must name the
  value first.
- Code that needs a plain string must ask for one (`t.string`), and such a string does not
  follow a change of language.

## Refined 2026-12-22: an app's name

Stage 1 raised one question this record had not met: is an app's name translated? macOS translates the display names of its own apps and leaves other makers' names as they are.

The owner, answering task T170: "An app's name is a message: our own apps' names can be translated, as macOS does."

So a first-party app writes its name as a message. The other options put to the owner were a name fixed in every language, and deciding app by app later. The owner gave no reason beyond the answer. The rule is in `kit/docs/component-style.md`, "Text".

## Links

- Refines [D95](D095-localization-from-the-first-release-our-own.md); the goal is
  [D75](D075-localization-is-a-design-goal-of-the-app-framework.md) and
  [D154](D154-localization.md).
- The proposal and its build plan in stages: `kit/docs/proposals/localization.md`.
- Tasks: T165 (the choices), T170 (stage 1, the package, the transform and the first app).
