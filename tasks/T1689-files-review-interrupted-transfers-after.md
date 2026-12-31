---
id: T1689
title: Files — Review interrupted transfers after a restart
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-31T07:05Z
blocked: If Files loses the result of a move, does Review give you enough information to decide what to do next? A file called Survey.pdf is at the destination, but the name alone can’t prove it’s the file you moved.
waiting: the owner
parent: T881
preview: canvas kit/t1689-preview: Apps/Files/Transfer review; Apps/Files/Transfer review — saved locations; Apps/Files/Transfer review — keep both
---

## Goal

After Files restarts, help the person check the source and destination of each interrupted transfer. Use the saved results from T1682. A copy or move can have finished before its final result was written.

Design this separately from T797. Show what is known and where to look without repeating the operation. Keep an operation that may still be active in another session distinct from a confirmed result.

## Thread

- 2026-12-26T14:44Z agent, iteration 1: The first example shows what Files knows after a restart. A copy or move may have finished before Files saved its result. The last copy never started. Dismiss hides just that notice.
  - In the narrow example, another session confirms the move after five seconds. Both examples use sample data.
  - Is it clear which transfers still need checking, and where to look?
- 2026-12-27T12:53Z owner: This is absolutely terrible UI. Please actually review your work. Never show me something like this again.
- 2026-12-27T12:54Z agent, state: I should have caught this before sending it to you. I’m withdrawing the preview and reviewing both widths against the existing transfer window before another round.
- 2026-12-30T15:07Z agent, iteration 2: Interrupted copies and moves now appear in the same window as transfers in progress.
  - Compare the two files named Coast survey.pdf. One was being copied from North and the other moved from South. Open Details to see both paths. Dismiss hides just that notice.
  - The examples use sample files. The progress bar stays still.
  - your turn: Can you tell which file needs checking and where to look for it?
- 2026-12-30T22:58Z owner: - What is this "Details" button next to Skip/Keep both? I didn't approve this in the other task?
  - Also: do you confirm that the middle line is the same font size? Every line should be the same font size here.
  - "Result unknown" is not an acceptable state. We can do better.
  - Same for "Request saved". What the hell does that mean? These states are not acceptable UX in the first place.
- 2026-12-30T22:59Z owner: Also, third line shouldn't extend under the buttons. We have a standard overflow fade that we should use. (The buttons are a different column).
- 2026-12-30T23:06Z agent, state: I added Details to show both paths after an interruption. It shouldn’t have appeared beside Skip and Keep Both. I’ll check all three text sizes, keep every line inside the text column and use the standard fade. I’ll also check what Files can establish after a restart and what action it can offer.
- 2026-12-30T23:12Z agent, iteration 3: All three lines were 13 pt. The middle one looked smaller because it was lighter. I matched its weight and color to the approved conflict row.
  - Skip and Keep Both are the only conflict buttons. In the long example, the last line fades before the buttons.
  - The two Coast survey transfers now tell you which name or folders to check. Locations shows both full paths. The last copy hadn’t started when Files last checked. These are sample files.
  - your turn: Does this give you enough information to decide what to do after reopening Files?
- 2026-12-30T23:34Z owner: - There's no long example that fades.
  - These failed states are 100% useless in their current state. First, EXPLAIN TO ME when that can happen and why we display this. 2nd, if it's because of an error, it should look like an error. "Check both folders"? What is this supposed to be...
- 2026-12-30T23:36Z agent, state: This can happen if Files crashes or the computer loses power during a move. For example, you move Coast survey.pdf from South to Archive. Files saves the two locations before it starts. It can finish moving the file and then stop before it saves the result.
  - On reopening, we show the notice because the move might have finished, stopped partway through or still be running in another session. Repeating it could create a second copy or affect the wrong file. A normal completed transfer clears on its own.
  - “Check both folders” leaves you to do the investigation. I’ll separate confirmed errors from interruptions, show what Files can tell you about that file, and make the long example visible in the preview you open.
- 2026-12-30T23:37Z agent: More precisely, a move on one disk changes the name and location in one step. The interruption can come just before or just after that step. The file isn’t half moved. What may be missing is Files’ record of which happened.
  - I checked the preview too. The first example only showed “Map 2.pdf”. I’d put the long name in a separate example, so the one you opened had nothing to fade.
