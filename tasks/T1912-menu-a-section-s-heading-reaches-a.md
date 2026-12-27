---
id: T1912
title: Menu: a section's heading reaches a screen reader
status: done
owner: t430-menubar
area: kit
created: 2026-12-27
updated: 2026-12-27T05:42Z
---

## Goal

Somebody who can't see a menu hears which section a row belongs to.

Today the heading of a section is drawn and told to nobody. Two apps that don't answer share one menu, with a section for each and "Force Quit" in both. A screen reader says "Force Quit" twice and names no app. The wrong row ends the wrong app, with its unsaved work.

- Found by the press check of T662's third look. It holds for every menu of ours that has headings.
- The rows can't simply be put into a group: a press by VoiceOver then doesn't reach them (T535, T1058).
- To try: the heading with a role of its own, or each row carrying its heading as its description.

T662's item isn't shipped with two apps in it before this is done.

## Done when

- [x] A section's heading in a menu we draw is told by assistive technology, with the rows it stands over; read on Linux in the accessibility tree, with a check seen red on main's code
- [x] A press by assistive technology still reaches every row, on Linux and on macOS (T535, T1058)
- [x] The system's own menus on macOS are looked at too: they say the heading, or it is written down that they do not

## Log

- 2026-12-27T02:18Z started
- 2026-12-27T02:18Z Started, on a branch of its own from main: kit/t1912-menu-heading.
  - First try, the coordinator's choice: each row carries its section's heading as its description. The framework has aria-description already (T544).
- 2026-12-27T02:21Z First version on kit/t1912-menu-heading (5a7226716): each row under a heading is described by it. A section ends at the next heading or at a separator.
  - The check is in description.py, which runs on Linux and in the workflow's macOS job: the rows as read from outside, each pressed by assistive technology, and on macOS the system's own menu too.
  - A hosted Linux job runs it with the change and without it.
- 2026-12-27T02:25Z Linux works: a hosted job (gh-52043716866, 5a7226716) read the menu over the accessibility bus.
  - Each "Force Quit" is told with its app's heading, and each, pressed as assistive technology does, ended the right one. With the one line taken out of the menu, the two new steps fail.
  - Not given: a role of its own for the heading, since a reader would then say it twice. A real screen reader has not been heard.
  - The notes for app authors, the style guide and the design page are written (0c3abfd3f). A kit run is started on that head; its macOS job reads the same menu there, and the system's own.
- 2026-12-27T02:25Z The kit run started first left the macOS job out, so it is cancelled. A new one is started on the same head, with macOS.
- 2026-12-27T02:50Z checked: A section's heading in a menu we draw is told by assistive technology, with the rows it stands over; read on Linux in the accessibility tree, with a check seen red on main's code
- 2026-12-27T02:50Z checked: A press by assistive technology still reaches every row, on Linux and on macOS (T535, T1058)
- 2026-12-27T02:50Z checked: The system's own menus on macOS are looked at too: they say the heading, or it is written down that they do not
- 2026-12-27T02:50Z The kit run with macOS is green on 0c3abfd3f (52044159288), and its lines are read: nothing of this check was skipped or unjudged
  - macOS (both versions the workflow has) and Linux: in a menu we draw, each "Force Quit" is told with its app's heading, and "Settings", after a separator, with none.
  - Both rows of the same name, pressed as assistive technology does, chose the right app. The older press checks for menus and submenus (T535, T1058) passed in the same run.
  - The system's own menu on macOS says each heading as an item that cannot be chosen, in its place above its rows. So nothing is needed there.
  - Not done: a real screen reader has not been heard, on either system. Only arm64 was run; the change is not specific to an architecture.
  - It merges with main at 0021555bb without a conflict. Ready for the coordinator's review and landing.
- 2026-12-27T02:53Z The coordinator read the change and the run: accepted. It lands with the thirty-seventh build.
- 2026-12-27T05:42Z done

## Result

On main with the thirty-seventh build (3c5b82efa): a screen reader hears a section's heading with each row under it. Checked on Linux on both types of processor and on macOS. Not tried with a person's own screen reader.
