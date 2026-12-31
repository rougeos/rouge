---
id: T1701
title: Portal front end: our patch before sandboxed apps use the file dialogs
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-31T07:20Z
blocked: Waiting for the coordinator to read the third report, and for the owner's answer on telling the project.
---

## Goal

The portal's front end carries one small patch of ours before the desktop's file dialogs are offered to sandboxed apps (T341, D521).

The details are with the coordinators of OS and Kit.

## Done when

- [ ] The patch is in os/patches with its NOTICE and its row in os/docs/upstream.md
- [ ] Kit's check runs in the image's tests: red without the patch, green with it
- [ ] Opening and saving through the dialogs work as before for a sandboxed app

## Log

- 2026-12-26T15:34Z started
- 2026-12-26T15:34Z Worktree and branch base/portal-front made; reading the element and the source.
- 2026-12-26T15:41Z Patch and element written on base/portal-front; looking at what BuildStream would build.
- 2026-12-26T16:07Z Patch built with meson and as the element. Kit's check: today's front end 4 pass, 6 fail; patched 10 of 10. Artifact compared with today's: unit files unchanged.
- 2026-12-26T16:19Z Committed on base/portal-front (local, signed). The coordinator has the report.
- 2026-12-26T16:19Z blocked: Waiting for the coordinator to read the report and private notes.
- 2026-12-26T16:20Z started
- 2026-12-26T16:20Z Resumed: a second patch before sandboxed apps use the file dialogs.
- 2026-12-26T16:39Z Second patch committed on base/portal-front (local, signed). Both stands pass on the element's build. The coordinator has the report.
- 2026-12-26T16:39Z blocked: Waiting for the coordinator to read the second report.
- 2026-12-26T16:40Z The second patch (7f0d68bc6) is read and accepted by the OS coordinator. A small addition to it and a third patch follow; the third is for an ordinary fault, by which an app that cuts a file by its path makes the files from the dialogs disappear for a moment.
- 2026-12-26T17:06Z started
- 2026-12-26T17:06Z Second round done, on the local branch only (not pushed).
  - The second patch is updated and a third is added: an app that cuts a file by its path no longer ends the portal that serves the dialogs' files.
  - Built and checked on this Mac, aarch64. No CI run, no image build.
  - The branch waits for the owner's answer on telling the project.
- 2026-12-26T17:06Z blocked: Waiting for the coordinator to read the third report, and for the owner's answer on telling the project.
- 2026-12-26T17:07Z Its author has finished both pieces: the addition to the second patch, and the third patch (cutting a file by its path no longer ends the document portal). The OS coordinator reads them next.
- 2026-12-26T17:08Z c0d984fbb read and accepted: the second patch with its addition, and the third. All three wait on a local branch for the owner's answer on telling the project.
- 2026-12-26T23:22Z Carried over to 1.22.2 on a second local branch (base/portal-front-1222, on top of base/portal-1222), and checked on this Mac. Not pushed.
- 2026-12-27T00:14Z On 1.22.2 the local branch is ready (base/portal-front-1222). It waits with the first for the owner's answer.
- 2026-12-28T04:46Z The text is written.
- 2026-12-31T07:20Z Asked for again by the owner's remark of 2026-12-30: an app outside the system could not open or save a file. The patch is ready; the lead coordinator takes the open point to the owner.
