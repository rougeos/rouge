---
id: T1628
title: Scrolling: showing a row keeps the content's padding in sight
status: done
owner: t741-commands
area: kit
created: 2026-12-26
updated: 2026-12-30T05:33Z
---

## Goal

Asking a scroll view to show its last row scrolls until the row touches the bottom edge. The content's own padding under it stays out of sight.

Owner, 2026-12-26, on the launcher (T741): "When using the keyboard to scroll, the autoscroll should respect the window padding rather than aligning the last item to the bottom edge."

The launcher does it for itself now. It is the library's to do for every list, menu and form.

## Done when

- [x] Showing the last row of a padded scroll view leaves the content's padding visible under it, in a check that fails without the repair
- [x] The same for the first row, and for a view that scrolls sideways
- [x] The launcher's own way round it (T741) is gone

## Log

- 2026-12-26T12:03Z assigned: t741-commands
- 2026-12-26T12:04Z started
- 2026-12-26T12:04Z One branch for this and T1629: kit/t1628-reveal-and-focus, from main (d9c50ed5c). Each first as a check that fails there.
- 2026-12-26T12:08Z checks written on kit/t1628-reveal-and-focus (c902dbab9): test/reveal_padding.py; hosted job gh-51945526111 running them on the unrepaired code, with T1629's
- 2026-12-26T12:15Z check fails on the unrepaired code (gh-51945526111): 0 of 12 points at both ends, held, own and sideways. Plan sent to kit-coordinator
- 2026-12-26T12:32Z repair pushed (331912c42): scroll element keeps max(fade clearance, content padding) for reveals, backend only; T1629: tree keeps the keys a batch deleted. Hosted job gh-51948180662 running, with a fault put in for the focus controls
- 2026-12-26T12:39Z hosted job gh-51948180662 green at 331912c42 (33 PASS, 0 FAIL, 1 UNJUDGED; fault for the focus controls caught). Whole run 51948979587 started
- 2026-12-26T12:43Z virtual list added to the check (c6e21e5a0, test only, after the whole run's head); hosted job gh-51949409304 running it
- 2026-12-26T13:02Z run 51948979587: every job green but unit (typecheck, a test app's Button; repaired at 03ad08e97). Pictures not compared with main's. Reported to kit-coordinator
- 2026-12-26T13:02Z gh-51949409304 green (22 PASS): virtual list keeps the padding too
- 2026-12-26T14:14Z checked: Showing the last row of a padded scroll view leaves the content's padding visible under it, in a check that fails without the repair
- 2026-12-26T14:14Z checked: The same for the first row, and for a view that scrolls sideways
- 2026-12-26T14:14Z On main in 49a01ff0a: a row brought into view stops as far from the edge as the content's padding, at the first row, the last row and sideways. What is open is the launcher's own way round it, which goes with the launcher's commands (T741, with the owner).
- 2026-12-26T15:54Z blocked: On main. Only the launcher's own way round it is left, which I take out on kit/t741-round-2 after the owner's answer on T741
- 2026-12-28T13:33Z The launcher's own way round it is gone on kit/t741-round-2 (e30d4ab19), not on main yet. The launcher's list keeps 6 points under and over the selected row by the framework alone: 0 of 96 checks failed, 18 with the framework's repair taken out (gh-52300054288)
- 2026-12-29T03:24Z checked: The launcher's own way round it (T741) is gone
- 2026-12-29T03:26Z unblocked
- 2026-12-29T03:26Z On main with the desktop's 63rd build (0076a2596): the launcher's own way round it is gone. Every item is true, so it is ready for the coordinator to close
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-30T05:33Z done

## Result

A row that is brought into view keeps its padding in sight. On main with the 63rd build (53959a365b).
