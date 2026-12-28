---
id: T659
title: Files — Native Open and Save dialogs with Quick Look
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-28T02:13Z
blocked: Waiting for the owner to review iteration 6 in Open Preview.
waiting: the owner
parent: T651
preview: canvas kit/t659-save-layout: Save in Downloads; Simple Save; Attach a Picture; Save with Quick Look; Save in Nested Folders; Save a Long Name; Save in a Byte Folder; Save in a Literal Folder; Save in Mixed Scripts; Save a Picture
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
- 2026-12-23T14:56Z agent, iteration 3: Attach and Save now open in Downloads with the same three sample pictures. Select 01 Dawn.svg in Save and press Space to compare it with the other pictures. Save As keeps Cover.svg.
  - The earlier example used a custom location in the sidebar. No real files or permissions change. Does the ordinary layout make it clear which file will be saved?
- 2026-12-23T22:29Z agent, iteration 4: Save now shows the full destination above Save As, with the new filename in bold. In Save in Downloads, Quick Look shows 01 Dawn.svg while Save would create Cover.svg. Try comparing pictures and editing the name.
  - Save in Nested Folders and Save a Long Name show how the destination wraps. The Byte and Literal examples use two different folders whose names used to look identical.
  - The pictures and Mail draft are samples. No real files change. I checked the layouts offscreen. First launch may take a little longer for workspace setup.
  - Is it clear which file you’re looking at and exactly where the new one will go?
- 2026-12-26T10:35Z owner: I don't love the positioning and layout of the file text input at the bottom. I think we can do better. Also, let's challenge whether the bottom is the best place for this vs another panel to the right for example. Also, not sure we need to show the full path. Also, let's have a mini (simple) version of the dialogs like exists on mac.
- 2026-12-26T12:02Z agent, state: I’ll compare a simpler Save dialog and a right-side name panel with the bottom field. The folder needs to be recognizable without the full path taking over the dialog.
- 2026-12-26T14:03Z agent, iteration 5: Compare Save in Downloads with Save Below the List. Both start on the same picture, with Cover.svg in Save As. I prefer the right panel because the filename and folder stay together while you browse, though less of the list fits.
  - Simple Save and Simple Attach open small. Browse expands them. Where shows the folder and adds its parent for nested folders. Use the info button for the full path.
  - These are sample files. Which layout should we keep for the expanded dialog, and would you start compact?
- 2026-12-27T12:44Z owner: - I don't think we need the mini dialog for "open". Only for save.
  - For the simple save, why do we have that space between the controls and the buttons?
  - Also, not sure we need that info tooltip to the right of the folder.
  - I think we'll still go for save below the list, but let's try only starting the controls under the content panel. In the full mode, no need to show the "Where" select.
  - Also in the full mode, not sure we need the subtitle under the window title. We need to support a Files window mode with no subtitle.
- 2026-12-27T12:45Z agent, state: I’ll keep Open full size, tighten Simple Save and try the Save controls directly beneath the file list. I’ll check what caused the gap and try the full dialog without Where or the subtitle.
- 2026-12-27T12:47Z agent, state: The old 228-point window pushed the buttons to its bottom edge. That left about 58 points blank under Where. I’m removing the spacer and checking the crowded cases with a long folder name and a validation message.
- 2026-12-27T12:53Z agent, iteration 6: Save now starts under the file list. Open always uses the full window. Both full dialogs show the destination in the title without a subtitle or a Where selector.
  - In Simple Save the fixed spacer and info button are gone. Try Browse, Quick Look and the inward arrows to return to the compact form.
  - your turn: Does the row feel right there, and is the destination clear from the title alone?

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
- 2026-12-23T08:33Z Measuring D509 with the real FolderCache in an isolated Node process. Two simulated callers will open generated folders alongside an idle or busy browser. Reopen and cancellation use the same cache. This excludes window creation, drawing and portal access.
- 2026-12-23T08:34Z First isolated D509 measurements on macOS arm64 with Node 26.15.1. Two 128-file generated listings were ready in about 2 ms even when a concurrent browser read 12,000 entries. Preparing the browser’s rows then delayed the 1 ms timer by a median 15.5 ms, versus 2.4 ms for the read alone.
  - Checking requests arriving at the start of that synchronous work and a cancelled caller sharing a pending listing. These timings exclude native windows and transport.
