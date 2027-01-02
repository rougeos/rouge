---
id: T3165
title: First-party apps: audit and fill in standard commands and keyboard shortcuts
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T08:28Z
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
- 2027-01-02T00:53Z Part A: Software's View menu (Reload, Show/Hide Sidebar) committed; the branch has kit/joint-96 merged in and the blank line is out. Kit's menu bar check is in Software's window check (the desktop's reader of menus under our compositor); tried first on a hosted runner.
- 2027-01-02T00:58Z Part A: Notes, Preview and Cosmos menus committed with their unit tests; window checks with real keys next. Show Sidebar's key (Alt+Mod+S) did not reach the window in the first hosted run of Software's check, under both choices (the menu item works); looking at why.
- 2027-01-02T00:59Z Files (kit/t3165-files): menus and keys built, joined Part A fe96eeb2; node tests pass on the Mac (one dialog test times out only under load). Next: window check with real keys, then the hosted run.
- 2027-01-02T01:01Z Blocker for the sidebar's key: Alt+Mod+S is Command-Option-S with Command chosen, which the compositor takes for the screen reader switch (reader_switch.rs, D478); the app gets nothing. With Control chosen it works. Sent to the coordinator with the choices; code keeps the key until answered, and should not join desktop 97 with it.
- 2027-01-02T01:01Z The key for Show/Hide Sidebar changes, decided by the coordinator: Option-Command-S is the desktop’s switch for the screen reader (T2603, D478), which the audit missed. With Command as the shortcut key it is Control-Command-S, a key the Mac uses for this too and which nothing of the desktop takes; with Control it stays Control-Alt-S.
  - Every other new key is checked against what the desktop takes before any app, by reading and by a real press under the compositor.
