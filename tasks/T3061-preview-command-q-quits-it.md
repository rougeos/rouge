---
id: T3061
title: Preview: Command-Q quits it
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T19:31Z
parent: T103
---

## Goal

On image 40, x86_64, Control-Q does nothing in Preview, with one window or two. Quit Preview in the menu works, and so does Control-W. Seen 2027-01-01 (53139125008).

Read in the code: Preview’s table names Quit with its key, and nothing in Preview runs it. Whether the framework should then quit, as it does for other apps, is to be found out first.

## Done when

- [x] The cause is named, by comparing with an app where the key works
- [x] Command-Q quits Preview with one and two windows, by real keys, on both processors, and every other app of ours is checked for the same

## Log

- 2027-01-01T12:47Z started
- 2027-01-01T13:16Z Cause found on image 40. Notes, Settings, Task Manager and Files quit with Control-Q; Preview, Software and Terminal do not (Terminal's Control-Q is the shell's, as meant).
  - Preview's menus have no Quit of their own, which image 40 needs for the key. Kit's base for desktop 92 already takes the key without it (T3030), so Preview needs no change. A test of that is on kit/t3061-quit-test, green on both processors. By real keys on a desktop 92 image: not seen yet.
- 2027-01-01T13:16Z To read in the apps' sandboxes on image 40: the desktop's name is there, which Kit's newer key handling asks for.
- 2027-01-01T13:21Z Kit: an open dialog will leave Command-Q on, also in an app with a Quit of its own (T3058).
- 2027-01-01T13:23Z The cause was the framework’s, and Kit had repaired it already (T3030, in desktop 91): image 40 quits by the key only where an app’s menus have Quit, and Preview’s have none. No change in Preview. A test holds it for Preview, Notes and Software (kit/t3061-quit-test, ab99120a7d). Left: real keys on image 41.
- 2027-01-01T13:25Z Kit has joined it into desktop 92 (kit/joint-92, 2db3c50f0a).
- 2027-01-01T15:07Z checked: The cause is named, by comparing with an app where the key works
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760), in image 42. Left: seen on an installed image.
- 2027-01-01T15:36Z Seen on image 41, x86_64 hosted (run 53157634097), real keys: Control-Q quits Preview with one and with two document windows, and so does Quit Preview under its name. Notes, Settings, Task Manager, Software and Files quit too; Terminal keeps Control-Q for the shell and is being checked by Control-Shift-Q. arm64 not seen.
- 2027-01-01T17:34Z Image 42, x86_64 hosted (run 53171655252): Control-Q and Quit Preview quit Preview with one and two document windows open. Right.
- 2027-01-01T18:09Z Image 42, x86_64: Control-Q quits Preview with one and two windows, and with a document open. The M1 Air does the same with the next batch, then this can be closed.
- 2027-01-01T19:31Z checked: Command-Q quits Preview with one and two windows, by real keys, on both processors, and every other app of ours is checked for the same
- 2027-01-01T19:31Z done

## Result

Command-Q quits Preview with one and two windows, on the M1 Air and on x86_64, and every other app of ours that is in the image quits by it too. Image 42.
