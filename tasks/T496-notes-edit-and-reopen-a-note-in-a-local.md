---
id: T496
title: Notes — Edit and reopen a note in a local library
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-30T11:03Z
blocked: Waiting for review of the warning below the editor in iteration 8 and the new Mac module for short-note bounce in T2778.
waiting: the owner
parent: T118
preview: canvas kit/t2738-notes: Apps/Notes/Local library; Apps/Notes/Empty library; Apps/Notes/Empty library at minimum size; Apps/Notes/Local library at minimum size; Apps/Notes/Long note; Apps/Notes/Long note at minimum size; Apps/Notes/Unsaved changes at minimum size
priority: high
---

## Goal

Start with durable notes in one local library. Preserve library identity so a second library can use a different adapter. Review Q209 before sharing code with another app.

## Thread

- 2026-12-23T12:12Z agent, iteration 1: Notes now opens a local library beside the title and text editor.
  - Try selecting a note, editing it and creating one with New Note. The list follows your edits.
  - This preview uses six made-up notes in a temporary database. Your changes disappear when the preview closes.
  - your turn: Does this layout feel right for writing and switching notes, or what would you change?
- 2026-12-23T14:44Z agent, iteration 2: Try hiding the list with the toolbar button, then open Long note. On a narrow window the list now uses 30% of the width and can be hidden entirely.
  - Unsaved changes at minimum size shows a sample save failure. Retry uses the same draft. All three examples reset on close.
  - The shared editor still leaves a gap below short notes. T791 covers that and the title style. How does the balance between the list and the writing area feel?
- 2026-12-26T08:25Z owner: The sidebar is awkward, we need standard style for these biffer side bar items so that their sizing (padding/margin, line spacing) looks consistent between apps. This looks super different compared to messages.
  - For the content of a note itself, I don't want multiple field, just one big editor panel: where we can write directly in it. The title will be the first paragraph.
- 2026-12-26T08:25Z agent, state: seen
- 2026-12-26T12:01Z agent, state: I’ll use one editor and take the title from its first paragraph. Kit is building the shared sidebar row in T1593 and the editor in T791. I’ll include Search and the New Note icon.
- 2026-12-29T03:45Z agent, iteration 3: Write anywhere on the page. The first paragraph is the note title. The sidebar uses the shared row spacing, with Search and the New Note icon above the list.
  - Try renaming Saturday by the sea, then search for sandwiches. Clear the search and use the pencil to start a new note.
  - The examples reset when you close the preview. The narrow example shows a failed save so you can try Retry.
  - your turn: Please tell me how the sidebar spacing and single editor feel, and what you’d change.
- 2026-12-30T03:28Z owner: Yeah that's good. But move the search and compose button to the top toolbar.
- 2026-12-30T04:33Z agent, state: I’ll move Search and New Note into the top toolbar and check that both fit in the narrow window.
- 2026-12-30T04:36Z agent, iteration 4: Search and the New Note pencil are now at the top right of the window. The sidebar starts with the first note.
  - Reopen the preview and compare Local library with Local library at minimum size. Does the toolbar placement work in both?
  - the canvas around it is older than main's
- 2026-12-30T06:31Z owner: Yeah that looks good.
  - We're missing a scrollbar in the content though. Make sure to use our standard tokens to fit the rounded corners.
- 2026-12-30T06:33Z agent, state: I’ll keep Search and New Note in the toolbar and check how the editor’s scrollbar fits the rounded corners.
- 2026-12-30T06:36Z agent, state: I found why the bar is missing. The editor scrolls the note itself but never draws the standard scrollbar. I’ve asked Kit to add it with the same corner spacing as other panels. I’ll post the next preview when it’s in.
- 2026-12-30T07:07Z agent, iteration 5: Long notes now show the standard scrollbar inside the editor. It clears the rounded corners with the note list open or closed. I kept the toolbar and sidebar you approved.
  - Close the old preview and choose Open Preview again to load the new editor. In Long note at minimum size, scroll to both ends, then hide the list and try again. Does the bar look right?
  - the canvas around it is older than main's
