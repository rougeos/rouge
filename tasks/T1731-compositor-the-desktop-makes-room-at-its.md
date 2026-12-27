---
id: T1731
title: Compositor: the desktop makes room at its end edge for a column
status: done
owner: t1731-edge
area: kit
created: 2026-12-26
updated: 2026-12-27T03:55Z
parent: T1599
---

## Goal

The clock opens a column beside the desktop: the desktop's end edge moves in by the column's width, over real windows, and back.

The compositor does it. It already keeps the desktop in an area with rounded corners, black outside. How it is done, what it says to the desktop's program and what it hears from it is on the page, section 7: kit/docs/proposals/notifications-and-controls.md.

The movement is the standard one, 0.4 s in and 0.3 s back; with Reduce Motion the edge is there at once.

No window is told of it, resized or drawn again.

## Done when

- [x] A surface of the desktop's program asks for the end edge and gives it back, and the desktop's area moves there and back at the screen's full rate with real windows in it
- [x] A press beside the column reaches the column or nothing, and closes it on the cropped desktop and on another screen
- [x] The lock, a window over the whole screen, the end of the program and a screen that goes give the edge back, each seen
- [x] The cost of a frame while the edge moves is read at two screen sizes, and is less than a list that scrolls

## Log

- 2026-12-26T17:25Z assigned: t1731-edge
- 2026-12-26T17:26Z started: Branch kit/t1731-edge from origin/kit/joint-hh-2. Reading the design, then the lines between the two programs go to the coordinator before any code.
- 2026-12-26T17:30Z Read the design and the compositor's code. The lines between the two programs are sent to the coordinator; no code before the answer.
  - In the piece file: `area = NAMESPACE`. The program says in, back, and whether motion is reduced; the compositor says in its state line where the edge is, how many asks are over, and why the last one ended.
  - Three points are the coordinator's to decide: whether the word on motion holds for all that the compositor moves, what Command-Space does while the column is in, and where the keyboard goes after it.
- 2026-12-26T17:31Z The lines are accepted and sent to T1732's agent. The word on motion holds for all that the compositor moves. A system key does what it always does and the edge goes back. The keyboard goes back to the window that had it.
- 2026-12-26T17:55Z The compositor's side is written (8e87a5d54, not compiled before): edge.rs, the piece's area key, the feed's lines, input, endings, drawing. The first hosted build runs.
- 2026-12-26T18:02Z The compositor's side builds; clippy and the unit cases are green, and the steps desktop_corners, launcher, pieces, system_keys on both painters (gh-51985911994, 290 lines). Main is merged (6414492cd). The two new steps, edge and edge_ends, and the cost scene run for the first time (gh-51986693023); the faults come after they are green.
- 2026-12-26T18:31Z The steps edge (38 lines) and edge_ends (23) are green on both painters (gh-51988381609, gh-51989613865). Each frame of the movement is within half a point of the standard Move, 0.65 s in and 0.45 s back to rest, also turned round on the way.
  - Cost, one pass a frame: 0.15 million pixels written at 2560x1600 and 0.27 at 5120x2880, at most 0.75 and 1.27 in one frame; a list that scrolls writes 2.37 and 8.31.
  - 29 faults are being put back now, in three jobs.