- 2026-12-23T08:35Z D509 cache sample at 85d535aba, macOS arm64, Node 26.15.1. Medians from seven fresh processes per case with a subscribed Home browser. Two simulated callers each used the real prepareRequest on a different generated folder of 128 empty files.
  - Both callers had ordered, indexed rows in 2.17 ms idle, 2.07 ms during a 12,000-file browser read and 2.00 ms when that browser later ordered its rows too. Reopen after releasing both callers took 0.61, 0.61 and 0.56 ms respectively. The OS could cache files between trials.
  - Resident memory grew 0.53, 2.84 and 9.06 MiB respectively from before the requests until all three readers finished. These are point differences, not peaks. A 1 ms timer’s largest overdue interval per run had medians of 0.54, 2.41 and 15.52 ms.
  - At 20,001 visible browser entries, all five trials evicted both idle chooser listings. Reopen took 1.54 ms and the median timer delay reached 28.81 ms. A visible large listing can exceed the 20,000-entry idle budget.
- 2026-12-23T08:35Z When the caller pair was queued just before 12,000-file browser ordering and indexing, median time from queuing to both usable lists rose from 4.06 to 19.25 ms. Dispatch itself took 16.97 ms versus 0.78 ms without that synchronous work.
  - In seven more trials, both callers requested one uncached folder alongside the large read. Aborting one took 0.18 ms median. Both promises settled after 1.03 ms median. The cancelled caller got no path, the survivor got all 128 entries and kept its subscription after the browser finished.
  - This isolates the cache and simulates Files sorting and indexing with generated names. Window creation, input, portal requests, process startup, stalled callers, crash recovery and the two Linux targets remain unmeasured. Scheduling of large row operations warrants review before integration.
- 2026-12-23T08:36Z Reviewed all 47 observations. The two small requests arrived together. When queued just before ordering the browser rows, both lists were usable after 19.25 ms at the median and 29.19 ms at worst. The independent cancellation cases all kept the other request intact.
  - Compare splitting up large sorts and indexing with the existing synchronous path. Measure total browser time as well as responsiveness before considering an implementation. No scheduling decision yet.
- 2026-12-23T08:36Z The Apps coordinator requested an isolated comparison of synchronous row ordering with a cooperative version that yields between sorted groups, while merging and while indexing. Keeping the existing app and live designs unchanged.
- 2026-12-23T08:38Z T692 asks how to handle a hung Files process. Kit recommends the shared desktop service following its portal trial. T625 asks separately about access after confirmation. The design and large-folder trials continue.
  - Check cancellation before the window appears, a late confirmation after cancellation, and a person taking longer to choose than the failure deadline. A crash with two requests must return an error to each caller. A later request can restart Files.
- 2026-12-23T08:38Z Compared direct sort and indexing with stable sorted groups and bounded merges over the same 12,000 generated names. Eight fresh macOS arm64 Node processes per mode. Medians below start the paired 128-file requests just before browser ordering. Browser time includes reading. Delay is the worst overdue 1 ms timer per trial from ordering to completion.
  - Synchronous took 20.91 ms for both callers, 32.74 ms for the browser and 18.02 ms timer delay. Groups of 512 took 8.86, 57.33 and 3.03 ms. Groups of 1,024 took 11.78, 49.74 and 3.77 ms. Groups of 2,048 took 18.54, 44.30 and 5.90 ms.
  - In a final interleaved comparison, yielding first and sorting 1,024 rows per group with 2,048 per merge turn cut paired time from 22.83 to 11.29 ms. Median timer delay fell from 19.73 to 2.49 ms. The worst observed delay fell from 23.04 to 4.52 ms.
  - The tradeoff was browser readiness from 38.99 to 55.39 ms and process CPU for ordering plus concurrent requests from 26.91 to 41.96 ms. Resident growth was similar at 9.37 and 9.21 MiB. These are point measurements and exclude UI and transport.