- 2026-12-30T07:11Z agent: In this preview, dragging or clicking the scrollbar can interrupt typing. Click back in the note to continue. Kit is checking a fix.
- 2026-12-30T07:34Z agent, state: Kit fixed the interruption while typing. I’m rebuilding the preview with that fix. The old version is still available while it builds.
- 2026-12-30T07:46Z agent, iteration 6: Does the scrollbar feel right now, including when you go back to typing?
  - Please close the old preview and reopen it. In Long note, select some text and drag the scrollbar. Your selection should stay put, and you should be able to type without clicking back into the note. The layout is unchanged.
  - the canvas around it is older than main's
- 2026-12-30T10:50Z owner: Yes, scrollbar is good. Let's just make sure that even non-overflowing notes always bounce. Same for the sidebar.
  - Do you have an example of an empty sidebar?
  - Also, let's make sure for implementation that we support the idea of multiple libraries.
- 2026-12-30T10:50Z owner: (Not at the UI level, but at the DB level).
- 2026-12-30T10:52Z agent, state: I’ll check bounce in a short note and a short sidebar and show the empty sidebar. I’ll also record multiple libraries as a database requirement, keeping the interface as it is.
- 2026-12-30T10:55Z agent, iteration 7: Reopen Open Preview and choose Empty library. The sidebar says “No notes” and the pencil at the top right starts your first note. Does the empty sidebar look right at both sizes?
  - Local library now asks the short list to bounce. Short notes and an empty list still need Kit’s update.
  - The database already keeps edits and selections separate for each library. I checked that both survive closing unexpectedly and that upgrading keeps both libraries. The interface still shows one.
  - the canvas around it is older than main's
- 2026-12-30T10:58Z owner: Empty state is good. Short note still doesn't bounce scroll. Unsaved changes warning... I still think we don't know that, but if you really MUST let's try under the black content with the same width.
- 2026-12-30T10:59Z agent, state: I’ll move the warning below the editor and match its width. It only appears when a save fails or another edit conflicts with yours. Kit is working on bounce for short notes and empty lists.
- 2026-12-30T11:03Z agent, iteration 8: In Unsaved changes at minimum size, the warning now sits below the editor and matches its width. Does that placement work for you?
  - This example simulates a failed save. The words you just typed are still in memory, and closing Notes could lose them. Retry gives you another chance to save. You won’t see this warning during a normal save.
  - Short-note bounce still needs Kit’s update.
  - the canvas around it is older than main's

## Done when

- [x] An edit appears in the same render cycle and survives a restart. The same note ID in a second library resolves independently.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:58Z assigned: apps-t496
- 2026-12-23T11:59Z started: Tracing the local edit and reopen path, including two libraries with the same note ID.
- 2026-12-23T12:00Z Reviewed T391, D501 and the Q209 proposal. Kit can publish a local edit to the list and editor together.
  - Use library-scoped keys throughout, and open the saved selection before rendering. No shared adapter code.
- 2026-12-23T12:03Z Added private SQLite storage with ordered upgrades. A selection references both library and note, and upgrading an older library selects its newest note.
- 2026-12-23T12:05Z The controller now reads the list and selected note from live queries. New Note inserts and selects in a transaction. A failed save retains its draft for retry.
  - The coordinator is tracking Kit needs for a document editor and restoring the caret. Using standard fields for this round.
- 2026-12-23T12:06Z Sent the local and empty library canvas entries to the Apps coordinator before registration. App type check passed under the shared Mac lock. No visual checks run.
- 2026-12-23T12:07Z Five isolated controller and storage tests passed. One commit produced one render with updated list and editor.
  - A fresh process recovered independent notes with the same ID after exit without cleanup. Also checked failed creation, a database lock, conflicting revisions, upgrade rollback and a newer version.
