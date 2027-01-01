---
id: T2885
title: Files: enable deleting files (Move to Trash, Trash view, and Empty Trash) on installed images
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-01T21:30Z
parent: T1451
preview: canvas kit/t2885-trash: Apps/Files/Trash/Original folders; Apps/Files/Trash/Move to Trash; Apps/Files/Trash/Put Back; Apps/Files/Trash/Keep both files; Apps/Files/Trash/Delete Immediately; Apps/Files/Trash/Empty Trash
priority: high
---

## Goal

Expose deleting files (Move to Trash, Delete Immediately / Empty Trash, keyboard shortcuts, and context menu) in the running Files app on Rouge images.

Owner, 2026-12-30 (M1 Air on Image 34):

we're missing a trash in the dock, and the ability to delete files from Files.

Coordinate with OS on the second half of T783 (which currently blocks T1451 by leaving fresh accounts without the private Trash mount) and with Kit on the Dock Trash item, so a user on M1 Air can move files to Trash, view Trash, put items back, and empty Trash from Files.

## Thread

- 2026-12-31T07:26Z agent, iteration 1: In Files, is it clear how to get a file back and that emptying Trash deletes everything in it permanently?
  - In the Move to Trash example, right-click Weekend notes.md and choose Move to Trash. Open Trash under Locations, select the note and click Put Back.
  - In the Keep both files example, Home already has a Garden plan.pdf. Check the proposed new name. The Empty Trash example shows the warning you would see before deleting all four items. Cancel is the default. Only sample files change.
- 2026-12-31T09:28Z agent, state: Adding an example for deleting one folder from Trash so you can compare it with emptying the whole bin. The examples use sample files.
- 2026-12-31T09:32Z agent, iteration 2: Is it clear from the warnings that “Delete Immediately” deletes just the chosen folder and its contents, while “Empty Trash” deletes all four items?
  - Open the “Delete Immediately” example. Read the warning for “Trip photos” and click Cancel. Then read the warning in the “Empty Trash” example. Both examples use sample files.
- 2026-12-31T11:05Z owner: We need to more clearly decide the rules for primary buttons in dialogs. As a general rule I think the highlighted button should be the main action. Isn't that the macOS rule?
  - But yeah the dialog text is clear.
  - And to check: delete immediately is a different shortcut?
- 2026-12-31T11:14Z agent, state: seen
- 2026-12-31T11:14Z agent, state: In this preview, Delete and the usual Move to Trash shortcut only move items to Trash. Delete Immediately is a separate menu command in Trash and has no shortcut yet. I’m checking the Mac conventions for both the shortcut and the highlighted button with Kit.
- 2026-12-31T11:15Z agent: Yes for an action you chose. Apple’s alert guide uses Empty Trash as its example. Return confirms it, and Escape cancels. If a dialog warns about a different consequence, it can leave both buttons unhighlighted. I’ll show the two Trash warnings with the action you chose highlighted and take the general rule to Kit.
  - https://developer.apple.com/design/human-interface-guidelines/alerts
- 2026-12-31T11:17Z agent, iteration 3: Should Return confirm Delete Immediately and Empty Trash when you’ve chosen those commands?
  - In each example, Return now confirms the highlighted action. Escape cancels. In Delete Immediately, cancel and select Trip photos in Trash. Option-Command-Delete brings the warning back. Then open the Empty Trash example to try it for all four items.
  - Only sample files change. Command-Delete in Home still moves a file to Trash.
- 2026-12-31T11:19Z agent, state: no answer needed: Kit has the shared decision about Return in T2938. One answer there covers both Trash warnings. The Files preview remains available to try the two shortcuts.
- 2026-12-31T14:01Z agent, state: Adding an example with two files of the same name from different folders and one whose original folder is unknown. It uses only sample files.
- 2026-12-31T14:03Z agent, iteration 4: Does the Trash view make it clear which report you’ll get back and why you can’t put the notes back?
  - Click Open Preview and choose the example named “Original folders”. Meeting notes.txt is selected. Look at the Put Back button and the message below the list.
  - Select the Report.pdf from Downloads and click Put Back. When Downloads opens, click Trash in the sidebar to see which copy remains. Only sample files change.
- 2027-01-01T21:28Z owner: Yes all of that works.
- 2027-01-01T21:30Z agent, state: Thank you. I’m bringing the Trash view, Put Back, Delete Immediately and Empty Trash into the current Files, then it goes through the full checks.

## Done when

- [x] Coordinate with OS T783 so Trash is provisioned on fresh accounts in published images (unblocking T1451).
- [ ] Files exposes Move to Trash (context menu + keyboard shortcut), Trash view, Put Back, and Empty Trash / Delete cleanly in the running app.
- [ ] Verified end-to-end on a Rouge image on both architectures.

## Log

