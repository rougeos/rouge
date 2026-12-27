---
id: T1302
title: Files — Follow a confirmed app removal through its own job and inventory
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T771
---

## Goal

T1299 tested the service contract with generated replies. Give the shared session in T1301 an optional recipient that follows the exact Remove App Only request through Kit T1254. Wait for the result and check what is installed afterwards.

Keep the recipient disconnected from the interface. Exercise it only against generated data. No real service, app changes, access to saved data or downgrade from the separate erase choice.

## Done when

- [x] With two readers, follow one complete set of branches. Cover a job that ends before its receipt, interruption, reconnect, stale and unrelated jobs, a lost reply and a reinstall. Confirm only the exact outcome and never repeat Remove automatically.
- [x] Check for a fresh list after the outcome, no background connection while idle, no removal for an erase choice, no action without evidence and no interference with unrelated apps. Check types, structure and the relevant tests. Verify both Linux targets before landing.

## Log

- 2026-12-24T07:17Z started
- 2026-12-24T07:17Z The service retains terminal jobs for ten minutes. Store follows the current page and its inventory. Files can open a fresh Watch after receiving a job ID and stop after reconciliation, independent of the initiating window.
- 2026-12-24T07:20Z The first two-app reconnect check caught an extra subscription when a generated Watch returned its initial snapshot synchronously. I will coalesce reconnecting readers before opening the shared stream and recheck cleanup.
- 2026-12-24T07:22Z Two independent checks failed on the first trial. After an interruption, the app was absent but the result said refused. The OS can recover an Interrupted job after its filesystem change.
  - A delayed snapshot about another app also released the second question before its job ended after a lost receipt. Both controls use generated service replies. Recheck with the revised recipient.
- 2026-12-24T07:22Z Sharing reconnects fixed the extra subscription. Both apps use one stream, and the last terminal or aborted request releases it.
  - An interrupted job can have changed the installation before restart. The result remains unknown whether the new List includes the app, omits it or cannot be read.
  - A one-off fresh Watch guards a lost receipt that might otherwise take an older in-flight snapshot for proof that the app is idle.
- 2026-12-24T07:24Z checked: With two readers, follow one complete set of branches. Cover a job that ends before its receipt, interruption, reconnect, stale and unrelated jobs, a lost reply and a reinstall. Confirm only the exact outcome and never repeat Remove automatically.
- 2026-12-24T07:24Z Two-window and two-app checks passed on the revised recipient. Eight generated socket cases exercised the Kit client. Each sent one Remove and left no Watch stream open.
  - The recipient stays disconnected from the app. It never sends an erase choice. Lost receipts and interruptions stay unconfirmed, and an unchanged done row without a source needs confirmed absence.
  - Files types, structure and whitespace passed. Focused tests passed 154 with 10 skips and the full Files suite passed 465 with 89 skips on macOS.
  - Patch ecb62bc5007d is ready for review. Both Linux targets remain open.
- 2026-12-24T07:26Z I reran the eight generated socket cases. Each submitted Remove once and left no active stream. Both regressions from my earlier run now pass, with the complete Mac suite at 467 passed and 89 skipped including my two independent checks. Types and structure passed.
  - I checked that the staged tree matched the reviewed patch and verified the signature on 2af8ffe96 after 35987e5f7. The interface remains disconnected. No installed app or app data was touched.
- 2026-12-24T07:26Z blocked: Waiting for the joint Kit and T1254 checks on both Linux targets and landing with T1301.
- 2026-12-24T07:33Z Kit confirmed the order for the shared check. T1301 and T1302 follow T1265 once the apps service reaches main.
- 2026-12-24T08:52Z blocked: Landed on main in 66a146900. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 66a146900. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z checked: Check for a fresh list after the outcome, no background connection while idle, no removal for an erase choice, no action without evidence and no interference with unrelated apps. Check types, structure and the relevant tests. Verify both Linux targets before landing.
- 2026-12-24T09:09Z done

## Result

Files follows the acknowledged app-only removal and rereads the inventory. Erasure stays disabled. This used controlled replies. Landed in 66a146900.