- 2026-12-30T23:43Z agent, iteration 4: The first row now has a long name. “Keep both as…” fades before Skip and Keep Both.
  - The red warning means the copy failed because the disk was full. For Survey.pdf, Files didn’t get the final result. This can also happen briefly while Files is still open if it has to wait to save the result.
  - Choose Review beside Survey.pdf. The example finds that name in Archive and no longer finds it in South/Surveys. It can’t tell from the name alone whether it’s the same file. These are sample files.
  - Does Review give you enough information to decide what to do next?

## Done when

- [ ] Compare an uncertain copy and a move, including two similar names in different folders, in light and dark mode. Review the design with the owner.
- [x] Show both exact locations, distinguish unstarted from uncertain work and avoid offering an action that could run the operation again. A later confirmed outcome replaces the uncertainty.
- [ ] After approval, check recovery, dismissal and a live update from another session on both Linux targets. Verify an installed restart without moving, replacing or removing any file again.

## Log

- 2026-12-26T14:38Z started: Preparing a separate Files sample using the T1682 reading. I’ll compare a request that has not started with one whose result has not arrived, then show a saved result in the same place.
- 2026-12-26T14:40Z Using 2607302c3 on a separate local branch. The current main checkout lacks the T1682 evidence reading. A claim without a result can still belong to active work elsewhere. Only a saved answer can confirm the outcome.
  - The sample will use generated Home paths and the actual controller shape. No live queue controls or file access.
- 2026-12-26T14:42Z The generated copy has a full saved byte count without a final answer. It still reads Copy unconfirmed. A later saved answer in the narrow example changes only the move to Move finished.
  - Both entries drew off-screen in light and dark. At 360 points, a joined path split a filename awkwardly. Separating folder and filename before review.
- 2026-12-26T14:44Z Each From and To line now pairs a selectable Home folder with its own filename beneath it. The copy’s requested alternate name remains visible alongside the original. The two widths fit the long filename without clipping.
  - The Files type check passed. Reviewed private drawings at 496 and 360 points in light and dark, including 1× and 2×. Dismiss hides only that sample notice and Close preserves the sample’s outstanding items. No input or behavior checks, live data or workflow.
- 2026-12-26T14:44Z checked: Show both exact locations, distinguish unstarted from uncertain work and avoid offering an action that could run the operation again. A later confirmed outcome replaces the uncertainty.
- 2026-12-26T14:44Z Reviewed 18031b0ba and the light and dark drawings at 496 and 360 points. The copy keeps its alternate destination name. Even a full byte count leaves it unconfirmed. The later result changes only the move.
  - These samples can only dismiss notices. They do not operate on files.
- 2026-12-26T14:44Z Signed and verified local 18031b0ba on kit/t1689-recovery. The entries are Apps/Files/Review transfers and Apps/Files/Review transfers — later result. The second sample supplies a confirmed move after five seconds. Its static drawing shows the later state.
  - The existing previews are unchanged. Handed off to the Apps coordinator for design review. Persistent dismissal, both Linux checks and an installed restart remain open after approval.
- 2026-12-26T14:44Z preview: canvas kit/t1689-recovery: Apps/Files/Review transfers; Apps/Files/Review transfers — later result
- 2026-12-26T14:44Z blocked: Waiting for the owner to review the interrupted transfer examples and the later confirmation.
- 2026-12-27T12:54Z unblocked: The owner rejected this draft.
- 2026-12-27T12:54Z The owner, 27 December 2026
  - “This is absolutely terrible UI. Please actually review your work. Never show me something like this again.”
- 2026-12-27T12:54Z preview cleared
- 2026-12-27T12:55Z Withdrew the preview. At both widths each item led with a generic status and repeated the full paths. At 360 points one filename occupied four lines across both locations. Dismiss was the only action. My earlier review checked correctness and missed how hard that was to scan.
  - Reconsider the separate window. Start with the file and the next useful action in the existing transfer list. Keep exact paths available on demand, with no automatic retry.
- 2026-12-27T12:55Z blocked: Rework inside the shared transfer list after T797 settles the row and window. The rejected standalone draft is withdrawn.
- 2026-12-30T14:40Z The owner approved the shared transfer window in T797. The joint Files branch at 6573c9eb49 already puts earlier requests in that window. It shows the destination in the title and the source below.
  - Long paths can be shortened on both lines. Dismiss records the choice only in the current window controller. Check similar names and what returns after reopening before including these notices in a release.
