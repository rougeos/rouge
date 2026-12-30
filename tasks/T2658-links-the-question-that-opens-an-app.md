---
id: T2658
title: Links: the question that opens an app from a web page
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T22:27Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2596
preview: canvas kit/t2658-link-look: Link question A: said under the title; Link question B: a line at the foot; Link question: three apps; Link question: an app with no name; Link question: one cannot be chosen; Link question: the only app cannot be chosen; Link question: long everything; Link question: twelve apps
---

## Goal

When a web page wants to open an app, such as after signing in, the desktop asks the person once for that kind of link. This is the look of that question, for one app and for several, designed with the owner.

## Choice

When a website wants to open an app, which card should ask you? Open Preview on this task shows both, and the cases with several apps, long names and an app that can't be opened.

- A says under the title who asks and what a yes changes from now on.
- B shows the app first and says the same in a line above the buttons.

In both, pressing Return does not answer when there is one app: a yes is remembered, and the link can hold a sign-in, so a Return typed for the web page should not open anything. Because of that, Open is drawn as a plain button for now. Say so if you want it to stand out.

1. A: said under the title
2. B: a line above the buttons

Lean: 1

## Thread

- 2026-12-29T22:27Z agent, iteration 1: In "twelve apps" the list now scrolls inside its own box and ends with the same space above the buttons as the shorter lists.

## Done when

- [ ] The owner has said that the design is right
- [ ] The question holds everything that desktop/portal/docs/app-links.md asks of it, each with a check
- [ ] Heard with the screen reader and used by the keyboard alone

## Log

- 2026-12-29T22:21Z Begun with the look alone: an entry in the canvas with one app, several apps, an app with no name of its own, long names, and one that cannot be chosen. Nothing opens a link before the design is settled and both outside readings are done.
- 2026-12-29T22:23Z Began the card in its own branch: a library dialog like the disk and memory questions, the app's name, source and id in a row, and a choosable list for several apps.
- 2026-12-29T22:24Z preview: canvas kit/t2658-link-question: Link question A: said under the title; Link question B: a line at the foot; Link question: three apps; Link question: an app with no name; Link question: one cannot be chosen; Link question: the only app cannot be chosen; Link question: long everything; Link question: twelve apps
- 2026-12-29T22:24Z The look is up for the coordinator to see: eight canvas entries on kit/t2658-link-question at 2d202cbf8e, signed and pushed, with the preview named.
  - Each entry draws in light and dark and the type check passes.
  - Open Preview would first have to build the Mac native module: this line's Rust has no module kept yet. 'kit/tests/tools/ci module --branch kit/t2658-link-question' would make one on a hosted Mac (not run here).
  - Pictures were drawn with the nearest kept module. The other languages' texts are not filled in yet.
- 2026-12-29T22:26Z preview: canvas kit/t2658-link-look: Link question A: said under the title; Link question B: a line at the foot; Link question: three apps; Link question: an app with no name; Link question: one cannot be chosen; Link question: the only app cannot be chosen; Link question: long everything; Link question: twelve apps
- 2026-12-29T22:26Z After the coordinator's look: new words, lines that fill, a plain reason for an app that cannot be chosen, and no button takes Return until an app of several is chosen.
  - With one app Open is now drawn as a plain button: the library dialog has no main look without Return.
  - The look is on kit/t2658-link-look, from main, and the preview points there. A Mac module that matches it is already in the worktree.
- 2026-12-29T22:27Z asked: When a website wants to open an app, which card should ask you? Open Preview on this task shows both, and the cases with several apps, long names and an app that can't be opened. - A says under the title who asks and what a yes changes from now on. - B shows the app first and says the same in a line above the buttons. In both, pressing Return does not answer when there is one app: a yes is remembered, and the link can hold a sign-in, so a Return typed for the web page should not open anything. Because of that, Open is drawn as a plain button for now. Say so if you want it to stand out. (1: A: said under the title; 2: B: a line above the buttons)
