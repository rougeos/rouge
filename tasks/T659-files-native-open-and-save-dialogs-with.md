---
id: T659
title: Files — Native Open and Save dialogs with Quick Look
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T08:19Z
waiting: the owner
parent: T651
preview: canvas kit/t659-shared-panel: Attach a Picture; Save a Picture
---

## Goal

The owner chose to ship Quick Look and the native Open and Save dialogs with Files in T651.

Share the folder browser, localized folder labels and Quick Look. Keep each dialog’s selection and history separate from ordinary Files windows. Show the dialog with its requesting window.

A person should be able to attach a picture in another app, try several pictures with Quick Look and return only the confirmed selection. The Save dialog should make it clear when an existing item would be replaced.

## Thread

- 2026-12-23T07:23Z agent, iteration 1: Both samples use a mock Mail draft and generated files. They make no portal requests and read or write no personal files.
  - In Attach a Picture, select a picture. Press Space to preview, Up or Down to compare, and Escape to dismiss. Attach it, edit the draft, then try Change Picture and Cancel.
  - In Save a Picture, try a fresh name or double-click 01 Dawn.svg to copy its name. Save asks before replacing a file and defaults to Cancel.
  - your turn: Do the choices and the return to the draft feel clear in both dialogs?
- 2026-12-23T08:17Z agent, iteration 2: Attach and Save now share the Quick Look panel from Files. It leaves the action buttons clear, even in a small window.
  - Select a picture and press Space. Escape or the panel’s close button dismisses just the picture. The chooser’s Cancel and window close return directly to the draft.
  - In Save, try typing a name with spaces in Save As. The field keeps its own name while you compare pictures.
  - The pictures and Mail draft are simulated. I checked the layouts and picture changes offscreen. Live typing, keys and clicks still need checking.
  - your turn: How does switching between comparing pictures and completing the dialog feel?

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
- 2026-12-23T06:55Z Proposed the Files browser with large Cancel and Attach actions, and an independent sample return to Mail. T658 confirmed exact path identity with localized folder labels for the sidebar, rows and folder heading.
  - Kit T664 covers a wider parented dialog and Escape priority. First review will use the full Files frame. Responding to the live Quick Look round first.
- 2026-12-23T07:01Z T666 asks whether dialogs must keep working if the file browser hangs. The Open and Save design can proceed using sample data.
- 2026-12-23T07:01Z The shared macOS build lock has delayed first render for over four minutes. I am preparing the generated Mail sample and checking the active T650 round meanwhile.
- 2026-12-23T07:02Z Attachment sample prepared in Files. It includes a redirected Downloads folder, single image selection, disabled unrelated rows, Quick Look and a sample Mail draft that receives the confirmed name.
  - A disposable copy passed the focused type check and drew four preset states on the T650 toolchain. This worktree still waits for the shared native build lock. No file access, parent binding or preview registration.
- 2026-12-23T07:03Z The owner chose in T666 to run dialogs inside the Files browser process. Reuse the running app without navigating its ordinary window. Keep expensive work in the background and measure whether dialogs respond under load. Revisit the process choice if needed.
- 2026-12-23T07:04Z For T666 measure time to the first usable listing and memory with Files cold, running without a window and busy in another folder. Exercise cancellation while folder scans and thumbnail work are in flight.
  - OS requested two independent callers. Terminate the test instance with both dialogs open and confirm both receive cancellation. Repeat with a closed caller. The portal supplies the caller identity. Confirm Save grants access only to the chosen destination.
- 2026-12-23T07:05Z OS coordinator: followed the owner's choice (T666: the dialogs run in Files' process)
  - The base's part when the portal's backend exists: Files' unit takes the backend's bus name, so a request starts Files without a window; and its restart limit is set so that a few crashes do not stop every app from opening files. Seen on the lab PC on 2026-12-22: after a few restarts in a row the unit refused to start until it was reset
  - To test on the image with a Flathub app: Save gives the one file named and nothing else of its folder