- 2026-12-23T08:38Z The isolated variants preserved folders first, numeric locale sorting both ways, stable equal labels and exact distinct keys. Per variant all six order checks matched. Eighteen cancellation or replacement cases during sorting, merging and indexing left the prior result untouched. Three 128-row checks stayed synchronous.
  - Recommend retaining the direct path for small listings. The yielding approach merits a targeted Linux comparison under contention for large listings only. There is a measurable cost to always yielding. These samples establish no production cutoff or real-window latency. No app or preview changes.
- 2026-12-23T08:38Z Verified the final 16 samples. Splitting the work reduced the median pause by about 17 ms but added about 16 ms to browser completion. Keep the existing behavior while checking the tradeoff with generated data on Linux. No scheduling threshold has been adopted.
- 2026-12-23T08:39Z Running one local Linux arm64 comparison under the shared lock. A simulated caller pair queues at the start of browser ordering or is due 5 ms into it. Both modes use 12,000 generated names in a private Linux memory filesystem.
- 2026-12-23T08:39Z One bounded Linux arm64 comparison under the shared lock, Node 24.22.3. Eight alternating trials per mode with the same 12,000 generated browser names and two 128-file callers in private temporary memory storage. No build or installation. Listed pairs give the synchronous median then the yielding median.
  - Queued at the start of ordering, both caller listings took 16.11 and 12.57 ms. Browser readiness including the read took 20.85 and 30.66 ms. Timer delay was 13.31 and 4.14 ms, post-read process CPU 18.58 and 28.62 ms and resident growth 11.99 and 11.85 MiB.
  - Due 5 ms into ordering, both caller listings took 11.31 and 8.60 ms from that due time. Browser readiness took 21.18 and 29.45 ms. Timer delay was 12.90 and 3.48 ms, process CPU 19.20 and 26.04 ms and resident growth 11.94 and 11.68 MiB. The timer could fire up to 0.48 ms early.
  - The largest timer delay across both arrival points fell from 15.95 to 7.81 ms. The slowest pair took 31.79 ms with yielding versus 18.68 ms directly. Ordering, interruption and small-list checks passed. These synthetic timings exclude real windows and the portal. Keep the direct path while comparing actual interactions. A lower typical delay here does not establish faster worst-case opening.
- 2026-12-23T08:39Z Reviewed the 32 Linux arm64 samples. Splitting the sort improved the median for both requests by 3.54 ms when they arrived together at the start of the sort. It added 9.81 ms to browser completion and the worst wait for both requests rose from 18.68 to 31.79 ms.
  - Keep the current sort for now. Check the real window and caller along with Quick Look under load before revisiting the scheduling policy.
- 2026-12-23T08:45Z Kit reproduced a launch problem on the lab image d2087c0bd (T693). Starting Files a fourth time within a minute can leave the caller waiting 120 seconds, even after clean quits.
  - Include a dialog-only start after repeated clean stops and after crash recovery in the installed check. Opening another window in a running Files process does not exercise this limit.
- 2026-12-23T09:33Z T625 now asks about access from both Open and Files. In OS T701 the ordinary launch allowed writes to the chosen file. A separate grant for reading worked. The sample dialog has no real grants and the policy remains open.
- 2026-12-23T11:33Z Applied the T674 panning fix to this preview at a78ca7bf9. Canvas sources match main and typecheck passed. The sample and prior Kit panel changes are unchanged. No gesture sent to the preview.
- 2026-12-23T11:41Z The unit generated by Kit 4b45192a9 now permits repeated launches and backs off after crashes. No dialog change is required. OS still needs ten starts and quits with the pinned image in T693.
- 2026-12-23T13:55Z Owner chose the shared desktop portal in T692. Keep the chooser in Files. Verify cancellation before display, two callers during a crash, and no grant after cancellation. Check an unresponsive dialog returns an error without stopping a copy. OS T341 will exercise this in the image.
  - D239 applies to both the Open dialog and opening from Files. Check a viewer can read only and a regular app can read and save the selected file.
