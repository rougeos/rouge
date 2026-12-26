---
id: T1628
title: Scrolling: showing a row keeps the content's padding in sight
status: in-progress
owner: t741-commands
area: kit
created: 2026-12-26
updated: 2026-12-26T12:39Z
---

## Goal

Asking a scroll view to show its last row scrolls until the row touches the bottom edge. The content's own padding under it stays out of sight.

Owner, 2026-12-26, on the launcher (T741): "When using the keyboard to scroll, the autoscroll should respect the window padding rather than aligning the last item to the bottom edge."

The launcher does it for itself now. It is the library's to do for every list, menu and form.

## Done when

- [ ] Showing the last row of a padded scroll view leaves the content's padding visible under it, in a check that fails without the repair
- [ ] The same for the first row, and for a view that scrolls sideways
- [ ] The launcher's own way round it (T741) is gone

## Log

- 2026-12-26T12:03Z assigned: t741-commands
- 2026-12-26T12:04Z started
- 2026-12-26T12:04Z One branch for this and T1629: kit/t1628-reveal-and-focus, from main (d9c50ed5c). Each first as a check that fails there.
- 2026-12-26T12:08Z checks written on kit/t1628-reveal-and-focus (c902dbab9): test/reveal_padding.py; hosted job gh-51945526111 running them on the unrepaired code, with T1629's
- 2026-12-26T12:15Z check fails on the unrepaired code (gh-51945526111): 0 of 12 points at both ends, held, own and sideways. Plan sent to kit-coordinator
- 2026-12-26T12:32Z repair pushed (331912c42): scroll element keeps max(fade clearance, content padding) for reveals, backend only; T1629: tree keeps the keys a batch deleted. Hosted job gh-51948180662 running, with a fault put in for the focus controls
- 2026-12-26T12:39Z hosted job gh-51948180662 green at 331912c42 (33 PASS, 0 FAIL, 1 UNJUDGED; fault for the focus controls caught). Whole run 51948979587 started