- 2026-12-31T07:19Z started: The owner reported missing Trash and file deletion on the Air with image 34. Start with the Files preview using sample items. Check the current Home controllers and agree with Kit on opening Trash and requesting Empty Trash from the dock.
- 2026-12-31T07:20Z Preparing a Files List preview over sample data on desktop 84. Keep the Trash location separate from ordinary Home folders. Put Back will offer another name when Home already has that item. Empty Trash is a design question only.
- 2026-12-31T07:20Z Kit and Apps agree that Files shows the confirmation before emptying and handles the items. The dock needs the empty or full state, a count for accessibility, Open Trash, a request to empty it, and a way for dropped items to reach Files without the dock reading paths. Confirm the source of the count with OS.
- 2026-12-31T07:21Z OS has started the second half of T783 for new and existing accounts. Kit is reviewing the dock in T2884. Proposed that Files provide a count while windowless and report unavailable separately. Verify the Home mount and both folders before presenting Trash as usable.
- 2026-12-31T07:21Z OS targets image 36 or 37 if more work is needed. New accounts will start with Trash and existing accounts will move once at sign-in. Images 33 and 34 can already read both layouts. Verify a missing private mount gives an unavailable status.
- 2026-12-31T07:22Z Proposed the Files interface to OS and Kit. Count payloads up to 1,000, including those missing their original location. Do not count a record without a corresponding item. Watch for changes while subscribed and release at sign-out. The dock requests confirmation in Files. A drop waits for an actual outcome and never silently retries.
- 2026-12-31T07:23Z The sample uses the existing List menu and a separate Trash table with original folders and dates. The preview offers the shortcut from T081 and Delete only while the list has focus. The Empty Trash dialog uses Kit’s Cancel default.
- 2026-12-31T07:23Z Correction from Kit after reading the drag support. The dock receives the dropped paths. It cannot pass the drag itself. Keep dropping unavailable until Kit supports dragging Files selections and Files can match the offer and identities. Open and request confirmation to empty can go first. Kit T2889 covers removing only the confirmed item.
- 2026-12-31T07:25Z The four canvas entries on kit/t2885-trash passed the Files type check and rendered offscreen in light and dark. I also inspected Move to Trash in the row menu.
  - Only sample Home files move. Put Back reveals the restored item. Keep Both proposes a free name. Empty Trash counts every item and defaults to Cancel.
  - No real files, system calls, interactive tests or installed images were involved. The Apps coordinator has the preview for review.
- 2026-12-31T07:26Z preview: canvas kit/t2885-trash: Apps/Files/Trash/Move to Trash; Apps/Files/Trash/Put Back; Apps/Files/Trash/Keep both files; Apps/Files/Trash/Empty Trash
- 2026-12-31T07:26Z I read the preview code and checked Home, Trash, the name conflict and the confirmation. The sample moves one Home file at a time. Single-item permanent deletion, unavailable locations and the dock remain separate.
- 2026-12-31T07:26Z blocked: In Files, is it clear how to get a file back and that emptying Trash deletes everything in it permanently?
- 2026-12-31T07:40Z Kit is working on selected drags in T2888 and confirmed removal in T2889. Asked for the outcome of each confirmed item, retaining its restoration record until the item is gone. Leave later arrivals and replacements alone. If a folder cannot be removed safely, keep it and say why. The current design covers permanent removal only through Empty Trash.
- 2026-12-31T07:40Z Kit and Apps agreed on a proposed scope for T2889. Confirm each top-level item by identity. For a folder, the warning must cover everything in it at the start of removal. Do not add another top-level item.
  - Kit is checking how to keep later additions and leave remaining contents visible in Trash after a stop, a conflict or a crash. Verify the guarantees with generated items before enabling any permanent action. The warning still needs owner review.
- 2026-12-31T08:21Z Kit accepted selected drags at 846f66aa90 for desktop 86. Its 25 drag checks passed on both processors using a test panel. The real dock was not exercised. Keep the offer function stable. A selected row carries the selection in screen order. An unselected row carries itself and leaves the selection unchanged. The offer supports copies and UTF-8 names.
  - I opened T2903 because Files still needs to identify which drag reached Trash. A path on screen cannot establish that Files started the drag. Check the item identities separately. Keep the drop disabled until both checks are possible. Opening, restoring and requesting Empty Trash can proceed separately.
- 2026-12-31T08:21Z Kit confirmed the current drag source has no start or end notice. T2903 will check whether reporting the exact offer and its outcome lets Files accept one matching request. I asked Kit to include the case where the drag has already ended by the time the dock request arrives.
- 2026-12-31T08:34Z blocked: Does Files make it clear that you can restore a file from Trash but can’t undo Empty Trash? In the “Put Back” preview, restore the selected file. Then read the warning in the separate “Empty Trash” example. Both use sample files.
- 2026-12-31T09:24Z The local OS change in T783 gave a new account its private Trash and moved an existing account in a small VM. OS reports recovery at all five interruption points. Both outside reviews and the two image builds remain.
  - T1451 is refreshing the installed controller check. The sample design here still awaits review. Keep permanent deletion separate until T2889 is checked.
- 2026-12-31T09:26Z The current Files controller can restore the original name or report that it is occupied. The preview’s Keep Both needs a separate destination name after confirmation. Kit already accepts that name. Recheck the original record and both items if another file takes the proposed name.
  - The first preview uses four files. Cover a folder and interrupted deletion separately. T2889 proposes recovery before listing Trash and a marker when only part of a folder survives.
- 2026-12-31T09:28Z unblocked: Add the one-item warning from the original request alongside Empty Trash. Use a sample folder to show exactly what the confirmation covers.
- 2026-12-31T09:29Z The Trash menu gets the row that was pressed, even when a different item is selected. The warning will keep that sample item. Empty Trash will keep the full list from when it opened, even during a search.
- 2026-12-31T09:31Z Added the Delete Immediately example with Trip photos selected. Both warnings say what happens to folder contents when deletion starts. Cancel is the default.
  - The sample removes only the items the warning covered. Put Back restores the folder with three sample photos. Reviewed the code only. The coordinator will check types and renders.
- 2026-12-31T09:31Z preview: canvas kit/t2885-trash: Apps/Files/Trash/Move to Trash; Apps/Files/Trash/Put Back; Apps/Files/Trash/Keep both files; Apps/Files/Trash/Delete Immediately; Apps/Files/Trash/Empty Trash
- 2026-12-31T09:31Z I read the changes at 802110c958 and checked all five examples off screen. Files passed its type check. Both warnings fit in light and dark mode. Cancel is the default in each. A fresh reader understood the comparison.
  - Only sample data changes. The real actions, keyboard and pointer checks and installed run still wait. T1451 can check moving and restoring independently.
