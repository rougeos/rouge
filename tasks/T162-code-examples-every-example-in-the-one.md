---
id: T162
title: Code examples: every example in the one structure, with Tiwi in TSX and in Rust
status: in-progress
owner: code examples agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:32Z
parent: T161
---

## Goal

The code examples (T148) show the structure of D94: each TSX example is a component file in the three sections of kit/docs/component-style.md, with every piece of styling and layout it does declared as a Tiwi component (tiwi(Row) and tiwi(Column) with classes, not gap and align props or class strings), so that the owner reads Tiwi in every example; the Rust column shows the same example in the same three parts with tiwi! as its style, compiled where the Rust interface exists and marked proposed where it does not; one page shows how a library component itself is written (a small one, whole).

## Done when

- [ ] All 15 TSX examples restructured; the live results unchanged to the pixel; the examples test still holds that the code shown is the code that runs
- [ ] Every Rust example has a tiwi! style section declaring the same elements and classes as its TSX twin; for each, a test proves the two resolve to the same styles (as for the styling example today), so the Rust style sections are compiled even where the component around them is proposed
- [ ] A page 'How a component is written' shows one small library component whole, TSX and Rust, with the three sections
- [ ] The developer-experience notes updated: what the structure removed from the list of awkward things, and what it added
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T07:21Z started
- 2026-12-18T07:32Z Restructured all 15 TSX examples to kit/docs/component-style.md (Props/Style/Component, every look a named Tiwi component with tiwi(Row)/tiwi(Column), one utility a line, no class strings or $gap/$align/$tone props, export const Name: FC), files renamed after their components; the Rust twins in the same three parts with a tiwi! Style section. New: apps/canvas/examples/styles.mjs reads both Style sections; the examples test checks they declare the same components, and generates the two halves of the style equality test (tests/style-conformance/examples.tsx, crates/kit-macros/tests/generated/examples.rs), so every example's tiwi! block is compiled and compared variant by variant. New page 'How a component is written' (SettingRow). Overview and notes updated. Remote run 20261218-073228-2577: checks and live-result pictures before and after.
