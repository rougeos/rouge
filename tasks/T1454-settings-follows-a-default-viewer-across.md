---
id: T1454
title: Settings follows a default viewer across a fresh reader on arm64
status: done
owner: Settings defaults agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:02Z
parent: T645
---

## Goal

Exercise the landed Settings controller and Kit default-app interface on a disposable arm64 test account. Use only a private generated file type and generated test viewer entries. Do not launch any viewer. T1291 covers a viewer that changes during selection.

## Done when

- [x] Check the initial reading, selection, fresh process and return to the initial default through the normal Settings interface. Compare Files’ independent reading when available. Name the first missing support if the test system cannot provide it.
- [x] No real preferences, program launches, system registrations or desktop changes. Keep the test off the network and separate from the T372 and T644 designs. Use at most one test guest, verify it stopped and retain an offline replay.

## Log

- 2026-12-24T12:51Z started
- 2026-12-24T12:52Z Change of plan. The installed reader gets supported file types only from the image. A generated suffix cannot be used. Use an image-supported type on a generated file in the new test account. Keep the viewers and preferences private to that disposable account. Do not launch a viewer or change a real preference.
- 2026-12-24T12:55Z The installed API can use a generated text file and two private viewers with a process-local data and configuration directory. I will seed the first viewer there and use Settings to switch and switch back, checking Files independently.
  - This measures returning to a specific viewer. It cannot test clearing a default.
- 2026-12-24T12:56Z The isolated control exercised both mounted controllers. The installed Kit revision matches the corresponding app reader, writer and native code in 4592227d3. Only the three default lookup and save calls are available to the trial.
- 2026-12-24T12:57Z One disconnected arm64 TEST boot, 28.67 s including shutdown. The Settings and Files controllers agreed on all five reads using the installed Kit module.
  - Process one read seeded A and saved B. Process two read B and saved A. Process three read A. Both writes returned saved, with no other choice changed.
  - The isolated preferences returned byte for byte. No account preference existed before or after and the account configuration metadata was unchanged. No launch API was available to the trial. The guest stopped and released both locks.
- 2026-12-24T12:57Z checked: Check the initial reading, selection, fresh process and return to the initial default through the normal Settings interface. Compare Files’ independent reading when available. Name the first missing support if the test system cannot provide it.
- 2026-12-24T12:57Z Offline review is available with python3 -B build/t1454/check.py. It checks recorded evidence and driver hashes without booting. This covers switching back to a seeded choice, leaving clearing an explicit default and viewer launch outside the trial.
- 2026-12-24T12:57Z checked: No real preferences, program launches, system registrations or desktop changes. Keep the test off the network and separate from the T372 and T644 designs. Use at most one test guest, verify it stopped and retain an offline replay.
- 2026-12-24T13:02Z done

## Result

Replayed the five paired readings and two saves. Restoring the original explicit choice restored the private preference bytes. No changes to account preferences. T1458 follows delivery to the viewer.
