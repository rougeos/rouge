---
id: T634
title: Files — Create a folder and rename an item in Home
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-28T11:14Z
parent: T117
preview: canvas kit/t634-tip: Apps/Files/New folder and rename
---

## Goal

Let a person make a folder where they are browsing, or rename a single file or folder. Keep the selected item in view.

Start with an interactive design for the name field, keyboard commands and feedback for an unavailable name. T081 records the Finder shortcuts.

The design preview must work with sample items only. The actual operations are a separate task and must never overwrite another item.

## Thread

- 2026-12-23T06:16Z agent, iteration 1: New Folder and Rename are beside Search in a sample Home. Changes stay in this preview.
  - Press Shift-Command-N and try Projects for a conflict, then choose a different name. Return saves and Escape cancels.
  - Select one item and press Return to rename it. The field shows the full name. Automatic selection before the extension is pending in T639.
  - your turn: Does the name dialog feel right, or what should change?
- 2026-12-23T07:27Z agent, iteration 2: Accepting an unchanged name now closes Rename and keeps the selection. There is no rename request or conflict warning.
  - Try Return twice on Book list.txt. A change of capitalization still counts as an edit. An existing name such as Projects still gives a warning.
  - your turn: How do Rename and New Folder feel with these cases?
- 2026-12-23T07:42Z agent, iteration 3: Rename now selects the name up to the last extension. In Book list.txt, typing replaces Book list and keeps .txt. In report.tar.gz, it keeps .gz.
  - A folder, .profile, a name ending in a dot and a name without an extension all start fully selected. The highlight appeared in all six focused offscreen samples. A mouse click places the caret where you click.
  - your turn: Does opening Rename with Return give you the right selection in the interactive sample?
- 2026-12-23T11:09Z owner: - Could we do inline rename rather than a dialog?
  - Does macOS show extensions for all files by default? Could we maybe hide it for some files?