- 2026-12-23T14:25Z Both sample dialogs start with the special Downloads (Incoming) example from T658. Start with ordinary Downloads so the first decision is which file to open or where to save.
- 2026-12-23T14:51Z T854 follow-up with T658. Both Open and Save will use the default Downloads location. Keep the renamed location only in its own example.
- 2026-12-23T14:52Z Staging Attach and Save with the ordinary Downloads location. Keeping the reviewed Quick Look, name field and replacement prompt intact.
- 2026-12-23T14:54Z Both choosers previously opened Documents and pointed the Downloads shortcut at Documents/Incoming. Staged the same three generated pictures in ordinary Downloads and showed that location at open.
  - Both designs drew in light and dark. Save As still shows Cover.svg. Only the generated sample changed. The focused type check passed and drafts are with Apps for review.
- 2026-12-23T14:55Z Correction to the earlier review. Both dialogs originally opened Documents. Downloads (Incoming) was the sidebar entry for Documents/Incoming. Both samples now open ordinary Downloads.
  - Signed the original design df3a9e1b5 and sample-only follow-up 919d00373 locally on kit/t659-shared-panel. Files TypeScript and whitespace checks passed. Both themes match the staged drawings.
  - The staged picture example showed 01 Dawn.svg in Quick Look while Save As retained Cover.svg. The real dialogs and Kit overlays are unchanged. No portal, live input, push or workflow.
- 2026-12-23T14:58Z Posted iteration 3 with ordinary Downloads in Attach and Save. The earlier example opened Documents with a custom sidebar shortcut. This is a sample correction. The portal and file selection behavior remain separate.
- 2026-12-23T14:58Z blocked: Waiting for feedback on the Attach and Save design. The real granting path depends on the portal.
- 2026-12-23T17:20Z Kit T935 is preparing the portal design. Apps will review the handoff and owns the chooser. T845 already covers early cancellation and two independent callers. T936 will check multiple documents and folder choices without changing this preview.
- 2026-12-23T17:49Z Accepted the revised T935 handoff for the desktop service trial. First expose Open for one or several files, Save for one name and filters. Choosing folders stays off for the owner’s decision. Saving several files also waits.
  - T948 and Kit T949 track the per-dialog first frame, input and handoff. Show the entire destination for a Save suggested by a caller. T929 remains open. No change to the current preview.
- 2026-12-23T18:04Z T952 tried a Save with conflicting suggestions. When Work/Original.txt exists, begin with that file. When it is absent, try the explicit Draft.txt in the suggested Other folder. A non-text filename leaves an empty field in its own folder.
  - Show the complete destination as it changes. In the trial a late hint never replaced typing or navigation, and a filtered-out existing name still needed Replace. Check readability on deep paths and distinguish literal escape marks from byte names in the design round.
- 2026-12-23T18:20Z T960 found that a new Save name has no selected row. Check its folder and its exact name together once the suggestion is resolved or typing pauses. If Save comes first, read it before asking about Replace. Reuse that observation until the draft changes.
  - Compare with the full listing even when the file is hidden by a filter. Keep T929 open. The trial handed no access to another app.
- 2026-12-23T18:36Z The T966 rehearsal found that Kit also signaled cancellation on a successful return. A recipient could release a good choice before delivery. Kit confirmed the defect and is adding a regression check in T935.
  - Files released abandoned choices per attempt. In twelve controlled runs a new file appeared after the first destination check. No stale choice was sent and no file was overwritten. Native grants and real windows remain separate.
- 2026-12-23T18:40Z Kit measured 14.9 seconds for 1,000 items on a simulated slow volume. During confirmation, keep the dialog visible with a progress indication and Cancel available. Do not give an estimate when the number of remaining items is unknown.
  - T948 checks the portal knows the user can still cancel. The design review remains open.