- 2026-12-23T12:09Z Sent light and dark preview captures to the Apps coordinator for design review. The filled and empty entries drew at the default and minimum window sizes at both scales using the existing native module.
- 2026-12-23T12:11Z A burst test caught an edit arriving before React rendered the previous commit. The second edit used an old revision and reported a conflict. Checking the live snapshot between callbacks.
- 2026-12-23T12:11Z The burst now passes. Subsequent callbacks read the committed selection and revision from the live query. Late input after a note switch leaves both notes intact. All six data tests pass.
- 2026-12-23T12:12Z The canvas host already had the zoom fix. Applied the current preview loader from 235667e48 to the worktree. Both match main, a matching native module is available and the preview sockets fit.
- 2026-12-23T12:12Z preview: canvas kit/t496-app: Local library
- 2026-12-23T12:13Z checked: An edit appears in the same render cycle and survives a restart. The same note ID in a second library resolves independently.
- 2026-12-23T12:13Z Checked the first item at the controller and storage boundary. Re-ran the app type check after the burst fix. The Notes component structure, localization and workspace lock checks pass. Running the installed app still awaits the owner’s design review and integration.
- 2026-12-23T12:14Z Eight focused tests passed. Two readers shared one list read and one editor read per commit. Each test home kept its own app-private library. The second home opened empty.
- 2026-12-23T12:14Z Local commit 5a0258054 contains the Notes app and its two workspace lock entries. The preview loader from main stays separate in this worktree. No push or workflow run.
- 2026-12-23T12:15Z blocked: The local editing and restart checks passed. Waiting for the owner’s design feedback before visual verification.
- 2026-12-23T14:25Z The 860 × 550 sample leaves about 220 points of unused space under a 12-line text field. At 600 × 366, the same 228-point list takes 38% of the width. Try a writing surface that fills the available height, stronger title hierarchy, a compact library and a real long draft. Verify that errors stay reachable.
- 2026-12-23T14:29Z The minimum drawing uses 600 × 390 in notes.canvas.tsx. The earlier height of 366 excluded part of the frame. The sidebar is 228 points at both sizes.
- 2026-12-23T14:38Z unblocked
- 2026-12-23T14:38Z Resuming design work from T854. The draft editor wastes space below the body and the narrow window gives much of its width to the list. Keep installation checks for after design approval.
- 2026-12-23T14:39Z Reviewing the editor, compact list and save failures for T854. Staging offscreen drafts separately and preserving the database controller and current preview.
- 2026-12-23T14:43Z The staged design draws eight examples in light and dark at 860 × 550 and 600 × 390. The list now takes 30% of the narrow window and can be hidden. Long notes reach the bottom of the pane.
  - The sample database refuses one update so the app’s own draft and Retry replace the fixed error example. The production controller and schema are unchanged.
  - The title and body are both editable. T791 still limits title size and the click area below short notes.
- 2026-12-23T14:44Z Signed 8874f63db locally on kit/t496-app after Apps reviewed the draft. The compact warning and primary Retry button fit on one line. The preview loader remains separate.
  - TypeScript and whitespace checks passed. Inspected 16 offscreen drawings across both themes and sizes. No owner window, interactive test, push or workflow. T791 still covers the large editable title and full height for short notes.
- 2026-12-23T14:44Z preview: canvas kit/t496-app: Apps/Notes/Local library; Apps/Notes/Long note; Apps/Notes/Unsaved changes at minimum size
- 2026-12-23T14:44Z Reviewed the long note and regular draft at 860 × 550 and the compact failure at 600 × 390. The warning and Retry fit on one line. Posted the second iteration at 8874f63db. Keyboard behavior and a live retry are still to check.
- 2026-12-23T14:44Z blocked: Waiting for owner review of iteration 2. Kit T791 separately covers the editable title and short-note layout.
- 2026-12-23T14:53Z Reviewed the proposed DocumentTitle and DocumentText in T791. Keep the two fields under a single Page keyed by library and note. Test the save warning below the editable page in a narrow window. Focus the title only on creation. Arrow navigation in the list must keep its focus.
- 2026-12-23T14:58Z T791 has a TypeScript candidate at 2a5cbb519. Trying it in isolation with the current Notes samples. Leave iteration 2 unchanged while the Kit design and live input checks are pending.
- 2026-12-23T14:58Z Trying T791 at 2a5cbb519 under build on a copy of Notes 8874f63db. Keep the registered preview unchanged. Compare the blank writing area, long notes, empty library and save warning at both sizes and in both themes. No input or persistence checks during this round.
- 2026-12-23T15:01Z Reviewed the 16 T791 trial drawings. The short note body now fills 445 points at 860 × 550 and 285 at 600 × 390. Both fields share a left edge. The empty library and Retry remain clear in both themes.
  - Compact long text and the compact save warning cut through the last visible line. Sent Kit the examples for its separate scrolling and caret work. Native focus and persistence remain unverified.