- 2026-12-30T14:40Z started: Review interrupted copies and moves in the approved T797 window. Check the two locations and the meaning of Dismiss when a second session can still finish the work.
- 2026-12-30T14:40Z unblocked: T797 now has an approved shared window. Keep the old preview withdrawn and review the integrated rows privately before another round.
- 2026-12-30T14:41Z At 6573c9eb49 only the exact local job gets transfer controls. A saved claim cannot retry, stop, overwrite or delete a file. An earlier session and another writer look alike.
  - A pending record says “Not started” even if it came from a backup. A saved claim says “Result unknown” without naming Copy or Move.
  - The second-session check shares one database object. The installed open requests process-exclusive access. This check does not establish updates across processes.
- 2026-12-30T14:42Z Dismiss remembers one object. It survives a redraw and docking. A progress update, an earlier row disappearing or a restart can bring it back. A late success disappears without Finished.
  - Close with no usable sidebar and no local work hides all recovery notices and deletes local warning records. It does not change files.
  - Record explicit dismissal for the exact request, attempt and state. Leave the other writer’s record intact. Show any later warning and give a visible late success the usual three seconds.
- 2026-12-30T14:42Z Both shortened lines have pointer tooltips after 700 ms. There is no keyboard action to inspect both. The Home root and a folder called Home produce the same label. The database has no request time.
  - Keep the T797 row. Show Copy or Move and the filename, with an accessible Details action for both exact locations and an explicit Dismiss. Reserve × for Stop.
  - For live conflicts the alternate name replaces the source. Two identically named files can show identical choices. Keep Both on a move renames the source into the destination.
  - Source review only. T797 approved the live layout. The separate T1689 design stays withdrawn. No app, preview or tests run.
- 2026-12-30T14:43Z started: Prepare a private comparison in the agreed T797 window. Distinguish a copy from a move and show which source is involved before Keep Both. No live file operations or new review request.
- 2026-12-30T14:44Z The live conflict row has room for the source and proposed name if sizes move into Details. The saved request includes both names even after Keep Both.
  - Trying the approved 428 pt window with one running copy and the review rows together. The pending example will describe what was recorded.
- 2026-12-30T14:47Z The locally cached modules with the integration branch’s inputs belong to other branches. No matching main artifact was listed.
  - The reusable module from T797 matches a private copy of its Kit sources at e757f39fdd. I’ll use that for drawings and check the Typescript against 6573c9eb49.
- 2026-12-30T14:49Z The real window and row drew over five simulated transfers in both themes at 1×. The Files type check passed.
  - The expanded conflict used 24 pt more than the reserved space. That hid the last row’s source. I’ll simplify the conflict details and label each size.
- 2026-12-30T14:54Z Private comparison complete. Two copies of the same filename show different sources and actions. A prior request says “Request saved · Result unknown”. Details shows both exact locations. Dismiss is the only action on a notice.
  - Checked the drawings at 1× and 2× in both themes. The 428 pt frame keeps the live Stop and bar centered together, with the title and speed 21 pt above and below. Long proposals wrap and the list scrolls.
  - Files types passed against 6573c9eb49. Drawings used the verified T797 Kit and module. No native input, installed transfer, controller change, new preview or workflow run.
- 2026-12-30T14:57Z assigned: apps-coordinator
- 2026-12-30T14:57Z I reviewed the private 428 pt window at both scales, including the expanded paths and the conflict in dark mode. A copy from North and a move from South now have distinct labels. The saved notices offer Details and Dismiss. The live copy keeps its Stop button.
  - Keep the root and its child named Home as an edge case. Use an ordinary folder name in the main example. Verify the exact preview branch and its native module before another round. Durable dismissal and late results remain open.
- 2026-12-30T15:00Z started: Prepare an isolated preview on the approved T797 base with a matching module. Keep the old standalone preview withdrawn. The shared window needs to draw from the actual preview branch before I review it.
- 2026-12-30T15:02Z Created the isolated kit/t1689-preview worktree at e757f39fdd. Its native inputs match the existing T797 module and its canvas source matches main.
  - The preview base predates Yarn. I copied its matching dependencies locally without an install or a native build.
