---
id: T876
title: Emoji picker: the real one, from a key to an emoji in any app
status: in-progress
owner: t616-emoji-picker
area: kit
created: 2026-12-23
updated: 2026-12-23T15:30Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

A key opens the emoji picker over any app, and the chosen emoji lands in the text field in use (D147).

The look is settled: the owner approved it in T616 on 2026-12-23. This task is the system's part.

- The proposed shape is in `kit/docs/proposals/emoji-picker.md`, section 4: the compositor owns the key, a shell piece draws the picker, and the compositor puts the emoji into the field.
- It shares its path into text fields with input methods (T332) and dictation (D146).
- The emoji font is T131's.

Waits for the owner's four choices, asked here.

## Choice

Four choices before the real emoji picker is built. I recommend all four as written.

(1) The key: Control-Command-Space, as on the Mac. On a PC keyboard, Command is the Windows key.
People coming from Windows know Windows-period. It would not open the picker: on our desktop that is Command-period, which means Cancel on a Mac.

(2) When no text field is active, the key does nothing.
It could instead open the picker to copy an emoji. That can be added later.

(3) Some apps can't receive text from the picker: some games and terminals, and older apps made for X11.
There the picker still opens, says so, and copies the emoji you choose, so that you can paste it.

(4) Emoji names and search words come from Unicode's own lists, which cover many languages.
Their license lets us use, change and ship them for free, as long as its notice goes with them. The notice would go on the page of notices in Settings. The lists would not be under our MIT license, so they need your yes.

1. Yes to all four
2. Yes, but with no text field active, open it to copy an emoji
3. Yes, but Windows-period opens it too

Lean: 1

## Done when

- [ ] The owner's choices are recorded: the key, no text field active, apps that can't receive text, the names and their license
- [ ] A security design of what is new between the compositor, the picker and an app, read by both outside harnesses before anything merges
- [ ] The key opens the picker at the caret, and the chosen emoji lands in the field, in one of our apps, a GTK app and a Qt app
- [ ] Its opening has a measured bound: the first frame, with the page's emoji drawn

## Log

- 2026-12-23T14:56Z asked: Four choices before the real emoji picker is built. I recommend all four as written. (1) The key: Control-Command-Space, as on the Mac. On a PC keyboard, Command is the Windows key. People coming from Windows know Windows-period. It would not open the picker: on our desktop that is Command-period, which means Cancel on a Mac. (2) When no text field is active, the key does nothing. It could instead open the picker to copy an emoji. That can be added later. (3) Some apps can't receive text from the picker: some games and terminals, and older apps made for X11. There the picker still opens, says so, and copies the emoji you choose, so that you can paste it. (4) Emoji names and search words come from Unicode's own lists, which cover many languages. Their license lets us use, change and ship them for free, as long as its notice goes with them. The notice would go on the page of notices in Settings. The lists would not be under our MIT license, so they need your yes. (1: Yes to all four; 2: Yes, but with no text field active, open it to copy an emoji; 3: Yes, but Windows-period opens it too)
- 2026-12-23T14:56Z The four choices are in the owner's inbox. Nothing is built before the answer and the security design.
  - A correction to the goal: dictation is D146. Q146 is the open question on this picker's own design.
- 2026-12-23T14:58Z started
- 2026-12-23T14:58Z The security design is started, as a document only: who may insert, into which field, what an app learns, what a program of the person could fake, and what happens when the focus moves before the insert.
- 2026-12-23T15:07Z The security design is written: desktop/compositor/docs/proposals/text-insert.md, a0049c7b1 on kit/t876-text-insert, not pushed. It is for the coordinator to read. All of it is from reading code and the protocol; nothing was run.
  - One opening of the picker gives at most one emoji, from a fixed list, checked and inserted by the compositor alone, into the window that had the keyboard at the opening. If the keyboard would go elsewhere, nothing is inserted.
  - Not promised: the same field within that window. The protocol names no field, and our own renderer does not tell of a move between two ordinary fields, on purpose. A move to a password field is noticed.
  - The app keeps the keyboard's focus while the picker is open. Taking it away could end a rename, since our rename field commits its text when it loses the focus.
  - To try first: two receivers of the keyboard at once, and ordinary typing (dead keys, compose) in other toolkits once text input is offered to them.
- 2026-12-23T15:09Z The design is pushed on kit/t876-text-insert (a0049c7b1) and with the coordinator, who sends it to the OS coordinator. The question on text input for every app goes to the owner under T332.
  - Next, on the build machine: a trial of two receivers of the keyboard at once, which decides the shape. Then ordinary typing in other toolkits with text input offered.
- 2026-12-23T15:12Z Trial 1 is in the build machine's line (two receivers of the keyboard at once). Found while writing it: the picker's keys can be kept in the compositor as the volume keys are, and handed to the picker's own keyboard object. Smithay offers that without a change and without a second seat. Whether it works is what the run says.
- 2026-12-23T15:16Z Both trials now go in one job on the build machine, so that the line is waited in once. The first job had not begun and was stopped.
  - The second trial types the same keys in GTK 4, GTK 3, Qt 6, Firefox and Chromium, with text input offered and without: dead keys, compose, AltGr, shortcuts, a held key, fast typing. With it offered it also inserts emoji, and reads when each app asks for text.
- 2026-12-23T15:20Z The design has both coordinators' points (48c4452b6 on kit/t876-text-insert).
  - Added: what the key does when the picker is not running, keys that are dropped and never replayed, no serial for the app, and what the image's test of globals must hold.
  - Found on the way: the rule for menus takes the app in front for the one that holds the keyboard. With the picker open that is not so, and the rule must change with it.
  - Both trials wait in the build machine's line, 16th at 15:19Z. They decide the shape and whether text input can be offered to every app.
- 2026-12-23T15:23Z The design now has the picker as a part of the desktop's one program (D236), as the kit coordinator ruled: 31fd0315e on kit/t876-text-insert.
  - What follows from it:
  - The bar and the dock share the private protocol with the picker. The compositor's own checks are what bounds it.
  - A wrong request ends the picker's session, not the program's connection.
  - With the launcher's own field in use, the key opens nothing in the first version. This is for the coordinator to rule on.
  - What the panel adds to the program's memory is measured once T808 is there.
- 2026-12-23T15:30Z The kit coordinator accepted the four points on the one program, the limit for the desktop's own fields included. The design says so in its first section (055378f86).
  - The menus' rule has a task of its own, under this one. It is started after the trials.
