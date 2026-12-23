---
id: D521
title: The shared desktop portal service handles Open and Save requests
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D509]
specs:
  - specs/16-files-app.md
---

# The shared desktop portal service handles Open and Save requests

The shared desktop portal service forwards a sandboxed app’s Open or Save request to Files. If Files stops responding, the service ends the request with an error. Files draws the dialog.

**Decided on 2026-12-23 by the owner in T692**, resolving Q513.

## Context

Mail can ask for an attachment while Files is busy copying a folder. A person who spends several minutes looking for the right photo should be able to keep browsing. If Files freezes, Mail needs an answer and the copy might still be running.

## Options and rationale

The owner accepted the proposal to use the desktop’s shared service. It can tell the caller that the request failed without terminating Files. A dedicated helper would isolate dialog failures at the cost of another process. Having Files answer directly would leave the caller waiting when Files stops responding.

Kit tried a real portal with stand-ins for Files and the service. With a shortened interval, the service returned an error in 3.9 seconds. The direct request was still waiting when the trial ended at 20 seconds. These are trial results. They do not set a time limit for choosing a file.

## Consequences

A failure of the shared service can also interrupt other desktop requests until it restarts. Cancellation before display must prevent a late dialog. Once a request ends, a late confirmation grants no access. A later request can start Files again after a crash.

## Relationship to earlier decisions

This refines [D509](D509-file-dialogs-in-the-files-process.md) and keeps the dialogs in Files. [D239](D239-a-file-given-to-an-app.md) covers the access granted by Open. See [Quick Look and native file dialogs](../specs/16-files-app.md#quick-look-and-native-file-dialogs).
