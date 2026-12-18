---
id: T148
title: Canvas: a page of code examples for the components, in TSX and Rust, with syntax coloring
status: in-progress
owner: code examples agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:36Z
---

## Goal

The owner, 2026-12-18: "As part of the canvas: let's also add a page with code examples for components, so that I can provide feedback on the dev-X. With syntax coloring. In both TS and Rust." A page in the canvas that shows, for the components a developer uses most, the code that makes them: the TSX and the Rust side by side, colored, next to the live result, so that the owner can read the developer experience and say what should change.

## Done when

- [ ] A canvas page (or a small group of pages) with code examples for a representative set: a button and its variants, a text field with its state, a select, a menu with shortcuts, a switch and a checkbox, a table with rows from data, a sidebar, a window with a toolbar, a dialog, styling with our styled components and classes, and one small whole app; each in TSX and in Rust, beside the live component
- [ ] The examples cannot drift from the truth: the TSX shown is the source of the live example on the page (read from the file, not retyped), and the Rust shown is compiled and type-checked by the workflow (and run where the Rust interface can run today); where one language cannot yet say what the other can, the page says so plainly instead of hiding it
- [ ] Syntax coloring for TSX and Rust in light and dark from our own tokens, in the monospace font, selectable and copyable, with no entrance animation; how it is done (a tokenizer of ours or a dependency, its licence and size) stated; a reusable code view component if the library lacks one
- [ ] A written note for the owner beside the page: the places where the developer experience is awkward today in each language, found while writing the examples, as a list
- [ ] The workflow run read by the coordinator; landed on main; looked at in pictures from the Mac's renderer

## Log

- 2026-12-18T05:36Z started