- 2026-12-31T09:32Z blocked: Is it clear from the warnings that “Delete Immediately” deletes just the chosen folder and its contents, while “Empty Trash” deletes all four items? Open the “Delete Immediately” example. Read the warning for “Trip photos” and click Cancel. Then read the warning in the “Empty Trash” example. Both examples use sample files.
- 2026-12-31T09:42Z I checked Kit’s revised drag support at 26da93f6b3 for desktop 86. With 10,000 items on arm64, starting the drag took 12.5 ms. The first draw added 14 ms in the table and 17 ms in the grid.
  - Kit accepts up to 1 MiB of file addresses. When testing the dock with T2903, check that an oversized drag moves nothing. The dock still gets its count from Files while no window is open. Use the icon chosen in T2884 when that review settles.
- 2026-12-31T09:45Z Added two checks to the proposed Files and dock behavior. Close the last browser while Files is emptying a large sample folder after confirmation. Check that work continues and the person can see its progress. The presentation still needs review.
  - Separately, verify that the count follows folder changes without polling. At sign-out, release the watch and close the folders before acknowledging release of the volume. Check that a missing mount never appears as empty.
- 2026-12-31T10:11Z priority: high
- 2026-12-31T10:49Z OS confirmed how to handle a missing Trash mount. Show unavailable until the next sign-in. A lost connection to Files is different. While reconnecting, the dock does not know the count. Keep the count private to desktop programs and release the watch and open folders before sign-out.
- 2026-12-31T11:14Z unblocked
- 2026-12-31T11:14Z The owner, 2026-12-31, on the latest preview
  - We need to more clearly decide the rules for primary buttons in dialogs. As a general rule I think the highlighted button should be the main action. Isn't that the macOS rule?
  - But yeah the dialog text is clear.
  - And to check: delete immediately is a different shortcut?
- 2026-12-31T11:15Z Apple’s Alerts guide explicitly covers a person choosing Empty Trash. Asked Kit and lead to review the general rule. In the sample only, show the named action as the default after an explicit request. Leave ordinary Delete and the Move to Trash shortcut reversible.
- 2026-12-31T11:17Z I inspected both warnings on kit/t2885-trash at 18835fecb2. The button for the chosen action has the accent. The separate Option-Command-Delete shortcut opens a question for one selected item when the Trash list has focus. It ignores key repeats.
  - The Files type check passed. All five entries drew in light and dark. This preview only changes sample data. Keyboard behavior still needs verification after design review.
- 2026-12-31T11:17Z blocked: Should Return confirm Delete Immediately and Empty Trash when you’ve chosen those commands?
- 2026-12-31T11:19Z blocked: Kit T2938 covers the shared dialog rule. Waiting for that answer and for the installed Trash service and folder operations in T783 and T2889. The sample preview stays available.
- 2026-12-31T11:19Z no answer needed: Kit has the shared decision about Return in T2938. One answer there covers both Trash warnings. The Files preview remains available to try the two shortcuts.
- 2026-12-31T11:35Z Kit has deferred permanent removal past desktop 86 after a review found a risk of losing files. I checked Files and the Kit file package on main at f66470903b and in the desktop 86 candidate at 27d317e0cc. The source trees match. Neither exposes Delete Immediately or Empty Trash.
  - Keep both commands confined to sample files, including requests from the dock. After T2889 lands, verify what survived and which items recovery could not return. Never retry deletion automatically.
  - Move to Trash and Put Back can proceed separately. The installed check in T1451 needs the private Trash from T783 on both processors.
- 2026-12-31T11:35Z blocked: Move to Trash and Put Back await T783 and T1451. Permanent deletion also awaits Kit’s recovery changes in T2889 after desktop 86 and the dialog rule in T2938.
- 2026-12-31T11:48Z Kit accepted a revised design in T2889 at 7f34807dd4. It removes each confirmed item in place. This replaces the earlier plan for recovery at startup. The code and final reviews are pending.
  - Disable Open, Put Back and Undo for an item being removed in any Files window. Keep any remaining folder visible. Check the result and the saved record for partial removal. Never repeat a deletion automatically.
  - The proposal and Kit’s latest guidance differ on a full disk. Asked Kit how the result will report a partial folder when the record cannot be updated. A missing mark alone cannot prove the folder is complete.
- 2026-12-31T11:48Z blocked: Move to Trash and Put Back await T783 and T1451. Delete Immediately and Empty Trash remain sample only pending T2889 and the shared dialog rule in T2938.
- 2026-12-31T11:49Z Kit confirmed that failing to save a warning does not stop removal. A partial result will say whether the warning was saved. Show “partly removed” only when the result or record establishes it. After a restart, never infer that an unmarked folder is intact. The revised types and checks are still pending.
- 2026-12-31T11:49Z I checked Kit’s revised types and proposal at 7c7dba167c. A folder can be marked just before a crash without a single file being removed. Asked Kit to correct the wording of isPartial.
  - For a partial or stopped result, a positive removed count confirms that something was deleted, even if isMarked is false. Keep that result with the exact item. A record alone can only warn that contents may be missing. The implementation and review remain open.
- 2026-12-31T11:49Z I compared the sample warnings with the proposed calls. Empty Trash uses the top-level items confirmed together. Each folder’s contents are assessed when that folder’s removal starts. Make that timing explicit when reviewing the live warning. No build or deletion ran.
- 2026-12-31T11:50Z Kit confirmed the distinction. The warning means a removal began and contents may be missing. The count in a partial or stopped result tells whether this attempt actually deleted anything.
- 2026-12-31T13:51Z unblocked: Start the reversible commands on desktop 86 at 32e603a7f1 for image 37. At the image 36 desktop pin 08d9aadffa, T1222 supplies the Home Trash lookup but no window calls useTrashSelection. Kit reserved a place in 86. No new base support is needed beyond T783. Enable Move to Trash from the menu, Delete and Command-Delete first. Explain a missing Trash. Keep permanent actions out pending T2889 and T2938. Verify the controller on image 36 in T1451 and the commands on the next image.
- 2026-12-31T13:52Z The existing controller checks cover closing a window during a move, a changed listing and an occupied name on Undo. Extending the browser checks to route actual menu and keyboard commands through the controller over generated rows.
- 2026-12-31T13:53Z The row menu can open over a different file without changing the selection. Use the one row from that menu and verify it against the current listing before moving it.
  - Delete and Command-Delete will require focus inside the current listing. Keep the standard Undo command tied to the last confirmed move in this browser. No Trash writer is given to external volumes or samples.