- 2026-12-23T07:06Z OS confirmed in message 4010 that the existing Files unit can start on demand. Ask for a dialog while the test process is suspended and measure the caller response. After a crash a new request must start Files without a browser window. Kit and OS still need to agree on routing under T340 and T341.
- 2026-12-23T07:07Z The Mail return view now uses the same 44-point toolbar as the chooser. The editable sample draft and last confirmed attachment stay with the caller across another request or cancellation.
  - Brought in the same Kit Space and cursor changes as T650 and the centered Quick Look panel. The T666 answer places dialogs in the Files browser process. This sample makes no process calls.
- 2026-12-23T07:08Z Kit reports that the portal in the image can wait indefinitely on a nonresponsive backend. Kit will compare handling a hang in an existing desktop service with a small separate forwarder. The owner will review the choice before implementation.
  - The dialog itself stays in the Files process under D509. A responsive window stays open as long as the person needs it.
- 2026-12-23T07:09Z Prepared the Save sample with a name field, full folder collision lookup and explicit destructive confirmation, defaulting to Cancel. The original draft and destination stay with the caller on cancellation.
  - The new worktree remains queued for its first native module. No second build was started.
- 2026-12-23T07:10Z The attachment chooser followed four timed selection changes in one offscreen session. Noon, dusk, dawn and noon all matched the title and selected filename. These preliminary draws used the T650 module. Save and the Replace File confirmation also drew in both themes.
- 2026-12-23T07:11Z Reviewed the chooser and its return to the sample draft, then Save and Replace File in the preliminary draws. The draft is now fully visible. The confirmation names the file and default action is Cancel. These are samples. The review still needs the matching build and the owner’s design round.
- 2026-12-23T07:12Z T658 and T659 share the same native inputs. T659 keeps its existing place in the queue and should reuse the T658 build. Applied the preview launcher changes from d3866e918 locally to avoid future waits for current modules.
- 2026-12-23T07:13Z The Kit Quick Look check exposed clicks reaching underlying rows and loss of arrow navigation after a control press. Exercise both in the dialog, including clicks over an unselected file and confirming only the intended item. T102 is rerunning the proposed fix.
- 2026-12-23T07:17Z In Save a Picture, opening an existing image copies its name into Save As. It still requires Save and an explicit Replace. Arrow navigation alone leaves the name untouched.
  - The sample typecheck passed in the temporary copy. The first T659 draw has waited 21 minutes in the shared queue, currently behind T642 and T658.
- 2026-12-23T07:17Z blocked: Waiting for the matching native canvas module in the shared build queue. Both samples are prepared. Registration follows their own worktree’s draw.
- 2026-12-23T07:22Z unblocked: The initial draw completed at 07:22 UTC. The launcher reused the T658 native module with matching inputs. Drawing the two focused entries in their own workspace.
- 2026-12-23T07:23Z preview: canvas kit/t659-files-dialogs: Attach a Picture; Save a Picture
- 2026-12-23T07:23Z Registered Attach a Picture and Save a Picture on kit/t659-files-dialogs for the first design round. Focused Files typecheck passed. Both entries, the draft return and the replacement prompt drew in light and dark.
  - In one offscreen chooser, four timed selection changes showed noon, dusk, dawn and noon with matching images, headers and footers. This exercised selection changes without input. Real keyboard, pointer and portal checks remain open.
- 2026-12-23T07:23Z Reviewed Attach with the evening image, Save As and the replacement alert from the matching worktree. The panel and the footer show the same file. Cancel is the default for replacement. Both entries are available in Open Preview with sample files only.
- 2026-12-23T07:32Z Reviewed Kit’s draft for routing the dialogs. The existing plan for one desktop portal service would keep drawing and selection in Files. A responsive chooser could stay open as long as needed.
  - Asked Kit to test a cold start, cancellation during confirmation and two open dialogs. Portal routing and access on Open are still owner choices after the trial.