- 2026-12-30T15:02Z The T797 samples still import the older window and folder-row props. Keeping the shared-window sources together in a separate folder preserves those samples.
  - The draft returned an empty canvas after the last dismissal. I’ll add Replay to that state and clear the sample timer when leaving the example.
- 2026-12-30T15:03Z Files types passed. I reviewed the shared window, saved locations and Keep Both in light and dark at 1× and 2× from kit/t1689-preview.
  - Notes is the source for Field notes.txt. The two Coast survey.pdf rows keep their different sources, and the saved copy shows Coast survey 2.pdf. Saved notices offer Details and Dismiss only.
- 2026-12-30T15:05Z The private Home and Home/Home examples show different paths. With all rows gone the canvas now shows “Transfer window closed.” and Replay Example. The example’s timer is cleared on exit.
  - Reviewed these static states at both scales in both themes. I removed the temporary fixtures and drew the three remaining entries again with the preview’s own verified copy of the T797 module.
  - The branch is local and uncommitted. No preview opened or posted. Input, later results, durable dismissal, translations and an installed restart remain unverified.
- 2026-12-30T15:05Z assigned: apps-coordinator
- 2026-12-30T15:07Z I reviewed the shared window and both expanded examples in light and dark. The two Coast survey.pdf rows identify the operation and folder. Details shows the exact target, including the copy’s new name. I repeated the Files type check and rendered the three entries on kit/t1689-preview with its matching module. All 12 pictures at 1× and 2× matched the reviewed set byte for byte.
  - Local design commit d5657e7537 uses the approved 428 pt frame and 13 pt text. The copy progress is fixed. No live transfer, input check, persistent dismissal or installed restart was exercised.
- 2026-12-30T15:07Z preview: canvas kit/t1689-preview: Apps/Files/Transfer review; Apps/Files/Transfer review — saved locations; Apps/Files/Transfer review — keep both
- 2026-12-30T15:07Z blocked: Waiting for the owner’s review of the interrupted copies and moves in the shared transfer window, iteration 2.
- 2026-12-30T23:06Z unblocked: The owner replied to the design. Reviewing the preview and the behavior it represents.
- 2026-12-30T23:06Z started: Compare the design with the approved controls and verify the requested changes.
- 2026-12-30T23:06Z The owner, 2026-12-30, on iteration 2
  - “What is this "Details" button next to Skip/Keep both? I didn't approve this in the other task?
  - Also: do you confirm that the middle line is the same font size? Every line should be the same font size here.
  - "Result unknown" is not an acceptable state. We can do better.
  - Same for "Request saved". What the hell does that mean? These states are not acceptable UX in the first place.”
  - “Also, third line shouldn't extend under the buttons. We have a standard overflow fade that we should use. (The buttons are a different column).”
- 2026-12-30T23:08Z In iteration 2 all three lines used text-xs (13 pt). The title was medium weight. The middle line was regular and lighter than the approved T797 conflict text.
  - I compared the 428 pt window with T797 iteration 17. The extra Details button and the wrapping third line came from this draft. I will restore the approved conflict wording and controls and keep all lines clear of the buttons.
- 2026-12-30T23:10Z Reviewed all three drafts in both themes at 1× and 2×. A long filename faded before the buttons but also hid “already exists” when the first two lines faded at the end.
  - I will keep the approved middle truncation for the first two lines. The third line uses the standard end fade and all three share one column.
- 2026-12-30T23:11Z Files types passed. I reviewed the three entries in light and dark at 1× and 2×. The text ends 8 pt before the buttons in both the 210.2 pt conflict column and the 192.6 pt notice column.
  - The conflict offers only Skip and Keep Both. A long proposal fades on the third line. The first two lines keep the destination and “already exists” visible in the long example.
  - The copy names Coast survey 2.pdf. The move asks the person to check both folders. Field notes.txt says it hadn’t started at last check. Locations reveals both exact paths on a notice.
  - This is the private design only. The combined branch still needs the column change and revised notices after review. No input, live transfer, restart, translations or Linux checks.