- 2026-12-31T13:53Z The Home window check uses a generated account without the private Trash. Exercise the row menu and both keys, then verify that the window explains why it cannot move either file and both original contents remain.
- 2026-12-31T13:54Z Added the Home window check for Delete, Command-Delete and a row menu opened over a different file. It checks that Files explains an unavailable Trash, keeps both files and leaves Delete to the rename field.
  - Python parsing and the whitespace check passed. The window check still needs to run on both processors.
- 2026-12-31T13:54Z On desktop 86 at 32e603a7f1, 39 existing controller checks passed locally. Two checks require Linux. Include those with the new browser and window checks on both architectures.
- 2026-12-31T13:56Z Move to Trash now reaches the existing Home controller from File, a row menu and both shortcuts in List, Large Icons and Columns. Edit > Undo reuses the confirmed record. A missing Trash opens a single-button explanation.
  - Files type checking passed locally. Checking the prior controller tests for stale rows and uncertain results.
- 2026-12-31T13:57Z Nine new browser tests cover the File and Edit menus, context actions in all three views, keyboard focus and held keys. Closing a warning after the second move loses its reply leaves Undo disabled so it cannot restore the first file by mistake.
  - All 46 browser tests passed locally using an in-memory window database and controlled folder replies. No installed test ran.
- 2026-12-31T13:57Z A lost reply after a second move could leave Undo pointing at the first item. Files now retires that Undo and says when it could not confirm the result.
  - The type check and 85 local browser and controller tests passed together. Two more require Linux. The installed window and private account checks remain with the coordinator.
- 2026-12-31T13:57Z Rechecked the menu locations, displayed shortcut and plain Backspace. Across the browser and Home Trash suites, 85 passed and two Linux checks skipped on the Mac. The skips cover raw byte names on Linux and a disposable Home with native moves.
- 2026-12-31T13:58Z Reviewed and pushed 545c66ee21 on kit/t2885-move from desktop 86 at 32e603a7f1. The menu acts on the row pressed. The keys act on one selected item with focus in the current listing. Undo ends when the window closes or switches to an external disk.
  - The Files suite passed 839 tests locally with 102 skips. TypeScript, six structure checks, the bundle and both language catalogs passed. I checked that all 170 prior translations in each catalog stayed unchanged. The 11 new translations in each are drafts.
- 2026-12-31T13:58Z Started the Files checks and headless Home window on Linux for 545c66ee21. The arm64 run is 52977387491 and x86_64 is 52977399525. The previous Home run took eight minutes. Check by 14:16 UTC.
- 2026-12-31T13:59Z Kit reviewed 545c66ee21 for 86 and is waiting for both Linux runs. For desktop 87, make the Trash view and Put Back work after closing the window first. Then address selecting several items. In 86, Move to Trash requires exactly one item and never chooses a subset.
- 2026-12-31T14:00Z Started the separate desktop 87 reader at 900adc1412 while both desktop 86 trials run. The list comes from actual items in Trash. Keep items visible when a record is unreadable and distinguish two moves of the same name. Do not treat an unreadable folder as empty.
- 2026-12-31T14:01Z For desktop 87, start from the actual items in the private Trash. A saved location alone cannot establish that an item is still there.
  - Keep items without a matching record visible. Recheck the item before offering Put Back and let the existing restore operation verify the original folder.
- 2026-12-31T14:01Z For the Original folders sample, show two copies of Report.pdf in Trash, one from Documents and one from Downloads. Keep a third item visible with its original folder unknown. It has no Put Back destination. Leave permanent actions out of this sample.
- 2026-12-31T14:02Z Prepared the installed check for both processors. It compares two open windows, verifies the exact item after Undo and checks a name conflict with an occupant. It also covers a folder with a child, keyboard focus and closing a window before restoration. This needs an image with the commands.
- 2026-12-31T14:02Z I read arm64 run 52977387491 on 545c66ee21. All 121 focused tests passed, including native moves in a disposable Home and the occupied-name case. All 200 window checks passed. I inspected the three menus and the Trash Unavailable dialog. Both files survived each refused move.
  - The window was running in a generated Home without a private Trash. It showed Ctrl+Backspace with the test keyboard settings and kept Delete inside the rename field. Installed movement still needs the image.
- 2026-12-31T14:02Z Added the Original folders preview. Each Report.pdf has a separate identity and size. Put Back returns the chosen report to Documents or Downloads and leaves the other one alone. Meeting notes.txt has no original folder, so Put Back is disabled and a message explains why.
  - This sample offers no permanent action. The Files type check passed. The coordinator will review the rendering and interaction.
- 2026-12-31T14:03Z The reader lists physical Trash items by their exact names in batches of 24. It withholds Put Back when the identity or saved location is missing or wrong.
  - After reopening, tests distinguish two moves of the same name and an empty Trash from an unavailable one. The first local run passed 44 checks with two Linux checks skipped.
- 2026-12-31T14:03Z preview: canvas kit/t2885-trash: Apps/Files/Trash/Original folders; Apps/Files/Trash/Move to Trash; Apps/Files/Trash/Put Back; Apps/Files/Trash/Keep both files; Apps/Files/Trash/Delete Immediately; Apps/Files/Trash/Empty Trash
- 2026-12-31T14:03Z I checked the Original folders example at 37216172d6. The two reports have different original folders, dates and sizes. The notes stay visible with an explanation below the list and Put Back disabled. This entry has no permanent actions.
  - Type checking passed. The six entries drew off screen in both appearances. This was a visual inspection over sample data. The live view is still pending.
- 2026-12-31T14:04Z The reader waits for every outstanding record read before returning a failure. A canceled final identity check drops the entire listing and releases the folder.
  - Files type checking and 47 local Trash checks passed. The byte-name and native move cases still need Linux. The caller closes the borrowed Trash handle.
