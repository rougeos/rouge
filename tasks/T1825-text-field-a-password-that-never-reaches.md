---
id: T1825
title: Text field: a password that never reaches the app's own code
status: in-progress
owner: t1825-password-field
area: kit
created: 2026-12-26
updated: 2026-12-27T02:42Z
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
- 2026-12-27T01:01Z The workflow on c56ff8c27 (run 52032313363): the arm64 behaviour, pictures, conformance and macOS jobs are green; the unit job is red with two tests. One is mine: the handle's Node test read before React had told of a field that is gone; it now waits for that. The other is the answers service's copy of its interface file in kit/packages/system, untouched here; main's own run is red in the same job.
  - Eight faults put back, gh-52032320020: six are caught by the lines named beforehand. Two are not: the window's own guard, and the guard for a field that is disabled while it is typed in. Either the check does not reach them or they guard nothing. gh-52035191618 looks at which.
- 2026-12-27T01:02Z Piece 1 is read whole by the coordinator, and both outside readers have it now, as it stands at c56ff8c27.
  - Open before it can land: two of the eight faults that turned nothing red, the handle's Node test that is red on the runner, a clean run on x86_64, and what the readers find.
- 2026-12-27T01:13Z Both outside readers have read piece 1. Their points are judged and with the agent; what they are is told by message until they are repaired.
  - Two rules come out of it: an input that asks for a password keeps that one for its life, and one table of the fields that hold something decides when they are emptied and when a crash leaves no dump.
  - The check of Return was blind and is written anew. Both readers then read once more what has changed.
- 2026-12-27T01:27Z Pushed a11eeaa1a: what the two outside readers asked for in the field, judged by the coordinator.
  - An input keeps the first password it is given, in the core and in the client; one table and one thread for every field that holds something; every key, paste and menu edit goes through one function first.
  - The check is stricter: Return with a plain input that shows what it was given, the limit letter by letter, a disabled field compared with its repeat, the end of the time read twice.
  - Checked on the Mac: the handle's Node test 8 of 8, each of its two new tests seen to fail with its fault, types clean. The build, x86_64 and eleven faults run in five hosted jobs now (gh-52037921281, gh-52037932044, gh-52037945589, gh-52037957900, gh-52037970417).
- 2026-12-27T01:44Z Read the five jobs on a11eeaa1a. Core, 81 backend tests and clippy are green on arm64 and x86_64; 13 of 14 faults turned red what was named before.
  - Three lines of the limit's check were red with the clean build, on both: a click sets the caret among the dots, and the two fields are not equally wide, so I think the letter went in at different places. The check now presses End first; the next run shows whether that was it.
  - One fault was not caught (an expiry said twice): a slip in the table undid it. Repaired: a field leaves the table only where its text is wiped.
  - Merged main at bdbc2b254; only changes.md met. With the logo key as Command (T1796) in, a key with a modifier now counts as typed exactly where the renderer types it.
  - Head 3974308a4. Running on it: the workflow (arm64, macOS), a clean x86_64 job (gh-52039765485), five faults (gh-52039782213, gh-52039798180). (My entry before said eleven faults; they were fourteen.)
- 2026-12-27T01:53Z Head 3974308a4 is with the coordinator for both outside readers' second reading.
  - Read on it: a clean x86_64 job (gh-52039765485) with core, 81 backend tests, clippy and the password part 33 of 33; the same part 33 of 33 on arm64 (gh-52039782213). The limit's three red lines were the caret's place, as thought: with End pressed first they pass.
  - Seventeen faults in all, each seen red on the line named before, the expiry said twice now too.
  - The workflow (arm64, macOS) still runs. Not tried: a real suspend, assistive technology for real, accents on macOS, a real input method, the GPU painter.
- 2026-12-27T01:59Z The coordinator has read the native part and the interface at 3974308a4: both hold.
  - Both outside readers have it for their second reading.
  - A small commit for the renderer's fork is written, asked for by the coordinator; it is being tried on the build machine. The workflow on 3974308a4 is still running.
- 2026-12-27T02:04Z The small commit for the renderer's fork is tried on the build machine and told to the coordinator by message; the password check with it: 33 of 33.
  - The workflow on 3974308a4: macOS, unit, conformance and pictures green, five behaviour shards still running.
- 2026-12-27T02:12Z Second reading judged by the coordinator: six points to repair, no third outside reading after them.
  - Repaired at e273796cc, each with a check:
  - what one surface hands to another of a password is taken while it is held, and let go when nobody takes it;
  - an edit that comes by no key begins the field's time anew;
  - the checks of Return in a disabled field, of focus() and of 'said once' look closer.
  - The workflow on 3974308a4: all green but the launches part, which stood still at the place that T1633 names.
  - Jobs: gh-52042700495 (arm64), gh-52042717970 (x86_64), gh-52042738151 (the faults).
- 2026-12-27T02:30Z The repairs at e273796cc are checked: 83 Rust tests, clippy and 34 of 34 lines of the password check, on arm64 and x86_64.
  - Seven faults put back one at a time, each red on the line named beforehand.
  - Three small commits for the renderer's fork are with the coordinator for the next pin; what they change was measured once by hand.
  - Waiting for the coordinator's reading, then the whole runs.
- 2026-12-27T02:40Z The coordinator has accepted e273796cc and the three commits for the renderer's fork; they are in its next version.
  - The page now says that a paste was measured on Wayland, and not on X11 or macOS.
  - Next: merge the commit of T1592 that moves the pin, then the thirty-sixth build once it is on main, and run this task's own parts on that.
- 2026-12-27T02:42Z Merged the commit that moves the renderer to its next version, with this task's three commits in it (774ca2db8).
  - Waiting for the thirty-sixth build on main; then this task's own parts run on that.
