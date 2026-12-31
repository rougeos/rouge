---
id: T1797
title: Keyboard: more than one layout, and shortcuts where a layout has no Latin letters
status: done
owner: t2395-grid-frame
area: kit
created: 2026-12-26
updated: 2026-12-30T05:33Z
---

## Goal

The keyboard types with the first layout that was chosen (T1774), and only with that one. Who writes Russian or Greek needs two: one of them for passwords, addresses and names of files.

With such a layout alone, a shortcut that names a Latin letter finds none. Control-Command-Q does not lock then; read in the code on 2026-12-26, not tried.

## Done when

- [x] A person can have several layouts and change between them by a key and in the menu bar, which shows the one in force; the locked screen and the sign-in screen offer it too
- [x] With a layout without Latin letters, the desktop's own shortcuts and those of our apps work by the key's place, Control-Command-Q included
- [x] Seen with a Russian and a Greek layout under our compositor

## Log

- 2026-12-26T22:41Z From Apps (T1820): before a password is typed in the first-start setup, the program wants to know which layout its keys really come through, and not only which one the locale service names. The framework can tell it from the keymap that the window was given. It is part of this task: the menu bar needs the same.
- 2026-12-28T19:19Z assigned: t2395-grid-frame
- 2026-12-28T19:19Z started
- 2026-12-28T19:19Z Started on the second item alone, for the 67th: shortcuts by the key's place with a layout that has no Latin letters. Worktree t1797-latin-keys, branch kit/t1797-latin-keys, from kit/joint-65 at f866c4471.
  - Several layouts at once and their sign in the bar stay with the typing methods (T1922).
  - First: where a shortcut is matched today, in each layer.
- 2026-12-28T19:22Z Read where a shortcut is matched, before building. Not tried yet.
  - The compositor's own letters (Control-Command-Q, Command-M) go by the key's place since T1967. Command-period, which cancels a choice of app, does not.
  - Our apps: the renderer counts a key that types a non-ASCII character as the American key in its place, with the shortcut key held. Two gaps: a key that types an ASCII mark (Greek Q types a semicolon), and Control with a letter while Command is the shortcut key.
  - The rule to build, as macOS and GNOME do it: a layout that types no Latin letter counts as the American one while Command or Control is held.
  - It needs one patch to the renderer, so a pin. Next: a measurement of every key with Russian and Greek.
- 2026-12-28T19:22Z The shortcuts' half has begun (t2395-grid-frame). The desktop's own go by the key's place already; in our apps a few do not, such as Command-Q in Greek or Hebrew. The rule: where a layout types no Latin letter, a key pressed with Command or Control is the American one in its place, as on a Mac and in GNOME.
- 2026-12-28T19:32Z The renderer's change is written as a proposed patch: with Control or the logo key held, a layout without Latin letters is read as the American one, for windows, pieces of the shell and popups alike.
  - Measured over the system's list (gh-52368085036): 227 of 594 layouts and variants type no Latin letter, three type a stray z, every other at least 18. So the rule is at most one.
  - Also written: Command-period while choosing an app goes by the key's place in the compositor; the new part place-keys; the documents.
  - Three hosted jobs run on kit/joint-65 at 1c167502b: the new part with its neighbors and the packages' tests (gh-52369483069), five faults put back (gh-52369501982), the compositor (gh-52369520374). Nothing is seen to pass yet.
- 2026-12-28T19:33Z The measurement of what our apps hear without the patch (gh-52367916762) did not count: the probe stopped on a fault of its own, a file named as the compositor's socket. It runs again, without the patch and then with it, in gh-52369681142.
- 2026-12-28T19:41Z The compositor's part is seen (gh-52369520374): 579 unit tests and the 39 lines of its two headless steps pass, with nothing unjudged. With the older rule for the period put back, one unit test and one headless line are red, as named beforehand.
  - The renderer's jobs did not build, for a reason that is not the patch: the README's recipe for a proposed patch lists 15 crates and the manifest names 19 since the 65th, so two copies of some met. The recipe takes its list from the manifest now.
  - Started again: the new part with its neighbors (gh-52370930172), five faults (gh-52370940357), what our apps hear before and after (gh-52370950536).