- 2026-12-26T18:49Z 29 faults put back at f7feb7cbf (gh-51990241281, gh-51990248491, gh-51990255446): 22 seen red by the line named for them.
  - Two were caught by nothing: a surface of an ended process that a child still holds, and a press on the black over the dock. Both have a line now.
  - One showed code of mine that did nothing (an app's open menu already closes for any surface that takes the keyboard): taken out.
  - Four were faults badly made or red by another line than named: made again.
  - Added: other scales with the limit of half the screen, the last screen that goes. A clean run first, then the rest of the faults.
- 2026-12-26T18:57Z Second set of checks and faults.
  - Clean run gh-51992499452 (618bb714f): 457 unit tests passed, clippy clean, step edge_ends PASS 27 lines on both painters. Step edge FAIL 3 of 43 on both: only the new lines about scales 2 and 1.5, where the check worked out the half of the screen itself and rounded otherwise than the compositor. It reads the width from the compositor now.
  - New rule, with its check: a lock ends an edge that is still on its way back too (68f1a8928).
  - Clean run of that commit under way: gh-51993307812. Then 12 more faults.
- 2026-12-26T18:59Z Read whole by the coordinator: the edge, its movement, its input and keyboard, the lines on the feed, both steps of the check. Accepted; it lands with the next build after its last planted faults and a clean run.
- 2026-12-26T19:03Z The coordinator read the branch at 68f1a8928 and accepted it.
  - Clean run gh-51993307812 (68f1a8928): 457 unit tests, clippy clean, edge_ends PASS 28 lines on both painters. Step edge FAIL 2 of 43: at scale 1.5 the check read the usable width, which is rounded down, and not the width of the screen itself. Repaired in the check.
  - main merged in: 313ee3412. It touches nothing under desktop/.
  - Under way on that head: gh-51994101963 (step edge clean, 5 faults), gh-51994108276 (6 faults), gh-51994114046 (the neighbouring steps clean, 1 fault).
- 2026-12-26T19:17Z The three jobs on 313ee3412 are read.
  - Clean, on both painters: edge PASS 43 lines, edge_ends PASS 28, desktop_corners 66, launcher 45, pieces 8, system_keys 26; clippy clean.
  - 10 of the 12 faults are red by the line named for them.
  - One was not seen: the surface of a program that ended, while a child still holds its connection. The check let that child end by itself, so nothing held the connection. Repaired; the line asks the child now.
  - One made its line red, then stopped the step with an exception. The check reads that case as red now.
  - Both again, after a clean run of both steps, on 829804fab: gh-51995767937.
- 2026-12-26T19:26Z Trial gh-51995767937 with the repaired check: the two steps are clean on both painters (43 and 28 lines each), and both planted faults are red, each at the line that names it. The one that nothing had caught, a surface kept in use after its program ended, is caught now. So all the faults of the last round have been seen red.
  - The joint run of the build had met the same weakness of the check: its first part stopped on both processor types where the check ends a program that had gone already. The repair is in the build, and the desktop's whole run was started again.
- 2026-12-26T19:26Z checked: A surface of the desktop's program asks for the end edge and gives it back, and the desktop's area moves there and back at the screen's full rate with real windows in it
- 2026-12-26T19:26Z checked: A press beside the column reaches the column or nothing, and closes it on the cropped desktop and on another screen
- 2026-12-26T19:26Z checked: The lock, a window over the whole screen, the end of the program and a screen that goes give the edge back, each seen
- 2026-12-26T19:26Z checked: The cost of a frame while the edge moves is read at two screen sizes, and is less than a list that scrolls
- 2026-12-26T19:26Z Ready: kit/t1731-edge at 829804fab. The coordinator has it in the joint tree.
  - gh-51995767937 on that head: edge PASS 43 lines and edge_ends PASS 28 on both painters; the last two faults are red by the lines named for them, dead-holds-it by that line alone.
  - In all 34 faults were put back, and each was seen red by its named line, on pixman. 22 of them ran at f7feb7cbf; only edge.rs changed in the sources since, by 6 lines.
  - "Real windows" and "full rate" were seen on the headless screen at 60 Hz, with a test client as the window. Not seen: a real screen, a real card, the real program of the desktop.
- 2026-12-26T19:27Z The coordinator accepted the agent's final report (829804fab). 34 faults were put back one by one, and each was seen red at the line named for it.
  - Limits, as built:
  - Volume, media and the other keys that open nothing leave the edge as it is. The launcher's key gives it back.
  - An ask while the launcher is open is refused.
  - Behind the column is black: a translucent material of the column's is not drawn.
  - The pointer and the scroll over the part of the desktop that is still shown reach its windows; only a press gives the edge back.
  - An app opened from the column gets the keyboard once the column goes.
- 2026-12-26T20:25Z done
- 2026-12-27T03:32Z The edge's check was red once, on arm64, before the thirty-sixth build went in: it missed the movement's first frame, took the second for the first, and found every place one frame off. The places it saw were those of a green run without its first frame, and the repeat was green.
  - The check now counts frames from the one before the asking (kit/t1731-edge-check). A job tries it with the first frame missed on purpose, with a movement a frame ahead, and with one that stops as it turns.
- 2026-12-27T03:43Z The missed first frame did not come again: 56 runs of the check, on the tree before and after the thirty-sixth, half of them on a busy machine, all green, each with its first frame seen. So what held the check up that one time is not known; the repaired check no longer depends on it.
- 2026-12-27T03:55Z The repaired check was tried on a hosted machine (gh-52051159977): green as it is, green four times beside four busy loops, and it still catches a frame that is ahead and a movement that stops dead when it is turned round. With the first frame of each movement taken away, all lines of the ordinary motion stay green. Only the two lines of reduced motion turn red, as they should: there the first frame is the only one. It goes to main with the thirty-seventh.

## Result

On main (186cef199). The desktop makes room at its end edge for a column and gives it back, at the screen's full rate. The lock, a window over the whole screen, the end of the program and a screen that goes give the edge back too.

- Checks: 43 and 28 lines in two steps, on both processor types.
- Not seen yet: a real graphics card, and the image.
