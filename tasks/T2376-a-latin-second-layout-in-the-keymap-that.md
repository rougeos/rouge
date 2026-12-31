---
id: T2376
title: A Latin second layout in the keymap that apps get
status: done
owner: t2395-grid-frame
area: kit
created: 2026-12-28
updated: 2026-12-29T03:19Z
parent: T1796
---

## Goal

With a non-Latin keyboard layout alone, shortcuts do not work in most apps of other makers.

The compositor gives apps a keymap with one layout. With a Russian one, Control-C has no Latin letter for an app to find.

## Done when

- [x] With a non-Latin layout alone chosen, copy, paste and select all answer in a GTK field, a Qt field, Firefox and a terminal, with Control and with Command

## Log

- 2026-12-28T12:13Z Found by T1796's trial (hosted run gh-52289779213, our compositor with a Russian layout alone):
  - GTK 3, GTK 4, Qt 6 and Firefox text fields: Control-A does not select all and Control-C copies nothing. Command does the same, since it is told as Control.
  - Konsole: Control-C types the Cyrillic letter; no interrupt.
  - Chromium: copy, cut and paste work.
  - Kate: not judged.
  - Shift-Insert still pastes.
  - The compositor types with one layout (layout.rs); with a second, Latin group, toolkits have a letter to fall back to (not tried).
  - What others do, from public pages (search summaries, not confirmed by opening them):
  - macOS: non-Latin layouts generally type Latin while Command is held, as an Apple engineer says at developer.apple.com/forums/thread/810390.
  - Linux: the fault is reported against several toolkits where only the non-Latin layout is loaded; desktops commonly keep a US layout as a second group (from memory, not checked).
- 2026-12-28T21:57Z assigned: t2395-grid-frame
- 2026-12-28T21:57Z Taken up next by the agent of T1797's shortcuts, together with several layouts (T2485): both decide what is in the keymap that apps get.
- 2026-12-28T21:58Z started
- 2026-12-28T21:58Z Read first: apps have no keymap of their own. There is one for the seat, and a change of it goes to every program that has a keyboard. So the person's other layouts are not to be in it.
  - Proposed to the agent of several layouts (T2485): a switch is a new keymap with the layout in force alone as its first group, and the American layout as a second group that nobody types with, only where the first has no Latin letters.
  - Tried now, before anything is built: T1796's trial again, with that second group given by the seat's own setting, for Russian and Greek.
- 2026-12-28T22:07Z Agreed with the agent of several layouts: the keymap holds the layout in force alone, and the American layout as a second group only where that one has no Latin letters. The first is theirs, the second ours, both made in one function of the compositor.
  - The trial of the second group on other makers' programs is gh-52394284950. How long a switch of keymap takes in each toolkit is measured in the job after it.
- 2026-12-28T22:22Z The trial of a second, American group (gh-52394284950), nine programs in Russian and five in Greek, none left out: it is enough for all but one.
  - GTK 3, GTK 4, Qt 6, Firefox, Chromium and Kate: select all, copy, cut and paste work with Control, and what is typed stays Russian or Greek.
  - Konsole and Xfce's terminal do as with the American layout: Control-C interrupts, Control-Shift-C and Control-Shift-V copy and paste.
  - foot: Control-C interrupts as it should, but Control-Shift-C interrupts too where it copies with the American layout, and Control-Shift-V types a control character.
  - Tried next, for foot: the American layout as the first group and the person's as the second, which is typed with (gh-52398214474).
  - Command was not tried yet: other makers' apps are told it as Control.
- 2026-12-28T22:22Z gh-52398214474 was stopped: it hooked into a line that the trial's branch does not have. The same trial, repaired: gh-52398262605.
- 2026-12-28T22:29Z Started beside the trial: how long GTK, Qt, Firefox and Chromium take to read a new keymap, and whether a key pressed right after a switch is typed in the new layout (gh-52399328203).
- 2026-12-28T22:39Z The order of the groups is settled by a trial (gh-52398262605): the American layout first, the person's second and locked. All nine programs then do as with the American layout, in Russian, foot too, and what is typed stays Russian.
  - With the person's layout first, foot's keys for copying interrupted the running program.
  - Now built in the compositor, on the 67th's joint tree: only a layout without Latin letters gets the second group.
- 2026-12-28T22:39Z Decided: a layout without Latin letters gets the American one as a first group, and the person's own as the second, which is the one in force.
  - In the trial with Russian, nine programs of other makers then copied, cut and pasted by their shortcuts, and the terminals interrupted with Control-C. The other order interrupted the running program in one terminal on a copy.
  - Not tried yet: Greek, Hebrew, the Command key and X11 programs.
- 2026-12-28T22:43Z started
- 2026-12-28T23:21Z First round on dc581cdea2, before the merge of kit/joint-68: the compositor's steps 182 pass and three faults seen red in them (gh-52401758287), but its unit tests did not compile, a slip in the test; our own apps 657 pass (gh-52401780925).
  - Other makers' programs with Russian, Greek and Hebrew: copy, cut and select all right, with Control and with Command. Paste in GTK 3 and Firefox, and Kate, are not judged: the trial's probe offered no text type that they take (gh-52401805057, gh-52401827726).
  - kit/joint-68 merged (612d6b0461); all of it goes again.
- 2026-12-28T23:21Z Correction to the entry before: two faults were seen red in the steps (the group not locked; such a layout alone). The third, one stray Latin letter, is only in the unit tests, which did not compile, so it is not seen yet.
  - And Xfce's terminal gave an empty copy; whether it does with American too goes in the second round.
- 2026-12-28T23:57Z Second round, on 612d6b0461 with kit/joint-68: other makers' programs are right with Control and with Command (gh-52407368271, gh-52407393965): nine in Russian, four in Greek and in Hebrew, three as X11 programs; with the Russian layout alone the same programs copy nothing. Xfce's copy was not judged (empty with American too). Our own apps: 240 pass (gh-52407343953).
  - The unit test, compiled for the first time, found a real fault: Germany's Russian layout had two letters in each other's place after the American one. It now comes after Germany's American one (28c11ae6a7).
  - And 23 of the 230 layouts leave keys empty; those now type the American character (gh-52412224179).
  - Compiling a layout takes 2 ms, one without Latin letters 4 ms.
  - Going: gh-52412713783 on arm64 with four faults, and the same without them on x86_64.
- 2026-12-29T00:12Z Handed in at 28c11ae6a7 on kit/joint-68 (942c0086d9). Green on that head on both processors: 650 unit tests and 232 lines of eight steps each, none unjudged; four faults seen red (gh-52412713783, gh-52412761261).
  - Not tried: X11 programs with Command, Electron with a Russian layout, a real keyboard.
- 2026-12-29T00:19Z In the 68th joint tree.
- 2026-12-29T01:59Z blocked: Its last item is in the desktop's 68th build and is ticked when that is on main.
- 2026-12-29T03:13Z checked: With a non-Latin layout alone chosen, copy, paste and select all answer in a GTK field, a Qt field, Firefox and a terminal, with Control and with Command
- 2026-12-29T03:13Z On main with the desktop's 68th build (fbf812412d). Nothing is left here.
- 2026-12-29T03:19Z done

## Result

Copy, cut, paste and select all work by the key's place in other makers' programs on Russian, Greek, Hebrew and other layouts without Latin letters.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
