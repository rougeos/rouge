# 16. The Files app

The owner chose Files as the first app in T118 on 2026-12-22. The first read-only window in `apps/files/` starts from the [prototype](../kit/apps/prototypes/files/). T117 tracks delivery. The [comparison of seven file managers](files-comparison.md) ranks proposed work against the current browser and design samples.

## Decided

- **Nothing is hidden (D90, owner, 2026-12-17).** "No concept of hidden files. The user should feel in control and always see what's there." No dot-file rule, no setting, no key. Record: [D90](../decisions/D090-the-files-app-has-no-hidden-files.md).
- **Opening a folder is instant (D91, owner, 2026-12-17).** "As much as possible we should aim for instant load time when opening a folder. That will be done through heuristics to preload the content of folders, and register file watchers to update that cache while we maintain it. This should also be the case when no Files window are visible, so that opening a window is always INSTANT." Record: [D91](../decisions/D091-opening-a-folder-is-instant.md).
- **Its keyboard shortcuts follow Finder's** (D63; compared on the macOS test VM in task T081).
- **Requests from other apps ([D504](../decisions/D504-files-refused-folder-requests.md), T594).** When another app asks Files to show a folder outside the person’s files, return an error so the requesting app can explain the refusal. Leave the Files view unchanged and open no new window. Kit and Files enforce this on `main` (T630, T632). T631 checks the result in the installed image.
- **It may run with no window open, unseen (owner, 2026-12-17).** "The "nothing runs unseen" rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE." So the folder cache of D91 can be kept by the Files app itself or by a service of the desktop, with no indicator (D85's refinement).
- **Cloud file adapters and app file providers (owner, 2026-12-28).** Files will support adapters for cloud storage in the same way Mail and Calendar support adapters ([19-adapters.md](19-adapters.md)). A cloud file adapter may come from a configured system account (such as Apple or Google), or be exposed directly by an installed app, in the manner of macOS File Provider extensions. Design and delivery remain future work under Q209.

Decided elsewhere and binding here: the file manager shows a user's `files` folder as Files, and Home is one level up (D577, `26-account-service.md` section 2; where the text below says Home for the person's own folder, it means `~/files`); a selected file can be seen at once without opening an app (Quick Look, D168, task T102); earlier versions of a file or folder are shown from snapshots and backups (`09-agent-safety-snapshots.md`, `20-backup.md`).

## Folder views

**Decided on 2026-12-23 ([D514](../decisions/D514-files-folder-views.md), T775).** Offer large icons, list and columns. Files arranges the icons. There is no free placement or saved position for individual icons.

**Approved design (T775, iteration 6, 2026-12-28).** Use one view switch in the toolbar. Keep the current folder, search, sort, selection and Back and Forward history when switching views. Identify the selected item by its exact filename key, including when two display names look alike.

- **Large icons.** Fit as many items on each row as the window allows, in sort order. Highlight the icon and name separately. The selected name’s background is 24 pt high for one line, matching a List row, and 40 pt for two. Clearing the selection leaves the icons in place. Keep the selected item in view on resize. Give pictures rounded corners and a fine border. Request thumbnails only for visible items and keep an ordinary icon when a picture is unavailable (Kit T777).
- **List.** Keep the current table. The owner confirmed the existing 16 pt thumbnail size is useful in this view (T524). A thumbnail uses the icon slot without changing row height.
- **Columns.** Show adjacent lists along the current folder path, with space above and below the rows and no heading over each list. Selecting a folder shows its name in the window title and its contents to the right. Selecting a file keeps the containing folder in the title. Selecting a sibling replaces the columns that belonged to the previous selection (T776).

**Selecting by dragging (T3182, T3181; owner, 2027-01-01).** In Large icons, a drag from empty ground draws a rectangle and selects what it touches. In List and in Trash, a drag from beside a name or from below the rows selects the rows it crosses, with no rectangle. Shift adds, Control turns each item, Escape gives back the earlier selection, and a long folder scrolls at its edge. An unselected file is dragged out by its icon or name, a selected one from anywhere in its row. Files draws the selection as it changes and saves it once, when the button is released. Until then no command acts on a selection, since the saved one is not the one on screen. The Open dialogs that take several files work the same way.

