---
id: T1629
title: Focus: a field that takes the place of the focused control gets the focus it asks for
status: done
owner: t741-commands
area: kit
created: 2026-12-26
updated: 2026-12-30T05:33Z
---

## Goal

A field with `autoFocus` that appears in the same change that removes the focused control does not get the focus. Nothing has it then, and what is typed is lost.

Seen in the launcher (T741), where a button's press replaces the whole panel by one with a search field. It sets the focus by hand now.

## Done when

- [x] The case is written as a check that fails today: a field with `autoFocus` takes the place of a focused control in the same change
- [x] The new field has the focus and the next key reaches it
- [x] The launcher's own way round it (T741) is gone

## Log

- 2026-12-26T12:03Z reworded item 1 of 'Done when'; it was: The case is written as a check that fails today: a field with takes the place of a focused control in the same change
- 2026-12-26T12:03Z assigned: t741-commands
- 2026-12-26T12:04Z started
- 2026-12-26T12:08Z checks written: modes replaced, replaced-button and kept in test/focus_at_start.py; hosted job gh-51945526111 running them on the unrepaired code
- 2026-12-26T12:15Z both checks fail on the unrepaired code (gh-51946009375, 442e1da3e): replaced and replaced-button, under sway and ours; kept passes. Plan sent to kit-coordinator
- 2026-12-26T12:39Z hosted job gh-51948180662 green at 331912c42; whole run 51948979587 started
- 2026-12-26T13:02Z run 51948979587: focus checks PASS under sway and ours; unit red on the check's own type error, repaired at 03ad08e97. Reported to kit-coordinator
- 2026-12-26T14:14Z checked: The case is written as a check that fails today: a field with `autoFocus` takes the place of a focused control in the same change
- 2026-12-26T14:14Z checked: The new field has the focus and the next key reaches it
- 2026-12-26T14:14Z On main in 49a01ff0a: a field that takes the place of the focused control has the focus, and the next key reaches it. What is open is the launcher's own way round it, which goes with the launcher's commands (T741, with the owner).
- 2026-12-26T15:54Z blocked: On main. Only the launcher's own way round it is left, which I take out on kit/t741-round-2 after the owner's answer on T741
- 2026-12-28T13:33Z The launcher's own way round it is gone on kit/t741-round-2 (e30d4ab19), not on main yet. Each of the four turns of the panel leaves its new field with the focus by the framework alone: 0 of 5 checks failed, 4 with the framework's repair taken out (gh-52300082435)
- 2026-12-29T03:24Z checked: The launcher's own way round it (T741) is gone
- 2026-12-29T03:26Z unblocked
- 2026-12-29T03:27Z On main with the desktop's 63rd build (0076a2596): the launcher's own way round it is gone. Every item is true, so it is ready for the coordinator to close
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-30T05:33Z done

## Result

A field that takes the place of the one with the focus gets the focus. On main with the 63rd build (53959a365b).
