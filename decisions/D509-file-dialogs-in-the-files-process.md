---
id: D509
title: The Files process hosts Open and Save
status: refined
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D236, D521]
refines: [D508]
specs:
  - specs/16-files-app.md
---

# The Files process hosts Open and Save

Run the native Open and Save dialogs in the same process as ordinary Files windows. Keep expensive work off the UI thread and revisit the choice if Files cannot stay responsive.

**Decided on 2026-12-23 by the owner in T666**, resolving Q510.

## Context

[D508](D508-files-quick-look-and-dialogs.md) placed these dialogs and Quick Look in the Files package. It left the running process open. An app such as Mail needs an attachment dialog even when the last Files window has closed or another window is busy loading a large folder.

## Options and rationale

Apps and OS recommended running the chooser separately so a stalled browser would leave the dialogs usable. Another option was to compare both approaches in a prototype before choosing. The owner chose the browser process and set the standard for keeping it.

> We'll just need to write a robust app that properly backgrounds the heavy processes and doesn't hang, that's the bar we're aiming for. We'll revisit if we can't reach that.

## Consequences

The dialogs can use the running app and its folder cache. Each request has its own window state. A request can start Files without opening an ordinary browser window. The desktop portal handles access to confirmed items. Decoding untrusted files stays confined outside the UI process.

A crash or a hang can now affect several callers at once. T659 measures the time to a usable listing, memory and responsiveness under load. Test a stalled Files process, a caller closing, and a crash with two dialogs open. Both pending requests must end and a later request must be able to start Files again.

## Relationship to earlier decisions

Later on 2026-12-23, [D521](D521-file-dialog-portal.md) assigned Open and Save requests to the shared desktop portal service. Files still draws the dialogs.

This refines [D508](D508-files-quick-look-and-dialogs.md). It leaves the transport between the desktop portal and Files open. It does not choose where Quick Look runs when invoked from a different app. See [Files](../specs/16-files-app.md#quick-look-and-native-file-dialogs) and the [desktop session](../specs/34-session.md).