- 2026-12-23T15:01Z The isolated trial keys WindowContent by library and note. A successful New Note returns the new ID for one title focus request. Return in the title requests body focus. The title keeps spelling checks only.
  - The SQLite schema, write path and Retry logic are unchanged. The registered preview stays at 8874f63db for review.
- 2026-12-23T15:56Z Kit reported 27 successful headless Linux design checks with 8db80e46e on T791. Return from the title now opens the text at the start. A save warning can still hide the caret until the next key.
  - Requested Tab insertion in the note body only if keyboard users can also leave the editor in either direction. Keep focus navigation in the title. The existing preview is unchanged.
- 2026-12-23T16:56Z T923 measured a median 5.86 ms to commit an edit outside the summary in a 3,000-note library. The two readers reused the same result but every edit still fetched all summaries. No change to the design preview. Asked Kit about refreshing only the data currently visible.
- 2026-12-23T17:02Z T923 and T924 measured the list cost while typing. With 3,000 notes, ten edits took 31.75 ms when all summaries were read and 1.52 ms with a 64-note range. Kit T926 covers keyboard navigation and revealing a note outside the loaded range. The design and storage format are unchanged.
- 2026-12-23T17:12Z Read the T926 proposal and confirmed the Notes item mapping. The Kit trial found that one changed title sent 3,000 records, 1.27 MB. Comparing fields sent one record and reduced the median from about 9.5 to 4 ms before native drawing. Recommended that change first and a real window measurement before choosing a range. A failed save must keep the draft selected.
- 2026-12-23T18:15Z Kit T926 measured a title edit in an actual arm64 window. Sending only changed rows took the median for 3,000 notes from 26.2 to 11.7 ms. At 20,000 notes it still took 60.8 ms.
  - Use the changed-row improvement first. Hold range loading until the larger library needs it. The measurements used the Kit trial. The full Notes editor and draft still need their own check.
- 2026-12-23T18:40Z T969 found a recovery failure with two mounted readers sharing one library. A write was rejected in one reader, then the other selected a different note. The first reader still showed the draft but could no longer save it.
  - Testing a separate SQLite connection and the single-reader case. The current design preview opens only one reader.
- 2026-12-23T18:43Z A single Notes reader kept editing after a real SQLite lock cleared. With two readers sharing a connection, a selection change could leave the first draft stuck. A separate connection reached Save a Copy as intended. T970 covers recovery while the preview stays unchanged.
- 2026-12-23T18:48Z T970 is reviewed and signed separately as 6dd77e8ca on 8874f63db. Include it when integrating Notes after the design round. The preview still points to the original branch.
  - Both readers retained their text after recovery into a copy. The controller ignores repeated recovery and events from a closed editor. Unsaved text is lost on quit if the database still rejects writes.
- 2026-12-23T19:00Z I reviewed and verified the T978 controller at a07196991 on top of T970. Keep one reporter and the dirty reader mounted while asking. In the nine controlled cases Kit received counts only. A failed registration can still leave a gap, and a non-last window needs separate Close handling.
  - The preview stays unchanged. T977 asks about a separate recovery copy after a failed save.
