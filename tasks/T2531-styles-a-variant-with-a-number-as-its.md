---
id: T2531
title: Styles: a variant with a number as its key is ignored without a word
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T06:12Z
parent: T1602
---

## Goal

A style's variant may be written with a number as its key, as `$clamp={2}` with `2: ...`. Today it is ignored, and nothing says so.

Found while lines of equal length were built (T1602). Whoever writes it sees only that the look does not change.

## Done when

- [ ] A variant whose key is a number works as one with a name does, or is refused with a message where the style is written
- [ ] A test of the style crate and of the JavaScript side is red without the repair

## Log

- 2026-12-29T04:21Z started
- 2026-12-29T04:22Z Cause: a value of a group is looked up by name, so the number 2 finds nothing under the name "2", and nothing says so.
  - Chosen: refused where it is written, with a message that asks for a word. The vendored library and its types stay as they are, and Rust's macro takes names alone too; it refused a number already, without saying what to write.
  - On kit/t2531-number-keys (690b716c9b, on kit/joint-69): a test on each side, the rule in component-style.md, a change note. No component or app of ours has such a key.
  - Running: gh-52448172558 (arm64), the two tests, the types, the components' tests, and both tests again without the repair.
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T06:08Z In the desktop's 70th build (kit/joint-70). Nothing is asked of its author; it waits for that build's whole runs.
- 2026-12-29T06:12Z assigned: kit-coordinator
