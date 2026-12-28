---
id: T2004
title: Software — Prepare a read-only installed list and icon check for the sandbox
status: done
owner: Software integration agent
area: apps
created: 2026-12-27
updated: 2026-12-27T08:11Z
parent: T851
---

## Goal

Prepare the next installed Software check with OS for T516. Use a separate test package with its own test identifier. Compare Software’s installed entries with List and load local icons for an app from a catalog and one from the image. Recheck after one entry disappears.

Use only the standard test grant to the apps service. No host folder access, no changes to installed apps by the reader and no production identity. Keep this preparation separate from the image run and T527.

## Done when

- [x] Provide the smallest repeatable reader and packaging instructions for OS. Check the reader on generated data including a removal and missing art. List which artwork and catalog inputs need an OS handoff.
- [x] Review the check, agree the installed trial with OS and distinguish simulated cases from the trial on an image.

## Log

- 2026-12-27T08:00Z OS confirmed this check can use a separate test package while the production review is pending. OS can arrange a test slot after the next image lands. Start with the T1330 reader and T2000 cleanup evidence.
- 2026-12-27T08:01Z started: Reviewing the T1330 package, application list contract and Kit’s icon route before preparing an isolated read-only Software check.
- 2026-12-27T08:04Z List supplies catalog marks and a path, with no icon method. The app extension leaves out kit-system, which supplies apps.names on the desktop.
  - The reader will report those gaps separately and use generated inputs to check icon lifetime. It will never open a host path.
- 2026-12-27T08:06Z The current apps service requires an unsandboxed caller before dispatching List. A socket grant by itself should still give a refusal. OS has the question for T516. Keep that result separate from a failed comparison or missing artwork.
- 2026-12-27T08:08Z The private probe now restricts the transport to two empty List calls. It checks identities against the original replies in memory, including branch installations. The first generated replay matched four rows then three. A same-count replacement failed the comparison and a refusal withdrew the old view.
  - OS confirmed a sandboxed caller gets NotAllowed even with the socket today, so the installed trial must wait for T516. No service was contacted.
- 2026-12-27T08:08Z OS confirmed no current image can admit this sandboxed reader. A missing socket or a service refusal must stop the check immediately. Test listing, artwork and removal separately with generated data. A successful read inside the sandbox waits for T516 stage C.
  - OS logged the gaps on T516. Software also needs catalog text and an icon tied to the same source, catalog and bundle, or to the installed copy and build. The choice of interface remains open.
- 2026-12-27T08:10Z I replayed all 11 generated cases and matched the saved report. No socket sent zero requests, a refusal sent one and neither retried. The 4 to 3 comparison detected a changed survivor. All 11 simulated images were released, including one late reply.
  - Kit built and checked the package layout for aarch64 and x86_64 using its test framework metadata. Both bundles were 359,703 bytes and rejected a launch outside the test context. No network or host folder was declared. No image, signature, installation or live service was tested.
- 2026-12-27T08:10Z The handoff is in build/t2004/README.md. Reproduce with bash build/t2004/replay. Thirteen generated cases used the real Software inventory and catalog icon hook with in-memory service replies, text and RGBA stand-ins. All 14 picture handles released, including the late reply. A missing socket sent zero requests, NotAllowed ended after one and neither started a fallback.
  - The coordinator separately checked both draft package layouts against fixture metadata. The accepted service caller, matching installed framework and delivery of catalog text and both local icons remain unverified.
- 2026-12-27T08:10Z checked: Provide the smallest repeatable reader and packaging instructions for OS. Check the reader on generated data including a removal and missing art. List which artwork and catalog inputs need an OS handoff.
- 2026-12-27T08:11Z I reproduced the final 13 cases and checked both final package layouts with the test framework metadata. All 14 simulated images were released. The two additional cases withheld a superseded catalog and reported an absent image entry.
  - OS recorded the required inputs in T516. The next step is to review its stage C design and adapt the reader before the disposable account trial. The handoff is with OS.
- 2026-12-27T08:11Z checked: Review the check, agree the installed trial with OS and distinguish simulated cases from the trial on an image.
- 2026-12-27T08:11Z done

## Result

The read-only test package and the instructions for OS are prepared. Generated data covered the list, removal, missing artwork and refusal. The sandboxed image check waits for T516 stage C. The service currently refuses every sandboxed List request.