- 2026-12-23T19:45Z T997 follow-up for empty and failed saves. Use the title as the accessible name and keep the explanation in the description as in T544.
- 2026-12-24T05:28Z T1248 found that closing the window holding an unsaved note can discard the draft even if Quit would ask about it. Keep the editor mounted across that close. The sample with two windows saved the full edit on one Retry.
  - This exercised Kit’s JavaScript dispatch with a modeled native host. The preview is unchanged and live integration remains open.
- 2026-12-26T14:19Z started: The owner wants the first paragraph to serve as the title in a single editor, plus Search and a New Note icon in the sidebar.
- 2026-12-26T14:19Z blocked: Waiting for Kit’s shared editor (T791) and sidebar rows (T1593) before the next Notes comparison.
- 2026-12-27T03:05Z T791 now offers readDocument on the editor branch, including the actual number typed for a list. I asked for a conversion from plain title and body that preserves literal text, including list markers and blank lines.
  - The editor preview and our current two-string storage are unchanged.
- 2026-12-27T03:13Z T791 has plainDocument on its branch at 98d674a59. Use it once for legacy plain text and keep subsequent editor values as written. A newline inside a title would become a space. The prototype uses a single-line field, but check legacy values before converting them.
- 2026-12-27T23:09Z T2241 tried 18 generated notes with the library and T791 conversion helpers. A literal marker and a checked task could have identical stored bytes. Converting only known plain text preserved the literal lines. The trial left three multiline titles untouched.
  - A checkbox change left the words identical. The original stored value check protected the competing change on Retry. Preserve the full editor value when checking for conflicts and derive the preview separately. The format signal and treatment of old multiline titles remain open.
- 2026-12-29T03:39Z unblocked
- 2026-12-29T03:39Z T1593 landed in desktop 62. The owner’s T791 editor round is open. Compare the single editor with Kit’s T1593 trial row on a separate preview branch using the already built editor module.
  - Keep the current preview available while preparing the comparison. Use temporary example notes only. Leave stored libraries and the open format choice in T2241 untouched.
- 2026-12-29T03:41Z The T791 module matches the new preview checkout. Reused its compiled module and prepared JavaScript dependencies offline. Kit’s T1593 comparison row is compatible with the T791 branch after keeping its existing default selection look. No change to Kit on main.
- 2026-12-29T03:41Z Kit’s editor owns its page margins, and the standard List owns the row insets. I’ll give each the full pane and group Search with New Note above the list.
  - Only the canvas will supply editor values. Its temporary notes can keep the complete string on save and retry while the list uses the visible words.
- 2026-12-29T03:44Z The eight canvas examples now use one editor and Kit’s sidebar rows. Search reads the title and all visible text. New Note clears the filter and requests focus in the new editor.
  - The sample notes keep the entire editor string through the existing save and Retry path. The plain library schema and launch code match iteration 2.
  - I reviewed the source and whitespace. The Apps coordinator is checking the drawings and type results. Live input and stored-library conversion are outside this pass.
- 2026-12-29T03:45Z preview: canvas kit/t496-editor-preview: Apps/Notes/Local library; Apps/Notes/Long note; Apps/Notes/Unsaved changes at minimum size
- 2026-12-29T03:45Z Iteration 3 on kit/t496-editor-preview at ba31c2e70d pairs T791 with the T1593 comparison row and the T1616 preview window fix. Notes and the focused canvas passed their type checks. All eight examples drew in light and dark. I inspected the short note, long note, empty library and narrow save warning.
  - This is a design preview with temporary notes. Live typing, search, focus and Retry still need hands-on review. No change to existing libraries or to the installed app. T2241 tracks conversion.
- 2026-12-29T03:45Z blocked: Waiting for the owner to review the single editor and sidebar in iteration 3. Stored libraries still use the original format.
- 2026-12-30T00:54Z priority: high
- 2026-12-30T04:33Z unblocked
- 2026-12-30T04:33Z The owner, 30 December 2026 UTC
  - “Yeah that's good. But move the search and compose button to the top toolbar.”
  - Keep the shared sidebar rows and single editor. Move both controls in the temporary preview only.
