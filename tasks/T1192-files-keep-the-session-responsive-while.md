---
id: T1192
title: Files — Keep the session responsive while adding a large transfer group
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:08Z
parent: T856
---

## Goal

T1190 reproduced a delay of more than 200 ms when a session end arrived during the admission of 100,000 files. Most of that time passed before the closing handler could run. Find what occupies the JavaScript thread. Try a small change that makes the delay shorter without changing the current transfer contract.

Use generated inputs. Keep the current window design and system shutdown budget. Start in a separate trial and bring back the measurements before changing shipping code.

## Done when

- [x] Separate time spent preparing the group, inserting jobs, publishing work and canceling it. Compare ordinary groups and 100,000 files. Measure the longest period the session cannot answer as well as total time.
- [x] Show what happens when cancellation, replacement or shutdown arrives during preparation. Preserve order, original file identities and all-or-nothing admission. No partial group may reach a view or start a write. Record costs and remaining limits.

## Log

- 2026-12-24T02:55Z started
- 2026-12-24T02:56Z The large group repeats both parent identity copies, validates both paths for each job and allocates a progress meter per waiting transfer. I am timing the selection, Kit identity reads, queue insertion, host publication and shutdown separately using the T1190 fixture.
- 2026-12-24T02:59Z All three shared Linux slots have been occupied for over two minutes. The bounded wait continues. The generated replay now includes an early session end, Copy and Move cancellation, and replacements with file notifications withheld.
- 2026-12-24T03:01Z The first Linux slot opened after about 224 seconds. Insertion of 100,000 jobs took 225–235 ms and cancellation 65–77 ms. Acknowledgment took 329 ms on acceptance and 319 ms on host refusal. At 32 jobs it took 6.5 ms.
  - A separate queue-only control mutated every producer-received proof and all original input arrays. All 100,000 retained job proofs stayed correct, including on the variant sharing queue-owned parent bytes.
- 2026-12-24T03:03Z The next Linux slot wait is over two minutes. Delaying waiting-row meters alone and sharing queue-owned parents were insufficient on a loaded source-only control. A second variant prepares private jobs in the same small groups as the identity reads. A final parent check precedes one admission.
- 2026-12-24T03:05Z All 34 existing queue checks passed in a direct source-only run under the Apps lock. The intermediate Linux comparison had waited about 245 seconds without a slot. I canceled only that wait to prioritize the paired baseline and the private map trial. The trial tests a replacement in a later unread group too.
- 2026-12-24T03:07Z Review repeated all 23 generated Linux arm64 cases with the baseline first. For shutdown queued just before admitting 100,000 jobs, main took 470 and 519 ms. The trial took 22 to 30 ms in four cases. The first validation took 46 to 60 ms in this replay and up to 316 ms in the first run.
  - Stopping after the first batch acknowledged in 1 ms with no jobs visible. All replacement cases refused the group, including a later source that had not yet been read. The trial installs the prepared queue in one step only if it was empty. A busy queue, first validation and full redraw still need separate attention.
- 2026-12-24T03:07Z The 23-session Linux replay passed all state and disk checks. At 100,000 files the trial acknowledged closing queued at final admission in 26–50 ms. Main took 611–1,068 ms in the same run and 319–329 ms in the earlier pilot. At 32 files the trial took 15.9 ms and main 8.3 ms.
  - The first index and name validation still took up to 316 ms. No overall 200 ms guarantee. Test bounded validation and a large append to a populated queue before shipping.
  - After 4,096 entries, session end acknowledged within 1.6 ms with no admission. Copy and Move cancellation admitted nothing. Replacing the staged name, the destination folder, a later unread name or the first name at the final check gave staleListing without a write even with notifications withheld.
  - Two 9,000-item groups retained all three proofs per row despite producer mutations. Late success preserved both completed copies. No new producer or work announcement followed closing. Replay and limits are in build/t1192/README.md.
- 2026-12-24T03:07Z checked: Separate time spent preparing the group, inserting jobs, publishing work and canceling it. Compare ordinary groups and 100,000 files. Measure the longest period the session cannot answer as well as total time.
- 2026-12-24T03:07Z checked: Show what happens when cancellation, replacement or shutdown arrives during preparation. Preserve order, original file identities and all-or-nothing admission. No partial group may reach a view or start a write. Record costs and remaining limits.
- 2026-12-24T03:07Z blocked: Awaiting coordinator review of the measured admission improvement and remaining validation delay.
- 2026-12-24T03:08Z done

## Result

The trial prepared identities in groups of 4,096 and admitted the whole selection at once. In two Linux replays of 23 sessions each, shutdown queued at that point took 22 to 50 ms for 100,000 files. No interrupted group reached a view or started a write.

Initial validation still reached 316 ms. A full queue and a view reading every row add work. The prototype remains separate from production.
