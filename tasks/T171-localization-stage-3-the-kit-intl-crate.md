---
id: T171
title: Localization, stage 3: the kit-intl crate (messages, plurals, formats)
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-18
updated: 2026-12-23T19:27Z
parent: T165
---

## Goal

Stage 3 of the localization build plan (kit/docs/proposals/localization.md, section 9.2; D95): the crate that parses and formats messages, with no dependency on the renderer, so that the base system's services can use it too.

It can be built beside stage 1. Waits on the owner's choice of the message syntax (T165).

## Done when

- [ ] A crate kit-intl with no dependency on the renderer or the core's drawing:
  - MessageFormat 2 parse and format,
  - CLDR plural rules,
  - the formats on ICU4X (dates, times, numbers, lists, relative time, bytes, duration),
  - the catalog reader and its compact form,
  - the serialized message that crosses a process boundary
- [ ] Proven by unit tests, the standard's conformance tests that apply, and formats checked against ICU4X's own output;
  - the formatting data's size measured, compiled in and as one shared file, for the OS coordinator
- [ ] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T07:36Z Requirements added by the OS coordinator, now section 9.4 of the proposal: values are inert (plain text, bidi isolates, with a test);
  - a missing domain shows a generic line and is logged, English never crosses the boundary; English with no catalog on disk;
  - the formatting data as one shared file or compiled in, to settle with the OS coordinator.
- 2026-12-23T19:12Z assigned: t194-overlays
- 2026-12-23T19:13Z started
- 2026-12-23T19:27Z The plan is with the coordinator; no code yet.
  - The data can come from ICU4X's published crates as ordinary pinned inputs, nothing copied into the tree.
  - Measured on arm64 over an empty program: messages, plurals and numbers for every language 131 KB; every format compiled in 2.03 MB; every format read from one shared file 262 KB a program and a file of 1.01 MB (201 KB for sixteen languages). x86_64 is not measured.
  - Step 1 is messages, plurals, numbers, catalogs and the serialized message: what T172 can use.
  - Waiting for the coordinator on four questions: one way for the formats' data, when a value is isolated, MF2's conformance files, one crate that is Apache-2.0 only.