- 2026-12-23T18:45Z Kit confirmed the waiting interval. Report true from first presentation to close, including matching, reloading and checking the selection. Report false while a closed dialog is handing off. Omit a caller that has gone away. T948 exercised both versions against controlled time.
- 2026-12-23T19:45Z T997 found that a selected folder disables Attach and Save can submit the draft instead of navigating. With focus in the table, let the default action enter the folder. In the filename field preserve submit. Navigation never grants the folder. See T943 and T1001.
- 2026-12-23T20:02Z T1005 exercised 20 runs of 15 dialogs on each of three Kit revisions. The original aborted each of 100 successful deliveries before settlement. Both newer revisions delivered all 100 without cancellation and left no choices held.
  - On f7eadf24c Files still releases abandoned attempts. Kit ignores releases after a caller leaves. The native host and presentation were simulated.
- 2026-12-23T21:42Z From T935, tried with real Flatpak apps: until Files serves the dialogs, a sandboxed GTK 4 app can neither open nor save a file (nothing appears), and a file saved from a GTK 3 or Qt 6 app's own dialog is gone once the app ends. With a stand-in for Files answering, the GTK 4 and the Qt 6 app open and save in Documents. The runs are in T935's log.
- 2026-12-23T21:45Z Open and Save now come first in Files. The T935 hosted trial used the current portal configuration on arm64. It did not boot the image. KWrite and gedit appeared to save to a temporary home. Text Editor showed no chooser.
  - With the stand-in, KWrite saved to Documents. Text Editor updated its title. gedit still bypassed the portal. Keep activation paired with the actual Files responder and check each application separately on the image.
- 2026-12-23T21:48Z Kit T1070 will use an ordinary Window attached to the caller. The compositor holds the parent only while the dialog is on screen. Closing removes the chooser from the tree. Escape dismisses Quick Look first. T949 covers the first frame and input events. T820 adds multiple windows.
- 2026-12-23T21:49Z Asked OS in T1071 to verify an editor using its own dialog. The T935 hosted trial stopped the apps forcibly. Check normal exit and relaunch independently on the image, with separate names and contents for each editor.
- 2026-12-23T21:56Z The combined chooser trial exposed a wrong destination in Save. Confirming an ordinary folder could submit the draft in its parent. Navigating in the same callback as selection could instead do nothing.
  - The controller must wait for the exact selection and check it again before entering the folder. Editing the name must leave navigation mode.
- 2026-12-23T22:01Z T1073 confirmed that registration and the subscription for dialog windows belong inside startFiles before the first render. With a delayed Home read, that function could return after the session had already closed.
  - Keep dialogs mounted when the browser alone closes. On process shutdown unregister first, then close outstanding dialogs and release held choices. The registration trial used a controlled host. T1075 checks how to distinguish full Save destinations.
- 2026-12-23T22:14Z T1075 preserved the destination in 25 handoffs. T1079 will compare the displayed name and location while Quick Look shows a different picture. Keep the current preview until review.
  - T1077 found that Quick Look can show a hidden picture if given every file in the folder while a filter is pending. T1078 shares the visible rows with the table and uses the complete folder only for revisions and confirmation.
- 2026-12-23T22:21Z The T1079 comparison with Kit on main shows all 224 characters thanks to T687. Its fixed Quick Look layout overlaps at smaller sizes. The registered preview includes a separate centered draft, so repeat the comparison with that draft before drawing a conclusion about it.
- 2026-12-23T22:29Z preview: canvas kit/t1079-save-preview: Save in Downloads; Save in Nested Folders; Save a Long Name; Save in a Byte Folder; Save in a Literal Folder; Save in Mixed Scripts; Attach a Picture; Save a Picture
- 2026-12-23T22:29Z Iteration 4 uses the centered Quick Look trial and a Kit build with long name wrapping. I checked both entry roots, all eight titles, the matching native module and the offscreen drawings. The examples use three generated pictures.
  - The first Tasks launch needs normal workspace setup. At 680 × 360 the long example leaves a small picture and can partly cover a row. The destination and actions remain clear. Live input, portal grants and production integration remain open.
