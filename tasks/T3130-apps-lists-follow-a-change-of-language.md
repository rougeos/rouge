---
id: T3130
title: Apps: lists follow a change of language at once
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T09:26Z
blocked: The system applies a new language from the next sign-in, so this can't be seen with apps open
---

## Goal

When the language is changed while an app is open, the window changes and some lists keep the old words: the rows of Task Manager with their times and figures, the sidebar of Files and its dialogs. Task Manager also kept sorting names as the old language does.

They are kept between two drawings for speed, and the language is not among the things that make them be made again. Found by Kit, which repaired the same in Open With and the app switcher.

Every place in the apps that keeps translated words this way is looked at, and a check finds the next one. Notes was named here at first; its list turned out to follow by itself.

## Done when

- [x] Each such list shows the new language after a change, tested
- [x] A check fails when translated words are kept without the language
- [ ] Seen on an installed image: the language is changed with Notes, Files and Task Manager open

## Log

- 2027-01-01T22:10Z started
- 2027-01-01T22:10Z Started on kit/t3130-language, from the head of T3123.
- 2027-01-01T22:19Z Looked at every listed place. Stale on screen: Task Manager's rows, figures and name order; Files' sidebar and its file dialog. Notes' list and the dialog table hold messages that the list formats again by itself; they get the language all the same, for the new check. Check: kit/packages/components/test/memo-language.test.mjs.
- 2027-01-01T22:20Z Committed and pushed kit/t3130-language (on T3123's head). Joins origin/main, files-copy, files-clipboard, t2885-land and T3115 cleanly; with T3099 only the notes.tsx conflict already noted on T3123. Hosted runs on both processors started for both pieces: gh-53208457486 (arm64), gh-53208470011 (x86_64).
- 2027-01-01T22:24Z Hosted runs passed on arm64 (gh-53208457486) and x86_64 (gh-53208470011) at 46fa9d7eb3: notes 43, settings 166, task-manager 45, software 367, files 1067 with 1 skip, intl 76, static rules 27, translations check. No fail and nothing unjudged.
- 2027-01-01T22:24Z checked: A check fails when translated words are kept without the language
- 2027-01-01T22:25Z Notes' list and the file dialog's table were not stale. Both hold messages (t, not t.string), and List and Table keep the language among what makes their rows again, so they format them anew by themselves. A Notes test with a German stand-in passes on main's code; the table was judged by reading. Both got the language among the dependencies all the same, for the new check.
- 2027-01-01T22:25Z reworded the goal; it was:
  - When the language is changed while an app is open, the window changes and some lists keep the old words: “Untitled” in Notes, the rows of Task Manager, the sidebar of Files and its dialogs.
  - They are kept between two drawings for speed, and the language is not among the things that make them be made again. Found by Kit, which repaired the same in Open With and the app switcher.
  - Every place in the apps that keeps translated words this way is looked at, and a check finds the next one.
- 2027-01-01T22:32Z In desktop 95, whose whole run has started (kit/joint-95 at a6b42a5de7). Compared by the coordinator: Notes there is the same as in our own join.
- 2027-01-01T22:35Z kit/t3130-on-t3099 (a699080c93) pushed: one merge of T3099, no conflict left for Kit; 70 Notes tests pass on both processors (gh-53209258477, gh-53209273109).
  - kit/t3130-files (b8c3742019) pushed: Files' dates and name order follow the app's language; both new tests fail without it. 20,000 names: sort 102 to 103 ms. Files 1069 pass, 1 skip on both processors (gh-53209959173, gh-53209971364). Joins files-copy, t2885-land, files-clipboard and main cleanly; lands after the first two.
- 2027-01-01T22:36Z Files’ dates and the order of its names follow the language too (kit/t3130-files at b8c3742019); read by the coordinator. A folder of 20,000 names sorts as fast as before. Green on both processors (53209959173, 53209971364). It lands with desktop 96, after Copy and Paste and the Trash view.
- 2027-01-01T23:23Z Notes, Task Manager, the dock and the switcher are on main with desktop 95 (238692235e). Files’ dates and order of names follow with desktop 96 (kit/t3130-files b8c3742019), then the look on an installed image.
- 2027-01-02T01:33Z checked: Each such list shows the new language after a change, tested
- 2027-01-02T01:33Z On main with desktop 96 (042263a54c). Left: a look at it on an installed image, 46.
- 2027-01-02T07:23Z Installed image 46 and 47 (x86_64 VM): not seen. Settings still has no choice of language: General holds only reopening of apps, Keyboard only layouts and learned words, and a search for language finds Keyboard (gh-53263596404). Nothing was forced.
- 2027-01-02T08:28Z blocked: An installed image has no way to change the language yet; it is looked at when Settings has one (T372)
- 2027-01-02T09:26Z A correction: on an installed image a new language and new formats count from the next sign-in alone (spec 26, Accounts.Change), so nobody changes the language with apps open. The repair holds wherever an app's language changes while it runs, and its check stays. The last item can only be seen if the system one day applies a language at once.
- 2027-01-02T09:26Z blocked: The system applies a new language from the next sign-in, so this can't be seen with apps open
