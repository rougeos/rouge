---
id: T2293
title: Copy and paste: a paste in an app's second window once put nothing in
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T04:13Z
---

## Goal

In one run of the framework's checks (2026-12-28, arm64), a text copied in one window of an app was not there when it was pasted from the menu in the app's other window. It has been seen once.

The check copies and clicks the other window at once, with no pause between. Twenty-four further rounds on the same tree and twenty-four on `main` were green, so nothing says that a change of that day caused it.

One place to look first: the compositor takes a copy only from the app that has the keyboard. If nobody has it for a moment while it goes from one window to the other, a copy that arrives then may be passed over without a word. That is a guess.

## Done when

- [ ] The cause is known, or the check says enough at its next failure to find it: what the copy was at the moment of the paste, and whether the paste was asked for
- [ ] A person's copy in one window of an app is never lost when they click the app's other window right after it, shown by a check that copies and clicks without a pause
