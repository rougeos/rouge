---
id: T1658
title: Web view: what a developer writes, and all it has to do
status: done
owner: t1658-web-component
area: kit
created: 2026-12-26
updated: 2026-12-26T14:32Z
parent: T1656
---

## Goal

The web view is to be a standard component like any other: a sign-in page in an app, a help page, and each tab of our browser.

A first proof has seven props and draws pages on macOS (kit/docs/web-view.md). This task finds what the whole component is, before anything more is built.

It names nothing of the engine: the engine under it can change without an app noticing.

## Done when

- [x] A page gives the component as a developer writes it, in TypeScript and in Rust, with an example each for a sign-in page, a help page and a browser's tab
- [x] Every part a browser and an ordinary app need is in one table: what the first proof does, what is missing, and which side does it (the engine, the framework, the app)
- [x] What other systems' web views offer is compared from their public documentation, with sources
- [x] The questions that are the owner's are listed, each with a recommendation

## Log

- 2026-12-26T13:15Z assigned: t1658-web-component
- 2026-12-26T13:15Z started
- 2026-12-26T13:19Z Page written and pushed on kit/t1658-web-component: kit/docs/proposals/web-view-component.md.
  - TypeScript and Rust forms; sign-in, help and browser tab examples; table of what a page can ask; comparison with sources; four owner questions.
  - Outside providers' sign-in should use the person's browser (RFC 8252, Google's block), not a web view.
  - Nothing built or run. Asked t1659 and t1660 where we touch and used their answers.
- 2026-12-26T13:19Z checked: A page gives the component as a developer writes it, in TypeScript and in Rust, with an example each for a sign-in page, a help page and a browser's tab
- 2026-12-26T13:19Z checked: Every part a browser and an ordinary app need is in one table: what the first proof does, what is missing, and which side does it (the engine, the framework, the app)
- 2026-12-26T13:19Z checked: What other systems' web views offer is compared from their public documentation, with sources
- 2026-12-26T13:19Z checked: The questions that are the owner's are listed, each with a recommendation
- 2026-12-26T13:23Z Coordinator's five changes made, b59dc1280.
- 2026-12-26T14:32Z done

## Result

The page is on main in fd232c3db: kit/docs/proposals/web-view-component.md. A page is an object that a view shows, everything a page asks is a question in its state, and everything starts refused.
- Its questions for the owner are in T1656.
