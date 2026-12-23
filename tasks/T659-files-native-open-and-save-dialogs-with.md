---
id: T659
title: Files — Native Open and Save dialogs with Quick Look
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T06:55Z
parent: T651
---

## Goal

The owner chose to ship Quick Look and the native Open and Save dialogs with Files in T651.

Share the folder browser, localized folder labels and Quick Look. Keep each dialog’s selection and history separate from ordinary Files windows. Show the dialog with its requesting window.

A person should be able to attach a picture in another app, try several pictures with Quick Look and return only the confirmed selection. The Save dialog should make it clear when an existing item would be replaced.

## Done when

- [ ] Review Open and Save designs with the owner in Files. Confirm a location, change selection, use Quick Look, dismiss it, cancel and confirm an explicit replacement.
- [ ] Coordinate the caller contract, independent chooser lifetime, window parenting and portal integration with Kit and OS. Ask the owner in Tasks before committing to major architecture choices.
- [ ] Check on both architectures with an ordinary Files window, cold and warm starts, a missing caller, a failed preview and two independent requests. With a sandboxed caller, only confirmation can grant new access.

## Log

- 2026-12-23T06:51Z started
- 2026-12-23T06:51Z The owner settled packaging in T651. The first use case is attaching a local picture while the Files app has no ordinary window open. T650 covers Quick Look in the folder list, and T658 the folder labels shared with dialogs.
  - OS will supply the unit, service registration and portal configuration when the interface is agreed. Its recommendation is a separate chooser process for failure isolation. The process design remains open.
- 2026-12-23T06:51Z assigned: Files actions agent
- 2026-12-23T06:52Z started
- 2026-12-23T06:52Z Started the focused Open design on kit/t659-files-dialogs from bf90179ed. Reviewing shared Files navigation, search, selection and Quick Look for attaching a generated picture in Mail.
- 2026-12-23T06:54Z The Open sample will use the existing window frame with a draft attachment request, separate navigation and Cancel and Attach actions. A real parented chooser requires a wider layout and a way to dismiss Quick Look before the dialog.
  - The agent is prioritizing the T650 keyboard fix while the design is live.
- 2026-12-23T06:55Z Kit T664 covers the wide dialog, parenting and the order of Escape actions. Folder locations and display labels are shared with T658.
