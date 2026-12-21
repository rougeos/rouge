---
id: T148
title: Canvas: a page of code examples for the components, in TSX and Rust, with syntax coloring
status: done
owner: code examples agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:32Z
---

## Goal

The owner, 2026-12-18: "As part of the canvas: let's also add a page with code examples for components, so that I can provide feedback on the dev-X. With syntax coloring. In both TS and Rust."

A page in the canvas that shows, for the components a developer uses most, the code that makes them: the TSX and the Rust side by side, colored, next to the live result, so that the owner can read the developer experience and say what should change.

## Done when

- [x] A canvas page (or a small group of pages) with code examples for a representative set:
  - a button and its variants, a text field with its state, a select, a menu with shortcuts, a switch and a checkbox, a table with rows from data, a sidebar, a window with a toolbar, a dialog, styling with our styled components and classes, and one small whole app;
  - each in TSX and in Rust, beside the live component
- [x] The examples cannot drift from the truth: the TSX shown is the source of the live example on the page (read from the file, not retyped), and the Rust shown is compiled and type-checked by the workflow (and run where the Rust interface can run today);
  - where one language cannot yet say what the other can, the page says so plainly instead of hiding it
- [x] Syntax coloring for TSX and Rust in light and dark from our own tokens, in the monospace font, selectable and copyable, with no entrance animation;
  - how it is done (a tokenizer of ours or a dependency, its licence and size) stated; a reusable code view component if the library lacks one
- [x] A written note for the owner beside the page: the places where the developer experience is awkward today in each language, found while writing the examples, as a list
- [x] The workflow run read by the coordinator; landed on main; looked at in pictures from the Mac's renderer

## Log

- 2026-12-18T05:36Z started
- 2026-12-18T05:37Z Plan sent to the coordinator: CodeView in the component library;
  - examples in apps/canvas/examples as their own files, source text through a build-time ?raw import (Vite natively, a small esbuild plugin in the snapshot bundler);
  - Rust today is tiwi! only (crates/kit is a README), so most Rust columns say what is missing; own tokenizer for TSX and Rust.
- 2026-12-18T05:38Z What the Rust interface is today: styles through tiwi! only (styled components with variants, and icon styles), resolved at compile time into the core's style values;
  - no elements, components, state, events, windows, menus, queries or a way to run a Rust app (crates/kit is a README).
  - The page's Rust column therefore has three labeled states: 'Rust, compiled' (styling), 'Rust, proposed (not built)' (spec 13's design written out, not compiled), and 'Not designed'.
- 2026-12-18T05:38Z The agent's plan, accepted by the coordinator: a code view component with our own small tokenizer for TSX and Rust;
  - the examples in their own folder, one file each, their text read from the file at build time;
  - one page per topic. Found while planning: the Rust interface today is styles only (the tiwi! macro); there are no Rust elements, components, state, events, windows or a way to run a Rust app.
  - So the Rust side of each example is labeled as one of three things: compiled (styling), proposed and not built (the design in spec 13 written out for that example, with every choice the spec does not make listed in the notes), or not designed.
  - Told to the owner.
- 2026-12-18T05:53Z Pushed kit/t148 b4e23482: CodeView and tokenizer, syntax tokens, 15 example pages, compiled Rust styling example with a parity test, proposed Rust files, picture check.
  - Running the unit checks on the remote machine; the workflow runs meanwhile.
- 2026-12-18T06:12Z Workflow run 50236262439 (e597c792): all arm64 jobs green but conformance: canvas.switch failed, the Table and lists page took 131 ms (7.9 frames, budget 6) on first visit, 3429 ops, 62 ms of React render.
  - Fixed: code view runs are plain text elements with whole class strings instead of a styled component per run, and the table and the long list are on pages of their own.
  - Pushed 'code view runs as plain text elements'.
- 2026-12-18T06:15Z Merged origin/main (the T145 cleanup, T142 shadow tokens; one conflict in snapshots.sh, both checks kept) and pushed f4e0824a.
  - On the remote machine, aa486596: canvas.switch PASS, the slowest example page 40 ms (was 131 ms on the runner; React render halved).
  - Pictures of run 50236262439 read: pages render in light and dark, the small app's live query works.
- 2026-12-18T06:32Z Workflow run 50238515923 on f4e0824a (main merged): every job passed on arm64 and x86_64 (unit with the tokenizer, examples and style parity tests; pictures with code-view.mjs; conformance with canvas.switch).
  - Pictures of the 16 pages and the code view entries, light and dark at scale 2, in the worktree's build/t148/pages. Done from my side; for the coordinator to review and land.
- 2026-12-18T06:32Z checked: A canvas page (or a small group of pages) with code examples for a representative set:
  - a button and its variants, a text field with its state, a select, a menu with shortcuts, a switch and a checkbox, a table with rows from data, a sidebar, a window with a toolbar, a dialog, styling with our styled components and classes, and one small whole app;
  - each in TSX and in Rust, beside the live component
- 2026-12-18T06:32Z checked: The examples cannot drift from the truth: the TSX shown is the source of the live example on the page (read from the file, not retyped), and the Rust shown is compiled and type-checked by the workflow (and run where the Rust interface can run today);
  - where one language cannot yet say what the other can, the page says so plainly instead of hiding it
- 2026-12-18T06:32Z checked: Syntax coloring for TSX and Rust in light and dark from our own tokens, in the monospace font, selectable and copyable, with no entrance animation;
  - how it is done (a tokenizer of ours or a dependency, its licence and size) stated; a reusable code view component if the library lacks one
- 2026-12-18T06:32Z checked: A written note for the owner beside the page: the places where the developer experience is awkward today in each language, found while writing the examples, as a list
- 2026-12-18T06:37Z Landed on main as 32e7125a (signed); run 50238515923 on the branch read by the coordinator, 16 of 16 jobs.
  - One conflict with a landing made since (two added lines in the pictures script) resolved by the coordinator keeping both; every other file equals the tested one.
  - The Button page's picture looked at: live result, the TSX from its file, the Rust column badged as proposed. The owner's canvas restarted for the new pages.
- 2026-12-18T07:32Z checked: The workflow run read by the coordinator; landed on main; looked at in pictures from the Mac's renderer
- 2026-12-18T07:32Z done

## Result

Landed as 32e7125a; main's run 50244869252 passed (every job, both architectures and macOS), read by the coordinator. Sixteen pages rendered on the Mac's renderer at landing.

The pages could not be panned (fixed in T159) and do not yet follow the component structure (T162).