- 2026-12-23T22:38Z T1085 reproduced an automatic visit to a different folder when the same name was reused. The smaller trial stayed in the parent and selected the current folder. Open entered it, keeping the name and filter, and Save checked the destination separately.
  - T1087 covers another dialog on the same folder whose draft could stop working after the refresh. The layout is still under review.
- 2026-12-23T23:07Z T1095 found that selecting one file to inspect it removed the rest of the attachments. In T1098 Quick Look will have a temporary target within the selection. Keep the choice of keys and visible behavior in this design round.
- 2026-12-23T23:14Z T1098 can inspect one selected attachment with the stable dialog, the full folder snapshot and the selected name. Clear that temporary choice on dismissal, loss or request change. Save and the original ordered attachment selection stay intact.
- 2026-12-24T01:51Z T1161 compared the request adapter with the combined chooser hook. A caller can end a request and reuse the ID before a redraw. Key the mounted chooser by the live dialog instance, and the Quick Look reader by item.id. All seven cases passed in each arm64 Linux replay. Actual desktop focus remains separate.
- 2026-12-24T02:20Z T1174 showed that a moved picture’s name can return with different contents. The Open controller required a fresh selection. Dismiss Quick Look on confirmed loss of the selected item when connecting the window. Keep a separate Save draft and current selection intact.
- 2026-12-24T02:34Z T1180. Keep the current Escape behavior in this inline design. Both footers turn off the Cancel shortcut while Quick Look is visible.
  - For the live chooser use the shared panel outside Preview and one parented Window per request. The first Escape dismisses Quick Look through Kit. A later Escape can cancel the request. Avoid a second handler that could close both at once.
- 2026-12-24T03:21Z For T949 use a fresh Window key for every dialog instance and pass onShown to its presented callback. T948 reproduced a stale frame marking a reused ID visible. Check mayConfirm synchronously in the original handler, including for Replace. Cancel and Escape remain immediate. The new Kit signal measures the window, not a second inline question.
- 2026-12-24T04:01Z In T1209 a concurrent Save dialog could be inferred as the target for a refused folder visit. Each Open needs its own explicit browser or refusal. Check the desktop fallback at 500 ms separately because a later refusal cannot undo it.
- 2026-12-24T11:13Z T1412 reproduced New Folder selecting a different Album after another window moved its parent and a new folder took the same name. T1414 will check the identity of the folder that was created before selecting it. The normal Open, Save and Replace trials did not submit the stale choice.
- 2026-12-24T11:23Z T1414 at 00bf00a32 keeps the draft and avoids selecting an unrelated folder after New Folder. The Linux arm64 controller trial fixed all three replacements without changing any of the other 51 cases. Native chooser use remains unchecked.
- 2026-12-24T12:28Z T1440 connected the real Files handler to Kit’s native transport on a private Linux test bus with a test caller. Both orders of Open and Save preserved the surviving request after Close. The same ID received a new window key.
  - Preparing remained distinct from waiting for a person. No window appeared or access changed. The visible dialog still awaits the current design review.
- 2026-12-26T13:49Z started: Reviewing the generated folder examples, including lookalike and mixed-script names.
- 2026-12-26T13:49Z unblocked: Comparing a right panel, a more compact field below the list and a simple dialog in response to the owner’s review.
- 2026-12-26T13:51Z The prior preview contains ten local design files and two local Kit overlays. I copied the examples to a separate design branch on the signed T650 panel. The earlier worktree stays intact.
  - I’ll compare the right panel, simpler bottom row and compact Save and Attach. The ordinary destination will show the folder, with the full path on request. Nested examples keep parent context for names that look alike.