- 2026-12-30T04:35Z preview: canvas kit/t496-editor-preview: Apps/Notes/Local library; Apps/Notes/Local library at minimum size; Apps/Notes/Long note; Apps/Notes/Unsaved changes at minimum size
- 2026-12-30T04:35Z Iteration 4 at 5b29fb0772 moves Search and the New Note pencil to the right of the top toolbar. The sidebar starts with notes. Added the narrow library to the preview so the pencil can be tried without a save failure.
  - The Notes and focused canvas type checks passed. All eight examples drew at 1× and 2× in light and dark. I inspected the 860 and 600 point windows, including the disabled pencil while a failed save awaits Retry.
  - The preview uses temporary notes. No change to saved libraries. Live input and the installed app still need verification after design approval.
- 2026-12-30T04:36Z The board flags the older T1616 change after applying the T2557 tabs. Compared the files. The 720 × 400 minimum and close handling are intact. Only one line of the T1616 comment changed.
  - Compared with af1b0c1da3, the three canvas files differ only in the toolbar subtitle color token used by this older branch. Posting with the older canvas notice.
- 2026-12-30T04:36Z blocked: Waiting for the owner’s review of the toolbar in iteration 4. Stored library conversion remains separate in T2241.
- 2026-12-30T04:37Z blocked: Waiting for the owner’s review of the toolbar placement in iteration 4. The conversion trial is finished. The stored format remains open.
- 2026-12-30T06:33Z unblocked: The toolbar placement is settled. Checking the editor’s scrollbar and the standard corner insets in the long note.
- 2026-12-30T06:33Z The owner, 30 December 2026 UTC
  - “Yeah that looks good.
  - We're missing a scrollbar in the content though. Make sure to use our standard tokens to fit the rounded corners.”
- 2026-12-30T06:36Z I traced the long note at 5b29fb0772. DocumentEditor fills WindowContent. Kit creates its multiline scrolling box after deciding which controls get the standard scrollbar, so the box never gets one. The preview also predates T2336, which makes scrollbars follow the corners of their frame.
  - Asked Kit for T2738 on the editor’s own scrolling box. Once its native preview is available, check the bar during scrolling at both ends of the long note, with the sidebar visible and hidden.
- 2026-12-30T06:36Z blocked: Waiting for the shared editor’s scrollbar and a matching preview build in Kit T2738. The toolbar is approved. Check Long note while scrolling before posting the next iteration.
- 2026-12-30T06:38Z Kit is preparing kit/t2738-notes from T791 with the shared corner handling and a matching Mac module. A direct merge of T791 with Kit build 79 would need 12 conflicts resolved. The four native files for T2336 apply cleanly to the editor in a dry run.
  - Keep iteration 4 available until the new module is ready. Bring the editor fix into the existing Notes preview so the approved toolbar and sidebar stay intact.
- 2026-12-30T06:44Z Kit’s preview revision 20281f561b adds the bar to the existing multiline viewport. The trial merge with iteration 4 is clean. I found that the older editor branch can’t build a preview module on a hosted Mac yet. Kit is bringing in the branch build support from T2087 and will send the checked revision.
  - Iteration 4 remains available on its original branch while that runs. No change to saved notes.