- 2026-12-23T07:32Z Kit confirmed the three cases for the portal trial and will include window parenting in its design (T664). After the trial Kit will ask the owner in Tasks which program answers the portal and whether Open grants reading only or also writing. No timeout on a person using a responsive dialog.
- 2026-12-23T07:35Z Kit’s revised draft lets each request finish independently and drops late confirmations. A cold start can miss the first check while the dialog opens. The 15 second limit if Files stops responding is still a proposal. During a stall, the caller can receive an error while the dialog remains on screen.
  - A Mail draft closed while another is open should cancel its own Attach request. Losing just a parent handle is a separate case for review. The portal trial has not run yet.
- 2026-12-23T07:36Z Kit clarified modality. A modal dialog holds input in its parent only while its request is alive. Other windows stay usable. Releasing the request should release the parent even if Files is still stalled. Keep keyboard focus on the current window if the person switched away.
- 2026-12-23T07:38Z Kit revised the proposal in #4244. The hold on a modal parent would start when the dialog first appears and end when either window closes or Files stops responding to the compositor. A second Attach press in the same window would be refused while waiting.
  - The portal’s proposed 15 second limit concerns when to return an error. A dialog that appears late should leave the keyboard with the person typing in another draft.
- 2026-12-23T08:10Z Stage the shared Kit Quick Look panel from T650 inside Attach and Save. Keep the existing samples in place through review. Check that the panel fits above the action row, tracks the selected item and lets Save keep its text input.
  - This design trial still uses generated items. It will not authorize access or write a file.
- 2026-12-23T08:10Z Preparing both Mail examples on the same Kit panel as Files T650, in a separate checkout. Keep the registered dialogs unchanged. Reuse the existing 534e88374 host and generated images only.
- 2026-12-23T08:12Z The staged Attach and Save dialogs now use the same Kit Quick Look component and generated pictures as T650. The native module was cloned from that worktree with the same stamp. No native compilation. Focused typecheck passed.
  - Save dismisses the picture on field focus or editing. Escape belongs to the panel while it’s open. Replacement confirmation has its own command scope. Checking the layout and focus draws next.
- 2026-12-23T08:13Z The first narrow draw exposed Quick Look covering the action buttons when centered over the entire chooser. Moving it inside the browser area.
  - The second grouped entry with the same generated picture stayed on Loading at 6115 ms and 6051 ms. Save alone showed it at 689 ms. Sent the reproduction to Kit T102. The old sample remains available.
- 2026-12-23T08:13Z I saw Quick Look cover Cancel and part of Attach in the minimum-size window. Save alone showed High noon, but after Attach the same picture stayed on Loading. Keep the current preview while Kit investigates T102.
  - Keep the whole action row clear. Escape should dismiss the picture first. Clicking the chooser’s Cancel or its window close should cancel the request at once and preserve the draft.
- 2026-12-23T08:15Z The updated chooser keeps the 520 × 240 panel above the action row at 680 × 360. Attach follows the selected generated picture and Save As retains its own name. The focused offscreen Save sample placed the caret after Cover.svg.
  - Kit’s 85c87962c reconciler changed the repeated grouped Save picture from Loading at 6157 ms to the full image at 1032 ms. The narrow case changed from 6106 to 736 ms. The original grouped Kit lake also appeared at 121 ms. I inspected both appearances and sent the result to Kit. No native build or change to the live preview.
  - The chooser window close and Cancel end the request immediately. The panel close dismisses just the picture. The code routes Escape to the picture first. Live keyboard and pointer behavior still need verification.
- 2026-12-23T08:17Z Reviewed the grouped Attach and Save results with Kit’s 85c87962c fix. Both sizes show the picture and leave the action row clear. Compared with separate draws, light pictures match exactly. Dark pictures differ by one level on one toolbar pixel. The replacement prompt still defaults to Cancel.
  - Cleared the corrected design for the next iteration. These are offscreen drawings with generated files. Keyboard and pointer interaction and the real portal remain unverified.
- 2026-12-23T08:17Z preview: canvas kit/t659-shared-panel: Attach a Picture; Save a Picture
- 2026-12-23T08:19Z Registered iteration 2 on kit/t659-shared-panel while the preview was idle. Both entries use the generated Mail draft and pictures. The prior checkout remains available for rollback.
