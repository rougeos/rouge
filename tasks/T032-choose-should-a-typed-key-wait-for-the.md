---
id: T032
title: Choose: should a typed key wait for the app before it is drawn
status: done
owner: kit coordinator
area: kit
created: 2026-12-16
updated: 2026-12-17T01:49Z
parent: T023
---

## Goal

Today a typed key is drawn one frame before the app's own state has it; during a 500 ms handler the field shows keys almost half a second before the app has them. (Q87; D70, D76)

**Where to look:** nothing to look at; the measurements are in `kit/docs/threads.md`.


## Choice

Should a typed key wait for the app before it is drawn? (Q87)

1. Leave it: a key is drawn one frame before the app's state has it
2. Wait for the app, with a limit of a few milliseconds: every key 2 to 8 ms later when the app is idle; a busy app still shows keys once the limit passes
3. Wait with no limit: always consistent, but typing freezes while the app is busy

Lean: 2

## Answer

- 2026-12-17T01:48Z wrote: Could text inputs have a controlled and non-controlled mode to choose that behavior depending on the situation? There are cases where we might want app logic to run sync so that it prevents some characters, but in the default case like a large textbox for a messaging app, we want to be as responsive as possible.

## Log

- 2026-12-16T23:33Z blocked: waiting for the owner's choice
- 2026-12-17T01:01Z choice: Should a typed key wait for the app before it is drawn? (Q87)
- 2026-12-17T01:48Z answered: Could text inputs have a controlled and non-controlled mode to choose that behavior depending on the situation?
  - There are cases where we might want app logic to run sync so that it prevents some characters, but in the default case like a large textbox for a messaging app, we want to be as responsive as possible.
- 2026-12-17T01:49Z done

## Result

The owner: two modes rather than one rule. Drawn at once by default; a field can opt into the app answering first. Recorded in D76 (refinement); the design note and the build are T049.
