---
id: D508
title: Files ships Quick Look and the native Open and Save dialogs
status: refined
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D509]
refines: [D168]
specs:
  - specs/16-files-app.md
  - specs/17-first-party-apps.md
---

# Files ships Quick Look and the native Open and Save dialogs

Quick Look and the native Open and Save dialogs ship with the Files system component. Other apps can request them without opening a file browser window.

**Decided on 2026-12-23 by the owner in T651**, resolving the packaging question in Q509.

## Context

A person attaching a picture in Mail may want to look through several pictures before choosing one. The same navigation, file names, thumbnails and Quick Look interaction are useful in both Files and the attachment dialog. Files already ships in the image. The desktop also needs to serve requests from sandboxed apps.

## Options and rationale

The owner proposed packaging these pieces together and selected that option.

> Ship Quick Look and Open and Save dialogs with Files

The alternatives were to ship just Quick Look with Files and leave the dialogs in the desktop, or to ship both in the desktop and reuse components from Files. The Apps recommendation favored a consistent browsing experience and one place to maintain it. The owner gave no further reason.

## Consequences

Files owns the user interface. Kit supplies the interface used by apps and works with OS on the desktop portal. The portal handles access to a confirmed selection. Previewing a file inside a dialog grants the requesting app no new access.

A Files regression could affect dialogs throughout the desktop. Shipping together leaves room to isolate the chooser from the browser process. OS recommends a separate chooser process. Its lifetime, how the desktop reaches it and how it relates to the desktop portal service remain design work. File decoding stays confined.

The standalone Preview app remains separate. Files keeps its own thumbnail cache under [D507](D507-files-thumbnail-storage.md). The decision about where to ship the panel gives other apps no access to that cache.

## Relationship to earlier decisions

This refines [D168](D168-quick-look-and-preview.md) by identifying who ships Quick Look. Its desktop-wide role is unchanged. Later on 2026-12-23, [D509](D509-file-dialogs-in-the-files-process.md) placed Open and Save in the running Files process. See [Files](../specs/16-files-app.md), [first-party apps](../specs/17-first-party-apps.md) and the [session](../specs/34-session.md). T650 covers the initial Quick Look interaction and T659 covers the dialogs.
