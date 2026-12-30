---
id: T1689
title: Files — Review interrupted transfers after a restart
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-30T14:57Z
parent: T881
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