- 2026-12-28T20:14Z Seen with the patch over the pin: with Russian, Greek, Hebrew and Arabic, each of 137 presses (every printing key with Command, with Shift too, with Control) is heard as on an American layout, in a window and in a piece of the shell; 31 to 52 of them were not before. German and French are the same as before there. With Control chosen the four are right too (94 presses); its German and French have no before yet (gh-52370950536).
  - Twelve neighboring parts pass, 589 lines, none unjudged, and every package's tests, 3,428 of 3,435 with 7 skipped (gh-52370930172).
  - The new part had 4 red lines of 40, by the look of it the check's own mistakes: two pressed Control-Shift-K in a field, and two expected AltGr to type a ruble sign in Russian, where it types nothing. Of the faults, four lines did not turn red as named: one Hebrew line, as Shift types Latin capitals there, and the three about AltGr, for the same Control-Shift-K.
  - The check uses Control-J now. It runs again with its five faults (gh-52376716186), and what was missing of the measurement (gh-52376727366).
- 2026-12-28T20:48Z The new part passes, 40 lines, none unjudged, and five faults in the renderer's rule turn red every line named for them (gh-52376716186). With Control chosen, German and French are the same as before too (gh-52376727366).
  - Six lines have not been red yet: what is typed, and Control-A that types nothing in a password, each on three layouts. Two more faults run for them (gh-52382525514). A seventh, AltGr with Control in Russian, could not fail, as AltGr is a plain Alt there, and is taken out.
  - The patch is with the coordinator to read.
- 2026-12-28T20:48Z Kit coordinator: the renderer's patch and the desktop's half read and accepted for the 67th build. Left: the last two faults of the check, and one job on x86_64.
- 2026-12-28T20:49Z The coordinator read the renderer patch, the compositor's half and the documents, and took them for the 67th. The renderer's commit is be26711e, on the pin 6dc0e9b9, for t1118-zoom to put in the next pin; it is not pushed.
  - Running: the last two faults (gh-52382525514) and a job on x86_64 (gh-52382715861).
- 2026-12-28T21:05Z Committed and pushed at the coordinator's word, before the last two jobs are read: df3c5522a on kit/t1797-latin-keys, on the 65th's code. The new part place-keys is red there until the pin holds the renderer's commit be26711e.
- 2026-12-28T21:29Z Handed in: df3c5522a, and the renderer's be26711e. On x86_64 the new part passes, 39 lines, and the switcher's and the lock key's steps, 39 lines (gh-52382715861). The last two faults turn red the six lines named, so each line of the new part has been red once (gh-52382525514).
  - Left for the 67th: one commit on main's head once the 66th is there, with the patch's note as in the pin. The second and third item are ticked when that is on main.
- 2026-12-28T21:29Z Shortcuts by the key's place, on layouts with no Latin letters: accepted for the 67th build of the desktop. All 39 lines of its check were red once with a fault, and pass on both processors.
- 2026-12-28T21:31Z Accepted by the coordinator. One commit on the 67th's pin: e8e7aad471 on kit/t1797-67, with the patch's note as in the pin (91a69c6a, tag pin-2026-12-28g). Two jobs build that pin: gh-52389852369 on x86_64, gh-52389870728 on arm64.
- 2026-12-28T21:59Z The 67th's pin is green with this commit on both processors: on x86_64 the new part and the compositor's two steps, 39 lines each (gh-52389852369); on arm64 the same and 12 neighboring parts, 606 lines (gh-52389870728). None red or unjudged. Ready to be joined.
- 2026-12-28T22:00Z The shortcuts' half is on the tree of the 67th build (e8e7aad471) with the renderer's new pin: 39 lines on each processor, 606 of the neighbors on arm64.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z checked: With a layout without Latin letters, the desktop's own shortcuts and those of our apps work by the key's place, Control-Command-Q included
- 2026-12-29T00:03Z checked: Seen with a Russian and a Greek layout under our compositor
- 2026-12-29T00:03Z Shortcuts by the key's place are on main with the sixty-seventh build (d3b0f05777). The first item, several layouts and the key between them, comes with the sixty-eighth (T2485).
- 2026-12-29T01:43Z Items 2 and 3 are built, accepted and in a joint branch. Nothing is being worked on here: they are ticked once that branch is on main.
- 2026-12-29T01:43Z Correction to the entry before: items 2 and 3 are ticked and on main since 00:03Z, with the 67th build. What is open is the first item, which comes with the 68th (T2485), and is not mine to build.
- 2026-12-29T03:13Z checked: A person can have several layouts and change between them by a key and in the menu bar, which shows the one in force; the locked screen and the sign-in screen offer it too
- 2026-12-29T03:14Z The first item is on main with the desktop's 68th build (T2485: Control-Space, the menu bar's item, the locked screen).
  - The sign-in screen does not offer an account's layouts, by decision: it keeps the computer's layout for everyone, since an account's own would tell something of the person before the password (D421, T1776; settled in T2485).
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-30T05:33Z done

## Result

Several keyboard layouts with a key between them, and shortcuts that go by the key's place on keyboards without Latin letters. On main with the 67th and the 68th build.
