---
id: T1825
title: Text field: a password that never reaches the app's own code
status: in-progress
owner: t1825-password-field
area: kit
created: 2026-12-26
updated: 2026-12-27T00:35Z
parent: T1813
---

## Goal

Settings will ask for the person's password to change it, to add or remove an account and to make a new recovery key (T1813). Today a secure field hands its text to the app's code at every key.

The setup of a new computer may do that, since it is the only program and ends right after (T1817). Settings runs for hours beside the person's other programs.

What is wanted is a field that keeps what is typed to itself. The app knows whether something was typed and says to which call it belongs, and the framework hands it to the service.

Example: a person changes their password in Settings. The page never holds the old or the new one. It learns that the change was made, or why not.

The same field serves the desktop's question for an administrator (T933), a Wi-Fi network's password, and later the setup. The new recovery key, which Settings has to show once, is part of the page's question.

It is needed before Settings can change a password. The base builds other parts first.

## Done when

- [x] A page, read by the base's side and the apps before any code: what an app writes, where the typed text is held and when it is wiped, how it reaches a service, and what the field cannot protect from
- [ ] The field exists with a stand-in for tests; both outside readers have read it
- [ ] Settings' password page uses it, and nothing of what was typed is found in the app's own code, its log or its saved state

## Log

- 2026-12-26T23:31Z assigned: t1825-password-field
- 2026-12-26T23:31Z started: The page and small trials first, no product code. Branch kit/t1825-password-field.
- 2026-12-26T23:36Z The plan is with kit-coordinator.
  - Read: the field from the key to JavaScript, the service client, the lock's password, and the renderer's edit crates at our pin.
  - Next, one hosted job: a search of the process's memory for a typed word after the field closed, with today's field and with a rough patch that keeps the text back.
- 2026-12-26T23:46Z Trials so far, two hosted jobs, both on a rough patch or on today's field, nothing committed of either.
  - Input method (gh-52026266630, ended ok): in 3 of 3 runs an ordinary field took the input method's text, the secure field none of it, and four typed keys all arrived.
  - Memory search (gh-52026079090, ended FAILED, so not counted): its own control asked for the word in a field whose app takes every key, and such a field is empty. The control is corrected, the search now names what it cannot read and proves that it can find base64, and it runs again.
- 2026-12-26T23:54Z The page is on kit/t1825-password-field at 4ab9ea818: kit/docs/proposals/password-field.md, 150 lines. A proposal, no product code; not yet read by the base or the apps, so no Done when item is ticked.
  - Memory search, second run (gh-52026969656, ended CONTROL ok, nine runs): a word of 12 letters, counted whole or from six letters on.
  - Today's secure field, 4 of 4: 19 copies while open, 16 once closed, 6 after 20 seconds and 136 other letters.
  - Kept in the native part by a rough patch, 4 of 4: 2 while open and after sending, 0 once closed, 0 later; the call held the exact word.
  - A field that asks for every key got all 12 letters, once in one run: the build needs a guard.
  - Not tried: a sending that fails, a paste, x86_64, the graphics painter, core dumps turned off by the app.
- 2026-12-26T23:59Z The page's settled form is on kit/t1825-password-field at 605e01572 (150 lines): the base's and the apps' answers in section 7, the rules for a page of several fields in section 1.
  - Read in the code, not tried: accents, dead keys and Compose are put together by the keyboard library in the app, so they go on working on Linux in a password field.
  - Read too: inspect's tree tells only the field's name; a picture and a screen reader get one dot for each letter, so its length.
  - Next is piece 1, on kit/t1825-field.
- 2026-12-27T00:00Z The page is settled with the base and the apps, and on main with its decision record D248.
  - Next: piece 1, the field with its handle, the wiping and the guard of the keys. Both outside readers read it before it lands.
- 2026-12-27T00:00Z checked: A page, read by the base's side and the apps before any code: what an app writes, where the typed text is held and when it is wiped, how it reaches a service, and what the field cannot protect from
- 2026-12-27T00:00Z The page's last form is kit/t1825-password-field at de4afd74a: a picture for our checks shows what the screen shows, so that line is out of piece 1.
  - Piece 1 is planned on kit/t1825-field, nothing written yet. The plan and its size are with the coordinator.
- 2026-12-27T00:01Z Piece 1 is agreed as one landing (about 950 lines, 570 of them product code). The guard is stricter than planned: only Return, Escape, Tab and keys with Command or Control leave the field; a paste over 1,024 bytes puts nothing in. Writing it on kit/t1825-field.
- 2026-12-27T00:11Z Piece 1 is written on kit/t1825-field: the core, the native part, the handle, PasswordInput, the canvas entry, the docs and a check with the memory search.
  - Types are clean and the handle's Node test passes (6 of 6). Nothing of the Rust has been compiled before now: hosted job gh-52029744966 does it, with the core's and the native part's tests and the new check.
- 2026-12-27T00:16Z Hosted job gh-52029744966 did not compile: a closure's lifetime in the native part, a missing import in the core's test, and a function private to its file. Nothing was checked by it but the interface's list, which is taken over. Repaired; gh-52030313228 runs the same again.
- 2026-12-27T00:22Z The coordinator's word on the five minutes: they count while the machine sleeps too. Written: a clock that goes on in sleep, read at each key before the field has it, and by the waiting thread every five seconds; nothing wakes the machine for it.
- 2026-12-27T00:25Z Hosted job gh-52030313228: it compiles, the core's and the native part's tests pass (78 there, 3 of them the password's; 4 with the next push), clippy is clean.
  - The new check: 14 lines passed, 5 failed. Three failures are the check's own mistakes: a wrong expected word, a wrong place for Control+S, and 1,023 letters typed one by one until the time ran out. So the 1,024 bytes, the disabled field and clear() are not checked with real keys yet.
  - The memory search found nothing at all, not even its control, the word in an ordinary field. So its line "nowhere once closed" counts for nothing. The cause is not known; gh-52031300034 looks for it.
- 2026-12-27T00:26Z Correction to the entry before: 15 lines of the new check passed in gh-52030313228, not 14; 5 failed, as said.
- 2026-12-27T00:35Z Hosted job gh-52031300034, all green on arm64: the core's tests, 79 of the native part, clippy, and the new check's 25 lines, the 1,024 bytes, the disabled field and clear() with real keys among them.
  - The memory search, one run: 12 letters are there twice while the field is open, never as a JavaScript string, and nowhere once it has closed. An ordinary field's word was found 29 times, 9 of them as a JavaScript string.
  - Why the search was blind in the run before: most likely the 1,023 letters whose time had run out went on being typed into the next app, between the letters of the words. That typing is gone. Not proven; each search now has to find the ordinary field's word, or its line is red.
  - Merged main. Running now: the framework's whole workflow on c56ff8c27, and gh-52032320020, which puts eight faults back one at a time.