**Decided in [D530](../decisions/D530-files-window-views.md) (T786, T875).** Keep one view while navigating within a window. Store the view and sidebar width in that window’s SQLite row. A newly created window copies these two choices from the most recently used window. Restoring an existing window uses its own saved choices. There is no per-folder view preference. [Sort order](#folder-sort-options) is saved separately for each folder.

**Sidebar (T875, T822).** Start at 200 pt when there is no saved width. Drag between 160 and 320 pt, leaving at least 480 pt for the folder. At the smallest window size of 680 × 360, a wider sidebar temporarily uses 200 pt. Widen the window to recover the preferred width. Escape cancels a drag. Hiding the sidebar keeps its width for the next time it opens.

**Drawings under test (T1126, T1907, T2386).** Use Kit’s folder and document drawings in List, Columns and Large Icons. Choose the document drawing from the original filename even when its extension is hidden. A thumbnail replaces the drawing when available. The 64 pt preview in Columns still uses a simple file icon while waiting for a picture. Open and Save keep their existing icons.

**New Window ([D556](../decisions/D556-files-new-window-folder.md), T1709).** Open the folder visible in the window that received the command. Start with nothing selected, an empty search field and a fresh history. Leave the original window unchanged. Publish the command in the desktop File menu (T2369) and bind it to the usual New Window shortcut. The File button beside Search was for the preview only. An explicit request to open a folder and the restoration of an existing window still supply their own locations.

On an external volume (T2031), give the new window its own reader for the same opening through `opened.again()`. Keep the folder path in memory. Its saved location starts at Files. Neither opening this window nor restoring its saved row may remount the drive. If the opening has ended, leave the new window in Files.

**Open Folder from the dock (T2760).** Open the requested folder in a new Files window, even when another window already shows it. Keep each existing window’s selection, search and history. With no browser open, show just the requested folder. Return the new window’s ID to the desktop. Other folder requests keep their current behavior.

**Window size trial (T2769).** New Window copies the visible size of the browser that received the command. Open Folder from the dock takes the front browser’s size when the request arrives. Give the new window its own position. With no browser open, reuse the last closed window’s size and position (D245, T1490).

## Files and Home

**Decided in [D577](../decisions/D577-home-holds-files-apps-config-and-trash.md) (T2985).** The person’s own folder is `~/files`, and it is called Files wherever a person reads it: the sidebar, the window’s title, the Open and Save dialogs, Settings and Software. Home is the folder above it, `/home/<name>`, with `files`, `apps`, `config` and `trash`.

- Files and its dialogs start in `~/files` when there is no other folder to show. No sandboxed app is given Home, whatever it asks for and whatever is chosen in a dialog.
- Nothing in Home itself can be added, renamed, moved or removed. The system refuses it.
- The folder’s name comes from Kit (`FILES_FOLDER` of `@rouge-kit/system`). `apps/accountFolders.ts` is the one place where our apps put the two paths together.

**Home and its places (owner, 2027-01-02, T2985).** A Files window knows the folder above Files. **Go > Home** (Shift-Command-H) and **Enclosing Folder** from Files lead there. It lists Apps, Config, Files and Trash, and it is not in the sidebar. The Go menu has Home, Files, Apps and Trash. The sidebar’s Locations start with Apps and Trash.

- Nothing in Home can be created, pasted, dropped, renamed, moved to Trash or deleted. Trash there opens the Trash view.
- Apps and Config, and everything below them, are for looking only, and the window’s subtitle says **Read Only**. Copying out of them works. Their files are not opened in another app, since no app is given these folders; Quick Look shows them.
- The refusal is made where Files writes (`folderCache.ts`, `transferQueue.ts`), and the menus are greyed to match.
- The yellow folders Files, Apps, Config, Documents, Downloads and Projects carry a sign. It goes with the place: a folder that only shares a name is plain.
- Open and Save dialogs, external disks and other apps’ requests are given none of Home, Apps, Config or Trash.
- A saved window inside Files keeps its path relative to `~/files`, so windows, view settings, history and favourites of earlier versions reopen where they were. A window in Home, Apps or Config saves its place beside an empty path, and an earlier version opens it at the top of Files.

## Standard folders

[D407](../decisions/D407-the-standard-folders-of-a-person.md) specifies Documents, Downloads and Projects for new accounts. Files and the Open and Save dialogs read all three locations from the account’s `user-dirs.dirs` through Kit (T660 and T689). Display translated labels and keep the exact on-disk names for navigation and file operations.

Show a shortcut only for a configured folder that exists inside `~/files`. Skip that folder itself and show each destination once. For example, if `XDG_PROJECTS_DIR` points to a folder called Code, the Projects shortcut opens Code. If the entry is absent, a folder named Projects remains an ordinary folder in the listing. Files leaves existing accounts intact, including any Desktop folder. T658 covers the sidebar design and translation.

Downloads starts as a removable favorite for the account’s standard Downloads folder (T658, 26 December 2026). People can replace it with another favorite. Each app chooses where it downloads files. Changing that app’s choice leaves the Files sidebar and existing files alone.

**Favorites (T1690, T2060).** Add and remove shortcuts through context menus. Drag favorites to change their order. Files, called Home until D577, can move anywhere in Favorites and cannot be removed (owner, 30 December 2026). Leave Move Up and Move Down out of the menu. Kit’s shared sidebar handles dragging and will handle keyboard reordering.

**Unavailable favorites (T1690, T1974).** When Files cannot open a favorite’s folder, keep its name, change its icon and show a Remove button in the row (owner, 31 December 2026). Explain why the folder cannot open in a tooltip on the row. Omit the “Unavailable” badge at every width. Keep **Remove from Favorites** in the context menu too. Both actions remove only the shortcut.

**In review.** In the sample, choose **Remove from Favorites** on Downloads in the sidebar. The folder stays in Files. Use **Add to Favorites** on Downloads in the list to bring back the shortcut, even while Documents is selected. The preview uses temporary shortcuts. Whether the Add command should name the folder is still open.

## External disks

**Access and scope ([D456](../decisions/D456-two-people-use-an-external-disk-together.md), T2034).** The owner chose four rules on 28 December 2026.

1. Two people signed in at once can use the same disk. Each opens it for themselves at the computer: a new drive asks once, and then opens by itself ([D569](../decisions/D569-an-external-drive-asks-once-and-then-opens-by-itself.md), owner, 29 December 2026; until it is built, each time needs a click). Until then, that person’s apps cannot read it, even if someone else has already opened it. If the other person is still using the disk, the desktop refuses to eject it, names that person and leaves their work alone.
2. Open a disk even if someone else owns files on it. Respect the permissions on the disk and never change file ownership.
3. In the first version, a person can give an app a file or a folder on a drive. They cannot grant access to the whole drive.
4. The first version of Files leaves out erasing and formatting disks.

Image 24 supports [separate openings for each person](../os/docs/external-disks.md#several-people-at-one-disk) on supported volumes (T2305). Check for `shared_open` in `can`. Older services reserve the disk for its first opener. A disk can still be busy when every volume is closed for the current person. Use the eject result and `held_by` to identify who is still using it.

Test by switching accounts with a document open. Check that the second person must open the drive independently, that both can use it together and that the first person can still save after a refused eject.

**Sidebar and disk-in-use dialog (T2031, T2032).** The owner approved iteration 6 on 29 December 2026. The [comparison of five systems and user reports](files-comparison.md#when-can-i-unplug-a-drive) informs the removal and wake choices in T2036.

- **Connect.** Give each volume a top-level row in the sidebar (owner, T2032). Show the device name only when volumes share a disk or volume names repeat. This lets someone see that Studio and Archive on Field SSD eject together. Keep Files and Favorites usable while a volume opens or fails. Explain a locked, unsupported or read-only volume and offer only actions it supports.
- **Matching names.** When even the device names match, show just “Disk 1” and “Disk 2” beside the status in the sidebar. The subtitle keeps the item count and “Read Only” when it applies. The number stays with the attached disk while other disks come and go.
- **Cannot read a volume.** For `not_readable` (Kit `notReadable`), say that Files cannot read this volume. A healthy filesystem spanning two disks can give this result. Do not diagnose damage or offer to erase the disk.
- **Windows in hibernation (T2467).** When Kit reports `readOnly: "hibernated"`, explain why the volume is read-only. Proposed wording for Files and Save As is “Windows saved its session on this drive. You can open files and copy them elsewhere. To make changes here, start Windows from this drive and choose Restart.” Fast Startup can leave this state even after Shut Down. The service protects every NTFS volume on that disk.
- **Uncertain disk state.** `notClean` also covers a disk the service could not check for hibernation. Say “You can open files and copy them elsewhere. The system couldn’t confirm that it was safe to make changes on this drive.” Avoid diagnosing damage or assuming Windows is present. For `other`, explain only that the volume is read-only. Use the current status of each volume after reopening.
- **Use a file.** Use the same volume in Files and the Open and Save dialogs. A sandboxed editor receives the chosen document through the existing handoff ([D239](../decisions/D239-a-file-given-to-an-app.md), D521). A read-only volume can be a copy source. Never offer it as a writable destination.
- **Names on NTFS (T2459, T2468).** The lead coordinator chose to check new names in the library. The driver option could remove an existing file before rejecting the name. Explain a refused destination in the name field. Allow opening an existing file with such a name and renaming it to a valid one.
- **Replace on NTFS (T2031, T2468, T2479, under test).** OS observed the old file disappear in 3 to 14 of 200 replacements on a completely full test volume. At Replace, ask Kit to check the space available to the caller on the same open destination folder. If the volume is full or the check cannot establish space, keep the draft, explain which happened and withhold the choice. Check again on a fresh confirmation.

  Files gives the requesting app a destination. The app writes later. A temporary file or another writer can consume the remaining space in between. The trial with 4 KB free lost no files, but established no safe minimum. Test the actual write separately. Rename, Copy and Move continue to refuse an occupied name.
- **Eject.** Identify the whole disk and all volumes affected. Release idle previews and folder handles. Keep copy progress in the [existing transfer view](#copy-and-move-progress) and send notices through the system notification service (owner, T2032). Keep the folder contents clear of both. When another app holds the disk, the system can name the app and offer a retry ([D88](../decisions/D088-in-use-messages-name-the-responsible-app.md), D173, T111). Show that it is safe to unplug only after the system confirms the entire device is ready. A timeout, partial unmount or disappearance cannot establish that.
- **Disconnect.** Retire the old listings, previews and pending actions in every affected window and dialog. Keep the user’s work on other disks intact. If the disk vanished during a copy, explain what may be incomplete. An interrupted move keeps the original under [D548](../decisions/D548-files-verified-move.md). A replacement with the same label or mount location must never receive a pending write.

**Removal status (T2036, T2032).** The owner approved the sidebar statuses and the disk-in-use dialog in iteration 5. Each volume shows its drive’s status, even while browsing the person’s own files. Read the status and any device identifier aloud with the name. The system checks for safe removal still need an installed trial. A quiet drive may still have changes to write.

| What the system knows | What the person needs |
| --- | --- |
| The drive is open | Show that it needs ejecting. Being open alone tells us nothing about a particular app. |
| A copy or write is in progress | Identify the work. Keep “Finishing writes” visible after the last byte until the write completes. Let the person ask to eject when it finishes. |
| Something still holds the drive | Show which app in the desktop’s own dialog. Keep the disk connected while the person decides. |
| Another person still uses the drive | Name the person in the desktop’s dialog. Leave the drive connected and offer no action to quit their apps. |
| The system confirms the whole drive can come out | Say “Safe to unplug”. Withdraw it before another use. |
| The service is unavailable, an eject failed or the outcome is unknown | Explain what is uncertain and offer a check or a retry. Keep any warning about earlier writes separate from the current status. |

The [disk service](../os/docs/external-disks.md) can also confirm that a newly connected drive nobody has opened is safe. An eject result and the current status answer different questions. An open drive still needs ejecting. Keep automatic closing off in Files pending the handoff trials in T2305. No timer, missing activity or empty list of apps can substitute for system confirmation.

**Connected drives (T2031, T2305).** Before showing “Safe to unplug”, read the [disk state](../os/docs/external-disks.md) again through Kit. Check that the same attachment still has `takingOut.now === "safe"` and the same `since` number. Discard a pending answer if that number changes. Closing every volume alone gives no assurance. Another account opening a volume, even for reading, ends the previous confirmation. Treat a missing, unfamiliar or stale value and a lost service as `notKnown`.

**Before displaying the label (T2497).** Desktop 68 supplies the check. When the watch reports `safe`, call `disks.isSafeNow(attachment, since)` and leave the label hidden until it returns true for the current display. Keep watching `disks.state` to withdraw the label. A disk that leaves the list still needs its own matching eject result.

Keep one check per window, attachment and `since` for the current showing. Discard it when hidden, when the reading becomes uncertain or when Files asks to open a volume. Discard late replies. Recheck on returning to the sidebar or resuming a session, even if the watch still shows the old number. A new request or a failed safety check in one window withdraws the old advice in every window.

Test by confirming drive A, switching to B and opening A elsewhere while the watch is delayed. On returning to A, the label must stay hidden both while the new reading is pending and after it returns false. Also measure how long the sidebar takes to withdraw a visible label after another app opens the drive.

**Idle close trial (T2031, T2035, T2036, T2305, T2325).** If every opener opted in, the service can try closing a volume after a few quiet seconds. It waits longer when the drive sees repeated use. Files follows the service’s report and shows no countdown.

1. When an open volume reports `rest: soon`, release its idle folder handles, watchers and previews. Other volumes stay usable. Active copies, document grants and pending handoffs keep the volume open. An idle close never asks an app to quit.
2. If the service abandons the close, `rest` clears and the volume stays open with the same opening and folder. Kit can reacquire the root once with `again()`. Check the attachment, volume, opening and folder before and after. Create a fresh reader. Skip the service’s `Open` call.
3. If the volume closes with `rest: closed`, keep the folder’s relative path and a list for display only, in memory for this account, attachment and volume. Discard the live selection, old grants and pending actions. On deliberate use, open once and check the new listing before acting. A watcher, search or preview cannot reopen it. Clear the list on removal, lost access or uncertain identity.

If `rest` has an unfamiliar value, release the idle reader once and wait for deliberate use. Even if the field disappears next, do not reacquire the reader automatically. The service schedules retries. Elapsed time alone cannot confirm the outcome.

Refresh the reason a disk is busy even when `since` stays the same. Recent writes can stop while the disk remains in use.

An open document can need the drive between reads. Preview reopens a PDF for each page. A sandboxed app with a document grant can close its file and save a minute later. Keep a separate folder handle for each active copy or document so retiring an idle listing cannot cancel that work.

In the OS trial, a delayed save failed after the kernel dropped cached data. A file granted but never read could lose its mount even without memory pressure. The desktop portal must hold the volume from the first grant to a running app. Closing one of two recipients must leave the other protected until it too exits.

For each `soon` attempt, the service needs confirmation from every desktop that has the volume open. Each desktop portal checks grants afresh with the documents portal. If nothing is held, it sends `MayRest(volume, written)` for that reading. Files never sends it. A missing, late or stale confirmation keeps the volume open. A file handed over after confirmation must still prevent the unmount.

**Handoff before idle close (T2305, T2325).** Keep automatic closing off. In the joint virtual machine trial, saves succeeded once the portal held the volume. Of 50 files handed to an app outside the dialog in the second before idle close, eight apps failed to start and one save failed.

For Open and Open With, Kit’s `host.openFiles` identifies each receiving app, then waits for the desktop portal to hold its volumes before delivery. Files makes no separate request for a hold. The portal keeps the hold for the caller until the app is running, then transfers it to the app. A cancellation or failed launch releases the caller’s hold.

A drag directly into another app’s window can bypass this handoff. The source app uses [`disks.keepFor(path)`](../kit/packages/system/README.md#a-document-that-is-open) from the start of the drag until shortly after the drop, or releases it on cancellation. A viewer such as Preview keeps its own hold for the lifetime of each document it reads by path, including between PDF pages. Closing one document releases only its hold.

Keep the volume’s `opening` number with the selection. Once the hold is confirmed, check that the same attachment and volume are still open with that number. Otherwise discard the old path. When Kit confirms that the volume closed before delivery, Files can reopen the same volume for that request, find the item by its relative path and verify its identity again. The file dialog waits for the same hold before replying and handles a close itself using the person’s selection.

Kit 58 returns [one result per file](../kit/packages/apps/README.md#what-a-request-came-to) in selection order. Only `closedBeforeDelivery` qualifies for the retry above. For example, three files go to different apps. The photo was delivered, the text file got `noAnswer` and the video got `closedBeforeDelivery`. Recheck only the video. Stop on removal, eject, cancellation or uncertain identity.

Repeat the trial on an installed image containing Kit 58 or later during the last second before idle close. All 50 handoffs must succeed before automatic closing can be enabled. Check that cancelling or failing to start an app releases its hold without affecting other recipients. Wait through the idle warning before the first read, then read and save. Repeat with the portal delayed and again after a portal restart. After a refused eject, save on the same opening. In Preview, turn the page after the idle warning and check that closing the document releases the volume.

Check a drive still mounted in a development environment after the desktop closes its view. A second mount blocks “Safe to unplug” even after an explicit eject. If the service cannot account for every view, the status stays unknown.

**Finishing a copy (T2323).** Wait for `fsync` to succeed before reporting a completed copy. On slow drives up to 16 MiB per disk can still be waiting in memory after the progress bar reaches the last byte. The limit excludes Btrfs and USB disks at 10 Gb/s or faster. Measure the final wait separately and report a failed write even if every byte was copied.

**When eject is blocked (T111, T2305).** Release idle previews, watchers and search work first. They must never reopen the disk behind a removal notice. Files calls `disks.eject(attachment)` once. The desktop watches the disk service for a new `busy` result from this person’s eject request, even if the request came from another app.

For `kind: "busy"`, Files refreshes its volumes silently. The desktop alone names the apps using the disk (D173), shows the dialog and handles retries on the same attachment. The existing call gives Files neither a list of apps nor a separate reply from the dialog.

**System notifications (T2580).** The desktop issues one warning across all windows for a failed write (a volume that a fault has made read-only), a failed eject, also one after sleep, and a drive that vanished when a write was in progress or uncertain. Files does not send a second warning. Only the connected drive’s row in Files gives advice about unplugging.

The desktop can offer to show an app, ask one or all to quit normally and eject, or cancel. It never forces an app to quit. If an app has no windows and cannot be asked to quit normally, leave it running and offer Try Again. An unknown holder, another account or a system task never gets an app quit action.

**Check on an installed system.** With two Files windows and a chooser open, expect one desktop dialog. If Files itself holds the disk, it handles a request to close as it would an ordinary Quit. Check that a background copy can finish even when its last window has closed.

If an app has unsaved changes, its save question comes to the front. Cancel there or in the desktop dialog must stop the eject. Check this by closing the window by hand one or two seconds after Cancel. Even if the disk is now free, the desktop must wait for another press of Eject.

**Image 28 trial (T111, T2031).** On desktop 72 in a virtual machine, closing the trial editor about 1.3 seconds after Cancel left the disk mounted for 45 seconds both times. The desktop offered Not Now and Eject. The sidebar still said “In use” after the editor closed. An open volume needs ejecting even when no app holds it.

**Separate Save dialog still to check (T111).** Use a save dialog attached to the app’s window. If Save lets the app quit on its own, the desktop can retry the eject. A press inside the main window could also be an unrelated action. If the app asks there, expect to press Eject again even after Save. Check that the desktop brings back the dialog when the service is busy or unavailable.

**Proposed for review in T111.** Before requesting eject, the desktop warns if a running app received a file from the drive and might still need to save. A grant alone does not prove the file is open or prevent the person from continuing. Cancelling here must preserve access without sending an eject request.

**Integration plan (OS T2034, Kit T2035).** The system reports which disks this account can use. Each connection has a new identity. Each mount of a volume gets a fresh identity and folder, even when the disk has stayed connected. Files gets that folder from the current system state. Kit checks the mount before and after opening the root folder. Files starts at that open folder for browsing, the chooser and each end of a transfer. Kit T2045 opens a folder beneath it without crossing onto another volume. A retry starts from that same root. A fresh document at the chosen name in the same folder can qualify under D532. A different mount cannot. [D504](../decisions/D504-files-refused-folder-requests.md) still applies when another app asks Files to show an arbitrary path outside Home.

OS assigns each disk and volume a number. When two drives called “Atlas 7” both contain Archive, use Disk 1 and Disk 2 in the sidebar and in spoken Eject actions. After ejecting Disk 1, keep Disk 2 on its sidebar rows. Omit both the model and the disk number from the folder subtitle. Kit formats the names for Files, spoken actions and system messages (T2038, T2046). OS reserves the number until the last related record disappears. Access always depends on the actual connection and mount.

**Reading the [disk service](../os/docs/external-disks.md) (T2034, T2035).** Follow the latest system state for this sign-in. A missing state file means the disk list is unavailable. A mount gets a new `opening` even after the disk service restarts. Retire the old visit and clear its selection before showing the new listing, even if the folder and all the names match.

Starting with the sixteenth base image, the service waits up to five seconds for partitions before listing a disk. An optical drive may take longer to read a disc. Show `notReadable` as soon as Kit reports it and update the view if a slow disk later reports more volumes. When an open volume disappears while its disk remains, the service keeps it listed for up to two seconds. Follow the reported state without adding another timer in Files.

On `closing`, stop new work and release idle handles across windows and dialogs immediately. The service allows about a second before checking what still holds the disk. Leave active writes alone. A slow lookup may still be finishing after its reader has been retired. Closing a local cache cannot establish that eject succeeded.

Check the current system state after a reply or lost connection. A successful eject can leave a reader powered and ready to open again. To use a particular successful eject as evidence the disk can still be taken out, require `canBeTakenOut(state, attachment)` to return that result’s exact eject number (T2282). Discard the confirmation across windows on a new Open or Eject, a changed number or an unavailable reading.

The desktop’s warnings about failed writes or unexpected removal (T2580) describe what happened. They give no advice about unplugging. The connected drive’s sidebar label uses the fresh `isSafeNow` check above (T2497). Files shows no separate removal notice.

If the result is `busy`, some volumes may already be closed. Read the remaining volumes and their access rights again. For each new selection, get a fresh signal from `opened.untilClosing()` before awaiting `holdEntries`. The previous signal stays aborted even when the opening number survives. Release the selection and close any folder owned by that request on every exit, including a refusal while acquiring the selection (T2283).

**Eject requests (T2034, T2203, T2238).** Before Eject, remember the current eject number for that attachment. Once `closing` appears, eject continues even if the connection closes. The connection limit and the limit on outstanding requests are separate. Two windows and a chooser can encounter three different outcomes.

| What Files receives | What Files can tell the person |
| --- | --- |
| `Unavailable` with reason `busy` | The service already has eight requests for this person. No eject started. Files offers to try later. |
| `NotEjected` with reason `busy` and an eject number | The system tried to eject the disk. Some volumes may have closed. Refresh the list and leave the explanation and retry to the desktop (T111). |
| `NotKnown` or no reply | A connection may close before a request starts or while an eject continues. Recheck the current state without replacing the folder view. Withhold removal advice while the outcome is uncertain. |

For a lost Open reply, check the volume and its opening. For a lost Eject reply, look for a pending eject or a newer result for the same attachment. Even when a reply arrives, Kit can return a later result for that attachment. Its number describes the disk and cannot identify which window asked. An earlier success cannot confirm this eject. The service clears `ejected` and `vanished` when it restarts. If the evidence is missing, keep the outcome unknown.

A refusal with reason `closing` can mean the system is shutting down or restarting. For Open it can also mean the disk is being ejected. An Open request still in the queue when it expires or its caller disappears will never start. Check the current state for an opening already in progress.

**Sleep and wake (T2034).** Keep the open folders and selections only if the USB disk stays connected, its port keeps power and the volume has the same live opening. If the port loses power or the disk disconnects, treat any returning disk as newly connected. Retire old selections, document access and queued actions. Never resume a write on the new mount.

A failed eject with `after_sleep` means the computer slept with the volume open and the system cannot confirm that all writes finished. Data loss is unconfirmed. If the same disk is present, suggest opening a volume and ejecting again. Repeating Eject alone keeps returning `failed` until a volume has been reopened. Keep that choice with the person.

On removal, use Kit’s `wasWriting` to decide whether to warn about missing changes. A closed volume can still have unwritten data.

- `yes` means the disk was closing. Warn that changes may be missing.
- `notKnown` means a volume was open for writing or the last eject did not finish successfully. Give the same warning.
- `no` means nothing was open for writing since the last successful eject. On the fifteenth image it could also follow a failed eject. Keep any failure already observed for that attachment.

When `isDuringSleep` is true, skip the unexpected disconnect warning. Still explain any interrupted work. Changing a card in a reader that stayed powered needs a separate hardware check.

**Trials with simulated disks.** Check these cases again on disposable media before enabling disk operations.

- In T2282 both windows withdrew the old removal notice when a powered reader reopened. In another case both saw a failure. The person reopened the volume and ejected it successfully before Kit received the earlier reply. Both calls returned the newer success number. A window started after the retry could no longer see the failure. Keep a copy’s own result separate from current advice about the disk.
- In T2272 two windows shared the same warning in either event order. A window that saw the failure could keep it even if only the disappearance remained in the history. A new reader with only the older `no` could infer neither failure nor success. A replacement with the same name inherited no warning.
- In T2269 Files missed an eject and a reopening. Reopening A in one example and B in the other left identical final reports after B ejected successfully and A failed after sleep. Only one failure closed the opening used for the original copy to A. The disk warning belongs to A in both cases. Even knowing which opening closed cannot establish that a particular file was lost.
- In T2237 two disks had the same name and the same destination path. After two restarts Files still had both copy results and repeated neither copy. The saved requests could not tell which disk had unconfirmed writes after sleep. In the trial, linking the request and attempt to the attachment, volume and opening, then to the eject observed as that opening closed, identified one affected copy. The final disk report omits the opening. If that link is missing, report the disk outcome separately. A later successful eject can allow removal without verifying the earlier copy. Whether to save such a link, and for how long, remains open.
- In T2238 two windows and a file chooser sent nine requests. Eight were admitted in the mixed case. Of three identical eject calls, one lost its reply, one reported a held volume and one hit the request limit. They produced one simulated eject. Retrying by name sent both Open and Eject to a replacement disk in separate trials. Checking the attachment first stopped both stale requests. Choosing the replacement explicitly allowed each action once.
- In T2192 a late eject reply and a matching name marked an open replacement disk safe to remove. Checking the attachment and eject number against the latest state at display time prevented the false notice. A single observer for both windows counted each event once. The system keeps at most 20 results in each list and records no delivery receipts. How to avoid repeating or missing a notice across restarts remains open.
- In T2203 the same powered reader still had an earlier `done` when a second eject lost its reply. Canceling the old pending notice as soon as the new request began prevented a stale “safe to unplug” message. Remember the previous eject number for that attachment. The T2034 branch checks that new attempts get higher numbers even after a busy or failed result or a service restart. Calls joining an eject already in progress share its number. If Files missed `closing` and has no eject number from the reply, the outcome of that request remains unknown. A newer event describes the disk until a volume reopens. It cannot identify which caller requested it.
- The OS example `state-ejected-before` retains a successful eject beside an open volume. Check the current volumes again before showing the notice. Both windows suppressed the earlier success when a volume was opening, open or closing.
- A watcher can miss `closing` and go straight to `busy`. In T2203 the surviving volume kept its opening number and accepted an old listing. Retiring idle visits once for the new busy event rejected four delayed callbacks across two windows. Later reports of the same event left the new visit alone. In T2206 all 20 simulated copies kept the source item and both parent folders until the reply. Retiring the visit left the destination unverified. A separate read refreshed the new visit only after checking the same opening and parent folder again.
- Kit’s `releaseHeld` covers the whole mount for the process. In T2207 on Linux arm64, a late or repeated call released the new selection in a second window, including a request that had yet to return. Copy refused the item and left the destination alone.
- The successful trial stopped taking new selections on that mount, waited for earlier calls and acquisitions to finish and shared one cleanup across both windows. Repeated closing notices for the same event joined that cleanup. Once it finished, a fresh choice in the surviving folder copied the selected file. The folders used tmpfs and the trial simulated the change in volume state. T2215 measures how long a reader keeps its folder open after closing starts.
- In T2033 a replacement at the same path showed the previous contents. Giving each mount its own cache kept late results out of the new window. Cloned disks can share file identities. [Kit](../kit/packages/fs/README.md) cannot establish lasting identities on FAT and exFAT. T2037 covers holding the chosen item for one action.
- In T2039 a disk changed while Files was marking a transfer as started in SQLite. Checking both mounts before and after this step kept all seven valid starts and blocked five that would have reached a replacement. History can describe each volume. A retry requires the original access on both sides.
- In T2255 a waiting copy got another chance to start after a database lock. Checking both original openings around the claim caught six changes early. The destination could still turn read-only while Files compared the selected items. The last write check caught it before copying. No replacement received a copy in the simulation. Canceling during a lock could leave the history showing an unstarted request. Reopening started nothing.
- In T2260 the canceled copy never started. Saving its cancellation once more after the lock cleared corrected the history in six cases. The first trial erased progress that another writer had added. T2262 requires the same pending copy with neither a result nor progress. The next copy can take its turn while Finish waits for the cancellation to be saved. Stop, immediate shutdown and another refusal can still leave the request marked unstarted. The trial used a real database and simulated disk events.
- In T2041 both volume roots had the same relative path. Reusing a listing by path gave the copy operation the source folder twice. Comparing both the opening and path produced two distinct handles. When the connection failed after a confirmed copy, Files flagged the location as unverified and kept the copy complete.
- In T2048, Home and a disk both contained a folder called Archive. Saving only the relative path reopened Home. Checking the volume opening first avoided reading either Home or a replacement. Back and Forward could still reach earlier folders when they skipped visits to disks the system had confirmed were gone.
- In T2049, a late picture from a closed viewer left the newly opened picture alone. The decoder held its file until it finished. Check with the installed portal that a grant for a file on an external disk ends when the volume closes.
- In T2050, upgrading the database during a simulated transfer prevented the earlier version of Files from recording completion. Try the upgrade at startup after the previous process has exited. An interrupted transfer can remain in history without blocking the upgrade or starting again. The trial restored both Home windows without reading either unavailable disk location.
- In T2051 the current List reader showed all 22 thumbnails correctly. Sharing the experimental T1735 cache across drives showed an earlier drive’s pictures four times after replacement and four more after restart. Limiting reuse to the same volume opening kept all 22 correct and still let Home reuse its pictures after restart.
- In T2053 a failed folder read kept the Save draft and canceled Replace. Closing the cache alone did not tell the chooser the disk had gone. In the trial, notifying the chooser first kept a late confirmation from reaching a different drive with the same name. Saving required a fresh choice of writable folder and another confirmation.
- In T2085 the old Size and Modified results stayed out of the replacement listing, but all four trials that kept the old selection selected a same-named file on the new disk. A fresh visit with a cleared selection prevented that in all four comparisons. The second disk stayed usable. A deliberately delayed lookup held one folder handle past a second on eject, sign-out and shutdown.
- Count a pending read through the last child folder’s close (T2139). In the T2215 Linux arm64 trial the idle reader had no open descriptors or watches by 0.496 ms. When the trial held a completed metadata reply for 1.25 seconds, the root closed in 0.086 ms but a child folder was still open at one second. The last scan confirmed release 0.2 ms after delivery. This measures a delayed reply on tmpfs. The installed trial still needs service delivery and a blocked device read.

**Opening by itself ([D569](../decisions/D569-an-external-drive-asks-once-and-then-opens-by-itself.md), T2036).** The desktop asks each person whether to use a new drive. After No, the drive stays closed. The person can still open it later in Files.

After Yes, Files shows the volumes the disk service opens when the drive connects or regains power after sleep. A drive connected while the screen is locked waits for unlock. After a restart it waits for sign-in. Locking the screen leaves an already open drive open.

**Known drives (T2718).** Files and Settings list the drives this person approved. “Forget this drive” brings back the question next time for that person. It leaves app folder permissions alone. See [external drives for apps](45-external-drives-for-apps.md) for how to review and remove those separately (T2332).

Trash on other volumes and the folder cache policy for removable media (Q206) remain open. The launcher initially skips removable drives ([D175](../decisions/D175-file-search-names-first.md)).

For dragging between disks, see [Copy and move progress](#copy-and-move-progress).

## Network shares

**Goal ([D169](../decisions/D169-great-built-in-smb.md)).** A video editor can work directly on a film stored on a server. The following is a proposal for T104 and T2364. OS is collecting the open choices in [Q164](open-questions.md).

**Connect.** Open Network to see nearby servers. Show the host alongside matching names. Keep **Go → Connect to Server** available even when discovery returns nothing. Enter a host to browse its shares, or enter an address such as `smb://studio.example/Films/Cut` to open a known folder even if the server hides its list. Show the server being contacted before signing in. Discovery alone never starts a sign-in.

In the T104 draft, the server can return two share names that look the same after shortening. Show their numbers and select the exact offer from the service. A valid offer finishes the connection without asking for the password twice. If it expires, refresh the choices. In the example above, the share is Films and the first folder is Cut. A second window choosing another folder keeps its own destination.

**Remember.** The first stage starts with a typed address. The second adds discovery, saved places and guest access. Offer separate choices to save the location and remember the login for this account. Files and the file dialogs use the same per-person list from the system. Keep passwords out of addresses, favorites and restored windows.

Show the share with its server in the sidebar. A guest connection always requires a click to reconnect. Disconnecting leaves the saved location available. Removing a shortcut leaves files on the server alone.

**Open one film.** Choosing a film gives a sandboxed editor that file alone. The first stage could use the document portal if another app can still open a local document promptly while the share is stalled.

Kit will check the file dialog portal with a folder that never answers (T2381). OS will check the shared document portal on the image by cutting the connection to a real share (T104). Until both checks pass, single-file access through the portal remains open. If the document portal stalls, use the direct handoff planned for the third stage.

**Open a project folder.** An editor that saves by writing a new file and renaming it over the original needs access to the folder. This limits the first stage. Try a save with each editor and name those affected.

In the third stage, the editor asks to open a folder in a separate request. The file picker never offers to widen a single-file grant. The folder picker names the app and its button says what the person is granting. For example, choosing Cut makes that folder available at its real path each time the editor starts. Other folders in Films stay private. The person can withdraw access in Settings.

For either choice, tie the handoff to this account and connection. If the connection changes during the choice, verify the destination again before delivering anything. A server with the same display name cannot inherit access.

**During a break in the connection.** Keep the person’s own files and the rest of the app usable. Mark an old listing as unavailable and pause edits. Distinguish reconnecting, a required sign-in, lost access and a missing share. On a verified return, refresh the folder, discard late replies from the old connection and restore selection only for the same item.

Draw the sidebar from the system’s report, without reading a folder on the server. A missing report leaves the state unknown and prevents new operations. Before Files or the chooser browses shares, `@rouge-kit/fs` must isolate each connection in its own process (T2381) so a stalled read leaves Home and other shares usable.

**Slow reads.** If opening a folder takes two seconds and the server still answers, show that Files is waiting. End the read as interrupted if the system reports a lost connection or the wait reaches 30 seconds. A read timeout says nothing about whether a save reached the server.

**Changes to files.** Disable Rename and Move where the server cannot guarantee an existing destination will survive a name conflict ([D505](../decisions/D505-rename-without-overwriting.md)). Explain why. Offer Copy separately only if it can create the destination safely and keep the original. Checking the name first leaves time for another person to create a file there.

If a change never started, offer Retry. If it might have happened, refresh the folder when the connection returns. Never repeat the change automatically.

**Unconfirmed saves.** Keep the local draft until the server confirms the save. After an uncertain result, Kit can compare the exact revision sent with the destination on the same verified connection. A match in the local cache alone cannot confirm a save. If the contents differ, keep the draft and let the person inspect both versions. A late success for an earlier edit cannot clear newer changes.

A password request during an interrupted save must keep the pending writes visible. Dismiss the request if the connection it belongs to has ended. After a crash or power cut, name the affected share and explain which changes may be missing. A successful reconnection alone cannot confirm a save.

For example, if the cable comes out while copying a film, show what finished and which file still needs checking. Count only progress the service can confirm. Keep the original when the destination is full or the result is uncertain. Resume only from verified progress after checking both files for changes. Otherwise let the person inspect the destination before retrying. An editor must confirm its own save.

**Disconnect.** Show read-only access, open apps and pending writes separately from connection status. Use the same busy dialog as for a disk (T111) to return to an app with work open or cancel the request. Keep a disconnected saved share available to reconnect. Never suggest unplugging a network share.

**Trial to agree with OS and Kit.** Use two servers with the same display name, two signed-in people and an editor limited to one project. Interrupt an open, a copy and a save. Switch networks, sleep, restart the server and change the password. Check that Home still responds, the editor keeps its unsaved work, and the bytes on the server match every reported success.

## Quick Look and native file dialogs

[Files ships Quick Look and the Open and Save dialogs](../decisions/D508-files-quick-look-and-dialogs.md) (T651). The standalone Preview app is separate. Share navigation and rendering where useful. Give each dialog its own selection and history. Preserve any ordinary Files window.

[The Files process hosts Open and Save](../decisions/D509-file-dialogs-in-the-files-process.md) (T666). A dialog alone can start Files. Keep expensive work in the background and untrusted decoding in confinement. Revisit the process choice if Files cannot stay responsive.

Kit supplies the Quick Look caller interface (T102). Sandboxed apps use the [FileChooser portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html). The [backend](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.impl.portal.FileChooser.html) supplies the caller identity and requests the chooser. The portal handles access to a confirmed selection. Browsing, using Quick Look or cancelling must grant no new access.

**Open and Save layout (T659, iteration 7 approved).** Open always shows the folder browser. Simple Save shows Save As and Where. Give the two fields 16 pt of space above and below. Browse expands the same request and keeps the name. In full Save, put Save As and the actions under the file list, leaving the sidebar its full height. Omit the Where menu and the window subtitle. Use 13 pt for the fields, labels, hint and buttons.

Changing the picture in Quick Look leaves the typed filename alone. Escape dismisses the preview first. When a name already exists, ask before replacing the file and make Cancel the default.

T659 starts with attaching a picture. Check the dialog above the caller with Files running and after it has stopped. Try two callers, a closed caller and a preview that fails. Verify that cancelling leaves the selection private. With an app that starts without broad file access, confirm one picture and check that a sibling is still inaccessible.

**Decided in [D521](../decisions/D521-file-dialog-portal.md) (T692).** The shared desktop portal service forwards Open and Save requests to Files. If Files stops responding, the service returns an error to the caller without killing Files or interrupting a transfer. Keep a responsive dialog open as long as the person needs.

**Decided in [D448](../decisions/D448-every-app-has-a-home-of-its-own.md) (T1910).** The [launcher](../os/docs/apps.md) now gives each app a Home on disk inside its own storage (T2297). This replaces the temporary Home and the refusal proposed in [D545](../decisions/D545-refuse-temporary-home-writes.md). Access to the person’s Home and grants from the system dialog stay the same.

An app can save in its own sandbox without ever asking Files. In image check F29 on x86_64 the app read the same document contents after exiting and starting again. Firefox and GIMP also used their own folders on the test PC. T1082 still needs a comparison on the installed desktop. Save and reopen a document in gedit using its own dialog, then repeat with an editor that calls Files through the system dialog. Check the contents of both files after relaunch.

**Earlier trials with a temporary Home.** OS reproduced the hosted trial (T935) on the arm64 test image in T1071. In gedit 51.1’s own dialog, saving to the default Home appeared successful. After two normal exits and a forced stop, only the names remained in Recent. A document saved under `user/Documents` through the same dialog survived.

KWrite and LibreOffice also lost documents saved in their temporary Home on normal exit. OS tried two alternatives with a stand-in for the sandbox launcher on the arm64 image. Neither gave an app more access to the person’s Home.

| Trial | Documents in gedit, KWrite and LibreOffice | App compatibility |
| --- | --- | --- |
| Keep a private Home on disk | All three documents survived. | All six apps started. GIMP retained its settings. |
| Refuse writes at the top of the temporary Home | All three apps reported the failed save and kept the text open. | GIMP could not start. |

After a brief first launch, the private Home held 313 KB of GIMP settings. The other five apps left only empty folders once test documents were excluded. These figures measure file contents. Directory overhead and growth over time remain unknown.

With gedit, removing the app and retaining its data kept the document through reinstall. Erasing the data deleted it.

Two launcher changes on main affect these checks.

- The [current rule for extra names](../decisions/D414-a-second-name-for-an-app.md) lets LibreOffice start without the original workaround (T1138). On the published image, the running app opened a document from a second launch. A reader outside the app found the edit in the saved Word file.
- An app with access to the person’s entire `~/files` folder (`~/user` at the time) now gets a read-only list of standard folder locations (T1958). On the test PC, Chromium downloaded a 3 MB file to the person’s Downloads folder. The contents were intact after the browser closed.

**The study behind D448 (T1910).** OS started the 150 most used free apps twice with each kind of Home. Of the 141 that showed a window, five stopped when Home refused writes and all started with a private Home on disk. Three lost their settings with a temporary Home. The trial covered startup alone. Removing an app with its data must warn that documents may go too, and Settings counts the folder once as app data.

In the 20 December Flathub snapshots (T1909), 98 of 4,224 distinct app IDs requested writes directly to a hidden entry such as `~/.myapp`, excluding `.config`, `.cache`, `.local` and `.var`. Of those, 82 requested neither broad writes (`home` or `host`) nor persistence. A request can name a file or a shared folder. All four apps that had trouble in T1071 requested `host`, so a trial restricted to those 82 would miss them.

The owner suggested keeping a sandboxed app’s Home inside its own data (Q205) and chose that arrangement in T1910. See [Show App Data](#apps-location-under-review) and [Storage in Settings](17-first-party-apps.md#storage-in-settings). Neither a leading dot nor a file’s location tells us that it is safe to discard.

Kit handles routing and the parent window (T340, T625, T664). OS wires the service into the image (T341). In Files (T659), measure time to the first usable listing, memory and cancellation while another window is busy. If the caller cancels before the dialog appears, suppress the window. Ignore a late confirmation for a request that has ended.

If Files crashes with two dialogs open, both callers must receive an error and the next request must be able to start Files. Verify that Save only grants access to the chosen destination.

**Decided in [D239](../decisions/D239-a-file-given-to-an-app.md) (T625, T935).** The default for an editor is to read and save the selected file. A viewer such as Preview gets read access alone. Check both routes with the same document.

When the [portal](../desktop/portal/docs/file-dialogs.md) offers a choice, start Open with the access the app requested. Let the person choose Read Only or Read and Save. If any selected item is unwritable, show Read Only for the whole selection. Omit the control when the service offers no choice. A folder grant includes its contents. The whole Home folder cannot be granted.

**Choosing a folder on an external drive (T2669, T2668).** Under [D456](../decisions/D456-two-people-use-an-external-disk-together.md), a person can share a folder inside a volume. At the top of the volume, explain the limit before confirmation. With no folder selected there, keep Choose disabled and ignore Return. The portal checks the volume independently. This restriction leaves Open and Save available for individual files at the top.

The Files preview uses a sample drive. The installed dialog does not yet accept app requests for folders or browse external volumes. Copy and Move use a separate request within Files. Remembering access when the drive returns is designed in [spec 45](45-external-drives-for-apps.md), not built.

**Desktop trial (T935, T948).** The first version accepts filters, opens one or more files from a single folder and saves one file. The folder and access choices still need integration in Files. When another app suggests a Save location, show the full destination before confirmation.

The desktop can ask which dialogs are waiting for a person. In T1069, list each request as soon as it arrives. Count it as waiting from its own first frame until its dialog closes. Keep Cancel available throughout matching, reloading and checking the choice. A slow check can take longer than the desktop allows for work without a visible dialog.

After the dialog closes, keep the request listed as no longer waiting until Files hands off the answer. Drop it immediately if its caller leaves. If Files quits with a dialog open, the caller gets a failure.

Ignore confirmation for the first 500 ms after the dialog appears or regains keyboard focus without a press on it. Ignore a key held across that boundary. Cancellation stays available throughout. Kit T949 tracks the signals this needs.

**Starting location trial (T952, T954).** A suggested folder may start Open or Save inside Home. Keep each path component in its original bytes, separate from its label. A suggestion grants no access. Never tell the caller whether it exists.

For Save, try these rules when the caller sends conflicting suggestions.

- If the file exists and is a regular file, use its folder and name together. If its name cannot be shown as text, keep the folder and leave the field blank.
- If the file is missing, prefer an explicit name to the missing file’s name. Try the suggested folder, then the file’s parent, then Home. A non-text filename still leaves the field blank in its own usable folder.
- Never let a late suggestion replace typing or navigation. Check for an existing file against the complete listing, even if the current filter hides that name.

Five runs in a generated Home on Linux arm64 checked the proposed rules with the existing chooser and a simulated adapter. The first run took a median 0.51 ms to resolve an existing file with a fresh cache and 0.29 ms with a reused cache over 31 samples each. This measures preparation on a memory filesystem. The visible dialog and the access check remain separate.

**Selection cost (T941).** In a generated folder of 10,000 files, identifying one item took 0.37 ms and identifying 1,000 took 1.18 ms. In a separate comparison, identifying every item before sorting increased the time to prepare the rows from 6.05 to 16.29 ms. These are medians over 21 runs on Linux arm64 with files in memory, excluding painting.

The chooser trial (T946) asks for the selected items together and closes the folder while the person decides. Keep the difference between an item that disappeared, a failed lookup and a disk that cannot provide a stable identity. The trial grants no access.

### When the selected file changes

The Files and Kit integration plan (T650, T102, T681) gives each version of the selected item its own identifier. Change it when the selection changes or Files detects new content, including a replacement under the same name. Discard a late picture for an earlier identifier. If a folder reports no changes, a person may need to reopen Quick Look to see an edit.

Renaming an unrelated file should leave the selected picture visible. In the T650 trial, a folder change during opening triggers one extra check of the selected entry. Files compares the parent directory, the exact row and the file’s device, inode, size, modification time and metadata change time. It can do this without scanning the folder again or waiting for a notification.

The listing records names and kinds. The first open establishes the file’s identity. If the file was already replaced and no notification arrived, Quick Look reads the current file at that name.

**Open during the design round (T650, T102).** The comparison panel has only Close. If it keeps an Open action, that action should open the picture on screen. With the first picture still visible after two steps, opening the selected row in T1189 sent the third file. A separate action tied to the displayed picture’s ID and original row sent the first file. The displayed title can contain escapes and cannot supply the filename.

The trial used real image reads and recorded the path instead of starting a viewer. Checking the original file again caught a replacement before submission. A change after submission still reached the recorder because the receiving app opens a path. T1191 covers bringing the viewer forward when an ordinary window starts it.

When the person moves to another item or dismisses the panel, Kit signals Files to stop opening the old item. Files closes handles it still owns. Kit closes any file handed to it, even if it arrives after dismissal.

Quick Look compares the open file’s size, modification time and metadata change time before and after decoding. If they change, keep any thumbnail while retrying once from the beginning of the same file. If the file changes again, stop loading and show the ordinary icon and unavailable message until the item changes or the panel reopens.

Before keeping a thumbnail (T524), Files also checks that the directory entry still refers to the same file. An open file can outlive its name.

## Opening documents

[Files can change a default](../decisions/D506-choosing-default-apps.md) for a file type. Opening a document once with another app leaves the saved choice alone. Make changing the default a separate, explicit action. Files and Settings must agree on the current choice.

The desktop owns the Open With dialog shared by Files and links from a web page (T2658). Files asks for a choice through Kit (T644, T625), keeps the folder and selection on cancellation or failure, and reports the outcome of opening separately from saving a default. The first read-only window opens folders only.

A downloaded AppImage or executable cannot be launched from Files ([D413](../decisions/D413-nothing-runs-outside-the-sandbox-but-our-own.md)). Explain the restriction when someone tries to start one. Never offer Run Anyway. Opening a document in an installed app is a separate action. The base system tracks enforcement in T276.

**Decided in [D532](../decisions/D532-open-latest-matching-document.md) (T929).** For Files and the Open dialog, accept the latest regular file of the requested type at the exact chosen name in the same folder when granting access. An editor may have replaced the file during a normal save. Recheck the folder and match before handing it off. A changed folder, a link or a different type does not qualify. D239 still governs access after the grant.

The [image defaults](../os/docs/desktop-entries.md) include `com.rougeos.Files.desktop` for `inode/directory` where Files ships with folder support (T576). Installing another folder browser leaves that default intact. A person’s explicit choice takes precedence. The default does not extend what Files opens for another app beyond `~/files`.

The shared chooser in Files and Settings (T644, T645) needs to distinguish a saved preference from the app that would open a file today.

- With only one viewer installed, **Always** still saves a choice. If another viewer is installed later, that explicit choice holds. Opening once leaves the preference alone.
- If the chosen viewer is missing, offer the available alternatives. Opening once preserves the original choice in case the viewer returns.
- If preferences cannot be read, allow **Open Once** with a compatible app. Disable **Always** and explain why. Leave the preference file untouched.

Use Kit’s list of compatible apps. Kit will use the image’s `text-kinds.list` to include plain-text editors for scripts and other file types the system treats as text. Keep the system’s refusal entry out of the chooser.

### Show in Folder from another app

[D451](../decisions/D451-the-list-of-what-a-sandboxed-app-may-reach.md) lets a sandboxed app contact `org.freedesktop.FileManager1`. The Files handler is planned in T2302. When someone chooses Show in Folder in Chromium or GIMP, open the containing folder in Files and select the requested item. Leave the document closed.

The path the app sees can differ from the one Files sees. Work with OS to resolve it within the caller’s existing access. If the caller lacks access, leave Files unchanged and give the same response whether or not the item exists.

## First read-only window

The owner approved **Browse Home**, iteration 4 of T484, for the first version on 2026-12-22. The canvas uses a sample directory. The app reads the actual Home folder and follows its changes.

- The 980 × 600 pt window opens with a 200 pt sidebar. The first sample showed Home, Desktop, Documents and Downloads in Favorites. T658 updates the sample for D407. The contents of Home still include every entry, including Pictures and Music when present.
- Back, Forward and search accompany the folder name and item count. The table shows Name and Kind. Sorting by Name keeps folders before files in both directions.
- Both columns use the primary text color. Folders use filled accent icons and files use neutral icons. Sidebar icons keep their outlines.
- Files uses the standard 24 pt table rows approved in T642. The table has 8 pt of padding above and below the rows inside the scrolling area. In Files, even a short list bounces at the edges.

## Copy and move progress

**Decided in [D518](../decisions/D518-files-transfer-speeds.md) (T797).** Show transfer speeds for copies and moves that transfer data. For a rename on one volume, show the operation and its outcome without inventing a byte rate.

**A copy that shares its data goes by items (T3189).** On one disk, a copied file can share its data with the original, and nothing is written. Bytes then say nothing of how far a folder is. From the first file that is shared until the end, its line says “415 of 120,000 items” and its bar goes by items, with no rate. The bar carries on from where the bytes had it, so it never goes back. A folder whose data is all written shows bytes and speed as before. Among other copies in the sidebar, one that goes by items leaves the joint bar without a percentage.

[Files hosts the transfer window](../decisions/D236-the-desktops-parts-are-one-program.md) alongside Quick Look and the native file dialogs. Each view follows the same operations (T814). Closing a window never cancels a transfer.

**Decided in [D524](../decisions/D524-files-transfer-lifetime.md) (T799).** Files continues running when the last browser window closes. Restore its collapsed transfers in a dedicated window that cannot close while it is the only way to see the unfinished work. Show conflicts that need an answer. On explicit Quit, offer to finish before quitting or stop safely. If interrupted, report unfinished work on reopening without silently replaying it, overwriting a file or deleting the source.

**Closing the last window during a write (T2680, T2682).** Files registers Rename and New Folder with Kit before starting the write. A single report covers those edits and transfers across all windows. If Kit has already accepted Quit, Files starts no new edit. With only edits or result saves left, a normal Quit waits for them to finish. Stop applies to transfers.

**Finishing during a database write (T2249, T2256, T2258, T2682).** When another writer holds the database, Files keeps the transfer result in its work report through the scheduled retry after 100 ms. This applies during normal operation and after choosing Finish. It never runs the copy again. Cancel Finish lets the saves proceed without quitting. A second refusal leaves the outcome uncertain on reopening. The checks used a simulated desktop host and a real database.

**When the desktop ends the session (T2231, T2265).** Kit gives a database write already in progress up to four seconds to finish. Files normally gets an immediate refusal if another writer holds the lock. During the 100 ms wait to try saving again, Kit sees no active write. Session end cancels the timer even if the person chose Finish. The copy can then appear as uncertain on reopening.

In a trial with a simulated host, the proposed Finish change saved the result when the lock cleared before the retry. Ending the session first left the result uncertain in both versions. None of 20 fresh launches restarted a transfer. Check native exit, saved status and the destination after login on an installed system.

**Decided in [D550](../decisions/D550-files-transfer-window.md) (T797).** All transfers share one window. Close collapses the group into a summary at the foot of the Files sidebar. With no browser to receive the group, disable Close while work is unfinished. Reopen the same group from the sidebar. New transfers join it wherever it is, including while collapsed. A person can stop an individual copy but cannot split it out or collapse it separately.

Keep the speed visible in the summary. Preserve the source, destination, progress and any question that needs an answer. Animate the progress bar between measured values without changing the reported speed or advancing past the latest byte count. Center the regular × button that stops a copy on the bar, with equal spacing above and below the bar between the title and speed.

**Decided in [D566](../decisions/D566-files-finished-transfers.md) (T797).** On success, show Finished briefly at the same row height, then remove the row. Close the transfer window or clear the sidebar summary when the last row goes away. Leave the files and saved results intact. Keep stopped copies, conflicts, warnings, failures and uncertain outcomes visible.

**Approved in T797 on December 30, 2026.** Show Finished for three seconds. Use 13 pt text throughout the window and sidebar, a plain chevron in the sidebar summary and a round Stop button. For a single transfer, show the name below the window controls, directly above the bar.

When a name is taken, keep the copy or move title and include the source folder so two originals with the same name are distinguishable. Put the existing destination path and “already exists” in place of the progress bar, beside Skip and Keep Both. Show the proposed name alone on the third line. Each button describes its action and the full paths.

If two rows offer the same name in the same folder, choosing Keep Both on one should update the other suggestion. The second transfer still needs a choice. An earlier choice cannot authorize a newly suggested name. Another writer can still take that name, so check again when creating the destination.

T798 measures the rate from completed bytes over elapsed time. Count each transfer once. Distinguish measuring, stalled and finished. A full byte count can precede finalization. While the destination is finishing, show indeterminate progress and omit the rate and time remaining. Other active copies still contribute to the combined rate. Keep the total unknown while Files is still discovering items. Kit T804 covers the progress bar.

Kit T800 starts with cancellable copies of a regular file between open folders. A name conflict leaves the existing item alone. Keeping both tries a new name. If the source changes during the copy, discard the incomplete result and let the person retry. Show success only when the destination exists under its final name.

T726 and T727 cover a move on one volume without replacing an existing file. T848 binds the transfer to the selection and the two displayed folders. T846 checks again before moving. Another writer can change a name between the last check and the rename. After a successful rename, check for the selected item at the destination. If it differs or cannot be confirmed, say where Files checked and what it found. Do not guess when it changed, reverse the move automatically or retry it.

**Decided in [D529](../decisions/D529-files-transfer-requests.md) (T881).** The UI schedules a copy or move by committing a request in the Files database. A separate engine inside Files executes the work. The [reactive views](10-reactive-data.md#requests-that-change-files) follow the same request from any window.

After an interruption, show each affected transfer with its source and destination. Keep these details until the outcome is confirmed or the person dismisses the notice. A destination can exist before the engine records completion. Automatic resumption remains open. Do not silently replay an operation.

**A lock before a copy starts (T2250, T2259).** In the trial, if a writer prevented the claim update from even starting, Files kept the copy at the front for 100 ms. It asked the host again and checked the same live request with no saved result or progress. A second refusal left the request unstarted. Moves and uncertain claims cannot trigger this wait. Reopening Files started nothing.

**Decided in [D548](../decisions/D548-files-verified-move.md) (T1297).** An explicit Move of a regular file from Home to another disk removes the original to release its space. Before removal, verify that the complete copy is at the requested destination under the requested name, that it preserves the required contents and metadata, and that the source is still the same unchanged file. Removal must target only that verified original.

If the transfer is interrupted before removal, a check fails or the source changes, keep the original. Explain what arrived and what still needs attention. After an interruption, never infer permission to remove a source from the byte count or a saved transfer record.

**Decided in [D563](../decisions/D563-files-drag-between-disks.md) (T1931).** Dragging a file to another disk requests Copy by default and leaves the original in place. Holding a modifier key at drop requests Move under the same verification rules as the Move command.

Files still refuses moves between volumes until the whole operation can meet those conditions. A refused move never starts a copy. Copy remains available separately.

**Dragging out of the window (T3143).** A file, a folder and a selection drag from the List and Icons views of Files into another app, as a copy: the original stays. Files offers what Copy takes, so Trash, external disks, a link and a name that is not text offer nothing. A drag of a selection leaves those items out and carries the rest, and one that begins on such an item starts nothing. Columns view does not offer a drag yet.

In T1295 the byte count reached the file size before the destination name existed. Moving the destination folder during the copy left the new file in that folder at its new location. Editing the copy before Files received the result changed the contents while preserving the identity, size, permissions and modification time. None of those observations alone establishes that the original can be removed.

### Choosing a destination

In the T1168 trial, a new folder took the place of the one chosen for Copy To or Move To. By the time Files opened it, even a fresh listing described the replacement. Using just the name sent both files to the wrong folder.

The T1173 trial keeps the chosen folder’s identity inside Files. Before adding the group to the queue, Files compares that identity with the open destination. If the chooser refreshes first, the old confirmation no longer applies. If the change arrives late, the comparison still stops the group. Canceling before this point leaves the queue untouched. Afterward the queue owns the jobs. The desktop dialog reply stays the same.

### Copying folders

In T1175, Files finished copying a subfolder and closed it. Moving that output into an unread branch of the source caused Files to copy its contents again. Checking only the folders still open missed it. The trial kept the identity of every folder it created until the walk ended, and checked each source folder before listing it. With 97 output folders it held at most five directory handles.

Moving a finished subfolder into a branch already read left a gap at the destination. Checking the names and identities of the expected children again before leaving their parent caught that change. Another move can still happen after the check.

T1175 simulated folder creation. T1182 repeated the walk on Btrfs and ext4 with Kit’s actual directory creation and file copying operations. Keeping only the open folders’ identities copied three files from two originals. Keeping every output folder’s identity stopped the walk before it reentered the moved folder. FAT could not supply the identity and the trial stopped before writing.

**Decided in [D536](../decisions/D536-folder-copy-name.md) (T1163).** Use the requested folder name from the start. T1160 found that the folder needs its own progress across files, including empty folders and files that can share storage without writing all their bytes. Try a slightly dimmed folder with an explicit incomplete status in the design round. The current queue accepts regular files for copying.

**Decided in [D549](../decisions/D549-files-stopped-folder.md) (T1170).** Stopping a folder copy leaves the originals and completed copies in place, along with anything another app has added. The same transfer shows Stopping until copying has stopped, then shows the final count, for example “Stopped · 80 of 100 copied”. Count completed files even if one finished while the stop was pending. Omit an unknown total. Other transfers keep running.

Offer Show in Files in that transfer. Check that the destination is still the folder this transfer created before revealing it. If it was replaced or cannot be identified, explain that the folder could not be located. Do not open a replacement, show another dialog or offer to move the folder to Trash. Recovery after a crash is separate (T881).

## Restoring a selection

**Decided in [D517](../decisions/D517-restoring-files-selection.md) (T739).** Highlight only the same item at the saved location. Check each selection independently. Keep the saved window recoverable when the folder is unavailable. When it is available, clear a highlight if the item is missing, replaced or uncertain.

With an explicit restore key in T737, a different item at the exact same path inherited the selection. Even a folder replacing a file was highlighted. Restoring the highlight did not open the item or change it.

An edit in place can preserve the highlight. Some editors replace the item on save, which clears it. Do not assume every volume offers persistent identifiers. T785 covers older saved windows without enough evidence, large selections and checking the parent as well as the item. The desktop handoff of window keys remains open in T423 and T426.

**Within an open window, [D531](../decisions/D531-files-visible-selection.md) (T1052, T1428).** After a refresh or Back and Forward, keep each highlight on a match by exact name and kind in that folder. This includes a save that replaces one regular file with another. Clear the highlight if the entry is missing, its kind is unknown or the kind changes. While a listing is stale, Open must not enter a replacement folder. Check the item separately for each command.

T1049 showed why comparing names alone is insufficient. A folder replacing a file inherited its highlight. The stricter check used when reopening a saved window in D517 remains separate.

## Renaming without overwriting

Files uses [Kit’s rename operation](../decisions/D505-rename-without-overwriting.md) to rename a single entry without replacing an existing one (T638, T641). Files reports a conflict and keeps the other item intact. A filesystem that cannot make that guarantee must refuse the rename. See [New Folder and Rename](#new-folder-and-rename) for the interaction.

## Trash and restore under review

**Decided in [D516](../decisions/D516-private-home-trash.md) (T723).** A sandboxed app’s general access to Home excludes discarded items and their original locations in Trash. [Q179](open-questions.md) separately covers an app’s ability to move a file it already has to Trash.

**Where Trash is (D577, T2985).** Trash is `~/trash`, a plain folder beside `~/files`, with `trash/files` and `trash/info` in it. Both ends of a move are in one mounted volume, so a move is a single rename. Until desktop 90 Files reached them through a second mount at `/home/.volume/<uid>`, which is gone. A person can still use any ordinary name inside `~/files`, including `trash` and `.Trash-<uid>`.

Trash is available only when `files`, `trash/files` and `trash/info` are all directories there. Report it as unavailable otherwise. Never create a substitute.

Before moving `~/files/X`, check that it is still the listed item. Write the record in `trash/info` first, with `Path=` relative to `~/files`. Then rename the item into `trash/files` without replacing anything. Never follow a link when resolving the folders. Move to Trash, Undo, the Trash view and Put Back all open the same `~/trash`. Kit T784 supplies the reversible operations.

An account made before this layout is not opened (spec 26 section 2), so Files meets no other layout. Under [D517](../decisions/D517-restoring-files-selection.md), Files restores the folder but leaves unconfirmed selections clear. Put Back checks the full saved identities of the item and its original parent. A path alone cannot establish a match.

**Reversible commands (T2885).** Desktop 86 moves one item and desktop 88 a whole selection with one Undo. Moving several items stops at the first failure and says what was moved. A context menu acts on the item under the pointer. Delete and Command-Delete act on the selection only when the current listing has focus. A missing Trash leaves the item in place and explains the problem. Undo refers to the last confirmed move in that browser. Closing it or switching to an external volume clears Undo. An uncertain result must never let Undo restore an earlier item by mistake.

In the Trash view, which waits for the owner’s review, open Trash independently of the previous browser. List the actual items, even those without a readable record. A record on its own adds no row. The name in Trash distinguishes two moves of the same original name. Show the original folder and enable Put Back only for a record that matches the item. Check the item, record and destination again on Put Back. An unavailable listing must never appear empty.

**Several items in Trash (T3182).** Several items can be selected in Trash, as in a folder; Put Back and Delete Immediately act on all of them, and one that cannot does not keep the others. Put Back is off while any selected item's original folder is unknown.

**Proposed desktop interface (T2885, T2884).** Files already runs without a window after sign-in. The dock asks Files for the state of Trash, opens it in Files and can ask Files to confirm emptying it. The transport under review is a private desktop socket for this account. A sandboxed app must not have access. Check the caller and review both ends before enabling it.

**The dock's half as built (T2884).** It differs from the proposal below in who connects: Files connects to the dock and says how the Trash is (`ReportTrash`), and the dock asks Files for its actions `open-trash` and `empty-trash` with the press. What goes over, who may say it and what the dock shows are in [shell-surfaces.md](../kit/docs/shell-surfaces.md#the-trash-in-the-dock). Files' half and the two outside readings come before it is switched on. Dropping a file on the Trash is not built.

- `WatchTrash` gives the current state and changes on one connection. While Files starts or reconnects, the state is unknown. If the mount or either folder is missing, Trash stays unavailable until the next sign-in. Do not retry a missing mount during the session. Neither state means empty.
- Count the entries in `trash/files`. At 1,000, report at least that many. The dock needs no names, dates or paths for this. An item without a usable record still appears in Trash with its original location unknown. A record without an item does not increase the count. Watch the folder for changes while subscribed, without polling. Group nearby updates. On sign-out, release the watch and close all folders on the private mount before acknowledging the volume release.
- `OpenTrash` and `RequestEmptyTrash` carry the activation from the press. The latter brings the confirmation forward in Files. The request alone never removes anything. In the proposal for T2889, confirm the top-level items together by identity. Empty Trash processes them one at a time. Explain that each folder includes its contents when removal of that folder begins. Keep later additions, replacements and surviving contents visible. Delete a matching restore record only after its item is gone. Kit is checking what it can guarantee after interruption or a concurrent change.
- **While removing an item (T2889, proposed).** Remove it in place. Disable Open, Put Back and Undo for that item across Files windows until the operation ends. Keep any remainder visible in Trash. If the operation stopped or left part of a folder behind, use the count of removed entries to say whether this operation deleted anything. Keep the result with the confirmed item, even if a full disk prevented saving the warning.
- **After an interruption (T2889, proposed).** The warning is written before the first deletion. A crash can leave it on a complete folder. With only that warning, say that some contents may be missing. An absent warning cannot establish that a folder is intact either.
- **Closing the last Files window during Empty Trash (proposed).** Once confirmed, emptying a large folder can take time. Keep the operation running after the last browser closes and let the person see that work is still in progress. Check closing the window separately from Quit and sign-out. After an interruption, show what remains and never repeat the deletion automatically. How to show progress is still open.
- A future `DropOnTrash` must match a selection that Files offered for that drag, including the identities of the items. Today the dock receives paths and cannot hand the drag itself to Files. Do not keep or log paths. Leave dropping off until Kit can carry a selection (T1627, T2888) and Files can verify it. Report a move only after it is confirmed and never replay an uncertain result.

**Earlier trial (T724).** A rename on the Home volume took under 0.1 ms for a 300 MB file and for a folder of 2,000 items. Covering a directory inside Home to hide it from apps allowed writes that could then disappear. The separate mount avoids that problem. The timing came from the earlier trial.

T721 proposes starting in Home. Undo and Put Back would refer to one specific move, so two discarded files with the same name could be restored independently. Keep the original in place if a move cannot be completed safely. If the original folder has disappeared or a new file occupies the name, offer another destination. Cancelling would leave the item in Trash.

Permanent deletion, automatic cleanup and other volumes remain open. A sandboxed app may send a file to Trash that it could already change or delete ([D451](../decisions/D451-the-list-of-what-a-sandboxed-app-may-reach.md)); nothing carries such a request out yet (T783).

## Apps location under review

The owner proposed an Apps location on 2026-12-23 (Q31, T771). Try a sidebar entry that lists installed apps by their localized names and icons. A double-click would start the app. Include built-in apps even before they have saved any data.

**Decided in [D525](../decisions/D525-show-app-data.md) (T778).** Choosing Show App Data opens a warning for the selected app. Only after confirmation may the person browse and copy out their saved data, settings and state. This includes data kept after removal. The view is read-only by default. An advanced setting for administrators can enable writing. Keep the warning in both modes.

Under [D448](../decisions/D448-every-app-has-a-home-of-its-own.md), include the app’s own Home in that view. A single document there counts as saved data even if the other folders are empty. After Remove App Only, the person can still find the app under Uninstalled and copy the document out. The T771 preview calls the folder App Home.

**Integration in progress (T2297, T771).** App Home is the `home` folder in the app’s private data. Omit the empty mount points named `apps`, `config` and `files` at its root. Keep ordinary folders with the same names elsewhere. When the system moves a file or link aside to make room for a folder, show it under its saved name, such as `Notes.set-aside` or `Notes.set-aside-2`.

Installation and permission records, caches and temporary files stay outside this view. The rule applies in Files. Other apps keep their existing access, including the Home limit on Open and Save. Reset, removal and deleting retained data remain separate actions.

**Decided in [D534](../decisions/D534-app-data-account-switch.md) (T1115, OS T1607).** The setting is saved per account and starts off. Administrators can change it for any account. Other people can enable it for themselves after the system confirms an administrator’s password. Anyone can turn it off for themselves. The choice only affects the selected person’s view of their own app data.

**Integration in progress (T1607, T1829, T2144).** Files reads the switch on the current person’s account. If the switch is off, the account reading goes stale or the account or its revision changes, cancel pending changes to app data in every window. This includes a waiting confirmation, Keep Both and Retry. A quick off and on can leave only a new revision as evidence. Even a language change can therefore require a fresh action.

Check again before sending each file change in a batch. In T2152 a separate Files process could still accept a waiting confirmation after Settings reported success, until Files observed the new revision. The OS replaces the list before replying to Settings.

Kit T2154 tracks a fresh read after preparation for each file. Compare the account ID, revision and saved value with the original confirmation. If the read fails or times out, stop the edit. A change can still arrive between the read and the file operation. An operation already sent may finish or fail. Keep its actual result. Turning the switch back on never restarts canceled work.

**Decided in [D535](../decisions/D535-authorized-recovery-copy.md) (T1155).** A recovery copy already authorized from an opened file may finish after removal or reinstallation. Close the old view, keep using only the original open file and create the destination exclusively. Require fresh confirmation for any new copy. Do not remove an already published document on late cancellation.

The owner also suggested keeping removed apps visible when the person chose to keep their data. [Group them by status](#folder-grouping) by default. Try dimming these rows, with an explicit status and the saved name and icon. They remain selectable (Kit T772). A double-click could offer to reinstall the app. How to handle a different installation source belongs to OS T770.

**Planned checks with Kit (T770, T1331, T2655).** Show one row per removed app even when stable and beta shared its Home. The first list can omit entries beyond 200. If the service reports more entries or cannot read the saved records, a missing row leaves the app’s status unknown. Check that Files can still find the last app if someone removes the first record between pages.

Before acting on a saved choice, read the app again through Kit. If the service cannot read the built-in apps or the records of removed apps, a failed lookup leaves the app’s status unknown. If the service cannot tell whether data remains, keep the warning and the option to keep data. Even a positive answer can mean only that the app saved settings. Use the separate storage reading for the size.

**A running app after removal (T1444, T770).** An older version can stay open after Remove App Only. Before allowing changes to its saved data, check that the service read the list of open apps and reported this app as stopped in the same reading. If either answer is missing, keep the view read-only.

For a new recovery copy, open the source first, then recheck the app’s status and installation through Kit (T1865). A copy already authorized follows D535.

In the T771 design round, open actions with a context click on the app itself. If Notes is selected and someone opens the menu on Music, the actions belong to Music. Dismissing the menu leaves the original selection alone. A menu opened on a previous installation cannot act on its replacement.

**Decided in [D520](../decisions/D520-files-app-removal.md) (T771).** Moving a removable app to Trash asks whether to remove the app alone or remove the app and its data. Removing the app alone keeps its saved data and settings even when the size is unknown. Cancel changes nothing. Built-in apps stay installed.

**Design round.** Start with keeping the data selected and Cancel as the default button. Show the data size when known. Keep resetting a built-in app a separate action.

The OS plan (T770, T2297) keeps the app’s own Home, data, configuration and state when removing just the app. It removes the program, menu entry, permissions, cache and temporary files. Files sends the choice to the platform. It never infers permission to delete data from a missing size.

Warn before erasing app data that this also deletes documents saved in the app’s own Home. This applies to Keep nothing, deleting data kept after removal and resetting an app’s data. A copy saved elsewhere, such as in the person’s Downloads, stays there.

**Planned handoff to the apps service (T818, T1258, T1265).** The question belongs to the app the person selected. Files closes it when the selection changes or the app disappears. Before sending a choice, check the account, app ID, source and every installed branch. Stable and beta versions can share one data folder. Kit’s `installationsOf` supplies the complete set of installation identifiers. Updates keep them and a reinstall changes them. The date is only for display.

Files cannot offer removal when it cannot rule out a built-in copy or Kit cannot supply the whole set. An older service that omits the other branches leaves the set unknown. Even an app installed from the terminal can have an installation identifier without a separate record linking it to its saved data. In that case only removing the program and keeping the data is possible. An unknown data size alone does not rule out either choice.

**Service trial (T516, T1299, T1301).** The service checks the whole set again when the job runs. If it has changed, refresh and ask again. The current Remove operation always keeps data. A request to remove both must leave both intact until the platform can carry out that choice (T770).

An accepted request can still fail. In a two-window trial with a simulated service, treating acceptance as completion allowed three requests for one pending job. Share pending work across Files windows for that app. Match completion by the job identifier. After a lost answer, refresh the inventory and report what is currently installed. A completed job for the same app alone cannot confirm the request. Never repeat removal automatically.

The [app model](03-app-model.md) separates the installed program from the folder holding its data. Directory names alone cannot tell Files which apps are installed. This proposal leaves the Home limit on requests from other apps unchanged.

## Next interactions under review

The owner put Quick Look ahead of the Preview app on 2026-12-23 (T118). Files is the first place to try the shared Quick Look panel (Apps T650, Kit T102, [D168](../decisions/D168-quick-look-and-preview.md)).

Try Space with an image selected, arrow keys to see the next selection and Space or Escape to dismiss. Keep typing in a text field independent. Dismissal should leave the current item selected in Files. A late image must never replace a newer selection or bring back a closed panel.

Measure the time to show the first image and to switch images. A request from the person should not wait behind background thumbnails. The first design uses sample images. The key, panel controls, supported types and how to confine previewers are under review (Q163).

In the T988 trial on arm64 Linux, all 64 first requests with a busy queue started while two thumbnail readers were still running. Files saved the selection, opened a generated JPEG and received the pixels for a 1040 × 650 view. The trial simulated the visible rows and display scale. The times end before drawing.

| Median time until the picture was available | Idle queue | Busy queue |
| --- | ---: | ---: |
| Open a 1200 × 900 JPEG | 11.4 ms | 11.4 ms |
| Open a 12 MP progressive JPEG | 90.0 ms | 90.6 ms |
| Switch to a 12 MP baseline JPEG | 49.8 ms | 50.9 ms |
| Switch to a 12 MP progressive JPEG | 87.9 ms | 93.3 ms |

In each workload, six of the 64 progressive images took longer than 100 ms. With both thumbnail slots busy, switching to a progressive photo took a median 0.8 ms to start the read. The median time from starting the decoder to receiving its first byte was 88.5 ms. OS T907 covers decoding and Kit T908 covers input and drawing.

**Decided in [D547](../decisions/D547-quick-look-pdf-pages.md) (T1062).** Quick Look in Files can show every page of a PDF. Start with the first page and request later pages as needed. Ignore late page replies after changing documents or closing the panel.

**PDF controls chosen by the owner (T102 and T1938, 2026-12-28).** Keep pages up to 520 pt wide for now, with no extra margin around the document. A button shows or hides page thumbnails beside the rounded panel. Remember that choice. Page Up and Page Down turn pages. Left and Right still switch files.

**Under review in T102.** In the third preview each page and thumbnail keeps its own proportions. A landscape page fills the available page width without gray bands above or below it. The review of picture motion and the neutral close button stays in T650.

In T1057 an isolated Quick Look trial used the same reader as Preview to decode the first page of a PDF. The existing panel declines PDFs before opening them. The trial returned the correct page for all 128 generated selections. On arm64 Linux the first page took a median 20 ms for a vector document and 129 ms for one starting with a 12 MP photo. With two thumbnail readers busy, the medians were 17 ms and 133 ms. These times end before drawing.

All 16 replacements under the same name produced a fresh page. None of the 48 interrupted reads or 24 delayed replies published a stale page. The reader gives PDF dimensions in points. The current panel describes image dimensions in pixels.

## New Folder and Rename

In `~/files` on Linux, use **New Folder** (Ctrl-Shift-N) in the current folder, from the toolbar or File menu (T634). T081 records the keyboard shortcuts.

To rename one file or folder, press Enter with the item selected or choose **Rename** on its context menu (T2536, owner feedback on 28 December 2026). The File menu has **Rename** too (T3165). If the menu is on an unselected item, edit that item. Dismissing the menu leaves the previous selection alone. Edit the name in place in Large Icons, List or Columns. Return accepts the draft and Escape cancels.

Neither operation replaces an existing item (T635). After Files checks the changed entry in the refreshed listing, it selects the item and returns keyboard focus to the list. Up and Down continue from the new position after sorting. If Files cannot confirm the result, it tells the person to check the folder before trying again. A late result cannot take focus in a different folder.

In T1182, another empty directory took the new folder’s name while Files refreshed the listing. T1177 highlighted the replacement. Comparing the refreshed entry with the directory still open from creation caught the swap on both Btrfs and ext4. T1187 takes that check into New Folder. The result describes the instant of the check. A later operation still has to verify what it will act on.

**Decided ([D527](../decisions/D527-confirm-extension-changes.md)).** Before renaming a file to a different extension, ask for confirmation. Compare the proposed name with the complete original name, even when the list shows a shorter one. If `file.jpg` appears as `file` and the person enters `file.png`, show the change from `.jpg` to `.png`. Changing only the stem needs no such confirmation. Cancelling leaves the file untouched.

**Decided ([D560](../decisions/D560-files-rename-visible-name.md), T634).** Start the field with the displayed name. Large Icons and Columns show the full name and select only the part before the extension. If the list shows `Lake` for `Lake.jpg`, select `Lake` and preserve the hidden `.jpg` on an ordinary rename. If two names would both read `Map`, show `Map.jpg` and `Map.pdf` in the list and in the field. Check the whole folder even when a search hides one of them. Select only `Map` when editing starts.

When someone adds a new extension, show both complete names. Offer **Use “.png”** and **Keep “.png.jpg”** whether they type `Lake.png` over `Lake` or type `Map.png` over the selected part of `Map.jpg`. Cancel returns to the draft. Show a forbidden character or an existing name in the same tooltip beside the field (T634, T887). Keep the draft and focus in place.

**Open.** Which extensions to hide by default and how to recognize a new extension. The first implementation keeps the preview’s choices. It shortens unambiguous simple names ending in `.jpg`, `.pdf`, `.txt` or `.png`. It also recognizes `.md`, `.sh` and `.zip` when typed. A dot in `Map.edit.jpg` or a change from `Trail.png.jpg` to `Ridge.png.jpg` still finishes inline.

## Cache trial

The owner put speed first for both opening a folder and opening a new window. These are the experiments for T117. Files will keep its own process alive after the last window closes ([D225](../decisions/D225-an-app-may-outlive-its-last-window.md)). The cache budget remains open.

- **Browse Home (T484).** Show every entry in `~/files`, including dotfiles. Open ordinary subdirectories and follow changes without writing files. Use a made-up Home in the design preview. Keep any question about exposing `apps` or `config` separate (Q31).
- **Read ahead (T483).** Keep Home and recent listings, and start reading a directory on the first click of a double click. A warm lookup returns the current snapshot synchronously. Prioritize visible folders. Avoid speculative traversal of links. Test a pointer-based hint only if it improves readiness enough to justify the extra work.
- **Keep listings current.** Start watching before listing, and read again if the directory changes while a read is in progress. Exercise moved parents, failed watches and changes after the last reader leaves. The trial starts with three concurrent reads, 16 watches and 20,000 retained entries. Keep large visible listings complete, including during the handoff to the first window. Measure memory, idle activity and missed predictions before choosing limits.
- **Reopen (T485, Kit T486).** Adopt the Kit lifetime interface when it lands. Measure memory and activity while idle, and how long a new window takes to draw from the retained cache.

Measure from activation or the open action to presentation of the first frame containing the right entries. Record startup, directory access and drawing separately. Compare cold, predicted and warm opens at the median and 95th percentile. Close every window, modify the fixture, then ask for a new window. Check its first visible rows against the changed directory. A render callback alone cannot establish that the right rows were visible.

### Image thumbnails on the roadmap

The owner requested image thumbnails in the Files list on 2026-12-22 (T484, T524). Start with an ordinary file icon so the directory can open immediately. Prioritize visible images. Replacing a file or navigating to another folder must prevent an older result from appearing on the wrong row. [D507](../decisions/D507-files-thumbnail-storage.md) places the thumbnail cache in Files’ own storage under `~/apps/com.rougeos.Files/`. [D513](../decisions/D513-app-data-cache-and-temporary-folders.md) keeps them across sign-outs in `cache/`. The current window database shares `data/` with transfers until [the window state moves](#window-state). History and backups skip `cache/` and `tmp/`. Use the platform’s directory locations. The paths here describe the layout on disk. Use memory alone when the platform cannot provide an excluded cache (T756, T757).

Before reuse, open the current entry by its exact name and check access, identity and freshness. Discard stale results after edits, replacement, removal or loss of access. If the check fails, show the ordinary icon. Rebuild only from a readable original. A missing or damaged cache must never prevent browsing. T758 measures the cost with generated images.

**Decided in [D533](../decisions/D533-files-thumbnail-eviction.md) and [D558](../decisions/D558-files-thumbnail-budget.md) (T939, T1742).** List, Large Icons and Columns share up to 100 MB (100,000,000 bytes) per account, including database overhead. Grow the cache as needed and evict the least recently used entries first. A missing original need not trigger a purge. An old entry can remain on disk but cannot supply a picture without a fresh check.

Use only `appFolders().cache` for persistent thumbnails. The OS keeps that folder in its own subvolume. A history snapshot contains an empty folder (T756). [Backups](20-backup.md) follow the same exclusion. After restoring an account, regenerate pictures on demand. Restoring a single original still requires a fresh check, even when the cache survives.

- **Capacity trial (T1742).** In a private trial with 480 generated pictures, List took 1.59 MB. Opening the same folder in Large Icons and previewing 60 pictures in Columns brought the total to 78.37 MB. With a 100 MB limit, all 1,020 thumbnails were available on the return visit. With 32 MiB, 950 needed decoding again.
  - Visiting 240 previews instead filled both caches. Returning through List, Large Icons and Columns missed 1,074 of 1,200 at 100 MB and all 1,200 at 32 MiB. Reopening Columns directly reused all 240 at 100 MB and 83 at 32 MiB.
  - T1742 used the T1735 worker with uncompressed pixels at the sizes measured in T1433. It reopened the database between views and waited for each write. The size includes database overhead on a memory-backed filesystem. The live List can skip writes to keep browsing responsive. The trial measures capacity only.

### Window state

**Decided in [D554](../decisions/D554-window-state-reserve.md) (T1207).** Reserve about 1 MB per app for its reactive window database outside history and backups. A restart retains positions, open folders and panel sizes. A backup restore can lose them. OS T2062 and Kit T2063 cover the storage and interface.

In T1632 a competing writer could use space freed by a reserve file. On the target kernel, a running test app using the current database setup crashed on its first write to a full account (Kit T1694). A preallocated database completed all 200 updates to existing rows in each case tested, including while another program filled the account.

A clean close can remove the write-ahead log and prevent a later write. Check a clean restart, a first launch, new window rows and concurrent sessions on the target system before relying on preallocation.

Files currently opens one database for windows and transfer records. Keep transfer requests, their claims and results in backed-up data alongside other durable work. Migrate window state separately. A failed write must never cause Files to repeat a transfer.

Restored records describe what Files knew when the backup was made. In T2095 a copy still waiting at that point finished before the original session ended. Treat the saved status as history. Opening that backup must never start the copy again or imply it never ran. The Files queue started none of the five restored requests in the trial. A separate new request ran once with a simulated producer.

**Migration trial (T2090).** Give the reserved store a different filename from the existing `windows.sqlite`. On macOS the proposed Kit interface uses the ordinary data directory and can recreate a damaged state file. The existing file still holds transfer records.

In a generated example, copying the windows first, recording the change in the original database and only then making the copy available survived all six interruptions. Changing the database version also prevents a running older app from recording a transfer result. Wait for it to finish before changing versions.

Before shipping a migration, verify the previous release can explain a newer database to someone who rolls back ([D259](../decisions/D259-an-apps-database-is-its-own.md)). It must leave the data untouched and tell them to update to a compatible version.

**In review for desktop 72 (T2554, T2099).** Before Files changes the shape of its database, Kit keeps the previous version ([D282](../decisions/D282-an-app-keeps-its-last-database-before-a-change.md)). Files makes the changes in one transaction. If the copy runs out of space, ask the person to free space and reopen Files. If the database is newer than Files can read, ask them to update Files. Leave both versions alone. How to protect work done in an earlier copy when the next upgrade replaces it is still open.

Stay quiet during background startup. On a visible launch, explain the problem once in a window that will not be restored. Leave saved windows and transfers alone. A delivery receipt for Open only confirms that Files received the request. Answer Show in Files with `unconfirmed` and `noAnswer`. Restore currently gives Files no way to distinguish an automatic request from one the person accepted.

In T2090 and T2099 the older Files code rejected the newer databases. The two files already in write-ahead log mode stayed byte-identical. Kit changed a third file from DELETE to WAL journal mode before the check, preserving its version, schema and rows. Kit T2102 covers detection before that change. Keep the check under the writer lock too. An invalid negative version raised the same error as a newer version, so the message alone cannot identify the problem.

An older backup without the reserved file looks like a first upgrade. Importing missing rows from it brought a closed window back. The trial required separate evidence of an upgrade to import those windows. Today the system gives the app no indication that its data came from a backup. Whether to import those old windows remains open. Losing the reserved file after the move left the four transfer records intact and started with no saved windows.

**Decided in [D561](../decisions/D561-files-temporary-window.md) (T1207, T2370).** A first launch can lack space for the reserve. Another process can hold the database. If Files can open the requested folder but cannot save a new window, offer a temporary window or Retry. Keep the temporary window free of ongoing notices. It forgets the folder and layout when it closes. A later launch tries normal storage again.

File changes are real. Transfers still require a durable record. Retry only the window request. Leave existing visits intact and never substitute another folder for a failed Restore. A newer database version has its own refusal.

In the Mac trial, another process held the writer while Files tried to open its window database. Kit’s T2063 branch (fad6fc98f) reported contention in 58–85 ms across ten attempts, down from 5.27 seconds. With a second connection in the same process, opening succeeded but the first write to initialize Files failed after about 1.1 seconds. Check both steps. The trial used a working transfer store and a page limit on the window database. It did not exercise a full filesystem.

Files uses the app ID `com.rougeos.Files` and stores its SQLite database in `~/apps/com.rougeos.Files/data/` (T495). Confirm the namespace before the first release as agreed in [D227](../decisions/D227-app-ids-under-com-rougeos.md).

Keep a window's folder, relative to `~/files`, selected names and sort direction in its own SQLite row (T495). The listing comes from the directory. A missing item stays out of the visible selection. Keep the saved folder identity when a location is unavailable. A newly created window gets an opaque key. Only an explicit close retires it. Keep it on quit or a session restart, following [D501](10-reactive-data.md#what-belongs-to-the-app-and-the-desktop).

The desktop offers placement IDs from front to back (T426, T1509). Look up the saved window key for each placement. Restore the known windows together in that order, skipping duplicates, unknown IDs and windows already open (T1709, extending T1684). A late offer can add other windows while keeping the folder someone just opened. A slow folder must leave its neighbors usable.

The first new window can reuse the placement of the last one closed while keeping its own key and folder (D245, T1490). A second launch must never take another window’s saved state based on its position in a list.

An empty restore request does not establish that a window is obsolete. An offer accepted just before expiry can survive a session ending and be offered again at a later sign-in (T1678). Age alone cannot tell Files that a saved window is safe to forget.

**Desktop restore (Kit T1771).** After startup, use `forgottenWindows` to ask the desktop which saved placements it can no longer offer. Keep all rows if the answer is unknown. Before acting on an answer, recheck both the window key and the placement. Keep windows in use, loading or needed for recovery. The desktop can forget a placement even when Files itself still needs the folder after a crash.

**Decided in [D559](../decisions/D559-files-crash-recovery.md) (T1678).** On the next manual launch after a confirmed Files crash, offer once to reopen the windows lost in that run. Never reopen an explicitly closed window. A background start must not use up the offer. If the desktop restores a window in the meantime, avoid opening it twice. [Interrupted transfers](../decisions/D524-files-transfer-lifetime.md) have their own recovery rules.

Quit, sign-out, restart, forced close and an unknown exit do not trigger the offer. A saved row or a missing shutdown signal alone cannot establish a crash. Keep the rows when the reason is unknown. In the Kit T2075 candidate, a pressed activation means that a token accompanied the launch. Files cannot tell whether the desktop accepted it.

**Recovery trial (T2077 and T2100).** Match the crash record to the saved window key, its placement and the run that showed it. In the simulation, closing Plans or restoring it from the desktop left only Reports to offer. Acknowledging an older crash left the newer report available.

Recheck the window before opening it through either path. When a Close deletion failed, a simulated late desktop request reopened Plans by placement alone. The desktop normally removes an offer when the window appears. We have not seen it send that late request. If saving the restored window’s new owner and deleting its row on Close both failed, even the recovery offer could include Plans again. Keep uncertain rows and leave those folders closed.

In T2105 the trial immediately excluded the closing window from both paths and recorded Close separately before attempting to delete the saved row. When deletion failed, the recorded Close still kept Plans closed after restart. Reports could reopen, as could a new window in the same position.

**Still open.** If Files could save neither the new owner nor the Close and could not delete the row, the surviving data matched a crash with both folders still open. A restart could offer both again. The trial also skipped older windows without a recorded owner while preserving their rows. Check how to handle those windows and what evidence can survive a failed write before adopting this approach.

### Folder sort options

**Decided in [D546](../decisions/D546-files-folder-sort.md) (T637).** The default for all folders is Name A–Z. Downloads starts with a visible Date Modified override, newest first. People can change or clear it like any other folder’s override. **Reset to Default** returns even Downloads to Name A–Z. Show when an override applies.

When a window opens a folder, read its saved order. If someone changes the order, update that window and save the choice for future opens. Another window already showing the folder keeps its rows in place. Refreshing its listing leaves that order alone. A fresh visit reads the latest choice.

For example, two windows open Downloads newest first. In one, choose Name A–Z. The other keeps showing the newest file first until it leaves Downloads and comes back. A third window opened on Downloads now uses Name A–Z. List, Large Icons and Columns stay with each window under D530.

Today Files carries the current sort direction between folders. T1929 checks the difference between a fresh visit and restoring a saved window, including navigation history and folder identity.

#### What other file managers remember

| File manager | Scope and controls |
| --- | --- |
| Finder on macOS | [Sort order persists for a folder](https://support.apple.com/guide/mac-help/mchlp1745/mac). [Use as Defaults](https://support.apple.com/guide/mac-help/mchldaafb302/mac) applies view settings to folders using the same view. Column view lacks this action. |
| File Explorer on Windows | [Explorer’s view state](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-iexplorerbrowser-setpropertybag) can come from a saved location or the folder type’s template. [Microsoft’s moderator guidance](https://learn.microsoft.com/en-us/answers/questions/6048002/windows-11-file-explorer-changes-the-order-and-vie) describes applying a view separately for each type. |
| GNOME Files on Linux | [Clicking a list heading](https://help.gnome.org/gnome-help/files-sort.html) changes the sort. [The implementation](https://github.com/GNOME/nautilus/blob/main/src/nautilus-files-view.c#L492-L547) reads and writes the sort key and direction as metadata for ordinary folders. Some special locations impose their own order. |
| KDE Dolphin on Linux | [Display style](https://docs.kde.org/stable_kf6/en/dolphin/dolphin/view-properties.html) includes sorting. It can be shared or remembered per folder. In the latter mode, a person can apply changes to a folder, a subtree or all folders, and set defaults for folders without custom settings. |
| Directory Opus on Windows | A [column click changes the current format](https://docs.dopus.com/doku.php?id=basic_concepts:folder_options). [Save](https://docs.dopus.com/doku.php?id=basic_concepts:folder_options:folder_options_dialog) explicitly targets one folder, a new default or a favorite format. |

#### Verification

Check two windows on the same folder, Back and Forward, revisiting from the sidebar, a restart compared with explicitly closing a window, and a rename followed by reuse of the old name. A new folder must never inherit a previous folder’s exception just because the path matches. An Open or Save dialog must not silently change a browser window’s order.

### Folder grouping

**Decided in [D553](../decisions/D553-files-folder-grouping.md) (T771, T1957).** Group By defaults to None. Applications starts with a changeable Status override. Installed comes first, including built-in apps. Uninstalled comes last. Choosing None there restores a single sorted list and remains in effect on the next visit.

Apply the [folder sort](#folder-sort-options) within each group. Save only the setting a person changes. For example, if one window clears grouping and another changes the order to Z–A, the next visit shows one list in Z–A order. Each window keeps its own arrangement until it leaves the folder.

**Group headings (T1960, T2555).** The owner accepted 32 pt for the height of a table heading on 30 December 2026. Kit is comparing smaller text for a heading style shared by the sidebar and the table. The text size remains open.

**Open.** Which grouping choices to offer for ordinary folders, and whether to offer a control for changing the global default.

## Open

- **Space for particular views.** The limit is shared across all views. Whether to reserve part of it for a particular view remains open.
  - **Earlier trials (T524, T758, T934, T938).** With a 30 MiB test database and a 4:3 image at 2×, Files could keep 9,392 list thumbnails or 268 large icons. In a separate test with a 2 MiB allowance for compressed images, protecting space for the list kept all 60 list thumbnails and 39 large icons. Keeping only the most recently used images left 41 large icons and no list thumbnails. Returning to the full list took 46 ms with protection and 233 ms without. These are medians of three trials in temporary storage with generated JPEGs. The earlier proposal reserved up to a quarter of 32 MiB for List, lending unused space to other views. Protection for particular views and reuse by Quick Look remain open.
  - T1433 tried the full 32 MiB with the index included. List and Large Icons together occupied about 26.4 MiB for 480 generated pictures. With List protected, returning to Large Icons after 0, 60 or 240 selections in Columns required 0, 97–98 or 480 new decodes. Reading all 480 grid pictures took 248, 556 or 1,633 ms respectively.
  - Evicting older Columns pictures first kept all 480 grid pictures and took 244 ms on the last return. The cost appeared on an immediate revisit in Columns. Only 31 of 240 pictures could be reused there, down from 170. After reading both listings again, either rule retained 31. These are three-run medians on arm64 in temporary memory-backed storage with simulated scrolling. Which view gets priority remains open.

- **Cloud storage (Q209).** Files will support cloud file adapters both from system accounts (such as Apple and Google) and exposed directly by installed apps, like macOS File Provider extensions (owner, 2026-12-28; [19-adapters.md](19-adapters.md)). The provider contract, how other apps open a cloud item, offline access and the scope of backups remain open.
- **Q205:** what "nothing hidden" means for programs that write dot-files to a home, in and out of containers, and whether it covers the other places files are shown.
- **Q206:** the folder cache: heuristics, budget, what is cached, where it lives and what keeps it with no window open (within D86; D85 does not apply to our own system apps), and how "instant" is measured.
- **Q31** (the OS coordinator's): whether `apps` and `config` show in the file manager. D90 bears on it: nothing is hidden where the Files app shows a folder.