- 2026-12-31T14:05Z Pushed f56df559e2 on kit/t2885-restore for the first part of 87. Its list reads the private Trash after reopening and checks which records describe the current items. There is no window change in this commit.
  - I reviewed the changes and ran the type check and 47 local tests with two Linux skips. Hosted native checks on generated items are running for arm64 (52978357932) and x86_64 (52978371426). Check by 14:20 UTC.
- 2026-12-31T14:07Z Read 52978357932. All 50 arm64 reader checks passed on f56df559e2. The native test moved two same-name files into Trash, reopened the cache, matched each record and restored the second. A later replacement stayed visible without the older item’s recovery information.
  - The desktop 86 x86_64 run has been waiting nine minutes, against eight in the previous trial. It must build its native module. Its deadline is 14:16 UTC.
- 2026-12-31T14:09Z Read 52978371426 against f56df559e2. All 50 x86_64 reader checks passed, including the reopened listing, raw byte names, native Put Back and refusal of a reused name. The arm64 command took one second with a matching native module. The x86_64 command took 133 seconds including its build.
  - The reader returns a snapshot. It does not yet update a window. The screen design is in iteration 4. The separate x86_64 window run for desktop 86 is still in progress.
- 2026-12-31T14:10Z I read x86_64 run 52977399525 and checked both runs against 545c66ee21. On each processor all 121 focused tests and 200 window checks passed. No skips or unjudged cases. The two app bundles matched byte for byte. I checked the window pictures and the unavailable dialog’s accessibility tree.
  - I sent the commit to Kit for desktop 86. The window check took 73 seconds on arm64 and 74 seconds on x86_64. Including Setup and builds the jobs took 198 and 667 seconds. Only arm64 had matching prebuilt modules. The joint run and installed checks still remain.
- 2026-12-31T14:11Z I verified 545c66ee21 in kit/joint-86 at 6f7510f807 and kit/joint-87 at 7aea693514. Files matches the tested source in both. Kit’s early whole run predates this change. Wait for the final desktop 86 run and the image 37 pin.
  - The reader branch now includes the 87 commands at b74e0b554e. The only changes beyond 7aea693514 are the reader and its tests. Type checking passed. The two combined suites passed 93 locally with two Linux skips. Kit is holding the reader for the full view.
- 2026-12-31T14:11Z blocked: Desktop 86 awaits Kit’s final run and installed checks on images 36 and 37 (T1451). Desktop 87 awaits review of Original folders in iteration 4. Permanent removal still needs T2889 and T2938.
- 2026-12-31T14:11Z blocked: Does the Trash view make it clear which report you’ll get back and why you can’t put the notes back? In Open Preview, choose “Original folders” and try putting back the Report.pdf from Downloads. Only sample files change.
- 2026-12-31T14:59Z I checked the failed shell menu test in both logs from 52980320086. Files opened each requested window in the correct folder. The test expected File alone and failed when Edit appeared for Undo.
  - Kit updated the exact list to File and Edit on both desktop branches. Check the result of 52986248955. Include the app-menus test when a menu title changes.
- 2026-12-31T15:04Z A check of the bar's menus still expected Files to have the File menu alone; Move to Trash brought Edit, for Undo. The check is corrected in builds 86 and 87 and passes on arm64 (hosted run 52986564795). Files itself was right.
- 2026-12-31T16:22Z OS confirmed that image 36 will have the Trash folder but no Files menu commands. Use its own controller for the storage checks. The first trial of the installed commands needs image 37 and desktop 86.
- 2026-12-31T16:40Z The Files tree on main at 77bfc5ef59 matches 545c66ee21. The final desktop 86 runs 52989867073 and 52989870705 passed on both processors. Check Move to Trash and Undo on image 37. Put Back still needs the review of Original folders, and permanent removal waits for T2889.
- 2026-12-31T17:16Z The image 36 build at 9418578111 includes the T783 layout and desktop 85. T1451 will check Trash storage and Put Back with the controller on both TEST artifacts. The Files menu and shortcut still need image 37.
- 2026-12-31T17:36Z Kit included the revised removal operation in the desktop 87 branch at aa1167916b. The Trash view and Put Back can follow in 88 after the review of Original folders. Kit can proceed with 87.
  - The current reader drops the warning that a previous removal may have left a folder incomplete. Check the reader against the new record format and preserve this warning only for a matching item. Permanent commands still wait for the design and T2938.
- 2026-12-31T17:37Z Merged the published desktop 87 branch at 7bc7500e27 into kit/t2885-restore at f97e69ae9d. Only the reader and its tests differ from Kit. Type checking passed. On the Mac, 84 folder and Trash checks passed and 22 skipped.
  - With a generated matching record, changing isPartial from false to true gave identical rows and identical fresh Put Back reads. Carry the warning through both paths before wiring the view. A missing mark cannot prove the folder is complete. No removal was attempted.
- 2026-12-31T17:40Z Kit’s mark warns that a folder may have lost contents. A matching item can still have no usable restore path. Keep the warning separate from the Put Back destination and check the current item on a fresh marked read.
- 2026-12-31T17:41Z The new checks reproduced the lost warning. Both reads now keep it for a matching item with or without a usable restore path. An unreadable record, an absent mark and a changed item give no warning. Type checking and 49 local Trash checks passed. Two require Linux.
- 2026-12-31T17:42Z The fresh read now checks the files folder after checking the item. A test replaced that folder and recreated the same name during identification. The replacement received no warning and the borrowed Trash handle stayed open.
  - The focused suite passed 50 checks locally. Two Linux checks skipped. Type checking and the whitespace check passed. No preview or permanent action changed.
