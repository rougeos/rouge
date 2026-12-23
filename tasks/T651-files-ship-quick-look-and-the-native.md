---
id: T651
title: Files — Ship Quick Look and the native Open and Save dialogs together?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T06:55Z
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

## Answer

- 2026-12-23T06:49Z option 1: Ship Quick Look and Open and Save dialogs with Files

## Done when

- [x] Agree with Kit and OS on which parts ship with Files and which responsibilities remain with the desktop. Record the owner’s choice.
- [x] Define the checks for requests from Files and a sandboxed app, including startup with no Files window, cancellation, loss of the caller and a failed preview.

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
- 2026-12-23T06:49Z answered: option 1 (Ship Quick Look and Open and Save dialogs with Files)
- 2026-12-23T06:49Z The owner, 2026-12-23 UTC
  - “Ship Quick Look and Open and Save dialogs with Files”
  - Sent the decision to Kit, OS and the Files and Quick Look agents. The package choice leaves process boundaries and the interface between those processes open.
- 2026-12-23T06:49Z checked: Define the checks for requests from Files and a sandboxed app, including startup with no Files window, cancellation, loss of the caller and a failed preview.
- 2026-12-23T06:51Z OS confirmed the split. It will wire the chooser into the image once the interface is agreed. T659 tracks the dialogs and T650 the first Quick Look design.
- 2026-12-23T06:55Z Kit confirmed the caller interface and portal backend, and accepted the interface for account folders in T660. The implementation work is now in T650 and T659 with T102, T660 and T664 in Kit.
- 2026-12-23T06:55Z checked: Agree with Kit and OS on which parts ship with Files and which responsibilities remain with the desktop. Record the owner’s choice.
- 2026-12-23T06:55Z done

## Result

D508 landed on main in a7575df26. Files ships Quick Look and the native Open and Save dialogs. Kit confirmed its caller interface and portal work, and OS will wire the chooser into the image.
T650 and T659 cover the working interfaces. The design of the processes and checks on the installed system remain open.