- 2026-12-30T23:12Z I checked the three revised examples on kit/t1689-preview at 4cf63a3da7 against T797 and the saved records in T1682. The middle line already used 13 pt. Its weight and color now match the approved conflict row.
  - A missing answer can mean a transfer finished before Files saved its result. A matching filename or byte count cannot prove which copy arrived. The sample shows where to check and never repeats the transfer.
- 2026-12-30T23:12Z blocked: Waiting for feedback on iteration 3. Verify real recovery, dismissal and a late result after approval.
- 2026-12-30T23:36Z unblocked: The owner asked when this can happen and why the notice exists. Reassessing the information and actions before the next preview.
- 2026-12-30T23:36Z started: Compare what Files knows after a restart with a confirmed error. Check the exact long example in the first entry.
- 2026-12-30T23:36Z The owner, 2026-12-30, on iteration 3
  - “- There's no long example that fades.
  - These failed states are 100% useless in their current state. First, EXPLAIN TO ME when that can happen and why we display this. 2nd, if it's because of an error, it should look like an error. "Check both folders"? What is this supposed to be...”
- 2026-12-30T23:37Z I reopened the saved drawings from iteration 3. The default example showed “Keep both as Map 2.pdf” and had nothing to fade. Only the third example, labelled “Transfer review — keep both”, had the long text. I should have put it in the first view.
  - The previous three recovery rows all used the same treatment. I asked for a separate read of what Files knows at restart and a design that distinguishes a confirmed error from an interruption without giving the person a list of chores.
- 2026-12-30T23:38Z Reviewed the saved and live transfer records at 219fab65c9. A saved request can have no start, no recorded outcome after starting, or an actual result. An older session may still complete it. Only a matching live transfer can stop or retry.
  - The previous iteration reduced these to three vague rows. The next preview will distinguish a confirmed disk error from an interruption. Review will compare what appears at the named locations now, using sample data. A matching name cannot prove a move succeeded.
- 2026-12-30T23:38Z The existing busy conflict test also shows a brief gap while Files is open. Another writer can hold up saving a result. Both windows recover the conflict once the write succeeds, without repeating the copy. A missing record alone cannot prove a crash.
  - I checked dismissal in the combined branch. It uses an in-memory set. Before landing, verify that a dismissed notice stays dismissed across a restart and that a new result from another session still replaces it. Never erase a live request to hide its notice.
- 2026-12-30T23:39Z A saved result can be missing while Files is still running, including while a conflict answer waits to be written. The next preview will separate a reported error from a missing confirmation and a request last seen queued. Review will show what each saved name matches now in the sample.
- 2026-12-30T23:41Z The first draft now shows a long Keep Both proposal in every entry. In the default view, a red alert marks the reported disk error and a question mark marks the unconfirmed move. Review shows the two saved paths and the names found there in the sample.
  - The Files type check and both scales passed. The queued example clips its destination. I’ll shorten that line and check the individual disclosures.
- 2026-12-30T23:43Z Reviewed 8806696899 on kit/t1689-preview. The first window now opens with the long name. The proposal fades 8 pt before the button column. The full disk example has a red warning. I inspected the initial window and the expanded error, move, unavailable source, pending copy and confirmed result in the sample drawings.
  - The move compares the name in South/Surveys and Archive. The copy example shows an unreadable source and the new name in Archive. These are sample observations. Input, disk reads, late replies and dismissal across restarts still need live verification.
- 2026-12-30T23:43Z Reviewed all three entries and eight extra static states at 1× and 2× in light and dark. The 13 pt conflict lines end 8 pt before Skip. The proposed name fades in the first row of all three entries. The queued row now shows Notes → Documents in full.
  - Review shows no match in South and a name match in Archive for the move. The copy shows an unreadable source and a match for Survey 2.pdf. The warning explains why the name alone can’t confirm the transfer.
  - Files types and the diff check passed. The preview changes are unstaged for coordinator review. Static samples only, with no input, real file operations, timed confirmation, persistent dismissal, restart or Linux checks.
- 2026-12-30T23:43Z blocked: Waiting for feedback on the first-row fade, confirmed error and Review panel in iteration 4. Live recovery, a late result and dismissal across restarts follow design approval.
- 2026-12-31T07:05Z blocked: If Files loses the result of a move, does Review give you enough information to decide what to do next? A file called Survey.pdf is at the destination, but the name alone can’t prove it’s the file you moved.