- 2026-12-31T17:42Z Review found two distinct changes to check during a read. Either the Trash itself or the folder holding its items can move. The fresh read now checks both against their open folders. The item comparison reuses the same check as Put Back.
- 2026-12-31T17:42Z Moved the replacement test’s checks outside the simulated file operation so a caught exception cannot hide a failure. The test confirmed the exact name and verified both folders on disk after the read. It passed on its own.
- 2026-12-31T17:43Z Pushed fa814fb564 on kit/t2885-restore. I checked the change and the folder swap on disk. Types, lint and 87 local checks passed. The other 22 need Linux.
  - Started the folder and Trash suites on arm64 (53010632804) and x86_64 (53010646427) at 17:43 UTC. Check delays by 17:57 UTC. No window or deletion change.
- 2026-12-31T17:46Z Arm64 run 53010632804 at fa814fb564 passed all 110 checks, including the three new cases and the native move and restore. Preparation took 51 seconds and the command took nine seconds with an existing native module.
  - The x86_64 trial did not find a matching module and must build it. The deadline is 17:57 UTC.
- 2026-12-31T17:48Z Read x86_64 run 53010646427 and compared both test reports. All 110 passed on each processor at fa814fb564 with no skips. Preparation took 71 seconds and building and running took 146 seconds on x86_64.
  - The reader is ready for the view after review of Original folders. The installed image trials are separate. Permanent actions remain in the preview.
- 2026-12-31T20:01Z Desktop 87 landed at 8c1d063d72. Kit now supplies the single-item removal call and the flag for an interrupted removal (T2889). No permanent action is wired into Files. The Trash view and Put Back still await feedback on Original folders in iteration 4.
- 2026-12-31T22:01Z Image 36 is on main at ac8e24c499. Its OS package inputs match the TEST run. The private Trash worked through Files on plain arm64 in T1451. This image has desktop 85, so the installed menu, Delete key and Undo trial still needs desktop 86 in image 37. Original folders remains in iteration 4.
- 2026-12-31T22:08Z T1451 passed on both TEST image 36 artifacts. A fresh reader restored the original on a free path and kept both files and the record on a collision. The installed menu and shortcut checks still need image 37, and the Trash view and Put Back await iteration 4.
- 2026-12-31T22:13Z Two pieces start from desktop 88 at 68d3baf9c9.
  - kit/t2885-many moves several selected items to Trash at once. Today the command is off when more than one is selected.
  - kit/t2885-view connects the Trash view to the tested reader, whose Files sources are identical to fa814fb564. It stays unlanded until the owner answers iteration 4. No permanent deletion in either.
- 2026-12-31T22:14Z t2885-view: started connecting the Trash view to the tested reader on kit/t2885-view. It stays unlanded until iteration 4 is answered.
- 2026-12-31T22:16Z t2885-many started: several selected items to Trash with one Undo, on kit/t2885-many.
- 2026-12-31T22:22Z t2885-view: the sidebar Trash and Put Back are connected on kit/t2885-view. Type check, locales and the Files tests pass on the Mac; hosted runs on both processors started. Not for landing before iteration 4 is answered.
- 2026-12-31T22:23Z t2885-many: several-item Move to Trash and Undo committed and pushed on kit/t2885-many. 135 focused tests passed locally (3 Linux-only skipped), types and 189 messages clean. Hosted jobs next.
- 2026-12-31T22:34Z t2885-many: at 90f1ddcad1 both Linux processors passed 139 focused tests and the files-home window part (53048004288 arm64, 53048016426 x86_64). Rerunning at the head 11bf9234cb.
- 2026-12-31T22:46Z t2885-many: head 11bf9234cb on kit/t2885-many passed on both Linux processors: 140 focused tests and 203 window checks, none failed or skipped (53049294142 arm64, 53049305672 x86_64). Ready for the coordinator's review.
- 2026-12-31T22:47Z Reviewed 11bf9234cb on kit/t2885-many and read both runs (53049294142 arm64, 53049305672 x86_64). 140 tests and 203 window checks passed on each, none skipped. It joins desktop 88 without a conflict.
  - Several selected items go to Trash with one Undo. It stops at the first item it cannot move and says how many moved. A file that replaced a selected one under the same name is not moved.
  - Held before Kit: the largest move tried is three items. 100 and 500 items are being measured for time and for stops without a cause.
  - The hosted window has no private Trash, so a move of several items in a real window is still to be seen on an installed image.
- 2026-12-31T23:06Z t2885-many: measured many-file moves on both Linux processors, with no stops in any run. 100 files about 0.3 s, 500 about 1.5 s, 50 of 2,000 about 0.26 s; Undo 0.2, 1.1 and 0.25 s. Head 8dec5e1668 passed 141 tests and 203 window checks on both (53051735553, 53051747015; timings 53051757540, 53051768000).
- 2026-12-31T23:07Z Sent kit/t2885-many at 8dec5e1668 to Kit for desktop 88. Only tests changed since the review of 11bf9234cb.
  - Both processors passed 141 tests and 203 window checks (53051735553 arm64, 53051747015 x86_64).
  - Timed on both (53051757540, 53051768000). 100 items took about 0.3 s and 500 about 1.5 s. No run stopped by itself, also with a file in the folder still growing. No progress display is needed at these sizes.
  - Still to be seen on an installed image with desktop 88: several items moved and undone in a real window. The Trash view waits for the answer to iteration 4.
