---
id: T2895
title: Task Manager — Remove transient quit status bar; show failures with Notes' standard banner
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-01T16:11Z
blocked: Is Task Manager’s warning clear without covering the last CPU reading? Open the “Quit failure” preview. The banner below Journal says Waveform is not responding. Click Dismiss, select Waveform and click Quit. Check Journal’s CPU reading when the banner returns. Only sample apps are shown.
waiting: the owner
parent: T506
preview: canvas kit/t2895-quit-banner: Apps/Task Manager/Running apps; Apps/Task Manager/Quit failure
---

## Goal

Remove the transient bottom status bar in Task Manager that briefly flashes for a few frames while quitting an app; only show a notice if quitting actually fails, using the standard in-window banner pattern used in Notes (and Kit's standard banner component in T2784 once settled).

Owner, 2026-12-30 (M1 Air on Image 34):

The task manager has a sort of weird status bar at the bottom that shows for just a few frames while it's trying to quit an app. We don't need that. Just show it if it failed maybe, and use the standard banner we used with notes.

Keep Quit / Force Quit quiet on success (no brief bottom status strip while the quit request is in flight); if Quit fails, surface the failure with the standard in-window banner used in Notes.

## Thread

- 2026-12-31T08:01Z agent, iteration 1: Does the failure message in Task Manager look right?
  - Click Open Preview in this task. No real app will close.
  - In the first example, “Running apps”, select an app and click Quit. Its row disappears without a message.
  - In the second example, “Quit failure”, you’ll see a banner as soon as you open the tab. The sample app Waveform has stopped responding. Click Dismiss to hide the banner. Select Waveform and click Quit to see it again.
  - In this preview the banner covers the bottom edge of the last CPU reading. We’re fixing that separately.
  - Your turn: Is the Waveform message clear, or what would you change?
- 2026-12-31T08:28Z agent, iteration 2: The last CPU reading is now clear of the failure message.
  - If the preview is open, close it and click Open Preview again to load the updated table. In “Quit failure”, look at Journal above the message, then click Dismiss. Select Waveform and click Quit to bring it back. These are sample apps.
  - your turn: Is the message clear, and does the table move as you expect when the message appears and goes away?

## Done when

- [ ] Remove the transient bottom status bar shown while Task Manager is quitting an app.
- [ ] Show only Quit failures (not in-flight/success states) using the same standard in-window banner pattern as Notes (aligned with T2784).
- [ ] Update Task Manager tests and preview, and verify on both architectures.

## Log

- 2026-12-31T07:47Z started: Compare the brief status strip reported on the Air with the failure banner in T2784. Keep the memory preview in T2887 separate.
- 2026-12-31T07:49Z Kit confirmed the shared Banner at b45173b6d3. Table does not yet reserve space below its last row. Kit is adding that in T2784. The preview uses the current Task Manager and canvas over the shared component at 49daa9cab3.
  - The first offline dependency check lacked the older branch’s package versions. The pinned install passed using a matching project cache.
- 2026-12-31T07:49Z The bottom strip renders every request state, including both pending states. Mixed replies also warn today even when one copy accepted Quit and another already closed.
  - Kit can track each launch separately, including one whose sandbox outlives the launcher. Use that to limit the banner to the copies that failed.
- 2026-12-31T07:53Z Task Manager now gives Kit’s Banner a message only for failed requests. Dismiss returns focus to the table. The app’s type check passed.
  - The Quit failure entry starts with an unresponsive Waveform. Retry with Quit or confirm Force Quit on the sample app. Running apps keeps its normal successful sample actions.
- 2026-12-31T07:54Z The offscreen snapshot stopped before rendering. Its only matching native module belongs to the Kit banner branch. The Apps coordinator has the details. No new module was built.
- 2026-12-31T07:55Z The shared preview module can only run on its own branch. Started module-only run 52927007749 at 07:54 UTC for the previously published Kit banner base b45173b6d3. The Task Manager design stays local. A typical run takes about four minutes. Check by 08:08 UTC.
- 2026-12-31T07:55Z Source review and final type check passed. The preview changes are with the Apps coordinator for the offscreen render once the matching module is available.
  - No interaction tests or architecture checks ran in this design pass.
- 2026-12-31T07:56Z Review found that opening the sample failure before selecting a row can invite Force Quit while its button is disabled. Show that suggestion only when the action is available. Keep the selection safeguards from T2544.
- 2026-12-31T07:57Z The preview at 19773fcd27 suggests Force Quit only while the action is enabled. Type checking passed again. The draft keeps launch identity checks and the confirmation. No in-flight notice or ordinary close message remains. Waiting on the branch module for pictures.
- 2026-12-31T07:58Z At 07:58 UTC the module had run for 3 minutes 26 seconds on the expected Kit revision. It was still building. The next check is at 08:00 UTC. The Sound preview was published during that wait.
- 2026-12-31T08:00Z Module-only run 52927007749 passed on b45173b6d3 in 3 minutes 43 seconds. The check at 08:00 UTC saw the completed result. Rendering both sample windows with the local Task Manager changes.
- 2026-12-31T08:01Z Both entries drew in light and dark with the real Banner. The first picture of Quit failure shows Waveform without a suggestion to use the disabled Force Quit button. The banner overlaps the bottom of the last CPU reading on this version of Table. Asked Kit for the revision to use with its scroll fix.
- 2026-12-31T08:01Z preview: canvas kit/t2895-quit-banner: Apps/Task Manager/Running apps; Apps/Task Manager/Quit failure
- 2026-12-31T08:01Z Kit is checking the Table fix for the last row. Keep the current preview at 19773fcd27 with the overlap identified until the checked revision arrives. The banner color stays in T2784. The examples use sample data. Button presses, live failures, scrolling and the installed app remain to be checked.
- 2026-12-31T08:01Z blocked: Does the failure message in Task Manager look right?
- 2026-12-31T08:22Z Kit checked the last row with the banner on both Linux processors at 27539b5f18. The remaining Table checks and Kit’s review are open. I verified the app and Canvas match the base of iteration 1.
  - Started Mac module run 52930659620 for that published Kit revision at 08:22 UTC. The Task Manager work stays local. Allow about four minutes for the module, then ten extra minutes before asking Kit.
- 2026-12-31T08:26Z The module build began five seconds after the request. It passed four minutes while compiling. The previous preview remains available. I saved its two local commits and prepared the matching offline packages.
- 2026-12-31T08:28Z Run 52930659620 passed in 4 minutes 44 seconds. The refreshed local preview at b6c00f5b58 uses 27539b5f18. All three Task Manager files match iteration 1. Offline install and app type checking passed.
  - I reviewed Running apps and Quit failure in light and dark. At 1× and 2× the bottom of Journal now sits 20 points above the banner. The table scrolls up 32 points to keep its last row visible. Running apps shows no banner. These are offscreen renders. Real input and installed checks still follow approval.
- 2026-12-31T08:28Z blocked: In Task Manager, does the Quit failure message make sense, and does the last row stay easy to read as the message appears and goes away?
- 2026-12-31T08:34Z blocked: Is Task Manager’s warning clear without covering the last CPU reading? Open the “Quit failure” preview. The banner below Journal says Waveform is not responding. Click Dismiss, select Waveform and click Quit. Check Journal’s CPU reading when the banner returns. Only sample apps are shown.
- 2026-12-31T08:45Z I verified a failure on installed arm64 image 34. A third VLC copy had no window and Quit could not reach it. Its message remained after that copy exited while another copy with the same name kept running. Selecting Demo cleared the message.
  - After design approval, check dismissal and changing rows. Drop a warning when its last targeted launch exits. Never apply a warning to another copy just because its name matches.
- 2026-12-31T08:58Z The installed Task Manager kept its table focused after both presses of Quit on Files on arm64 image 34 and x86_64 image 35. Keep focus in that table when the new design omits the status line. Repeat the installed group check on both processors with one copy slow to respond. Verify Force Quit targets only the surviving selection and Cancel leaves it running.
- 2026-12-31T09:06Z I compared the accepted T2784 change at 030f31ea3e with the Kit code under this preview. Only the test script changed. The banner wraps just the table pane and uses the default color. Kit plans it for desktop 86 after the color decision. The existing preview stays on its verified module.
- 2027-01-01T14:03Z Seen on the M1 Air with image 40: Quit ends Notes. Force Quit brought no question once, right after the app’s start; being repeated (T3028).
- 2027-01-01T14:07Z A fault on the M1 Air with image 40, 2 of 2: Notes is quit, started again, picked at once and Force Quit pressed; no question comes. The same steps work on the test PC and in the virtual machine. The next run on the Air notes what the window says at that moment.
- 2027-01-01T14:26Z Explained: on an app just started the selection in Task Manager is let go silently, so Force Quit is gray and asks nothing. Ten other tries on the M1 Air, after the first readings had come, asked each time. The repair has its own task.
- 2027-01-01T15:39Z Image 40 in an x86_64 virtual machine (runs 53151714433, 53154104640, 53157294567): quit in Task Manager, start Notes, pick it at once, Force Quit — the question came every time, 38 tries in all. Nothing seen that matches the Air.
- 2027-01-01T16:11Z Run 53160155989: 30 more tries, the question came every time (68 in all). But after a re-sort Task Manager's accessibility tree kept the old row places: screen showed Notes second, the tree said third, and a press at the tree's place selected Files (pictures tm-missed-0-*). A script that aims by the tree, as the Air batch does, can press another row than it names: compare with a picture there.
