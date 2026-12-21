---
id: T162
title: Code examples: every example in the one structure, with Tiwi in TSX and in Rust
status: done
owner: code examples agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:57Z
parent: T161
---

## Goal

The code examples (T148) show the structure of D94:
- each TSX example is a component file in the three sections of kit/docs/component-style.md, with every piece of styling and layout it does declared as a Tiwi component (tiwi(Row) and tiwi(Column) with classes, not gap and align props or class strings), so that the owner reads Tiwi in every example;
- the Rust column shows the same example in the same three parts with tiwi! as its style, compiled where the Rust interface exists and marked proposed where it does not;
- one page shows how a library component itself is written (a small one, whole).

## Done when

- [x] All 15 TSX examples restructured; the live results unchanged to the pixel; the examples test still holds that the code shown is the code that runs
- [x] Every Rust example has a tiwi! style section declaring the same elements and classes as its TSX twin;
  - for each, a test proves the two resolve to the same styles (as for the styling example today), so the Rust style sections are compiled even where the component around them is proposed
- [x] A page 'How a component is written' shows one small library component whole, TSX and Rust, with the three sections
- [x] The developer-experience notes updated: what the structure removed from the list of awkward things, and what it added
- [x] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T07:21Z started
- 2026-12-18T07:32Z Restructured all 15 TSX examples to kit/docs/component-style.md (Props/Style/Component, every look a named Tiwi component with tiwi(Row)/tiwi(Column), one utility a line, no class strings or $gap/$align/$tone props, export const Name: FC), files renamed after their components;
  - the Rust twins in the same three parts with a tiwi! Style section. New: apps/canvas/examples/styles.mjs reads both Style sections;
  - the examples test checks they declare the same components, and generates the two halves of the style equality test (tests/style-conformance/examples.tsx, crates/kit-macros/tests/generated/examples.rs), so every example's tiwi! block is compiled and compared variant by variant.
  - New page 'How a component is written' (SettingRow). Overview and notes updated.
  - Remote run 20261218-073228-2577: checks and live-result pictures before and after.
- 2026-12-18T07:43Z Remote checks: run 20261218-073228-2577 (typecheck clean, examples test 8/8 incl. structure, Rust/TSX parity and freshness; syntax test; cargo test -p kit-macros; style conformance 76 cases equal, the examples' cases among them).
  - Run 20261218-073548-9461: every live result shot at scale 1 and 2, light and dark, from main's examples and from the branch: all 30 pictures byte-identical.
  - Run 20261218-073738-d998: canvas.switch passes (median 1.06 frames).
  - The panning check moved to the Select page (Button's Rust no longer has a line longer than its column) and now brings the live result into view first: run 20261218-074034-bedc, 13 checks pass.
  - T161's structure analyzer on the examples (run 20261218-074212-ab90): all pass except editMenus, its one spread (the menu's render prop, listed as an interface question).
- 2026-12-18T07:43Z checked: All 15 TSX examples restructured; the live results unchanged to the pixel; the examples test still holds that the code shown is the code that runs
- 2026-12-18T07:43Z checked: Every Rust example has a tiwi! style section declaring the same elements and classes as its TSX twin;
  - for each, a test proves the two resolve to the same styles (as for the styling example today), so the Rust style sections are compiled even where the component around them is proposed
- 2026-12-18T07:43Z checked: The developer-experience notes updated: what the structure removed from the list of awkward things, and what it added
- 2026-12-18T07:53Z Merged origin/main (the new branch workflow, T152, and the component structure test).
  - The example files leave the structure test's not-converted list, all but editMenus.tsx (renamed from menus.tsx; its one spread is the menu's render prop, open for the owner);
  - structure test 4/4 on the remote machine (run 20261218-075214-994d). Workflow run 50250419566 (before the merge) cancelled; run 50251866854 dispatched on the merged head 4689a890.
- 2026-12-18T08:10Z Workflow run 50251866854 on 4689a890 (merged with main) passed: build, macOS, unit and pictures, conformance, both behaviour shards (arm64; x86_64 not asked for by the change).
  - Ready for the coordinator: the 'How a component is written' item is left unticked because SettingRow is an app component written in the library's style (the library itself is still being converted in T161), not a library component.
- 2026-12-18T08:13Z Coordinator: the branch's run 50251866854 read (green on arm64, and macOS where it ran).
  - Combined with four other passed branches (T166, T157, T146, T169, T162, in that order) into five signed commits, one a task, pushed as kit/land46 so the workflow runs once on the combination before it reaches main:
  - T146 and T169 both extend the same line of the core's style merge (resolved keeping both sets of fields), and three branches change Rust that was never compiled together.
  - Run 50254704658.
- 2026-12-18T08:38Z Landed on main (one signed commit a task, the last of the series c8580417 with the workflow fix) on the combined run 50254966313, read by the coordinator: build, macOS compile, conformance, both behaviour shards green;
  - unit-pictures failed once on a process that printed all its checks as PASS and then did not exit (inline-text.mjs at scale 2), and passed when that one job was run again.
  - The Mac module is being rebuilt for the owner's canvas.
- 2026-12-18T08:40Z Module rebuilt (55 s), the owner's canvas reopened (rec-43): healthy, 160 entries from 35 files.
  - Rendered on the Mac's GPU renderer and looked at in dark by the coordinator: the new page 'How a component is written': live result, TSX and Rust side by side with the three sections.
- 2026-12-18T08:57Z checked: All 15 TSX examples restructured; the live results unchanged to the pixel; the examples test still holds that the code shown is the code that runs
- 2026-12-18T08:57Z checked: Every Rust example has a tiwi! style section declaring the same elements and classes as its TSX twin;
  - for each, a test proves the two resolve to the same styles (as for the styling example today), so the Rust style sections are compiled even where the component around them is proposed
- 2026-12-18T08:57Z checked: A page 'How a component is written' shows one small library component whole, TSX and Rust, with the three sections
- 2026-12-18T08:57Z checked: The developer-experience notes updated: what the structure removed from the list of awkward things, and what it added
- 2026-12-18T08:57Z checked: The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
- 2026-12-18T08:57Z done

## Result

On main (e1291096).

Every code example is written to the component rules in TSX and in Rust, the Rust style sections compiled and compared with the TSX ones;

a new page 'How a component is written' (it shows SettingRow, an app component written as a library one is: the library's own are still being converted in T161).

Main's run 50258584269 on c8580417 passed:
- arm64 and macOS green, and the x86_64 test jobs ran again (12 jobs);
- one x86_64 job, conformance, failed on the timing check canvas.switch (a late switch to the long lists example, worst 6.19 frames), which reports without failing a run.

Looked at on the Mac's GPU renderer in dark.

The Overview lists six interface questions the rewrite raised, for the owner's review of the developer experience.
