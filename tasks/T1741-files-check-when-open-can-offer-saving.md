---
id: T1741
title: Files — Check when Open can offer saving the selected documents
status: done
owner: Files dialog agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:57Z
parent: T659
---

## Goal

Kit T1718 lets Files offer a choice of reading or saving when another app asks to open documents. Check whether Files can tell if the entire current selection can be saved. Use generated files and the existing chooser in a private trial.

Keep the permission decision in the service. This trial does not present a dialog, grant access or advertise the choice. The visible design stays with T659.

## Done when

- [x] Check a writable file, a read-only file, both together and a change to the selection while a reading is pending. Preserve the requested starting choice only for the current request. A request without a choice has no control.
- [x] Check cancellation, replacement and separate simultaneous requests. Explain which observations Files can make directly and give Kit any missing operation with a small example.

## Log

- 2026-12-26T17:46Z started
- 2026-12-26T17:48Z T1718 carries the requested starting access and final choice. Files does not yet advertise this option.
  - The portal checks write access on each held item at confirmation. Comparing what Files could observe on the exact selection, without requesting any access.
- 2026-12-26T17:51Z A private replay using the current Files request server, dialog state and shared folder cache read generated mode 0600 and 0400 files. Mixed selections in both orders stayed at reading only. Two starting choices stayed independent. An absent choice caused no write probe.
  - With watch delivery held back, the exact selection retired on same-name replacement. Cancellation settled before a delayed writable answer, even when the ID was reused. All 17 generated file handles closed and no choice was pinned. The Mac volume refused an invalid UTF-8 filename, so only its byte-key mapping was exercised.
- 2026-12-26T17:52Z checked: Check a writable file, a read-only file, both together and a change to the selection while a reading is pending. Preserve the requested starting choice only for the current request. A request without a choice has no control.
- 2026-12-26T17:54Z A replacement after an earlier answer had settled left the same selection object until watch delivery. A fresh observation refused the old directory stamp before reading another identity. Preserve the original evidence for confirmation and let the portal decide.
  - Files can ask the system about writability. Linux can likely check the held regular descriptor. This trial measured generated local paths only. If a descriptor check in Files is unsuitable, Kit could return per-entry write status alongside identity on the same held item. No new portal field appears necessary.
  - Two final replays agreed. Both selections involving a simulated Linux byte key delivered byte FF, distinct from the literal name. All 25 file and 22 observed directory handles closed. No UI, pin, grant or installed check. Sent the evidence for review.
- 2026-12-26T17:54Z checked: Check cancellation, replacement and separate simultaneous requests. Explain which observations Files can make directly and give Kit any missing operation with a small example.
- 2026-12-26T17:57Z My replay matched the recorded results exactly. All 25 file and 22 folder handles closed. No choice was pinned. I sent Kit the result. T1746 covers the Linux reading with a real byte name.
- 2026-12-26T17:57Z done

## Result

The generated selection trial passed and the result is on main in 14374b584. A writable indication is advisory and can go stale even if the selection looks unchanged. Confirm against the original evidence. T1746 covers the Linux reading and T659 owns the design.