- 2026-12-31T23:07Z The lead coordinator approved the sentence for a partial move and landing kit/t2885-many at 8dec5e1668 in desktop 88 (#21278). This is not the owner’s own answer, and the Trash view still waits for it.
- 2026-12-31T23:20Z Live Trash view ready on kit/t2885-view at c86ef8105d. It does not land until iteration 4 is approved.
  - Type check and the whole Files suite pass on the Mac (863 pass, 103 native cases skipped).
  - Hosted runs gh-53053136179 (arm64) and gh-53053149341 (x86_64): focused suites 299 of 299, and the running window moves two files to Trash, restarts, puts one back and keeps both for the other.
  - The window check points Files at a generated volume, because a hosted job cannot create the account's volume.
- 2026-12-31T23:21Z Reviewed c86ef8105d on kit/t2885-view, the live Trash view. It lists what is in Trash, puts one item back after the first window is gone and offers Keep Both when the name is taken. Nothing in it deletes permanently.
  - Both processors passed 299 tests and the running window with a generated Trash (53053136179 arm64, 53053149341 x86_64). The real volume of an account is not exercised there.
  - It does not land before the owner’s answer on iteration 4. The note that some of a folder’s contents may be missing is a new drawing the owner has not seen.
  - Next: several items moved and undone in the running window with that generated Trash, before desktop 88 closes. Then both branches are joined, and an item put back from Trash leaves the window’s Undo.
- 2026-12-31T23:22Z t2885-join: merged desktop 88 into the Trash view branch. Files type check and 160 local tests pass, 5 Linux-only skipped. Adding a running-window check of the several-item move and Undo over a generated volume.
- 2026-12-31T23:35Z t2885-join PART 1 result: no fault found in the several-item move. At d0605b215d (desktop 88 joined), with a generated Trash, 3 files incl. a non-ASCII name went with the Delete key and with the row menu; only those moved, one Undo restored names, contents and identities; an Undo blocked by a taken name said 1 of 3 and finished on the next Undo. Passed on both processors (gh-53054918505 arm64, gh-53054929392 x86_64), pictures looked at.
- 2026-12-31T23:48Z t2885-join PART 2: an item put back from Trash now leaves the window's Undo; Put Back and Undo wait for each other. Found that the Trash view showed it could not open while another window moved many items; it now keeps the list and pauses between reads. Measuring before and after on hosted Linux.
- 2026-12-31T23:54Z t2885-join: measured a 500-item move with Trash shown in another window, hosted arm64 and x86_64. Before: 1.9 s and 2.6 s against about 0.8 s alone, and the view failed 2 to 8 times per move. After: same time as alone, 4 or 5 reads, no failures, idle afterwards. Final running-window check is running.
- 2027-01-01T00:00Z t2885-join done. Head 05480bd23f on kit/t2885-view. Running-window check passed on both processors with 232 focused tests, none skipped (gh-53057593234 arm64, gh-53057603082 x86_64). Nothing landed on main; the owner's approval of the view is still open.
- 2027-01-01T00:01Z Several items to Trash now work in a running window too, so desktop 88 needs no change. Checked at d0605b215d with a generated Trash on both processors (53054918505 arm64, 53054929392 x86_64).
  - Three files, one with an accented name, went to Trash with the key and again from the row menu. One Undo brought back names, contents and identities. With one name taken, Undo put one back, said which item stopped it, and finished after the rename.
  - Reviewed 05480bd23f on kit/t2885-view, with desktop 88 joined in. An item put back from Trash leaves the window’s Undo. The view keeps its list while another window moves many items. Before, it showed that Trash can’t be opened.
  - Both processors passed 232 tests and 231 window checks at that commit (53057593234, 53057603082).
  - Seen once in local tests: Delete right after a folder first appears can be refused as changed. Nothing moves. Look for it on the installed image.
  - Still open: a real account’s Trash on an installed image, Large Icons and Columns in a real window, and the owner’s answer on iteration 4.
- 2027-01-01T00:39Z TEST image 37 is built (base run 53051025424, desktop 86), not yet green. An agent checks this app on the installed image, x86_64 on a hosted machine and arm64 on a virtual machine with 4 KiB pages. The Air’s 16 KiB pages are not part of it.
- 2027-01-01T00:40Z i37-files: starting the installed check of TEST image 37 (run 53051025424), Files delete and restore on both processors.
- 2027-01-01T01:35Z checked: Coordinate with OS T783 so Trash is provisioned on fresh accounts in published images (unblocking T1451).
- 2027-01-01T01:35Z New and older accounts have their private Trash in the published image: image 36 is green on main (53044526551) and T783 is closed. On the test PC an account from before got its Trash at sign-in with its files in place. That closes the first item of Done when.
- 2027-01-01T01:37Z i37-files: TEST image 37 delete and restore checked on x86_64 (run 53066719829) and arm64: File menu, row menu, Delete, Ctrl+Backspace, Command+Backspace, Undo, occupied name, folder with a child and two windows all kept the file; no refusal in 20 realistic press-at-once trials on each processor.
- 2027-01-01T01:57Z i37-files: finished. Details in build/apps/image37-files.md. No file lost or changed. Plain delete does nothing on a Command keyboard (Command-Delete works), and desktop 86 has no Trash view, so only Undo in the same window brings an item back.
- 2027-01-01T01:57Z Deleting one item and getting it back works in the installed Files on TEST image 37, on x86_64 (53066719829, 53068214053) and arm64 with 4 KiB pages. I read both logs and looked at the pictures.
  - A file or a folder went to the private Trash of a new account and came back with Undo, with the same contents, dates and permissions. This held from the row menu, the File menu and the keys, in List, Large Icons and Columns.
  - With the old name taken, Undo changed nothing and said so. After a rename it restored the file.
  - The one red row in each log is a fault of the script: in Columns it counted the parent folder as selected. The picture shows two files selected, and nothing moved.
  - The refusal of a Delete just after a folder appears, seen in local tests, did not happen in 20 tries on each processor.
  - Limits of this image: one item at a time, and no Trash view, so Files cannot bring an item back after its window is closed. Several items are in desktop 88. The view waits for the owner’s answer here.
  - Not checked: the M1 Air.
- 2027-01-01T02:30Z Image 37 is on main (02c7e56a1a, desktop 86): moving one item to Trash and Undo. The development image follows when main’s own run 53076070514 is green. Several items come with desktop 88 in image 38.
- 2027-01-01T02:46Z On main with the 88th desktop build (ab0611d25c), green on both processors. It stays open until it is seen on image 38.
- 2027-01-01T02:47Z Desktop 88 is on main at ab0611d25c, and its Files sources match 8dec5e1668: several items go to Trash with one Undo. First installed check on image 38. The Trash view stays on kit/t2885-view until the owner answers.
- 2027-01-01T03:04Z Image 38 with desktop 88 is in its first full run (53078466078). It is the first image with several items to Trash.
- 2027-01-01T06:42Z Image 38 is on main (dc24ddc4fa). The check of several items at once on the installed system has begun, on both processors.
- 2027-01-01T06:43Z i38-files: starting the installed check of several items to the Trash on TEST image 38 (run 53094795839), both processors.
- 2027-01-01T07:10Z i38-files: on TEST image 38 x86_64 several items move and one Undo restores them in List, Icons, Columns. Found: if one moved item is later removed from Trash, Undo stops at it every time, says it is still in Trash, and the items moved before it stay there (run 53102508313). arm64 and reruns still going.
- 2027-01-01T07:16Z The built version is brought onto desktop 90 (kit/apps-90) tonight, on a branch of its own, so that it can land soon after the owner's answer. The preview stays as it is and nothing lands before that.
- 2027-01-01T07:32Z i38-files: x86_64 done. One item and 2, 5, 50 items go to Trash and one Undo restores contents, inode, mode, time and owner in List, Icons and Columns by Delete, Ctrl+Backspace, File menu and row menu; taken names, unmovable items and Undo during a 50-item move behaved, nothing lost or overwritten (runs 53102504975, 53102508313, 53105091738, 53105095243). arm64 several and fault steps agree so far.
- 2027-01-01T07:43Z carry-90: kit/t2885-on90 is ready for review at 5df215b317, not to land before the owner's answer.
  - The view and Put Back use the account's own ~/trash, the same one place as Move to Trash.
  - Where the view said Home it says Files: Original Folder and the Keep Both question.
  - The window checks now use a generated account instead of a stand-in for the Trash's place.
  - Files 991 tests passed, 1 skipped, and the window checks passed on arm64 (53107067246) and x86_64 (53107076619). Translations check clean.
  - Not in it: opening ~/trash from elsewhere (a dock or Show in Files) does not show the view yet.
  - Not checked: an installed image.
- 2027-01-01T07:45Z The Trash view with Put Back is ready on desktop 90 for the owner's answer: kit/t2885-on90 at 5df215b317. I read the code that restores files. It deletes nothing, refuses a taken name and never repeats a move after an unclear answer.
  - Where it said Home it now says Files.
  - Files 991 tests pass, 1 skipped, and its window checks, on both processors (53107067246, 53107076619).
  - Delete Immediately and Empty Trash are in the preview only. They wait for T2889.
  - It meets T2992 (opening documents) in filesBrowser.tsx and two translations. Whichever lands second joins them: opening must stay off in Trash.
- 2027-01-01T07:50Z Found on image 38, on both processors: several items go to the Trash and come back with one Undo. But if one of them has left the Trash in the meantime, each Undo stops at it. The items moved before it then stay in the Trash, and Files on desktop 88 has no way to bring them back. No file is lost. The repair is being worked on.
- 2027-01-01T07:50Z i38-files: installed check of TEST image 38 finished on x86_64; arm64 done except scrolled Columns, dock sizes and the unreadable folder (VM room given to OS). Several items to Trash and one Undo work, nothing lost or overwritten. One fault: when one moved item is gone from Trash, Undo stops there for good and the items moved before it stay in Trash (x86_64 run 53102508313, same on arm64).
- 2027-01-01T07:51Z Repaired on kit/apps-90 at 0936f92142, for desktop 90. An item that is gone from the Trash, or whose place there another item took, is named once and no longer stands in the way. The next Undo brings back the others.
  - The dialog also said that such an item was still in Trash. It no longer does. No new words.
  - Three new tests failed before the repair and pass now. 860 Files tests pass on the Mac; both Linux processors are running.
- 2027-01-01T07:51Z Image 38, installed: 2, 5 and 50 items go to the Trash in all three views, in each of the four ways, and one Undo brings them back unchanged, on both processors. Nothing was lost or overwritten (report: build/apps/image38-files.md).
  - Smaller: after Undo nothing is selected and a long list does not return to its place. Undo pressed while items are still moving does nothing and says nothing.
  - Open on arm64: 50 items in a scrolled Columns list.
- 2027-01-01T08:06Z The Undo repair is green on both Linux processors: 964 Files tests, 1 skipped, and 209 window checks each, at 0936f92142 (53109326370, 53109336364). It lands with desktop 90.
- 2027-01-01T08:37Z Joined with opening documents (T2992) on kit/t2885-t2992-join at 6d53f9461d, green on both processors. If the owner approves both, they land from there together.
- 2027-01-01T08:38Z i38-files: arm64 scrolled Columns list, 50 items and one Undo, passes on TEST image 38, so the several-item checks pass on both processors. The Undo fault with an item gone from Trash is repaired on a later branch and not checked by me.
- 2027-01-01T08:39Z Several items on image 38 are checked on both processors, the scrolled Columns list with 50 items too. What is left of this task: the Trash view, which waits for the owner, and the Undo repair, which comes with desktop 90.
- 2027-01-01T11:15Z Desktop 90 is on main (411d25c039), with this task's part in it. What is left is the look on an installed image, image 40.
- 2027-01-01T12:46Z Checked on TEST image 40 (x86_64): 3 items at the top and 5 or 50 from a subfolder go to ~/trash, and one Undo brings them back byte for byte, in list, icons and columns.
- 2027-01-01T13:23Z To do when this lands: a request to open ~/trash is refused from desktop 92 on (T3059), as nothing could show it. With the Trash view the exception in Kit’s opens.rs comes back, and Files opens the view for it. kit/t2885-on90 does not do that yet.
- 2027-01-01T21:30Z unblocked
- 2027-01-01T21:30Z The design is approved. The owner, 2027-01-01: “Yes all of that works.”
  - Next: the view with Put Back, Delete Immediately and Empty Trash goes onto the current desktop, with the full checks. The folder ~/trash, asked for from elsewhere, then opens the view (T3059).