- 2026-12-30T06:45Z Off-screen on iteration 4, I set the existing editor’s scroll position to the end of Repair café in a temporary copy of the preview. At 600 × 390 the last line was visible, the first paragraph had scrolled away and the right edge showed no scrollbar. I’ll repeat this view with the new Kit build.
- 2026-12-30T06:47Z Kit published b756bb6826 with hosted preview support. The dry merge with iteration 4 is clean. Native module run 52697467580 and the separate scrollbar checks in 52696396722 are in progress. Waiting for Kit to confirm the matching module before changing the open preview.
- 2026-12-30T06:58Z The module run 52697467580 passed on macOS arm64 in 10.8 minutes. Kit is checking the matching module before handing it over.
- 2026-12-30T07:02Z unblocked: Kit supplied bfe84629d3 and the matching Mac module. Keep the approved toolbar and list, then check the editor while scrolling with and without the list.
- 2026-12-30T07:03Z The hosted module is specific to kit/t2738-notes. Its inputs match that worktree. T2087 deliberately prevents it from loading on another branch. I asked Kit to hand over that preview worktree so we can bring in the Notes changes there. Iteration 4 is unchanged.
- 2026-12-30T07:04Z Kit handed the dedicated preview branch to Apps. I merged the three local Notes changes into kit/t2738-notes at fcf8f1597e. The module stamp still matches after the merge. Notes and its toolbar match iteration 4. The sidebar keeps T1593’s two-line rows. No push or change to saved notes.
- 2026-12-30T07:07Z preview: canvas kit/t2738-notes: Apps/Notes/Local library; Apps/Notes/Local library at minimum size; Apps/Notes/Long note; Apps/Notes/Long note at minimum size; Apps/Notes/Unsaved changes at minimum size
- 2026-12-30T07:07Z The Notes and focused canvas type checks passed. All eight entries rendered in light and dark at 1× and 2×. A direct jump to the end did not reveal the fading bar. I then used the off-screen inspector to scroll the actual Long note entries, capturing 24 views across the two sizes, both appearances and both sidebar positions.
  - The editor’s standard bar appeared inside the right edge and cleared both rounded corners. There is no app-specific inset. Hand scrolling and dragging the thumb still need an interactive check.
- 2026-12-30T07:07Z blocked: Waiting for the owner’s review of the editor scrollbar in iteration 5. The shared control needs T2738 on main. The installed library check remains open.
- 2026-12-30T07:11Z Kit found in a Linux check that pressing or dragging the scrollbar can take focus away from the editor. I added a note to iteration 5. Waiting for Kit to verify its framework fix before building a new preview module.
- 2026-12-30T07:34Z unblocked: Kit verified that pressing or dragging the scrollbar keeps the editor’s focus, caret and selection. Apply that change to the Notes preview and check the matching module.
- 2026-12-30T07:35Z The one-file scrollbar change is at 92dd61497d on the Notes module branch. The hosted Mac build is 52704093020. The owner can still use iteration 5 until the new module is verified.
- 2026-12-30T07:35Z blocked: Waiting for the Mac module in run 52704093020 to recheck the editor and replace the preview.
- 2026-12-30T07:44Z unblocked: Hosted Mac run 52704093020 passed at 92dd61497d in 9 min 42 s. I’ll verify the branch-specific module, then check the same Notes views with it.
- 2026-12-30T07:46Z The Notes preview now runs at 1df282fc42 with the module from run 52704093020. The module’s stamp matches the branch and inputs. Only the editor focus change was added to iteration 5.
  - Kit’s Linux check kept the selection through pressing and dragging and sent the next key to the note. I checked types, all eight examples in both themes at 1× and 2× and 24 off-screen scrolling views. All 56 pictures matched the previous version byte for byte. I did not use a physical keyboard or mouse on the Mac.
- 2026-12-30T07:46Z The preview tool flagged the older canvas branch. I checked the proposed patch from 113967d46b. The preview already has its 720 × 400 minimum and window wrapper alongside the later tab change. Reapplying it would conflict. Retaining the tested version.
- 2026-12-30T07:46Z blocked: Waiting for the owner to review the scrollbar in iteration 6 and for Kit T2738 to land the shared editor repair. The installed library check remains open.
- 2026-12-30T08:12Z Kit’s full scrollbar run 52701782827 at 7191a008fc passed. All 44 jobs that ran succeeded, including both processor types, both macOS jobs and the final judgment. The box image was skipped. The focus fix is already in iteration 6. The shared change still awaits landing in Kit.
- 2026-12-30T10:52Z unblocked: The owner approved the scrollbar and asked for bounce and an empty sidebar example.
- 2026-12-30T10:52Z The owner, December 30, 2026 UTC
  - “Yes, scrollbar is good. Let's just make sure that even non-overflowing notes always bounce. Same for the sidebar.
  - Do you have an example of an empty sidebar?
  - Also, let's make sure for implementation that we support the idea of multiple libraries.
  - (Not at the UI level, but at the DB level).”