- 2027-01-02T01:05Z Sidebar key is Control-Command-S with Command chosen (76a7ed46a7). Software: Reload left out (owner, relayed by the coordinator); menu bar check for both choices written, hosted trial gh-53227013277 running. Task Manager and Settings take the shared Find.
- 2027-01-02T01:08Z Files: first hosted window runs (arm64 and x86_64) passed 254 checks each and stopped on a fault in the new check itself; fixed, both started again. Joined 76a7ed46 (sidebar key). Static reading: none of Files' keys is one the compositor takes; each is now also pressed under it.
- 2027-01-02T01:10Z Keys of this task against what the compositor takes before any app (is_key and its like in desktop/compositor/src), by reading. Cmd is the Command choice, Ctrl the Control choice.
  - | What | Command chosen | Control chosen | Compositor |
  - |---|---|---|---|
  - | Find | Cmd-F | Ctrl-F | free |
  - | Reload (Cosmos) | Cmd-R | Ctrl-R | free |
  - | Zoom In, Zoom Out | Cmd-Plus and =, Cmd-Minus | Ctrl-Plus and =, Ctrl-Minus | free |
  - | Actual Size, Zoom to Fit | Cmd-0, Cmd-9 | Ctrl-0, Ctrl-9 | free |
  - | Show/Hide Sidebar, Note List | Control-Cmd-S | Ctrl-Alt-S | free (Command-Option-S was the screen reader's: changed) |
  - | Checklist | Shift-Cmd-L | Shift-Ctrl-L | free |
  - | Open Location, Stop | Cmd-L, Cmd-Period | Ctrl-L, Ctrl-Period | free (Control-Cmd-Q is lock, not Cmd-L) |
  - | Back, Forward | Cmd-[ and ] | Ctrl-[ and ] | free |
  - | Previous, Next Page | PageUp, PageDown | PageUp, PageDown | free |
  - | Close Window, Quit | Cmd-W, Cmd-Q | Ctrl-W, Ctrl-Q | free; dropped only while a question stands beside the window |
  - | Waiting: Command-K | Cmd-K | Ctrl-K | free |
  - | Waiting: Option-Cmd-Q, Option-Shift-Cmd-Q | as named | Ctrl-Alt-Q, Ctrl-Alt-Shift-Q | free (lock needs Control and Command together, no Option); dropped while a question stands |
  - | Waiting: Control-Shift-W, Control-comma | as named | as named | free; Control-Shift-W dropped while a question stands |
  - Looked at: launcher (Command with Space or ?), desktops (Control-Command with arrows), switcher (Tab, key above Tab), shortcut_key (Alt-F4), minimize (Command-M, Command-H, Option-Command-H), lock (Control-Command-Q), reader_switch (Command-F5, Command-Option-S), way_back (Command-Escape), waiting_key (Control-Command-N), dock_keys (Control-F3), menu_key (Control-Escape), typing (Control-Space).
- 2027-01-02T01:19Z Files: the window check's 150 px workaround for Paste in a second window is taken out in a commit of its own (fcdeca1946), with a check that the first window is wholly covered. Runs: gh-53228634512 (arm64), gh-53228642912 (x86_64).
- 2027-01-02T01:20Z Hosted arm64 trials: Software window part passes whole (gh-53227013277, menu bar both shortcut keys). Notes real keys pass whole (gh-53227887670); Preview and Cosmos checks failed there on the checks' own side or start, being looked at (gh-53228703317). Unit tests with the apps' src set back to the base: Software 4, Notes 4, Preview 5, Cosmos 3 fail.
- 2027-01-02T01:28Z Files part, on kit/t3165-files at fcdeca1946: menus and keys built and passing hosted trials on both processors (356 checks gh-53228159941 and gh-53228168093; 357 with the covered-window change gh-53228634512 and gh-53228642912; none failed). The covered-window commit is kept. No full kit run yet; desktop 96 was not on main when last looked.
- 2027-01-02T01:29Z Files’ part is read by the coordinator: yes to kit/t3165-files, fcdeca1946. It lands after the shared titles have their German and Korean texts.
  - 357 checks pass in the window on each architecture, every key pressed once under the real compositor.
  - Kept: for half a second after the window goes into Trash or out of it, neither Put Back nor Move to Trash acts, since they share a key.
  - The item in the Go menu is Files for now. It follows the name that the owner chooses in T2985.
  - No Quick Look in the menu: the browser window has none yet (T102).
  - For specs/16-files-app.md, in the commit that lands it: Rename can also be chosen in the File menu.
- 2027-01-02T01:35Z Hosted arm64 trials of the real keys all pass: Notes (gh-53227887670), Preview (gh-53229986178), Cosmos (gh-53229272355), Software (gh-53227013277). Shared titles translated (e817d9550d). Full kit run on both processors started at af49aeb37b; a trial with the four apps' src set back to the base runs too (gh-53230003295).
- 2027-01-02T01:41Z The two test-import faults on the desktop 97 join are fixed on kit/t3165-files: 5a69939823 (menus on the bus in tests/lib) and 53f5c47172 (Files' keys through the shared app on our desktop). Runs with it: gh-53230821226, gh-53230845095; the join's head before it: gh-53230873613, gh-53230907797.
- 2027-01-02T01:42Z The new window checks fail with the apps' src set back to the base (hosted arm64 trial gh-53230003295): Software's view and menu checks, Notes' list and checklist, Preview's Actual Size, Cosmos' location, visit, forward, reload, Stop and close. Full kit run with x86_64: 53230326722.
- 2027-01-02T02:00Z x86_64 hosted trial at c204bc8683 passed (gh-53232236679): Software, Notes, Preview and Cosmos window parts, plan_test.
- 2027-01-02T02:19Z Full run 53230326722 (af49aeb37b) read to its end: the only red is ci.plan (fixed in c204bc8683); all ten arm64 behaviour shards pass, the window parts with 49 Software, 14 Notes, 6 Preview, 18 Cosmos checks, none red or unjudged. No x86_64 in that run; the parts passed on x86_64 in gh-53232236679.
- 2027-01-02T02:19Z The shared commands, Software, Notes, Preview and Cosmos are done at c204bc8683 and joined on kit/apps-97. Real keys pass on both processors with Command and with Control (x86_64: gh-53232236679; arm64: the full run 53230326722, whose one red, the list of the new checks, is repaired).
  - In Cosmos the keys do not act while a web page has the keyboard. That is the web view’s (T2859); asked of Kit to come sooner.
  - Not pressed for real: Quit in Cosmos, and the page keys of Preview, which need a PDF and the installed system.
  - Later: Alt with the arrows for Back and Forward in Cosmos, and an Edit menu there.
- 2027-01-02T02:19Z Correction on Cosmos: Quit does act while a web page has the keyboard (T2852). The others do not.
- 2027-01-02T02:39Z Test imports fixed, head 826c75e42f: passed on both processors (exported-menus gh-53235455944 and gh-53235466492; Files and Software gh-53233351569 and gh-53233361619, with the same counts as the join before).
- 2027-01-02T02:39Z What two tests borrowed from other tests is in kit/tests/lib, as T3132 asks (826c75e42f): menus_on_bus.py and wayland_log.py are new, and desktop_app.py can click. The same checks with the same counts before and after, on both processors (gh-53235455944, gh-53235466492, gh-53233351569, gh-53233361619). Joined on kit/apps-97 (52fabaeb52).
- 2027-01-02T02:49Z Terminal's part is written on kit/t3165-terminal (from kit/apps-97), 08ad66044c: Copy and Paste show the keys the view already takes under both choices; Split Right and Split Below; Show Tab 1 to 9, a row for each tab there is. Terminal's unit tests 125 of 125, the 6 new ones fail without the change; plan_test and imports_test pass. Window checks with real keys asked of hosted runners, both processors.
- 2027-01-02T03:26Z Terminal's part ready for the coordinator: kit/t3165-terminal at 08ad66044c. Hosted on both processors: terminal-keys 48 checks pass on each (arm64 gh-53240568566, x86_64 gh-53240595558), every new key a real press under our compositor, with Command and with Control; panels, tabs, size and menu parts and 58 core terminal tests pass (gh-53237975725, gh-53238011932). No full kit run.
- 2027-01-02T03:27Z Terminal’s part is read by the coordinator and joined on kit/apps-98 (b137e39b10) for desktop 98: Split Right and Split Below, a tab by its number, and the keys of Copy and Paste in the Edit menu. Real keys pass with Command and with Control, 48 of 48 on each processor (gh-53240568566, gh-53240595558).
  - With Control, splitting and the tabs have no keys: the shell needs them.
  - Clear History’s key waits for the owner, with the other two.
  - Not tried: an installed system, and macOS.
- 2027-01-02T03:46Z Desktop 97 is on main (6dded88ba7) with the shortcuts of Files, Software, Notes, Preview and Cosmos. Terminal’s follow with 98.
- 2027-01-02T07:58Z What is in desktop 97, on installed images 46 and 47 (x86_64 VM, runs 53265996145 and 53267350935), Command forced by file: Files views, Find, Open, Back, Forward, Enclosing Folder, New Folder, sidebar (Control-Command-S); Notes New, Find, note list, close; Preview zoom keys and Quit; Software Find, and the sidebar in a narrow window: all act. In a wide Software window Hide Sidebar is greyed, as built. Terminal's part is not in this image. Cosmos Back and Forward: follow.
- 2027-01-02T08:01Z Cosmos Back and Forward by Command-[ and ] between two pages: PASS (run 53268516838). Seen beside it (run 53267350935): an address typed without https:// (example.com) is refused with 'Enter an HTTP or HTTPS address...', 2 of 2.
- 2027-01-02T08:28Z The missing keys beside as Icons, as List, as Columns and Zoom to Fit are no fault: a row that can have a check mark shows no key, as the owner decided. Terminal's Copy and Paste show theirs with desktop 98.
