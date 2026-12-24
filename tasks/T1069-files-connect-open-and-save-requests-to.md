---
id: T1069
title: Files — Connect Open and Save requests to the shared chooser
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T659
---

## Goal

Prepare the Files side of the Kit file request interface, using the existing dialog controller. A sandboxed application needs a real destination that survives closing the application.

Accept Open for one or several files, filters and a single Save. Leave folder access and saving several names out. Keep the portal disabled until Files can put the chooser on screen.

## Done when

- [x] Map Kit requests to the process session and pass presentation metadata to the future window. Track each request from arrival to dismissal, including a caller that leaves. Keep Cancel available during matching and choice checks.
- [x] Return only the confirmed choice from the same attempt. Release abandoned choices once. Exercise distinct byte names, filters, Save and Replace, slow replies, concurrent callers and shutdown with the public Kit interface.
- [x] Check types, existing Files behavior and the new nonvisual adapter. Verify both Linux targets with Kit and land. Leave the T659 design and installed desktop verification separate.

## Log

- 2026-12-23T21:46Z started
- 2026-12-23T21:48Z The public Kit interface supplies the request metadata, opaque choice and caller signal. The session already checks identities and owns cancellation. Adding a per-dialog presentation callback and a stable snapshot for the future presenter. The handoff stays listed until settlement.
- 2026-12-23T21:49Z The adapter now exposes a stable chooser list, metadata, the existing dialog actions and one first-presentation callback per request. A controlled Kit host carried an Open with two different Linux byte names alongside a Save with Replace. Types and focused tests passed on arm64 with one permissions case skipped under the guest account. Checking post-pin cancellation before review.
- 2026-12-23T21:52Z Ready for review. Six new tests cover independent callers, Open and Save with Replace, cancellation during matching or a slow pin, caller loss and shutdown. The same request ID can return immediately after abort. Each chooser snapshot keeps its original check, including a failed attempt. Superseded checks are silent.
  - Linux arm64 Files types and all 89 launch and dialog tests passed after dropping read bypass capabilities for the isolated tests. The public Kit dispatch used generated files, real byte identity reads and a controlled host. No desktop activation, grant or window. Patch 5e090e4ca28b on 64db3c63f.
- 2026-12-23T21:52Z checked: Map Kit requests to the process session and pass presentation metadata to the future window. Track each request from arrival to dismissal, including a caller that leaves. Keep Cancel available during matching and choice checks.
- 2026-12-23T21:52Z checked: Return only the confirmed choice from the same attempt. Release abandoned choices once. Exercise distinct byte names, filters, Save and Replace, slow replies, concurrent callers and shutdown with the public Kit interface.
- 2026-12-23T21:52Z blocked: Waiting for Apps review and combined checks with Kit on both Linux targets.
- 2026-12-23T21:56Z started
- 2026-12-23T21:56Z unblocked: Apps approved the reviewed three-file patch for a local signed commit.
- 2026-12-23T21:56Z Signed locally as 46a4d29979d8ebde7886c2ff8e7d527011ba96b0 on 64db3c63f. Verified the SSH signature, approved three-file patch 5e090e4ca28b and clean worktree. No push.
- 2026-12-23T21:56Z blocked: Waiting for Kit combined verification on both Linux targets and landing.
- 2026-12-23T21:57Z Apps replayed all 89 focused tests on Linux arm64 with no skips and verified the signed patch. The server remains unregistered pending a working dialog.
- 2026-12-23T21:59Z Kit included the controller at c250b877a. Compared the full Files tree at d8026bdf7 with a fresh merge of the two reviewed revisions. They match. No changes to registration, windows or portal routing.
- 2026-12-23T23:18Z On main in a6f96a471. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Check types, existing Files behavior and the new nonvisual adapter. Verify both Linux targets with Kit and land. Leave the T659 design and installed desktop verification separate.
- 2026-12-23T23:18Z done

## Result

Files connects Kit Open and Save requests to the shared chooser in controlled sessions. The desktop route stays unregistered until the real dialogs can present and dismiss requests in T659.
