---
id: T169
title: Inline runs in a text element: a bold word, a link, an icon inside a sentence
status: done
owner: inline text agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:57Z
---

## Goal

A text element today holds one string.

Localization (D95) needs a sentence with elements inside it: a bold word, a link, an inline icon ("Press Return to save, or read the help."), and it is needed without localization too (spec 13 lists rich text among the gaps to close).

The owner, 2026-12-18: "I want to have localization from day one of release, so building and integrating the custom framework will be key."

This is the one renderer capability the localization proposal depends on (kit/docs/proposals/localization.md, sections 3.3 and 6.5), so it starts first.

## Done when

- [x] A short design, read by the coordinator before the wide build:
  - what a developer writes in TSX and in Rust (a text element inside a text element is an inline run), which styles a run may carry, how a run is pressed and focused (a link),
  - how an inline icon sits on the line, how it wraps, truncates and is selected, what the accessibility tree says, and what the protocol and the core carry;
  - nothing specific to the renderer outside the backend crate
- [x] Built: styled runs (weight, color, size, underline, italic) inside one paragraph that wraps and truncates as one text; a pressable run with the keyboard and a focus ring;
  - an inline icon; in light and dark, at scale 1 and 2, on the software painter and the GPU painter
- [x] Shaped so that localization can use it: the runs of a sentence can be given as slots whose words are filled in and reordered without a new render from React (the proposal's section 6.5), or it is said plainly why not and what the fallback costs
- [x] A canvas entry that shows it, checks for layout, pictures, pressing and the accessibility tree, the docs updated; written to kit/docs/component-style.md
- [x] The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer

## Log

- 2026-12-18T07:29Z started
- 2026-12-18T07:35Z Design note written (kit/docs/proposals/inline-text.md) and sent to the coordinator: the renderer at the pin has styled ranges, links and inline elements, so no fork patch is needed for v1;
  - runs are nodes, the core flattens a paragraph, slots and arrangements for localization. Building styled runs next.
- 2026-12-18T07:35Z checked: A short design, read by the coordinator before the wide build:
  - what a developer writes in TSX and in Rust (a text element inside a text element is an inline run), which styles a run may carry, how a run is pressed and focused (a link),
  - how an inline icon sits on the line, how it wraps, truncates and is selected, what the accessibility tree says, and what the protocol and the core carry;
  - nothing specific to the renderer outside the backend crate
- 2026-12-18T07:35Z Correction: the first Done-when item was ticked by mistake; it holds only once the coordinator has read the design (the tool has no untick).
- 2026-12-18T07:39Z Core: paragraph.rs flattens a text with runs (stretches, pressable runs, icons), drops a run's box properties with a warning naming property and source, and builds from an arrangement of slots (reorder, a dropped slot, a slot with no run: its words drawn plainly).
  - 12 unit tests pass in the build machine. underline/no-underline mapped in both resolvers (ul).
- 2026-12-18T07:48Z Coordinator's answers taken in: no hover change on a link (compare knob linkHover in the entry), focus ring 2 pt off the glyphs recorded, Rust via t! noted.
  - Built: backend paragraph (spans, links, inline icons), Link (link.tsx), entry 'Text: inline runs', behaviour part inline-text, picture check inline-text.mjs, docs.
  - Local checks in the build machine: tsc clean, style and components unit tests (structure test included) pass, style conformance 695/695 lines match.
  - Remote run 20261218-074529-35dc queued behind others; addon building locally meanwhile.
- 2026-12-18T07:54Z Pushed 6f597e16 (main merged; inline-text in behaviour shard 2): workflow run 50251863825.
  - Build machine: tsc, unit (structure included), conformance 695/695, core 16, behaviour inline-text 15 PASS, picture check inline-text.mjs pass at scales 1 and 2. Pictures in the worktree's build/t169/pictures.
- 2026-12-18T08:10Z Workflow run 50251863825 passed (arm64: build, unit-pictures, conformance, behaviour 1 and 2; macOS compile). Step 2 is complete on kit/t169 at 6f597e16; it is the coordinator's to review and land.
- 2026-12-18T08:13Z Coordinator: the branch's run 50251863825 read (green on arm64, and macOS where it ran).
  - Combined with four other passed branches (T166, T157, T146, T169, T162, in that order) into five signed commits, one a task, pushed as kit/land46 so the workflow runs once on the combination before it reaches main:
  - T146 and T169 both extend the same line of the core's style merge (resolved keeping both sets of fields), and three branches change Rust that was never compiled together.
  - Run 50254704658.
- 2026-12-18T08:31Z Coordinator: the combined run 50254966313 failed one job, unit-pictures: 'did not end within 60 s: node packages/components/test/inline-text.mjs … scale-2 2'.
  - Read in the log: the script printed all nine of its checks as PASS within 0.1 s, then the process did not exit for 60 s and was stopped by the time limit.
  - The same script, byte for byte, ended at once at scale 1 in the same job and at both scales in the branch's own run (50251863825). Nothing in it is asynchronous.
  - Treated as a process that hung on exit until shown otherwise: the failed job is run again, once.
- 2026-12-18T08:38Z Landed on main (one signed commit a task, the last of the series c8580417 with the workflow fix) on the combined run 50254966313, read by the coordinator: build, macOS compile, conformance, both behaviour shards green;
  - unit-pictures failed once on a process that printed all its checks as PASS and then did not exit (inline-text.mjs at scale 2), and passed when that one job was run again.
  - The Mac module is being rebuilt for the owner's canvas.
- 2026-12-18T08:40Z Module rebuilt (55 s), the owner's canvas reopened (rec-43): healthy, 160 entries from 35 files.
  - Rendered on the Mac's GPU renderer and looked at in dark by the coordinator: the entry: wrapping at three widths, truncation, the clamp, the ring around each line of a wrapped link, pressed and disabled.
  - Seen: in the clamped case the underline runs under the space after 'read' at the line's end (to check against what a browser draws).
- 2026-12-18T08:57Z checked: A short design, read by the coordinator before the wide build:
  - what a developer writes in TSX and in Rust (a text element inside a text element is an inline run), which styles a run may carry, how a run is pressed and focused (a link),
  - how an inline icon sits on the line, how it wraps, truncates and is selected, what the accessibility tree says, and what the protocol and the core carry;
  - nothing specific to the renderer outside the backend crate
- 2026-12-18T08:57Z checked: Built: styled runs (weight, color, size, underline, italic) inside one paragraph that wraps and truncates as one text; a pressable run with the keyboard and a focus ring;
  - an inline icon; in light and dark, at scale 1 and 2, on the software painter and the GPU painter
- 2026-12-18T08:57Z checked: Shaped so that localization can use it: the runs of a sentence can be given as slots whose words are filled in and reordered without a new render from React (the proposal's section 6.5), or it is said plainly why not and what the fallback costs
- 2026-12-18T08:57Z checked: A canvas entry that shows it, checks for layout, pictures, pressing and the accessibility tree, the docs updated; written to kit/docs/component-style.md
- 2026-12-18T08:57Z checked: The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer
- 2026-12-18T08:57Z done

## Result

On main (f9c24145). Runs inside a text, slots the core can rearrange for localization, and the Link component with no hover look.

Main's run 50258584269 on c8580417 passed:
- arm64 and macOS green, and the x86_64 test jobs ran again (12 jobs);
- one x86_64 job, conformance, failed on the timing check canvas.switch (a late switch to the long lists example, worst 6.19 frames), which reports without failing a run.

Looked at on the Mac's GPU renderer in dark.

Open:
- the owner's choice on a hover look (knob in the entry);
- a background behind words (inline code) needs a renderer change;
- the underline under a line's trailing space to check;
- a build-time check for styles a run cannot take.
