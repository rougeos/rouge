---
id: T3165
title: First-party apps: audit and fill in standard commands and keyboard shortcuts
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:41Z
---

## Goal

Audit keyboard shortcuts and menu-bar commands across ALL first-party apps (Files, Notes, Terminal, Software, Preview, Task Manager, and Settings/Cosmos where applicable) against classic macOS conventions (D63), and fill in missing standard shortcuts for basic actions.

The owner, 2027-01-01: "For the shortcuts, let's do a pass across our first party apps right now to make sure we have commands/shortcuts for most basic actions."

Audit checklist (for each app, verify both menu-bar command presence AND working keyboard shortcut):
- Universal: Cmd+N (New), Cmd+T (New Tab where tabbed), Cmd+W / Cmd+Shift+W (Close progressive / Close Window), Cmd+Q (Quit), Cmd+F (Find/Search), Cmd+C/X/V/A/Z/Shift+Z, Cmd+R (Refresh), Cmd+[/] (Back/Forward), Cmd++/-/0 (Zoom), Cmd+, (Settings once T3107 lands).
- Files: New Folder (Cmd+Shift+N), Open (Cmd+O / Cmd+Down), Enclosing Folder (Cmd+Up), Back/Forward (Cmd+[/]), Move to Trash (Cmd+Backspace), Quick Look (Space), View modes (Cmd+1/2/3), Copy/Paste/Move, Rename, Undo.
- Notes: New Note (Cmd+N), Search/Find (Cmd+F), Delete Note, Undo/Redo, formatting shortcuts supported by the editor.
- Terminal: New Tab (Cmd+T), Split Right / Split Down (Cmd+D / Cmd+Shift+D), progressive Cmd+W (T3156), Cmd+Arrow / Cmd+Shift+Arrow (T3158), Clear (Cmd+K), Cmd+1..9 tab jump, Copy/Paste/Select All.
- Software: Search (Cmd+F), Refresh (Cmd+R), Back/Forward (Cmd+[/]), Close/Quit.
- Preview: Zoom In/Out/Actual/Fit (Cmd++/-/0/9), Find in PDF (Cmd+F), page navigation, Close/Quit.
- Task Manager: Search/Filter (Cmd+F), Quit / Force Quit selected process, Close/Quit.

Deliver a concise audit table (Present / Missing / Conflict) and implement the clean missing standard shortcuts (coordinating with Kit for any shared standard command definitions in @rouge-kit/commands).

## Done when

- [ ] Complete audit table covering all first-party apps' commands and shortcuts against classic macOS conventions
- [ ] Clean, unambiguous missing standard shortcuts and menu items are implemented across all first-party apps (and any ambiguous/conflicting shortcuts are flagged to the owner)
- [ ] Covered by app command/shortcut tests on both architectures

## Log

- 2027-01-02T00:41Z The audit of all apps has begun, read-only. Its table decides what is built: the clean and small ones at once, anything with two sensible keys or that deletes or ends something goes to the owner first.
