---
id: T3165
title: First-party apps: audit and fill in standard commands and keyboard shortcuts
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:47Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Choice

Three keys in our apps need your word. Everything that is plain is being built already.
Terminal, Command-K: clears the screen and the history above it, at once and for good, as Terminal on a Mac does.
Task Manager, with an app selected: Option-Command-Q quits it, and with Shift it forces it to quit, after a question. They would end an app other than the one in front.
With a PC keyboard, where Control is the shortcut key: Terminal cannot use Control-W, since the shell needs it. Control-Shift-W would close step by step there, as Command-W does. Control-comma would open an app’s settings.
Shall I build all three?

1. Yes, all three
2. Yes, but not the keys in Task Manager
3. Something else

Lean: 1

## Done when

- [ ] Complete audit table covering all first-party apps' commands and shortcuts against classic macOS conventions
- [ ] Clean, unambiguous missing standard shortcuts and menu items are implemented across all first-party apps (and any ambiguous/conflicting shortcuts are flagged to the owner)
- [ ] Covered by app command/shortcut tests on both architectures

## Log

- 2027-01-02T00:41Z The audit of all apps has begun, read-only. Its table decides what is built: the clean and small ones at once, anything with two sensible keys or that deletes or ends something goes to the owner first.
- 2027-01-02T00:44Z Audit of the 8 apps done by reading the code; nothing run. Command chosen: our apps use their Mac keys. Control chosen (any PC keyboard by default): their other set, where some commands have no key, Settings among them.
  - Present / missing / conflict: Files 9/19/0, Notes 4/5/0, Terminal 8/6/1, Software 5/3/0, Preview 2/6/2, Task Manager 3/2/0, Settings 3/1/0, Cosmos 1/6/0.
  - New actions, more than a shortcut:
  - Files: Redo, Duplicate, Move Item Here (waits for T3079), Get Info, Go to Folder, Show Hidden Files
  - Notes: Delete Note, find inside a note, Print
  - Terminal: Find (needs Kit), text size keys (with T3098 and T3109)
  - Preview: Find, select and copy text, Open, Print
  - Software: Forward
  - Settings: Back and Forward between pages (near T3109)
  - Cosmos: New Tab, find in page, page zoom (near T503 and T2064)
- 2027-01-02T00:45Z The audit is read by the coordinator, and two pieces are being built for desktop 97: shared commands with Software, Notes, Preview and Cosmos (kit/t3165-shortcuts), and Files (kit/t3165-files, on top of 96). Terminal’s follow T3156 and T3158.
  - Decided from the Mac’s own keys (D63): Actual Size and Zoom to Fit in Preview on Command-0 and Command-9; in Files, Empty Trash with its question, Put Back only in Trash, and Eject.
  - Asked of the owner: Command-K in Terminal, the keys that end an app in Task Manager, and the keys with Control as the shortcut key.
- 2027-01-02T00:45Z Files part (B) started on branch kit/t3165-files from joint-96
- 2027-01-02T00:45Z asked: Three keys in our apps need your word. Everything that is plain is being built already. Terminal, Command-K: clears the screen and the history above it, at once and for good, as Terminal on a Mac does. Task Manager, with an app selected: Option-Command-Q quits it, and with Shift it forces it to quit, after a question. They would end an app other than the one in front. With a PC keyboard, where Control is the shortcut key: Terminal cannot use Control-W, since the shell needs it. Control-Shift-W would close step by step there, as Command-W does. Control-comma would open an app’s settings. Shall I build all three? (1: Yes, all three; 2: Yes, but not the keys in Task Manager; 3: Something else)
- 2027-01-02T00:47Z Part A, first commit for Kit to read and for part B to join: fe96eeb2d24d6f793a56d511f76416c645baf36d on kit/t3165-shortcuts. Shared Find, Reload, Zoom In/Out, Actual Size, Zoom to Fit, Toggle Sidebar in @rouge-kit/commands, outside the standard tables (keys taken entry by entry from SHARED_SHORTCUTS; Zoom to Fit has no shared key); useCommandHandler takes a title. Commands tests 66 of 66, types and structure test pass on the Mac.
