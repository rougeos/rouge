---
id: T158
title: Messages: the search field at the large size
status: done
owner: apps restyle agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:16Z
---

## Goal

The owner, 2026-12-18: "Messages: use the large textbox for search."

## Done when

- [x] The search field in the Messages prototype's sidebar is the large size of the search field (the component's own large size, not a one-off height);
  - the list below starts where the taller field ends, and nothing else in the window changes
- [x] A picture check holds the field's height at the large control size; light and dark; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T06:49Z started
- 2026-12-18T06:56Z SearchField already has the size prop; Messages' search field is now size="large" (28 pt, was 24);
  - the list starts below it, and T153's compose button keeps its centre on the lights' line and its end at the field's end (behaviour checks pass).
  - New picture check in window-layout.mjs: <window>.search-large, the field 28 tall in both layouts of the Messages compare entry, light and dark (34 PASS per scale).
  - One check measured the old layout: messages.field-grows used the search field's height as its reference for a regular text input; it now uses the regular height (24) directly.
  - Local, Linux build machine: prototypes behaviour 155 PASS 0 FAIL; picture checks at scales 1 and 2 pass (checks.mjs, window-layout 34, blur 32 light and dark).
  - Run locally rather than on the remote machine, since the remote works only on pushed branches.
  - Committed locally (f3? see next entry), not pushed: T153's run passed first, so per the coordinator T158 goes on kit/t158 from main after T153 lands.
  - Pictures in build/t158/after (before: build/t158/before).
- 2026-12-18T06:57Z The local commit is a7cdbc7 (on a local branch, on top of T153's d7e678b); it will be cherry-picked onto kit/t158 from main once T153 lands.
- 2026-12-18T06:57Z T153 landed (0a59ed9). Cherry-picked onto kit/t158 from origin/main (clean): 99ba553, signed; pushed once.
- 2026-12-18T07:12Z Run 50244194724 on 99ba553 (kit/t158): every arm64 job passed, and x86_64 too except conformance still running when read (x86_64 reports without failing a run).
  - T163 follows on the same branch as a further commit, as the coordinator asked.
- 2026-12-18T07:30Z Run 50246481651 on cb0248d (kit/t158: T158 + T163) passed: every arm64 job (behaviour shards, pictures, conformance, unit) and the macOS build;
  - x86_64 pictures, unit and behaviour-1 passed, its conformance and behaviour shards 2 and 3 still running when read (x86_64 does not decide a run). Ready for the coordinator; not marked done.
- 2026-12-18T07:32Z Landed on main as fd609036 with T163 (signed) on run 50246481651, read by the coordinator (arm64 and macOS green).
  - Rendered from main on the Mac's GPU renderer and looked at in dark: the search field is the large one.
- 2026-12-18T08:16Z checked: The search field in the Messages prototype's sidebar is the large size of the search field (the component's own large size, not a one-off height);
  - the list below starts where the taller field ends, and nothing else in the window changes
- 2026-12-18T08:16Z checked: A picture check holds the field's height at the large control size; light and dark; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
- 2026-12-18T08:16Z done

## Result

On main (fd609036). Messages' search field is the large size. Main's run 50251534595 on b9b31acd passed (arm64 and macOS; the x86_64 build too; x86_64 tests did not run there, see T152).

Looked at on the Mac's GPU renderer in dark.
