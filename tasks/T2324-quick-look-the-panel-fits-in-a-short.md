---
id: T2324
title: Quick Look: the panel fits in a short window
status: done
owner: t102-quick-look
area: kit
created: 2026-12-28
updated: 2026-12-28T12:48Z
parent: T102
---

## Goal

The Quick Look panel stands at a fixed place, 132 points from the top, with a stage of a fixed height.

In a short window, such as the dialog that chooses a file (680 x 360), it goes past the lower edge, its failure text is out of sight, and the dialog's Cancel and Attach are drawn over it. At 980 x 600 it just fits.

The panel is to follow the room there is: first the space above it shrinks, then the stage, and the header stays whole. It keeps the size it has today wherever there is room.

Found by the Apps coordinator while putting the shared panel into Files' chooser (T659). It does not wait for the round on PDF pages (T102), and changes nothing that the round asks about.

## Done when

- [x] In a window of 680 x 360 and of 980 x 600 points the panel, its failure text and the window's own buttons are all in sight and none lies over another; pictures in light and dark
- [x] In a large window it looks as today, point for point
- [x] The live floating panel and the canvas's one in place are both looked at, and what holds each to the window is written down
- [x] A check that is seen red against today's fixed place

## Log

- 2026-12-28T07:40Z started
- 2026-12-28T07:44Z The panel fits by layout alone; committed as 817f5f4d2 on kit/t2324-quick-look-fits. A hosted job runs its check now.
  - What holds the panel: an app's is laid out in the window's overlay layer, over the whole window, by its own style only. A preview's is drawn in place, in the element it is rendered in.
  - So 371 points of panel at 132 down end at 503 in a window. The 575 measured in the chooser is the preview's, hung from the table below the title bar.
  - Seen red is expected with the old place at 680 x 360 and 480 x 600, in both; the two larger windows stay green.
- 2026-12-28T07:50Z Checked in gh-52250309521 (arm64, 817f5f4d2): quick-look-room and quick-look, 0 failures. Pictures of the windows looked at in light and dark.
  - At 680 x 360 the panel is 520 x 248, from 56 to 304; the reason and every button are in sight. At 980 x 600 and 1400 x 900 an app's panel stands where it did, point for point.
  - With the old place put back, 7 lines go red: in-room at 680 x 360 and 480 x 600, in a window and in a preview; the buttons at 680 x 360, in both; and in-room in a preview at 980 x 600.
  - That last one was not foretold: the old panel kept 1 point free below and not 8. So a preview's panel there now stands 7 points higher.
  - Main is merged and pushed; the whole kit run starts on it.
- 2026-12-28T08:04Z Run 52251251509 is red in the unit job, and by this change: Files' chooser test follows the panel's element as it is removed and dismissed.
  - That element is now the box round the panel. The box gets a name for tests, and the test names it. The rest of the run is read before the next push.
- 2026-12-28T08:09Z The rest of run 52251251509 was green; Files' chooser test was its one fault. The fix is pushed with main merged in, and a new whole run is on it.
  - The apps coordinator read the change to that test and wants it in the same landing.
- 2026-12-28T08:28Z Read by the coordinator; in the 54th's joint tree. Run 52254016209 has one red line that is not this change's: first-content.offscreen-not-held.kept.gpu, a picture that took 975 ms. The app started right after it took a second longer too, with four times the processor time, so the runner stood still. The joint run runs that check again on both processor types.
- 2026-12-28T08:31Z checked: In a window of 680 x 360 and of 980 x 600 points the panel, its failure text and the window's own buttons are all in sight and none lies over another; pictures in light and dark
- 2026-12-28T08:31Z checked: In a large window it looks as today, point for point
- 2026-12-28T08:31Z checked: The live floating panel and the canvas's one in place are both looked at, and what holds each to the window is written down
- 2026-12-28T08:31Z checked: A check that is seen red against today's fixed place
- 2026-12-28T08:31Z Ready to land: b4fa1a3bd. The fix of Files' test passed three times in gh-52254020052, and in the whole run 52254016209.
  - That run's one red line is first-content.offscreen-not-held.kept.gpu, read by the coordinator; the rest that ran is green, on arm64 only.
  - The 32 older Quick Look pictures are the same bytes as main's.
  - Not checked: Files' real chooser with the panel open at 680 x 360. The check uses a stand-in with bars of 48 points; a taller bar could still be covered in a short window.