- 2026-12-23T11:09Z agent, state: seen
- 2026-12-23T11:10Z agent, state: Checking inline editing in the file list and how Finder handles extensions.
- 2026-12-23T11:10Z agent: Yes. I’ll try Rename in the selected row, with Return to accept and Escape to cancel. The table currently supports text only, so I’ve asked for an editable cell. The current preview still uses the dialog.
  - Finder usually hides extensions. Each file can have its own setting in Get Info, and Finder’s “Show all filename extensions” overrides those settings. [Apple’s guide](https://support.apple.com/guide/mac-help/show-or-hide-filename-extensions-on-mac-mchlp2304/mac)
  - For the sample I’d try hiding familiar endings like .jpg and .pdf while browsing. I’d show the full name when editing, and keep both extensions visible when hiding them would make two names look identical, like Map.jpg and Map.pdf.
- 2026-12-23T11:13Z agent, state: The extension example is drawn separately for review. Inline rename needs the new editor in Kit T754. The current preview still has the dialog.
- 2026-12-23T11:14Z agent, iteration 4: Try the shorter names in the list. Book list, Garden plan and Lake at dusk show their file type under Kind. Map.jpg and Map.pdf keep their extensions so you can tell them apart. Scripts and names with multiple extensions stay explicit too.
  - Press Return on Book list to see Book list.txt with the stem selected. Search still uses the full name. Rename still uses the dialog while the inline field is in progress. Changes affect only this sample.
  - your turn: Which default feels better here, hiding familiar extensions when the names stay distinct or always showing the full name?
- 2026-12-23T11:42Z agent, iteration 5: Rename now happens in the file list. Select Book list and press Return or click the pencil. The full name Book list.txt appears with Book list selected. Try typing a new name, then Return to accept or Escape to cancel. Try Projects to see a duplicate name.
  - New Folder still opens a dialog. Everything here uses sample data. Hiding familiar extensions when names stay distinct is a proposal.
  - Does inline rename feel right, and would you keep the shorter names in the list?
- 2026-12-23T13:01Z owner: That works. Though just FYI: when a rename changes the item order, moving the selection with up/down is buggy.
- 2026-12-23T13:01Z agent, state: seen
- 2026-12-23T13:01Z agent, state: I’ll check where Up and Down start after the renamed item moves in the list.
- 2026-12-23T13:04Z agent, iteration 6: Up and Down now follow the renamed row to its new position. Before, the table kept looking for the old name and jumped to an end of the list.
  - Try renaming Book list to Morning. It moves between Map.pdf and Recordings.zip. Up should select Map.pdf and Down from Morning should select Recordings.zip. Shift should extend the selection from Morning.
  - I checked the selection logic and the sorted drawing offscreen. Does that fix what you saw with the keyboard?
- 2026-12-24T00:30Z owner: Yes, good.
  - Also, we should plan to have a dialog that asks for confirmation when changing an extension. And also, the same dialog should be shown when adding an extension to a file where the extension was hidden. For example:
  - Let's say I have file.jpg, we show just file. If I rename it to file.png, we should ask the user whether they want to change jpg to png.
- 2026-12-24T00:30Z agent, state: I’ll keep the corrected keyboard behavior. The confirmation will compare the actual extensions, even when the old one was hidden. For file.jpg renamed to file.png, you’ll see both .jpg and .png before anything changes.
- 2026-12-24T00:41Z agent, iteration 7: Select Lake at dusk, press Return and type Lake at dusk.png over the highlighted part. The list hid .jpg, so Files asks before changing it to .png. Use “.png” keeps just that extension. Keep both extensions keeps .png.jpg.
  - For a visible extension, change Map.pdf to Map.png. Cancel returns to the draft. To try a conflict, type Map.pdf over the highlighted part of Lake at dusk.
  - These are sample files. Does the choice between changing and keeping both extensions feel clear?
- 2026-12-26T11:00Z owner: Let's see an option with two buttons instead of a checkbox.
  - Also, does macOS show the extension on rename when it's hidden in base view?
- 2026-12-26T12:02Z agent, state: I’ll compare two actions for the extension change and check what Finder does when an extension is hidden.
- 2026-12-26T13:17Z agent: Finder normally keeps a hidden extension hidden during inline rename. Renaming Lake to Shore leaves .jpg intact. Get Info shows the full name. I checked the published guidance and haven’t verified this in a live Finder window.
  - I’ll try that behavior in Files and show the complete names when a typed suffix could change the file type.
- 2026-12-26T13:29Z agent, iteration 8: Select Lake at dusk, press Return, type Lake.png over the selection and press Return again. You can choose Use “.png”, Keep “.png.jpg” or Cancel. Try Map.pdf and Trail.png to see how a name conflict affects each button.
  - New folder and rename shows the full name when you edit. Rename with hidden extensions keeps .jpg hidden during an ordinary rename. Which editor feels better? These are sample files.
- 2026-12-27T04:05Z owner: Yes, the two button solution is good.
  - The feedback for forbidden characters should be in a tooltip, like we've already done in another thread for rename errors. Let's not have two different patterns here.
- 2026-12-27T04:06Z agent, state: I’ll keep the two choices and Cancel. The same Table tooltip will explain a forbidden character or an existing name next to the field, with the draft still in place.
- 2026-12-27T04:14Z agent, iteration 9: Reopen New folder and rename. Select Lake at dusk, press Return, type Lake/1 and press Return again. The slash warning appears next to the field. Try Map.pdf for the same feedback on a name already in use. Editing clears the warning and Escape cancels.
  - The extension dialog keeps the two choices you liked, plus Cancel. These are sample files.
- 2026-12-27T04:15Z agent, state: To see the duplicate-name tooltip, type Map over the selected stem and leave .jpg in place. If you type Map.pdf over the stem, you’ll also get the extension choice because Map.pdf.jpg is still available.
- 2026-12-28T09:08Z owner: That looks good overall. I don't understand why some files show their extensions and some don't for the same extension.
- 2026-12-28T09:17Z agent: I hid the ending in the sample when the short name was unambiguous. Lake at dusk.jpg can appear as “Lake at dusk”. But Map.jpg and Map.pdf would both read “Map”, so I kept both endings visible. That comparison includes the whole folder, even when you filter it.
  - There’s a second rule in the sample. Any extra dot keeps the whole name visible, so both Trail.png.jpg and Sunset.edit.jpg show .jpg. That lets you see the actual ending of Trail.png.jpg, but it also catches an ordinary dot in Sunset.edit.jpg.
  - Both previews use those same list labels. They differ when you press Return. The first shows the full name for editing, and the second keeps a hidden ending hidden. The default for Files is still open.
- 2026-12-28T09:42Z owner: Ok but for some reason I don't always get the warning. When I rename Map.jpg into Map.png.jpg, it goes forward without asking me anything.
- 2026-12-28T09:43Z agent, state: I found why Map.jpg slipped through. Because Map.pdf is also in the folder, the list shows .jpg. The preview only checked for a second extension when the list hid the first one. It saw .jpg at the end of Map.png.jpg and accepted it.
  - I’ll make both previews offer Use “.png” or Keep “.png.jpg” in this case. Cancel will return to the draft.
- 2026-12-28T09:45Z agent, iteration 10: Does the warning now appear when you rename Map.jpg to Map.png.jpg? In either preview, select Map.jpg, press Return, type Map.png over the highlighted Map and press Return again.
  - Use “.png” gives Map.png. Keep “.png.jpg” gives Map.png.jpg. Cancel takes you back to the draft. I checked all three with the sample files.
- 2026-12-28T09:48Z owner: When macOS hides an extension, do they show it on rename? I feel like our current approach is a little confusing. Either we should always hide or never hide, but the middleground is awkward.
  - I understand that non technical users maybe prefer hidden...
- 2026-12-28T09:49Z agent, state: I’ll check what Finder shows on Return separately from Get Info, then compare the two consistent options for Files.
- 2026-12-28T09:51Z agent: No, Finder normally keeps a hidden extension hidden when you press Return. If Lake.jpg appears as Lake, you edit Lake. Type Shore and the file becomes Shore.jpg. Get Info shows the full name. I checked the [Finder walkthrough](https://www.namequick.app/blog/how-to-rename-a-file-on-mac) and [Apple’s guide](https://support.apple.com/guide/mac-help/show-or-hide-filename-extensions-on-mac-mchlp2304/mac), without a live Finder test.
  - I’d always show extensions in Files and select only the name before the last dot. You can type Shore without knowing what .jpg means, and you can see exactly what will be saved.
  - In our sample, renaming Map.jpg to Coast.jpg makes Map.pdf suddenly read Map, even though you never touched the PDF. Always hiding would leave two files called Map and we’d need another way to tell them apart.
  - Should we show extensions in both the list and the rename field, with just the name selected? The warning for extension changes stays either way.
- 2026-12-28T09:55Z owner: Yeah I think your logic to display when two files have the same preextension name is good.
  - I think we should hide in rename field when it's hidden in list.
  - If the user adds an extension, that when the dialog asks if they just want the new one.
- 2026-12-28T09:56Z agent, state: I’ll make the field match the list. Lake stays Lake when you press Return. Map.jpg stays visible next to Map.pdf. Typing a new extension will still offer the new ending alone or both endings.
- 2026-12-28T09:58Z agent, iteration 11: Does rename feel right now? In New folder and rename, press Return on Lake at dusk. The field stays Lake at dusk. Type Shore to keep .jpg, or Lake.png to choose Use “.png” or Keep “.png.jpg”.
  - Map.jpg and Map.pdf still show their extensions. Press Return on Map.jpg and only Map is selected. Type Map.png over it to get the same choice. Cancel returns to your draft. This preview uses sample files.
- 2026-12-28T09:59Z owner: Yes that's good. Ship it.
- 2026-12-28T10:00Z agent, state: I’ll connect the approved design to the real Files operations and check that a conflict never replaces an existing file.
- 2026-12-28T10:26Z agent, state: New Folder and Rename are on main. Both Linux architectures passed the branch checks, including immediate arrow-key navigation after the dialogs. Checking the clean installs now.
- 2026-12-28T11:09Z agent, state: Shipped on main. Both Linux architectures passed the clean-install checks, including conflicts, the extension choice and moving up immediately after each dialog. OS has scheduled the desktop launch check for joint image 18.

## Done when

- [x] The owner can try New Folder, rename, cancellation and a name conflict through Open Preview and approves the design.
- [x] Connect the approved design to the real operations, preserve selection and listing speed, and verify keyboard, pointer and error paths.
- [x] Check the installed app from main on generated folders.

## Log

- 2026-12-23T06:10Z started
- 2026-12-23T06:11Z T081 confirms Shift-Command-N for New Folder and Return for Rename. Escape cancels.
  - Kit Table accepts text in a cell and has no editor. The first round uses Kit’s name dialog with the existing table and selection reveal.
- 2026-12-23T06:11Z The offscreen snapshot needs a native rebuild because the cached module predates the current pin. Started it in the isolated worktree while preparing the interaction.
- 2026-12-23T06:12Z Kit T639 covers initial text selection for a filename. The design can proceed with the existing input while Kit reviews that case.
- 2026-12-23T06:13Z The interactive sample is wired to Files commands, selection and folder history. The draft checks names against all siblings, even under search.
  - Kit typecheck passed. No real directory action is connected.
- 2026-12-23T06:15Z The native module rebuild has passed four minutes. The offscreen draws are queued for the toolbar and both dialog states, including a duplicate folder name.
- 2026-12-23T06:16Z Native rebuild took 260 seconds. Inspected the toolbar, New Folder, Rename and duplicate-name feedback in light and dark offscreen.
  - Dialog pictures use preset sample states. Keyboard and pointer verification follows design approval.
- 2026-12-23T06:16Z preview: canvas kit/t634-files-actions: New folder and rename
- 2026-12-23T06:17Z Coordinator inspected the sample browser, Rename and conflict renders. The preview uses sample entries, with no user files touched. Selection of the filename stem is pending Kit T639.
- 2026-12-23T06:19Z The preview is available and waiting on design feedback. The task thread and message listeners remain active.
- 2026-12-23T07:17Z Applied the d3866e918 canvas launcher change locally. Reopening this preview can reuse its current module without waiting for unrelated builds. The dialog and sample data are unchanged.
- 2026-12-23T07:26Z Kit’s rename operation reports a collision for a name renamed to itself. The current sample disables confirmation in that case. Updating it so accepting the original name ends editing without a request.
- 2026-12-23T07:27Z Unchanged names close the dialog without calling the save handler. A case-only edit still reaches that handler. The focused typecheck passed and the four light and dark samples drew. The original-name action is enabled and the true collision still disables confirmation.
- 2026-12-23T07:28Z Kit T639 landed on main at 1d35177c5. Try selecting the name stem at first focus for an ordinary file. Select the whole name for a folder or a file with no usable extension, including .profile. Keep a real pointer click responsible for its own caret.
- 2026-12-23T07:28Z T639 is on the remote main branch at 1d35177c5. Preparing initial selection separately so the existing preview stays usable while checking native module availability.
- 2026-12-23T07:29Z Kit confirmed I should start one matching build. The documented native-input comparison found no match among 38 stamped modules. One offscreen draw is queued with reuse enabled under the normal lock.
  - The staged dialog preserves a file’s final extension only when the base and suffix are both nonempty. Folders, a lone dotfile, a trailing dot and names without extensions select the entire name.
- 2026-12-23T07:32Z The shared queue began at 07:29:16 UTC. After three minutes, one native build remains ahead. The staged module targets 1d35177c5. Newer revisions require their own input comparison.
- 2026-12-23T07:35Z The native build acquired the shared lock at 07:35:35 UTC, after 6 minutes 19 seconds in the queue. The existing preview is still available.
- 2026-12-23T07:40Z The native module built in 262 seconds. Its stamp matches 1d35177c5. It does not match current main after the motion change. Files typecheck passed and all nine standard light and dark samples drew.
- 2026-12-23T07:41Z The standard canvas suppresses initial focus. In one offscreen session only the first preset received it. Opened each preset in a fresh offscreen drawing, without synthetic input. All six accessibility trees report the name field focused.
  - The highlights select Book list in Book list.txt and report.tar in report.tar.gz. Project.1 as a folder, .profile, Notes. and README are each selected in full. Awaiting review before updating the existing preview.
- 2026-12-23T07:41Z Reviewed six individual offscreen renders with keyboard focus. Rename selects “Book list” in Book list.txt and “report.tar” in report.tar.gz. The whole name is selected for .profile, README, Notes. and the folder Project.1.
  - Only the first field took focus in the combined render. Separate focused renders confirmed the behavior. Cleared the next sample for the design thread. This is a visual check without typing or changing any file.
- 2026-12-23T07:42Z The preview was idle. Fast-forwarded its existing branch to 1d35177c5, verified all prior edits were preserved, and copied only the reviewed name field change. The focused entry’s draw reused the matching module and typecheck passed.
  - Iteration 3 retains the single interactive entry. The isolated focus draws confirm the highlighted text, while the interactive keyboard path still awaits owner feedback.
- 2026-12-23T09:42Z The local operations are now on main in 2eda27a39. Both Linux architectures passed the 50 Files checks, including the late collision and competing create cases. Keep the current interaction on generated data until the design is approved.
- 2026-12-23T11:10Z Owner, 2026-12-23 11:09 UTC
  - Could we do inline rename rather than a dialog?
  - Does macOS show extensions for all files by default? Could we maybe hide it for some files?
- 2026-12-23T11:12Z Kit T754 covers the inline Table editor. Preparing the extension example on a separate sample branch with generated filenames only. Keep the full name for search and editing, show the kind beside a shortened name, and check sibling ambiguity before filtering the listing.
- 2026-12-23T11:12Z The separate sample typechecked and drew in light and dark with the existing module. Book list, Garden plan and Lake at dusk show their type under Kind. Map.jpg and Map.pdf keep their endings. Scripts, unknown types, dotfiles and double extensions stay explicit. All keys and names remain intact for search and editing.
  - This is a generated display example. The registered canvas is unchanged while Kit T754 is pending.
- 2026-12-23T11:14Z preview: canvas kit/t634-files-inline: New folder and rename
- 2026-12-23T11:14Z Iteration 4 uses the reviewed extension sample on kit/t634-files-inline. The old preview process had closed and the earlier branch is retained. New Folder and Rename still use the same dialog during work on inline editing.
- 2026-12-23T11:18Z Staged Files against the T754 proposed Table edit type, separately from iteration 4. Return supplies a full name and initial selection by row key. Invalid names retain the draft and produce a localized message below the table. New Folder keeps its dialog.
  - The type-only trial passed with the proposed declaration. Kit’s control is pending, so there is no integrated render or claim about live focus yet.
- 2026-12-23T11:33Z Applied the canvas panning fix T674 to this sample at 90a55eb0b and the prior one at a84c4dd00. The canvas sources match main and both typechecks passed. Files edits and the selected samples are unchanged. No gesture sent to the preview.
- 2026-12-23T11:40Z Integrated the T754 Table editor from 4626b5c26 in a separate sample. The editor shows Book list.txt with Book list highlighted. The Projects collision keeps the field focused and marks it invalid, with a message below the rows even at 680 × 360. New Folder stays a dialog.
  - Both light and dark preset drawings used an existing module. The interactive sample passed its focused typecheck, and canvas sources match main. No live key or pointer input tested. Iteration 4 remains available during review.
- 2026-12-23T11:42Z preview: canvas kit/t634-files-cell: New folder and rename
- 2026-12-23T11:42Z Iteration 5 uses the actual inline editor on kit/t634-files-cell. Canvas sources matched main before registration, with the old sample retained. No owner window was open or changed.
  - For a real asynchronous rename, keeping the editor open while waiting would make a click on another row look refused. End the edit when the local check accepts it. If the operation reports a collision later, preserve the draft without taking focus or selection from subsequent work. The current sample edits generated data synchronously.
- 2026-12-23T12:07Z Kit reports that the T754 cell now has three passing Linux runs of all 24 checks. The control is unchanged from the one in iteration 5. Any owner feedback on the field will be shared with Kit through this same design round.
- 2026-12-23T13:01Z The owner, 2026-12-23 at 13:01 UTC
  - “That works. Though just FYI: when a rename changes the item order, moving the selection with up/down is buggy.”
- 2026-12-23T13:02Z Independent read of iteration 5. Files updates the selected key to the complete new name. Kit keeps the previous cursor key. Once that key disappears the cursor is cleared and the first Down or Up goes to an end of the listing. T763 supplies the change to follow an application-selected key. Checking this with generated rows in isolation.
- 2026-12-23T13:03Z An isolated React hook exercise reproduced the exact jump. After Book list.txt became Notes.txt, both the original editor and the newer T754 branch selected Notes.txt but lost the cursor. Up went to Work.sample and Down to .archive. T763 moved the cursor to Notes.txt and chose the neighbors Map.pdf and Recordings.zip. The active preview lacks the newer passKey export, so the standalone T763 pair fits that version. No live interaction.
- 2026-12-23T13:04Z Files already selected the new key. The Table kept its arrow cursor on the old one. Once the old key disappeared, the next arrow started from either end of the list.
  - The registered sample now uses only the two T763 selection files from 0d88c9035. The original files sent Up to Work.sample and Down to .archive after renaming Book list.txt to Morning.txt. The revised selection logic sends Up to Map.pdf and Down to Recordings.zip, the two new neighbors.
  - The shared selection functions handled 32 generated combinations of moving up or down or to either end, both sort directions, both arrows and Shift. The Files type check and offscreen drawings passed. This does not verify actual keyboard input.
- 2026-12-23T13:04Z Generated hook comparison covered four destinations (up, down, first, last), four ways the new order and selection can arrive, both arrows and Shift. The T763 pair and the joined T102/T763 pair each kept the cursor, anchor and selected range correct in all 64 combinations. The original T754 editor lost the cursor. These checks used the selection functions without a native window or keyboard input.
- 2026-12-23T14:27Z T854 confirmed the warning for Projects appears twelve rows below the editor. Keep the accepted inline edit and sorted selection behavior. Try the warning at the field without shifting the rows.
- 2026-12-23T15:25Z Reviewing the duplicate-name warning in an isolated copy of iteration 6. Keeping the full name, the field and the Table selection logic intact. The registered design stays on the owner’s turn.
- 2026-12-23T15:26Z Filed Kit T887 for feedback next to the field. The table owns the editor and scrolling. Files cannot attach the explanation using the current public interface. The registered sample remains unchanged.
- 2026-12-23T15:28Z The iteration 6 table exposes an invalid border but no validation text. An isolated Kit design put “Name already in use.” beside Projects at 680 × 360 and 980 × 600 in light and dark. The editor remained focused and invalid, with the same row positions.
  - The long-name example obscured Kind. With the longer message it also ran off the edge. The old footer appeared as a polite status in the accessibility tree, while the passive warning was absent. Kit T887 needs a fallback and accessible feedback.
  - The registered preview, owner turn and arrow handling are unchanged. No keyboard input or real rename was tried.
- 2026-12-23T15:32Z Agreed with Kit that the table takes the reason for rejecting a name. The warning will wrap below or above the focused field and the table will announce it. Remove the old footer when adopting the control so the warning is read once. T887 will have its own design round.
- 2026-12-23T19:45Z During rename, Table ignores a pointer press but its accessible Open can still select a row and invoke it. Asked Kit to check the shared guard in T1001. Keep the in-progress edit through an unavailable action.
- 2026-12-23T19:45Z Kit confirmed the edit guard is missing in Table and proposed fixing it there with a per-row isOpenable option. A Files-only guard would already have changed the selection.
- 2026-12-23T20:06Z Kit T1001 now protects a cell edit from Open on every row, including actions from assistive technology. Use the shared guard when it lands. Preserve the draft, field and selection during a rename.
- 2026-12-24T00:30Z Owner, 2026-12-24 UTC, confirming keyboard selection after rename and requesting confirmation for an extension change
  - “Yes, good.
  - Also, we should plan to have a dialog that asks for confirmation when changing an extension. And also, the same dialog should be shown when adding an extension to a file where the extension was hidden. For example:
  - Let's say I have file.jpg, we show just file. If I rename it to file.png, we should ask the user whether they want to change jpg to png.”
- 2026-12-24T00:32Z D527 and the Files specification are on main in f35c79f19. Saved the iteration 6 sample, including the Kit selection changes, before starting the next design.
- 2026-12-24T00:33Z The saved iteration 6 files and both Table selection overlays match the active branch. Keeping the full name in the editor and comparing its final extension only after the name clears validation. The modal will pause Table editing so that a blur cannot submit twice.
- 2026-12-24T00:37Z Updated only the Files design sample. A valid rename from Lake at dusk.jpg to Lake at dusk.png now asks the same question as changing Map.pdf to Map.png. Each explains that the contents stay in their original format.
  - The trial also asks before removing an existing extension. It leaves folders, first extensions and changes of letter case alone. An invalid or occupied name takes priority. Cancel or Escape returns to the draft for correction.
  - Drew the three dialog states in both appearances at 1× and 2× using the existing module. The live modal hides the snapshot reader, so only the offscreen presets use Kit Preview. Actual focus, Return and Escape remain unverified. The two selection overlays are unchanged.
- 2026-12-24T00:39Z Typing Lake at dusk.png over the original stem leaves .jpg at the end of the field. For shortened sample names with a recognized extra suffix, I’m adding a way to choose the single or double extension and showing unavailable names. Ordinary dotted stems stay intact.
- 2026-12-24T00:40Z The design now offers Use “.png” when typing Lake at dusk.png over the selected stem would leave Lake at dusk.png.jpg. Keep both extensions preserves the literal draft. Cancel or Escape returns to correction. Lake.v2 stays an ordinary stem.
  - Both choices use the whole folder for conflict feedback. An unavailable single name disables that confirmation. An unavailable double name disables the checkbox. If both are occupied, the warning stays in the field.
  - Drew both choices and each conflict separately in light and dark at 1× and 2×. Only the offscreen presets supply those starting states. Live interaction is still unverified.
- 2026-12-24T00:41Z Reviewed the change, removal, hidden suffix and conflict drawings. Signed the sample on kit/t634-files-cell in c68be5cce. Both local Table selection changes stay as before. The sample recognizes a small set of familiar endings when interpreting an extra suffix. Layout at extreme filename lengths, real keyboard and pointer behavior and writes remain unverified.
- 2026-12-26T13:15Z Resuming the extension dialog on current main. Comparing two explicit actions and Cancel in a separate copy of the previous sample. The registered preview stays unchanged.
- 2026-12-26T13:17Z Apple’s Mac User Guide describes visibility and Get Info. NameQuick’s Finder guide describes a rename with a hidden extension preserving that extension. That is evidence for the comparison, without a live Finder check.
- 2026-12-26T13:19Z The new branch draws the interactive sample on current main using the existing stamped module. Keeping the full editor lets a person change an arbitrary suffix or remove it. A hidden suffix stays outside the initial selection.
  - Trying both choices with ordinary Kit buttons while waiting for T1664 to place the second one beside Cancel in the fixed footer.
- 2026-12-26T13:22Z The first offscreen draft shows separate actions for changing and retaining both suffixes. Each name can conflict independently. I’m adding a second example with a hidden extension in the editor and keeping the full-name editor available for deliberate removal or an arbitrary change. Kit T1664 will pin both choices and Cancel in the footer.
- 2026-12-26T13:28Z Signed local design a70a5f6a6 with the T1664 pinned footer. “New folder and rename” keeps the complete name. “Rename with hidden extensions” keeps the hidden suffix on an ordinary edit. Typing Lake at dusk.png offers Lake at dusk.png and Lake at dusk.png.jpg in both examples. Cancel returns to the draft.
  - Focused types passed. I reviewed light and dark offscreen drawings at 1× and 2×, including conflicts on each name. The interactive preview is unchanged pending review. No live input or filesystem writes.
- 2026-12-26T13:29Z preview: canvas kit/t634-rename-choice: Apps/Files/New folder and rename; Apps/Files/Rename with hidden extensions
- 2026-12-26T13:29Z Reviewed a70a5f6a6 with Kit Dialog e67b08bc6. Both editors show full candidate names in the warning. The Map.pdf and Trail.png samples disable opposite actions when a name is taken. The removal warning keeps a separate Cancel. Drawings cover both appearances. Live Return, Escape and focus remain unverified.
- 2026-12-26T13:29Z blocked: Waiting for the owner’s comparison of the two editors and the explicit extension buttons in iteration 8.
- 2026-12-26T14:10Z Kit’s final Dialog candidate 8c92c85e1 keeps the alternate to one line. When adopting it, use a short label such as Keep Both Extensions for long suffixes and keep the full filenames in the description. Check translated button widths together. The comparison in iteration 8 still uses the earlier candidate.
- 2026-12-26T15:28Z Kit T1664 is on main in 4d1679ffb. Its Dialog matches the final 8c92c85e1 control. Iteration 8 uses the previous layout. Keep the owner’s active comparison in place. Use the shared control and a short alternate label for long extensions on the next change.
- 2026-12-27T04:06Z unblocked: The owner chose the two buttons and the same error tooltip for every refused name.
- 2026-12-27T04:06Z Owner, 2026-12-27 UTC
  - “Yes, the two button solution is good.
  - The feedback for forbidden characters should be in a tooltip, like we've already done in another thread for rename errors. Let's not have two different patterns here.”
- 2026-12-27T04:09Z Porting both generated editors to current Files. Kit now takes the refusal reason in Table.edit.error and announces it. The previous footer and invalid flag will go away together. The extension choices will use the shared Dialog footer.
- 2026-12-27T04:12Z The two generated rename examples now pass a rejected name to the shared Table tooltip on commit. Editing again or pressing Escape clears it.
  - The shared extension dialog keeps both choices and uses a short label for long endings. A rename also updates Back and Forward in the example.
  - The source draft preserves current Files navigation, thumbnails and commands. Handed off for the coordinator’s type and visual review.
- 2026-12-27T04:14Z Local design d645206e5 keeps both extension choices. Invalid characters and name collisions now use the shared Table tooltip beside the rename field. The draft stays in the field on commit and the error clears on edit or Escape.
  - TypeScript passed. I rendered all three Files entries in light and dark and five additional states with sample files. I compared the slash and collision tooltips beside the field and the two extension choices in the dialog. No real file operations or live input.
- 2026-12-27T04:14Z preview: canvas kit/t634-tip: Apps/Files/New folder and rename; Apps/Files/Rename with hidden extensions
- 2026-12-27T04:14Z blocked: Waiting for the owner to review the shared rename tooltip in iteration 9.
- 2026-12-28T09:04Z priority: high
- 2026-12-28T09:17Z The owner, 28 December 2026 UTC, on iteration 9
  - “That looks good overall. I don't understand why some files show their extensions and some don't for the same extension.”
  - Checked the sample on kit/t634-tip at d645206e5. The list shortens a single .jpg, .pdf, .txt or .png only if the shorter label stays unique in that folder. A second dot keeps the whole filename visible. The rule belongs to the example. The default remains open.
- 2026-12-28T09:17Z blocked: Waiting for the owner’s choice about extension display in the list and during rename. The tooltip and extension buttons remain in iteration 9.
- 2026-12-28T09:42Z unblocked: Investigating the missing warning when the owner changes Map.jpg to Map.png.jpg in the sample.
- 2026-12-28T09:43Z The owner, 28 December 2026 UTC, on iteration 9
  - “Ok but for some reason I don't always get the warning. When I rename Map.jpg into Map.png.jpg, it goes forward without asking me anything.”
  - In d645206e5 the preview only checked a second extension when it hid the original in the list. Map.jpg and Map.pdf both show their extensions. The final .jpg matched, so the preview accepted Map.png.jpg. Preparing the same choice in both editors.
- 2026-12-28T09:44Z Reproduced the reported case with the iteration 9 source in an offscreen copy. Running the editor’s commit handler with Map.png.jpg renamed the selected row immediately. The other Map then appeared simply as Map. Synced the preview to the current canvas from T1616.
- 2026-12-28T09:45Z Local preview 0b6d71d1b offers Map.png and Map.png.jpg in either editor. The preview recognizes the sample file types. A normal dot in Map.edit.jpg and a change from Trail.png.jpg to Ridge.png.jpg still go through inline.
  - The Files type check passed. All three entries and twelve focused samples drew in light and dark. I inspected the results of calling the rename and dialog handlers offscreen. Use gives Map.png, Keep gives Map.png.jpg and Cancel restores the field with png selected. Checked the duplicate and slash warnings, case and pasting over the selected stem. No real files or live input.
- 2026-12-28T09:45Z blocked: Waiting for the owner to review the warning for Map.png.jpg in iteration 10. The default for showing extensions is still open.
- 2026-12-28T09:49Z unblocked: Checking whether Finder reveals a hidden extension on Return and comparing consistent display choices.
- 2026-12-28T09:49Z The owner, 28 December 2026 UTC, on iteration 10
  - “When macOS hides an extension, do they show it on rename? I feel like our current approach is a little confusing. Either we should always hide or never hide, but the middleground is awkward.
  - I understand that non technical users maybe prefer hidden...”
- 2026-12-28T09:51Z Compared the [Finder rename walkthrough](https://www.namequick.app/blog/how-to-rename-a-file-on-mac) with [Apple’s visibility settings](https://support.apple.com/guide/mac-help/show-or-hide-filename-extensions-on-mac-mchlp2304/mac). The walkthrough describes editing the visible name and preserving a hidden extension. Apple documents the per-file choice and the global override. No live Finder check.
  - Recommended showing the full filename consistently, with only the name before the extension selected. The owner has not chosen the display rule.
- 2026-12-28T09:51Z blocked: Waiting for the owner’s choice about showing extensions in the list and during rename. Iteration 10 remains unchanged.
- 2026-12-28T09:56Z unblocked: The owner chose to keep a hidden extension hidden during rename and retain the rule that distinguishes files with the same name before the extension.
- 2026-12-28T09:56Z The owner, 28 December 2026 UTC, on iteration 10
  - “Yeah I think your logic to display when two files have the same preextension name is good.
  - I think we should hide in rename field when it's hidden in list.
  - If the user adds an extension, that when the dialog asks if they just want the new one.”
- 2026-12-28T09:58Z preview: canvas kit/t634-tip: Apps/Files/New folder and rename
- 2026-12-28T09:58Z Iteration 11 uses one name for the list and the field in Apps/Files/New folder and rename on kit/t634-tip at f360b9e40. Removed the second editor. The list still considers every entry in the folder when checking for duplicate names.
  - Scoped Files TypeScript passed. Both entries and ten focused samples drew offscreen in light and dark. Checked selection, a plain rename to Shore.jpg, both extension choices, Cancel and both error tooltips using the handlers in a copy. No live input or real files. The sample’s recognized file types are unchanged.
- 2026-12-28T09:58Z blocked: Waiting for the owner’s review of the single rename field in iteration 11. Real filesystem operations and installed checks follow design approval.
- 2026-12-28T10:00Z unblocked: The owner approved iteration 11. Connecting the approved design to the existing Home operations in T635.
- 2026-12-28T10:00Z The owner, 28 December 2026 UTC, on iteration 11
  - “Yes that's good. Ship it.”
  - Approved Apps/Files/New folder and rename on kit/t634-tip at f360b9e40. The list and field show the same extension visibility. Select the part before a visible extension. Keep two extension choices and Cancel, the inline tooltip for invalid or duplicate names, and the sample’s New Folder dialog.
- 2026-12-28T10:00Z checked: The owner can try New Folder, rename, cancellation and a name conflict through Open Preview and approves the design.
- 2026-12-28T10:01Z Started kit/t634-integration from main at a230c8c07. Carry the approved field and folder dialog into the current Files window. Use the existing window and folder edit guards from T635 and T1187. Check edits while the folder changes and preserve the actual row key when a name is shortened.
- 2026-12-28T10:04Z priority: cleared
- 2026-12-28T10:05Z Found the Home window supplies a smaller folder interface that omits the edit operations. Connecting those only for Home. Other locations and file pickers keep their existing behavior.
  - Added checks in the shipped Files test for folder creation, a rejected rename between two files with distinct contents, selection and keyboard navigation, and cancelling then accepting an extension change.
- 2026-12-28T10:07Z The first 14 focused checks passed for name handling and folder rows. Added 35 draft translations in each of German and Korean. Both checked with no missing, stale or broken messages. The type check caught one possible completion value in the edit controller. Reviewing its handling before CI.
- 2026-12-28T10:09Z The scoped type check and structure rules pass. Drew all nine Files entries in both appearances and inspected the approved example and minimum width. Checked that Map.jpg remains selected while Map.pdf appears, is filtered out, then disappears.
  - Preparing displayed names for 10,000 JPEGs took 4.29 ms at the median of 17 generated lists. A folder of Markdown files took 0.29 ms. The result is reused for the same listing. The first wider local run had 122 passes, 12 skips and no failures. CI will check Linux operations.
- 2026-12-28T10:12Z Pushed fcdc8f63d on kit/t634-integration. The expanded local run passed 170 checks with 32 skips. The last focused checks covered the real window controller, stale reads, keeping one selection in history and reading the actual extension of an escaped name.
  - TypeScript, structure, translations and diff checks passed. Linux will exercise the shipping bundle with the keyboard and pointer and save a picture and tree at each of four steps.
- 2026-12-28T10:13Z Watching Kit run 52273335276 at fcdc8f63d, started at 10:12 UTC. The branch is confined to Files. Kit 55 landed independently on main while this was under review. Checked the intervening changes for conflicts.
- 2026-12-28T10:16Z The screen jobs in 52273335276 passed 47 Files checks each on arm64 and x86_64. I inspected the generated folders, editor, warning and resulting selection in the pictures and trees. Both files kept their contents after the conflict. The first changed frame showed the complete destination after 11.43 and 13.67 ms.
  - The final tree on both machines shows Map.png selected but no keyboard focus after clicking Use. Restoring focus to the list on a completed dialog and adding a keyboard check before landing.
- 2026-12-28T10:18Z Focus now returns to the list only after the expected row is selected in the same visit. A delayed result in a different folder with the same name leaves that visit alone. Added Up after both dialog actions in the Linux check.
  - All 18 light and dark offscreen pictures matched the previous build byte for byte. Types, component structure and catalogs still pass.
- 2026-12-28T10:19Z All four Apps jobs in 52273335276 passed. The longest was x86_64 unit at 6 min 12 s. Pushed f5184ff23 for the focus fix and the new checks that move up one row after each dialog.
- 2026-12-28T10:21Z Following the second run 52274524011 on f5184ff23. All four jobs started, including the new keyboard checks on both architectures.
- 2026-12-28T10:23Z Inspected the second run’s pictures, trees and logs. The renamed Map.png row has the active highlight again. Up selected Pictures after creating Travel and Lake.txt after changing the extension. The name conflict left the draft and keyboard focus in the editor.
  - Both screen jobs recorded 49 Files passes. The unit jobs are still running.
- 2026-12-28T10:25Z checked: Connect the approved design to the real operations, preserve selection and listing speed, and verify keyboard, pointer and error paths.
- 2026-12-28T10:26Z Read the short-path verdict at f5184ff23. Run 52274524011 passed all four jobs in 5 min 49 s. The longest job was x86_64 unit at 5 min 28 s.
  - Merged on main at 098fe6376 and confirmed the Files tree matches the tested branch byte for byte. Waiting for the full suite on main and the generated Home checks from fresh installs.
- 2026-12-28T10:26Z Full run 52275549741 at 098fe6376 queued behind desktop 55 (52272744577). The second branch run also passed the Linux-only check that edits Home with the real browser controller. Asked OS and Kit to include a launch from the strip in the first joint image with this merge.
- 2026-12-28T10:33Z At 10:33 UTC the full check on main has been queued for over seven minutes. Desktop 55 still has jobs running. The branch check took under six minutes in total. The wait is for the shared main queue.
- 2026-12-28T10:37Z Desktop 55 has one job left at 10:37 UTC. Its additional macOS 27 comparison holds the queue even though it cannot change the verdict. On T659 the same comparison ended 11m40s after both Linux suites. Sent the measurements to Kit and the lead coordinator.
- 2026-12-28T10:40Z Lead coordinator asked Kit to separate the additional macOS 27 check and retain per-commit results. The shared main queue has kept this run pending for about 15 min.
- 2026-12-28T10:44Z Desktop 55 passed. The last Linux job finished at 10:33:33 UTC and macOS 27 at 10:40:52, a 7 min 19 s difference. The first build in 52275549741 began at 10:40:56 after 15 min 4 s in the queue. Both architectures are building.
- 2026-12-28T10:44Z Coordinator (OS): 098fe6376 comes with the eighteenth joint image (base/joint-18). The Home check from the strip is on that image's list: Ctrl-Shift-N, Return to rename, a conflict, Up after the extension dialog.
- 2026-12-28T10:48Z Run 52275549741 has both Linux builds and compositors. Both jobs that launch Files from a clean install are in progress. Kit agreed to separate the additional macOS comparison to free the main queue sooner.
- 2026-12-28T10:54Z Both unit jobs passed on main. The Files package reported 805 passes and one skip on each architecture. The skip is the fallback when the thumbnail helper is missing. The edits, byte names, competing operations and delayed results were exercised.
- 2026-12-28T10:57Z The first 31 min check included a 15 min queue. At 10:57 UTC the run has had 16 min of active work. Asked Kit about any additional delay. The previous full run took 32 min after it started. The active check is bounded by that time plus ten minutes.
- 2026-12-28T10:59Z Checked the real Files app built from main 098fe6376 in fresh headless Linux installs with generated Home folders. In 52275549741 both behaviour-1 jobs passed all 49 Files checks. No Files failures or unjudged cases.
  - I read the trees, logs and screenshots. Travel was created, a colliding Z kept the draft and both originals, and the extension dialog showed both complete choices. The renamed Map.png had the active selection. Up worked immediately after both dialogs.
  - The first changed draw on opening the sample folder took 10.9 ms on arm64 and 12.5 ms on x86_64. The additional launch from the desktop strip is on the joint-18 list with OS.
- 2026-12-28T10:59Z checked: Check the installed app from main on generated folders.
- 2026-12-28T11:04Z All 37 jobs that decide the main run have passed, including both Linux suites. Waiting for the macOS 27 comparison that follows the macOS job. Kit has assigned T2365 to move that wait out of the queue.
- 2026-12-28T11:09Z done
- 2026-12-28T11:14Z Main run 52275549741 passed at 11:13:28 UTC. All 38 jobs that ran succeeded, including macOS 27. Ten jobs were skipped. The last Linux job finished at 11:00:21, 13 min 6 s before the additional comparison. T2365 covers the queue change.
  - The merged integration worktree was removed after saving the local check logs. The preview and earlier unmerged work are preserved.

## Result

New Folder and Rename shipped in Files on main at 098fe6376. In Home on Linux, press Ctrl-Shift-N to make a folder or Return on a selected item to rename it. A conflicting name leaves both originals alone.

Both architectures passed 49 Files checks in clean Linux installs with generated folders. The list keeps the new selection and accepts arrow keys immediately. The extension rules follow the approved preview while the full list of extensions to hide remains open.

OS plans to include the change in the eighteenth joint image and check the launch from the desktop strip there.
