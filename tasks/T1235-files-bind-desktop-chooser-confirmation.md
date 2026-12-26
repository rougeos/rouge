---
id: T1235
title: Files — Bind desktop chooser confirmation to its own shown window and input
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T948
---

## Goal

Kit T949 supplies onShown and mayConfirm on the next shared build. Connect them to the nonvisual desktop chooser contract from T1069. A gesture meant for another window must not open, save or replace a file. Cancel and Escape stay immediate.

Use the real Kit input and window code with a recording host and generated choices. Keep the portal route disabled. T659 still holds the design, so leave the preview and its visuals alone.

## Done when

- [x] Expose a stable per-request window identity and its presentation callback. Only the current shown chooser and a current choice can confirm on a valid input, including Replace. Guard before starting any async work. Keep direct internal transfers and cancellation working.
- [x] Exercise the real public Kit guard, shown events, repeated and stale gestures, caller changes, held input and a pending check. Cover a reused ID, no gesture and quick cancellation. Keep visual approval, native timing and the installed portal check separate.
- [x] Review the change and verify the joint tree on both Linux architectures before landing.

## Log

- 2026-12-24T04:56Z started
- 2026-12-24T04:58Z Reviewed Kit 3becc92a1 and the Files desktop entry. The presentation callback already follows the request. The chooser still exposes a raw confirm and has no independent window key.
  - Kit mayConfirm checks the active input but does not take a window identity. I will check ordinary routed presses and an intentionally misrouted callback separately.
- 2026-12-24T05:00Z The desktop chooser now has a lifetime key and guards its own dialog.confirm before any reads or pins. Direct internal file requests still use the existing controller.
  - The isolated Files type check passed. Across the three affected Mac suites, 126 tests passed and 20 skipped. A pair of real Kit Window nodes on a recording host dispatched the generated inputs, including a reused request ID. Checking the controls and replay next.
- 2026-12-24T05:02Z checked: Expose a stable per-request window identity and its presentation callback. Only the current shown chooser and a current choice can confirm on a valid input, including Replace. Guard before starting any async work. Keep direct internal transfers and cancellation working.
- 2026-12-24T05:02Z checked: Exercise the real public Kit guard, shown events, repeated and stale gestures, caller changes, held input and a pending check. Cover a reused ID, no gesture and quick cancellation. Keep visual approval, native timing and the installed portal check separate.
- 2026-12-24T05:02Z Review patch d1d6024335f4 on 3becc92a1 is ready. Replay with bash build/t1235/replay. Isolated apply, Files types and 126 of 146 tests passed on the Mac, with 20 platform skips.
  - Removing either the input or presentation check let Save ask Replace too soon. Reusing the key failed the lifetime assertion. Normal Window routing kept simultaneous requests independent, even across ID reuse. A deliberately miswired handler can call a different live chooser because the public guard has no window argument.
  - Kit supplied the real JS dispatch. The recording host supplied frame and early-input events. No native delay, design or installed portal verification. Linux and review remain open.
- 2026-12-24T05:03Z Reviewed d1d6024335f4 and replayed on 3becc92a1 using the Linux arm64 host. Files types and structure passed for 40 source files. Across Files and Store access, 579 tests passed with one platform skip. Verified the five source digests.
  - Normal Kit routing separates the windows. A view must bind its handler to the same chooser it draws. The public input guard checks the active gesture and has no window argument.
- 2026-12-24T05:04Z Signed and verified d6af6c8f1 on 3becc92a1. Sent to Kit for the next shared tree. The excluded Linux case needs a missing image decoder. T659 and the installed desktop trial remain separate.
- 2026-12-24T05:04Z blocked: Waiting for the next shared Kit verification on both Linux architectures and landing.
- 2026-12-24T05:07Z Read whole and taken by the kit coordinator at d6af6c8f1, in the next tree.
- 2026-12-24T05:07Z Kit has picked d6af6c8f1. The complete Apps tree in the next combined branch at 016aeb9ec matches the reviewed change. Both Linux checks still pending.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z checked: Review the change and verify the joint tree on both Linux architectures before landing.
- 2026-12-24T08:14Z done

## Result

Open, Save and Replace check a current press in the matching displayed chooser. T1333 follows window events. The portal and design review remain separate.
