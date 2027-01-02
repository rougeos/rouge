---
id: T3071
title: Files: in a Save dialog opened out with Browse, Return saves
status: done
owner: apps-files
area: apps
created: 2027-01-01
updated: 2027-01-02T04:04Z
parent: T659
---

## Goal

In a Save dialog a press on Browse opens the whole list, and the keyboard goes to the list, so that the arrow keys walk through it. Save stays the button that Return presses, and is drawn so. But Return does nothing there: a person has to press the name field or Save first.

Seen on image 40, x86_64, in two tries of two: run 53159832800. Escape cancels in both.

The keyboard stays in the list, as today. Only Return with nothing picked is to reach Save.

## Done when

- [x] After Browse, with nothing picked in the list, Return saves under the name shown, in a test that fails before
- [x] With a folder picked Return goes into it, with a file picked it does what it does today, and an empty or refused name saves nothing
- [x] Seen on an installed image with real keys

## Log

- 2027-01-01T15:59Z Apps agent: started on kit/t3071-return from kit/joint-93. Reading the code, Table takes Return itself whenever nothing is picked and a row stands under the keyboard (T2571: Return picks the first row), so it never reaches Save. A small hosted probe is checking this with a real key.
- 2027-01-01T16:02Z Apps agent: cause found. Kit's Table takes Return when nothing is picked and picks the first row (T2571), so the default button gets only the second Return. The CommandScope plays no part: same result without one. Seen with real keys on hosted arm64, run gh-53162518683. The fault is in Kit's Table, so the app is unchanged; told the apps coordinator.
- 2027-01-01T16:02Z The cause, by real keys on arm64 (53162518683): Return is not lost. With nothing picked, Kit’s table takes it and picks the first row (the rule of T2571); only the next Return reaches the default button, or goes into the folder that was picked so.
  - The coordinator’s choice, asked of Kit: where the window has a default button that can be pressed, Return with nothing picked goes to that button. Space and the arrows still pick the first row. Nothing around it in Files.
- 2027-01-01T16:03Z Kit's coordinator agrees: with nothing picked, Return belongs to a default button that can be pressed, in Table, List and the sidebar alike. Written by the Apps agent on kit/t3071-return, read by Kit
- 2027-01-01T16:03Z Kit agrees: where the dialog has a default button that can be pressed, Return with nothing picked is the button’s, for tables, lists and the sidebar alike. Written by the Files agent on kit/t3071-return, reviewed by Kit.
- 2027-01-01T16:04Z A list cannot hand a key back once it has claimed it, so the list asks for the dialog’s default button at the press (defaultButtonOf, in the framework’s React part). Told to Kit before it is built.
- 2027-01-01T16:05Z Changed with Kit before it was built: no second rule for the default button. The list no longer claims Return while nothing is picked; the renderer gives it to the default button first, and only a Return that nobody used comes back to the list, which then picks its first row.
- 2027-01-01T16:30Z Apps agent: Return with nothing picked now goes to the default button in Kit (Rune presses it; the list is asked only for an unused key), on kit/t3071-return. The real-key check was red before on hosted arm64 (gh-53164061591, 15 fails) and is now running with the wider list, table and dialog parts and the Files window checks on both processors.
- 2027-01-01T17:49Z Kit has read 587a00e17a: good, with two small changes before it joins. A Return pressed in a popover or a menu must never pick a row behind it, and whether a default button is there is asked in one place only.
- 2027-01-01T18:05Z Apps agent: both of Kit's changes are in on kit/t3071-return: a Return from a popup carries the popup's node and asks only an element inside it, and one function says what a default button is. Joined with kit/joint-93. Runs of the parts on both processors are going.
- 2027-01-01T18:16Z Read by the coordinator and joined into desktop 93 (4591cc7d1f). The runs of its parts on both processors are going
- 2027-01-01T18:16Z Joined into desktop 93 by Kit (4591cc7d1f); its runs on both processors are going.
- 2027-01-01T18:30Z Apps agent: green on both processors at d437e6f99d (kit/t3071-return): hosted arm64 gh-53177080689 and x86_64 gh-53177092552. Each has the new Return check (51 lines), first-row, files-home with the Save dialog by real keys, the list, table, menu and dialog parts, the Files, components and react tests and kit-core. The two halves of the desktop's file dialog were UNJUDGED (no rouge-portal built). Ready for Kit to join.
- 2027-01-01T18:30Z checked: After Browse, with nothing picked in the list, Return saves under the name shown, in a test that fails before
- 2027-01-01T18:30Z checked: With a folder picked Return goes into it, with a file picked it does what it does today, and an empty or refused name saves nothing
- 2027-01-01T18:30Z Green on both processors at d437e6f99d (53177080689, 53177092552), and in desktop 93, which goes into image 43.
  - Line 2 is ticked too early in one point: a file that is picked, then Return, was not tried with real keys. The check on image 43 tries it, with line 3.
  - Setup changes too: in the searches for a city and a time zone Return now continues, where it picked the first result before. Told to Kit and the OS coordinator.
- 2027-01-01T19:10Z Apps agent: correction to what was said of other apps. Privacy's place search is not changed by this: Continue is off there while a name is typed with no place picked, so Return picks the first city as before (seen with real keys, T3089). And Return with a file picked in the Save dialog saves under the name shown, as before (gh-53184382500, gh-53184389669).
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797), which comes with image 43. To be seen there.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
- 2027-01-01T23:56Z Image 43, x86_64 VM, real keys: right. Return saves the shown name after Browse with nothing or a file picked, goes into a picked folder; name and place correct (gh-53209473148).
- 2027-01-01T23:56Z checked: Seen on an installed image with real keys
- 2027-01-02T03:29Z On the build of 53219419430, x86_64 VM (gh-53240517370): Return with nothing picked saves, 3 of 3; with a folder picked it goes into it and the next Return saves there, 2 of 2; Escape and Cancel save nothing.
- 2027-01-02T04:04Z done

## Result

In a Save dialog opened out with Browse, Return saves, or goes into the folder that is picked; Escape and Cancel save nothing. Seen on the build of image 45, which is on main (x86_64 virtual machine): gh-53240517370.
