---
id: T1629
title: Focus: a field that takes the place of the focused control gets the focus it asks for
status: in-progress
owner: t741-commands
area: kit
created: 2026-12-26
updated: 2026-12-26T12:39Z
---

## Goal

A field with `autoFocus` that appears in the same change that removes the focused control does not get the focus. Nothing has it then, and what is typed is lost.

Seen in the launcher (T741), where a button's press replaces the whole panel by one with a search field. It sets the focus by hand now.

## Done when

- [ ] The case is written as a check that fails today: a field with `autoFocus` takes the place of a focused control in the same change
- [ ] The new field has the focus and the next key reaches it
- [ ] The launcher's own way round it (T741) is gone

## Log

- 2026-12-26T12:03Z reworded item 1 of 'Done when'; it was: The case is written as a check that fails today: a field with takes the place of a focused control in the same change
- 2026-12-26T12:03Z assigned: t741-commands
- 2026-12-26T12:04Z started
- 2026-12-26T12:08Z checks written: modes replaced, replaced-button and kept in test/focus_at_start.py; hosted job gh-51945526111 running them on the unrepaired code
- 2026-12-26T12:15Z both checks fail on the unrepaired code (gh-51946009375, 442e1da3e): replaced and replaced-button, under sway and ours; kept passes. Plan sent to kit-coordinator
- 2026-12-26T12:39Z hosted job gh-51948180662 green at 331912c42; whole run 51948979587 started
