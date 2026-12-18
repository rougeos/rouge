---
id: T196
title: Canvas: a changed Rust example breaks the hot update until a restart
status: in-progress
owner: canvas agent
area: kit
created: 2026-12-18
updated: 2026-12-18T12:12Z
---

## Goal

A change to a Rust code example makes the running canvas report a build failure. Seen 2026-12-18 when stage 5 of T161 changed kit/crates/kit-macros/examples/cards.rs under the owner's running canvas: health went to ok: false with 'a saved file does not compile: crates/kit-macros/examples/cards.rs:27:19: Failed to parse source for import analysis because the content contains invalid JS syntax', and stayed so until the canvas was restarted (the file is read as text by the code examples' catalog; at start it loads fine). The hot update of a file read as text must not go through the script parser.

## Done when

- [ ] Saving a change to a .rs example under a running canvas updates the Styling example's Rust code and leaves health ok
- [ ] A check holds it

## Log

- 2026-12-18T12:12Z started
