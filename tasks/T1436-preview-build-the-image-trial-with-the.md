---
id: T1436
title: Preview — Build the image trial with the viewer and Kit from the same release
status: done
owner: Preview packaging agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:18Z
parent: T103
---

## Goal

T1422 found that the placement change in the newer viewer requires a newer Kit even though their interface numbers agree. The public branch still includes the previous viewer. Check whether the T1417 entry, package metadata and temporary trial icon alone can accompany that unmodified viewer on the existing TEST revision.

## Done when

- [x] Use the exact viewer and Kit from 076c9059f and only the three T1417 packaging additions. Compare both with current main. Verify strict checks and reproducibility of the two target packages. Keep all changes in the disposable trial.
- [x] Give OS and Kit the input list, extension branch, launch requirements and remaining limits. Do not install, alter window policy, register a handler, open a window or change a design.

## Log

- 2026-12-24T12:13Z started
- 2026-12-24T12:13Z The viewer, full Kit tree and CLI at 076c9059f match main at 6186ac364b exactly. The delivery element on that main revision still names 6dd6c9db3, so this trial keeps the TEST job record and its 0f501fc3e image recipe explicit.
- 2026-12-24T12:14Z Strict TypeScript passed on independent copies of 076c9059f and main 6186ac364b. Four direct builds and eight package runs gave the same executable bundle, 46530ed8e937. Both 14-file package manifests retained the T1422 modes and changed only files/lib/app/dist/app.mjs.
  - The artifact needs Kit 1.0 on 076c9059fbde-26.08. The seven-field descriptor was reconstructed from the OS recipe and checked against the saved TEST job refs.
- 2026-12-24T12:15Z checked: Use the exact viewer and Kit from 076c9059f and only the three T1417 packaging additions. Compare both with current main. Verify strict checks and reproducibility of the two target packages. Keep all changes in the disposable trial.
- 2026-12-24T12:15Z A second independent rebuild matched both inventories and the full input and result records. The offline verifier and handoff under build/t1436/review list exact source revisions, packaging patch, descriptor, both recorded extension commits, launcher and stock Platform dependencies. No runtime, grant or placement claim.
- 2026-12-24T12:15Z checked: Give OS and Kit the input list, extension branch, launch requirements and remaining limits. Do not install, alter window policy, register a handler, open a window or change a design.
- 2026-12-24T12:15Z blocked: Awaiting Apps review and relay of the matching TEST inputs to OS and Kit.
- 2026-12-24T12:18Z unblocked: Checked the frozen manifest and package declarations for both architectures.
- 2026-12-24T12:18Z I reran the offline verifier. All 14 files matched per target, including modes, across the two sets of inputs. Confirmed read-only JPEG and PNG entry, the TEST extension and Wayland and DRI access only.
  - Sent the exact viewer, packaging delta and launch requirements to OS, Kit and the delivery agent in message 9933. All are offline, so delivery is queued.
- 2026-12-24T12:18Z done

## Result

The unmodified viewer and Kit from 076c9059f passed strict checks with the three packaging additions. Both targets produced the same executable bundle. The test used local Node 26.15.1, one patch above the image recipe. T844 and T1017 still need a granted file and a launch under the stock runtime.