- 2026-12-28T08:43Z Accepted by the coordinator; in the train under test. T102's branch takes it in once the owner has answered there.
- 2026-12-28T09:09Z Apps check from T659 on desktop 54. The inline panel at 680 × 360 leaves 12 pt before the buttons. The offscreen app window with the actual FileDialog and generated files has a panel at y56–304 and ordinary buttons at y320–348. Both are clear.
  - A taller footer still overlaps in the app window. In Save, enter an existing directory name, select a picture and press Space. The error moves the buttons to y298–326, covering 6 pt. With File Type alone, 24 pt of the selector at y280–308 is covered in either dialog. With both, it disappears at y258–286. At 980 × 600 the controls are clear.
  - Please account for the actual footer height, including a wrapped error. Sent the trees and pictures to Kit in message 15310. This is separate from T102’s design round and the pending installed trial.
- 2026-12-28T09:16Z unchecked: In a window of 680 x 360 and of 980 x 600 points the panel, its failure text and the window's own buttons are all in sight and none lies over another; pictures in light and dark
- 2026-12-28T09:16Z On main with 934a62375, and not done: the apps' coordinator tried it in the real save dialog at 680 x 360.
  - With one row of buttons it is clear. With a name error, the File Type menu, or both, the bar at the bottom is taller, and the panel covers 6 pt, 24 pt or all of it.
  - Next: the panel keeps clear of what the window really has above and below, whatever its height, with nothing for the app to write.
- 2026-12-28T09:18Z started
- 2026-12-28T09:18Z One more step, from the real save dialog: its bottom bar can be taller than the 56 points kept free.
  - Proposed to the coordinator before code: the panel keeps to the height of the element it is rendered in, by the renderer's own layout. Branch kit/t2324-bars. First the check, with a name error, a File Type menu and both, red on main.
- 2026-12-28T09:23Z The check has the save dialog's rows now (ceed8bca8), at the heights measured in the real one. On main's panel, in gh-52264774759 (arm64), 7 lines are red, each foretold.
  - They are in-room and buttons with a name error, with the File Type menu and with both; and the rows that change while the panel is open.
  - The other 41 are green. The panel itself waits for the coordinator's answer on how it learns the room.
- 2026-12-28T09:29Z The coordinator agreed: the panel's room is the element it is rendered in, and the fixed 56 points go. Built on kit/t2324-bars.
  - An overlay can now name the element it stays inside (within); the renderer works that out in the same layout pass. A hosted job runs the check, with one more case: a notice that wraps while the panel is open.
- 2026-12-28T09:36Z The panel stays between the bars, in gh-52266453099 (arm64): the check's 7 red lines are green, with the notice that wraps too, and so with overlays in surfaces of their own.
  - With both rows it is 194 points high, from 56 to 250. At 980 x 600 and 1400 x 900 it stands where it did.
  - Two of our own rules failed there and are fixed in 5cd3f6667: the new field was missing in the interface's list, and a side was named by left and right. A second job runs them.
- 2026-12-28T09:41Z Second hosted job, gh-52267542967 (arm64): the panel's room check, Quick Look's own part and the same with overlays in surfaces of their own have 0 failures. Files' tests 780 of 780, the components' 210 of 210, the interface's 8 of 8.
  - The job ended red for its format step alone: that step looked at other crates, and nothing in the repository asks for it.
  - Main merged (c57a4932d); one whole run with macOS is started.
- 2026-12-28T10:02Z checked: In a window of 680 x 360 and of 980 x 600 points the panel, its failure text and the window's own buttons are all in sight and none lies over another; pictures in light and dark
- 2026-12-28T10:02Z The one whole run with macOS, 52268379625 at c57a4932d: every job that counts is green. The extra macOS 27 job, which decides nothing, was still going.
  - behaviour-4 has both Quick Look parts: 86 lines, all pass, 48 of them the panel's room
  - the macOS job has no Quick Look check: it shows that the rest holds there. Two lines about the display's scale are unjudged, since that runner has one scale only
  - the canvas's Quick Look pictures are the same as main's, byte for byte
  - Not checked: the real save dialog with the new panel, a real window on a GPU, x86_64.
- 2026-12-28T10:03Z Reported to the coordinator for landing: c57a4932d. Ten pictures outside Quick Look differ from main's and none comes from this change: one page prints its own timings, two show something that moves.
- 2026-12-28T12:48Z done

## Result

On main since 4c377e2b6: Quick Look stands between the bars of the window it is in, also in a small one.
