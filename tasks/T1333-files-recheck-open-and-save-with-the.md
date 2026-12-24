---
id: T1333
title: Files — Recheck Open and Save with the current window and focus events
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:19Z
parent: T948
---

## Goal

The dialog now has the T1235 confirmation guard and Kit exposes T949. Review the older T948 work with those changes and the current public Kit event order. Determine exactly which nonvisual cases we can check before the T659 design and T935 portal are ready.

Use the shared tree, isolated generated requests and no operating system portal. Keep live app windows, synthetic input on the owner’s machine, new UI and approval of the design out of this check.

## Done when

- [x] Follow focus, first appearance, replacement, dismissal and a second request with the same identifier through the real Files and Kit handlers where possible. Verify that only the intended visible chooser can accept a press.
- [x] Compare the replay with Kit’s current hosted evidence. Identify a minimal remaining native check or give an exact reproduction of a mismatch. Do not claim actual display or change the design.

## Log

- 2026-12-24T08:13Z started
- 2026-12-24T08:14Z Comparing main 0bdebd639 with the T948 and T1235 replays. Kit classifies each input in the backend. Files now owns the window key and guards confirmation. I will feed the public handlers both focus and presentation orders and reuse an ID while the first choice is pending.
- 2026-12-24T08:16Z With the real public Files adapter and Kit JS dispatcher, focus before a frame did not start waiting. A frame before focus started waiting only for its own request. Overlapping checks stayed separate. Reusing the caller ID gave a new root, and delayed events from the old root left it unconfirmed.
  - The recording host supplied focus, display and early-input messages. Checking deliberate wiring faults and Kit’s native evidence separately.
- 2026-12-24T08:18Z Two locked runs on main 0bdebd639 matched. Each checked 22 active reports and 14 refused inputs. No correctly routed event crossed callers. Escape and Cancel worked before a frame, and a late pin did not settle the replacement.
  - The three deliberate faults were detected. Reusing a public ID as the key marked a new dialog waiting on an old frame. Dropping the early flag let a key reach pinChoice. Calling a live sibling’s handler from the wrong window submitted the sibling’s choice.
  - Use windowKey and the same chooser’s presented and confirm. Keep key handlers scoped to that surface. Replay with bash build/t1333/replay and bash build/t1333/controls. Exact source IDs and trace are in build/t1333.
- 2026-12-24T08:18Z checked: Follow focus, first appearance, replacement, dismissal and a second request with the same identifier through the real Files and Kit handlers where possible. Verify that only the intended visible chooser can accept a press.
- 2026-12-24T08:18Z T949 records two Linux arm64 passes of 21 checks in 51532716307 and three macOS passes of eight in 51530000443. These cover the Kit question window. The replay used generated input classifications.
  - After T659, verify stacked Files Open and Save through the installed route on both Linux targets. Include a held Return, a fresh Replace, dismissal onto the other window, refocus, cancellation during checking and one intended reply per caller. No live grant or visual check here.
- 2026-12-24T08:18Z checked: Compare the replay with Kit’s current hosted evidence. Identify a minimal remaining native check or give an exact reproduction of a mismatch. Do not claim actual display or change the design.
- 2026-12-24T08:18Z blocked: Awaiting Apps review of the generated replay. The installed chooser trial remains under T948.
- 2026-12-24T08:19Z I checked the inputs and repeated the replay and three fault controls. All five traces matched across 22 activity checks and 14 refused inputs. The three faults changed the results as expected.
  - A real overlapping Open and Save still needs the T659 design and the installed presenter in T948.
- 2026-12-24T08:19Z done

## Result

The Files and Kit handlers kept each reply with its own request even when the next request reused the ID. Verified with a recording host. The operating system portal and actual focus timing remain open.