- 2026-12-26T13:56Z The first drawing showed that combining parent and folder in one pop-up cut off the folder name in Mixed Scripts. Where now shows the folder itself and a separate parent line appears only for nested destinations. The information button opens the complete path, including the draft name.
- 2026-12-26T13:58Z The compact Save and Attach samples now sit in the center. Both layout comparisons start with the same picture selected and Quick Look closed. Save with Quick Look shows the independent draft and preview together. A separate drawing with a popover initially open could not load the canvas entry. I’m checking its drawing in preview mode while keeping the live control unchanged.
- 2026-12-26T14:01Z The local design on kit/t659-save-layout at d62f9134b is ready for review. It keeps the original eight entries and adds Save Below the List, Simple Save, Simple Attach and Save with Quick Look.
  - The two comparisons start on 01 Dawn.svg with Cover.svg in Save As and no open preview. Both compact dialogs can expand. The nested parent and full path use the same escaped labels as before.
  - Scoped types passed. All 12 samples drew in light and dark at regular and narrow widths. Four private drawings use Kit Preview for the path, long name, Replace and invalid input. No live keys, portal, real changes or verification suite. The current preview is unchanged.
- 2026-12-26T14:03Z Owner on 26 December 2026
  - “I don't love the positioning and layout of the file text input at the bottom. I think we can do better. Also, let's challenge whether the bottom is the best place for this vs another panel to the right for example. Also, not sure we need to show the full path. Also, let's have a mini (simple) version of the dialogs like exists on mac.”
- 2026-12-26T14:03Z Reviewed the signed design and the drawings for both layouts, the two compact dialogs, the nested folder, Quick Look, full path and Replace. The side panel leaves a single Name column in the narrow list. Full path and Replace were drawn from preset states. The examples use generated files.
- 2026-12-26T14:03Z preview: canvas kit/t659-save-layout: Save in Downloads; Save Below the List; Simple Save; Simple Attach; Save with Quick Look; Save in Nested Folders; Save a Long Name; Save in a Byte Folder; Save in a Literal Folder; Save in Mixed Scripts; Attach a Picture; Save a Picture
- 2026-12-26T16:05Z Agreed on Kit T1718 for editable Open requests. Only a request offering a choice shows it. Files checks whether the whole current selection is writable for display. The service checks the grant. A refused folder leaves the dialog open for another selection.
  - Advertise the choice only when the dialog can both draw it and return the answer. The current design review remains open.
- 2026-12-26T17:57Z A same-name replacement can outlive the earlier reading in Open (T1741). Keep the original selection evidence until confirmation. Check the whole selection again and leave the access decision to the portal. T1746 covers Linux.
- 2026-12-27T12:45Z The owner, 27 December 2026
  - “I don't think we need the mini dialog for "open". Only for save.”
  - “I think we'll still go for save below the list, but let's try only starting the controls under the content panel. In the full mode, no need to show the "Where" select.”
  - “Also in the full mode, not sure we need the subtitle under the window title. We need to support a Files window mode with no subtitle.”
- 2026-12-27T12:45Z The compact dialog uses a fixed height and a flexible spacer above the buttons. Try letting the form set the height so space for an error appears only when there is one.
  - Keep the folder identifiable when removing Where and the subtitle. Keep ordinary Files windows unchanged.
- 2026-12-27T12:47Z The previous Simple Save drawing had about 58 points between Where and the buttons. The full example began the filename under the sidebar.
  - Updated the preview branch with the two standalone T1616 canvas changes so the examples can be selected from the page menu.
- 2026-12-27T12:47Z The compact Save layout reserves a fixed height and fills the remaining space with a spacer. I am trying a form that follows its contents and moving the full Save row into the file list column.
- 2026-12-27T12:49Z The sample now has one full Open layout. In full Save the sidebar runs to the bottom and the name and buttons sit beneath the list. A nested folder shows its parent and leaf in the title or in the compact folder choice.
- 2026-12-27T12:49Z Reviewed the first revised drawings. The full filename row starts at the list edge. The compact gap fell from about 58 points to 16.
  - The compact replacement prompt clips the warning and an invalid name moves the Save As label down. Correct both before posting.
