---
id: T651
title: Files — Ship Quick Look and the native Open and Save dialogs together?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T06:43Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T118
---

## Goal

The owner, 2026-12-23 UTC

“I think quick look and the native file dialogs can ship as part of the files app no?”

Consider delivering the Quick Look panel, Open and Save dialogs and ordinary Files windows with the same system component. Keep the application interface in Kit, support the standard desktop file chooser portal, and keep document decoding confined.

Distinguish shipping together from requiring a single running process. This decision does not choose thumbnail storage or the scope of the separate Preview app.

## Choice

Should the Files system component ship Quick Look and the native Open and Save dialogs?

I recommend yes. Someone attaching a picture in Mail would get the same folders, thumbnails and Space preview as in Files. They could dismiss the dialog without opening a Files window. The desktop portal would give Mail access only to what they confirm.

This keeps the experience together. It also means a Files regression could affect dialogs across apps. We can test the running Files process against a separate helper before deciding how to isolate failures. Document decoding stays separate either way.

1. Ship Quick Look and Open and Save dialogs with Files
2. Ship Quick Look with Files and keep the dialogs in the desktop
3. Keep both in the desktop and reuse Files components

Lean: 1

## Done when

- [ ] Agree with Kit and OS on which parts ship with Files and which responsibilities remain with the desktop. Record the owner’s choice.
- [ ] Define the checks for requests from Files and a sandboxed app, including startup with no Files window, cancellation, loss of the caller and a failed preview.

## Log

- 2026-12-23T06:35Z started
- 2026-12-23T06:36Z Files ships in the image (D203) and can stay running with no windows (D225). It could share navigation, sorting, the folder cache and Quick Look across its ordinary windows and the native dialogs.
  - The desktop portal backend is planned in T340 and T341. FileChooser handles choosing a file to open or a destination to save. The Open With chooser in T625 picks an application and is a different request.
- 2026-12-23T06:36Z A dialog should open above the requesting app even with every Files window closed. Check that browsing or previewing grants no new access, cancellation and caller exit return no selection, and a decoder failure leaves the dialog usable.
  - Try two callers at once. Keep each dialog’s selection independent of the other dialog and of a normal Files window. Only the confirmed selection goes back through the portal.
- 2026-12-23T06:36Z asked: Should the Files system component ship Quick Look and the native Open and Save dialogs? I recommend yes. Someone attaching a picture in Mail would get the same folders, thumbnails and Space preview as in Files. They could dismiss the dialog without opening a Files window. The desktop portal would give Mail access only to what they confirm. This keeps the experience together. It also means a Files regression could affect dialogs across apps. We can test the running Files process against a separate helper before deciding how to isolate failures. Document decoding stays separate either way. (1: Ship Quick Look and Open and Save dialogs with Files; 2: Ship Quick Look with Files and keep the dialogs in the desktop; 3: Keep both in the desktop and reuse Files components)
- 2026-12-23T06:39Z The current Files launcher directs a second launch to its existing window. Compare an independent dialog in the resident app with a helper shipped in the same component. Neither should navigate or restore the ordinary window.
  - Check a cold start after memory pressure as well as an idle process. Use a test caller without broad Home access. Previewing and cancelling should leave the item and its sibling inaccessible. Confirming a single item should leave the sibling inaccessible.
- 2026-12-23T06:43Z OS supports shipping these parts together and recommends a separate chooser process so an unresponsive Files window cannot block dialogs across the desktop. I recommend that separation too. Kit and OS will need to agree how to connect the chooser to the planned desktop portal service.
  - The packaging choice still belongs to the owner. The first sample of Quick Look is in T650.
