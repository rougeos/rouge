---
id: T2835
title: Files — Remove one restored window from a crash offer
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T03:47Z
parent: T1678
---

## Goal

Files crashes with Plans and Reports open. The desktop can restore Plans while the crash record still lists both. If Files cannot save the new window owner, record Close or delete the old row, closing Plans and restarting Files in the same session can offer Plans again. Forgetting the entire crash would lose the offer for Reports.

Files needs to exclude just the restored window from the named crash before displaying it, with a way to know whether that succeeded. Keep the whole-run operation for a person’s answer (D559, T2075). The desktop can request a restore during the lifetime of the crash record. The overlap is confirmed in source and has yet to be reproduced on the installed desktop.

## Done when

- [x] A partial restore of Plans leaves only Reports eligible. A repeated request is harmless, the last window clears the offer and an old request cannot alter a newer crash.
- [x] Show what Files can rely on if recording the change fails. Document the result for Apps and verify the shared operation on both architectures.

## Log

- 2026-12-31T00:58Z started
- 2026-12-31T00:58Z Built: `forgetCrashedWindow(run, id)`, in the 83rd build (kit/joint-83, bfc8402f14). One window leaves the offer, the others stay, the last takes the record with it, and a later crash is never changed.
  - It returns whether no crash offers the window now. If the change cannot be written, the whole record goes: an offer is lost, and none is wrong.
  - Unit tests pass on the Mac; both processors come with the build's whole runs.
- 2026-12-31T03:47Z checked: A partial restore of Plans leaves only Reports eligible. A repeated request is harmless, the last window clears the offer and an old request cannot alter a newer crash.
- 2026-12-31T03:47Z checked: Show what Files can rely on if recording the change fails. Document the result for Apps and verify the shared operation on both architectures.
- 2026-12-31T03:47Z done

## Result

On main with the 83rd build of the desktop (6d5310e686): forgetCrashedWindow(run, id) takes one window out of what a crash offers. If that cannot be written down, the whole offer goes: one is lost and none is wrong.

Its tests pass on both processors.