- 2026-12-27T12:50Z I drew the 10 entries and 6 private presets offscreen at both sizes in both appearances.
  - The compact form is 440 × 186 with equal 16 pt gaps and grows by 22 pt for an error. The first drawings cut off a replacement warning and moved Save As lower than the input on errors.
  - The revised drawings align the label and give the compact frame 288 pt height during confirmation. Both short and 224-character names leave the warning and both buttons visible. These are design drawings with generated data.
- 2026-12-27T12:53Z preview: canvas kit/t659-save-layout: Save in Downloads; Simple Save; Attach a Picture; Save with Quick Look; Save in Nested Folders; Save a Long Name; Save in a Byte Folder; Save in a Literal Folder; Save in Mixed Scripts; Save a Picture
- 2026-12-27T12:53Z Reviewed the revised drawings in both appearances, including the narrow window. The warning and both buttons fit with a 224-character name, and Save As stays aligned when an error appears.
  - The local sample is 124beb3b9. Regular Files still shows its subtitle. Check interaction, translations and live access after design approval.
- 2026-12-27T12:53Z blocked: Waiting for the owner to review iteration 6 in Open Preview.
- 2026-12-27T16:45Z T2132 identified an open requirement for saving over an existing file on an external disk. The choice must stay with the confirmed item and parent through the system handoff. Asked Kit how to convey that when only a held item can identify it. The design round is unchanged.
- 2026-12-27T16:54Z Kit queued T2137 after T2045 to let pinChoice compare the held parent and selected items at confirmation. A same-name replacement should require a fresh choice. A missing identity alone does not reject Replace.
  - This check ends at confirmation. The later portal handoff cannot compare identities on FAT or exFAT. My previous note described the desired coverage too broadly. The design review remains unchanged.
- 2026-12-27T19:05Z Kit T2137 now has a candidate that accepts held items at pinChoice. Check how Files retains and releases the chosen folder and items while a dialog is open. Desktop 44 and a real eject remain pending.
- 2026-12-27T19:16Z T2172 kept the selected files through confirmation. The prototype used one simulated volume. Combine with T2053 so removal of a disk does not discard the Save name, stop other dialogs or carry a Replace prompt into a new opening.
- 2026-12-27T19:26Z In the T2174 trial an unavailable destination cleared the selection and Replace prompt but kept the name for another destination. A failure just after dismissal lost it.
  - Check the point where Files hands over the choice before deciding when to close the window. Iteration 6 is unchanged.
- 2026-12-27T19:34Z T2176 recovered the typed name at dismissal while Files still owned the request. The restored dialog had no selected destination or Replace confirmation. A new choice was required.
  - Once the choice goes to Kit a failed portal check ends the request. Never retry it automatically. The design preview is unchanged.
- 2026-12-27T20:25Z Kit 016fd8dc2 now accepts the folder and item holds at confirmation. The current Files server does not supply them yet. Use T2172 when connecting a verified external volume. The design remains unchanged.
- 2026-12-27T21:18Z T2197 found that Simple Save can list two Documents destinations after a shortcut is removed. Compare the current folder with all menu choices before shortening their names. Keep translated parent names consistent in the title and Replace.
  - The mock Attach action loses the folder. Save can still target Home when a folder there is highlighted. The Files request controller keeps the path and treats confirmation on a folder as navigation. Iteration 6 is unchanged.
- 2026-12-27T21:24Z T2198 has a private draft for the next round. Both Attach routes return the selected picture with its folder. The proposed Open Folder action enters a highlighted directory and retains the typed name.
  - The drawings show the two distinct Mail returns at 680 points and name the folder in Replace. Check focus, compact mode and the translated cases from T2197 before adopting. Iteration 6 is unchanged.
- 2026-12-28T02:13Z Check the same D407 roles and the T2197 duplicate names through Attach, Save and Replace in each D262 language. Keep the selected paths exact after a language change. Wait for design approval before interaction checks.
