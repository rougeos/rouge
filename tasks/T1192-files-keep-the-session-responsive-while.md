---
id: T1192
title: Files — Keep the session responsive while adding a large transfer group
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:05Z
parent: T856
---

## Goal

T1190 reproduced a delay of more than 200 ms when a session end arrived during the admission of 100,000 files. Most of that time passed before the closing handler could run. Find what occupies the JavaScript thread. Try a small change that makes the delay shorter without changing the current transfer contract.

Use generated inputs. Keep the current window design and system shutdown budget. Start in a separate trial and bring back the measurements before changing shipping code.

## Done when

- [ ] Separate time spent preparing the group, inserting jobs, publishing work and canceling it. Compare ordinary groups and 100,000 files. Measure the longest period the session cannot answer as well as total time.
- [ ] Show what happens when cancellation, replacement or shutdown arrives during preparation. Preserve order, original file identities and all-or-nothing admission. No partial group may reach a view or start a write. Record costs and remaining limits.

## Log

- 2026-12-24T02:55Z started
- 2026-12-24T02:56Z The large group repeats both parent identity copies, validates both paths for each job and allocates a progress meter per waiting transfer. I am timing the selection, Kit identity reads, queue insertion, host publication and shutdown separately using the T1190 fixture.
- 2026-12-24T02:59Z All three shared Linux slots have been occupied for over two minutes. The bounded wait continues. The generated replay now includes an early session end, Copy and Move cancellation, and replacements with file notifications withheld.
- 2026-12-24T03:01Z The first Linux slot opened after about 224 seconds. Insertion of 100,000 jobs took 225–235 ms and cancellation 65–77 ms. Acknowledgment took 329 ms on acceptance and 319 ms on host refusal. At 32 jobs it took 6.5 ms.
  - A separate queue-only control mutated every producer-received proof and all original input arrays. All 100,000 retained job proofs stayed correct, including on the variant sharing queue-owned parent bytes.
- 2026-12-24T03:03Z The next Linux slot wait is over two minutes. Delaying waiting-row meters alone and sharing queue-owned parents were insufficient on a loaded source-only control. A second variant prepares private jobs in the same small groups as the identity reads. A final parent check precedes one admission.
- 2026-12-24T03:05Z All 34 existing queue checks passed in a direct source-only run under the Apps lock. The intermediate Linux comparison had waited about 245 seconds without a slot. I canceled only that wait to prioritize the paired baseline and the private map trial. The trial tests a replacement in a later unread group too.