- 2026-12-30T10:52Z The Notes spec now requires library identity in the database while keeping one visible library. This leaves the shared adapter question in Q209 open.
- 2026-12-30T10:53Z The preview uses Kit List, which can bounce a short list when shouldBounce is set. Kit renders zero rows as a static label. DocumentEditor also has no way to enable bounce on its own viewport.
  - I reported both gaps to Apps. The existing Empty library entries hide the sidebar at zero notes. I’ll keep it visible in the preview.
- 2026-12-30T10:53Z A short list can already use Kit’s bounce option. The empty sidebar and the editor’s own scrolling area need Kit T2778. The preview will show the empty sidebar separately.
- 2026-12-30T10:54Z Signed ac2ecbbdda on kit/t2738-notes. Empty library and Empty library at minimum size keep the list and toolbar visible. Short populated lists opt into Kit’s bounce.
  - The Notes and focused canvas type checks passed. The eight entries drew in light and dark at 1× and 2×. The 24 pictures of nonempty libraries matched iteration 6 byte for byte.
  - I inspected both empty sizes and the short list offscreen. No live gesture check. T2778 covers the editor and zero rows. No change to saved notes.
- 2026-12-30T10:54Z preview: canvas kit/t2738-notes: Apps/Notes/Local library; Apps/Notes/Empty library; Apps/Notes/Empty library at minimum size; Apps/Notes/Local library at minimum size; Apps/Notes/Long note; Apps/Notes/Long note at minimum size; Apps/Notes/Unsaved changes at minimum size
- 2026-12-30T10:55Z I checked the schema and writes. Notes and selections both use the library ID. Both existing database tests passed, including independent edits and selections after a forced exit and an upgrade across libraries.
  - I inspected the empty sidebar at both window sizes. The preview’s existing 720 × 400 canvas minimum is unchanged since iteration 6, so I kept its matching canvas and module.
- 2026-12-30T10:55Z blocked: Waiting for feedback on the empty sidebar in iteration 7 and Kit T2778 for bounce in short notes and empty lists. The installed check still needs the shared editor.
- 2026-12-30T10:57Z Kit is adding shouldBounce to DocumentEditor and extending the same option on List to its empty state. The shared editor change needs a new Mac module. Waiting for the checked revision in T2778.
- 2026-12-30T10:59Z unblocked: The owner approved the empty state and asked to try the warning below the editor.
- 2026-12-30T10:59Z The owner, December 30, 2026 UTC
  - “Empty state is good. Short note still doesn't bounce scroll. Unsaved changes warning... I still think we don't know that, but if you really MUST let's try under the black content with the same width.”
- 2026-12-30T11:00Z The warning currently takes space inside the note. I’ll keep the editor mounted and put the notice after its card, with the card’s own spacing at the window edges whether the list is open or hidden.
- 2026-12-30T11:01Z The warning is now a sibling of the editor’s card. The shared check paused under memory pressure. I prepared temporary examples of conflicting saves and of both warnings with the sidebar hidden.
- 2026-12-30T11:02Z Signed 63576a58f7 on kit/t2738-notes. The Notes and focused canvas type checks passed. The 12 views without warnings at 1× matched iteration 7 exactly.
  - At 600 × 390 the editor viewport and warning are both 412 points wide with 8 points between them. At 860 × 550 they are 637 points wide. Retry fits on one line.
  - Waiting for memory pressure to clear again to draw at 2× and check the temporary conflict examples.
- 2026-12-30T11:03Z blocked: Waiting for review of the warning below the editor in iteration 8 and the new Mac module for short-note bounce in T2778.
- 2026-12-30T11:03Z The 2× drawings passed. All 24 views without a notice matched iteration 7 byte for byte across both scales and themes.
  - Twelve extra offscreen pictures covered a conflicting edit and both warnings with the list hidden. The 8-point gap held throughout. The narrow conflict message wraps to two lines beside Save a Copy.
  - The save logic and actions are unchanged. I did not use live input. Short note bounce still needs T2778.
