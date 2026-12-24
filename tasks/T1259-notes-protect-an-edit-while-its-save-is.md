---
id: T1259
title: Notes — Protect an edit while its save is still running
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:45Z
parent: T978
---

## Goal

A native Quit can arrive during a save. Apply the T1251 finding to the actual Notes controller from T978. Retain the rejected draft without a gap in protection. Clear a successful edit promptly without clearing any other draft.
Keep the work private pending T496. Add no UI, persistence or new platform interface. T1257 covers the separate Linux cost.

## Done when

- [ ] Check Quit during a delayed save, success, rejection, Retry, overlapping readers and notification refusal or failure. Preserve a count-only localized report and previous controller cases.
- [ ] Review the actual controller change against T1251, measure added calls, and record limits on ordinary Close and forced exit. Leave window integration and landing with T978 after T496.

## Log

- 2026-12-24T05:43Z started
- 2026-12-24T05:45Z Working from T978 at a07196991. The opt-in reporter runs only after an update fails and treats a false reply as an announcement. Kit requires an immediate decision even if the count stays the same.
  - I will cover update and recovery writes, including a successful save after a notification exception. Ordinary Close still needs T1248’s stable owner above the Window.
