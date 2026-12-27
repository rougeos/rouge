---
id: T2113
title: The "can't start" screen: the login service writes the same line 256 times for each question
status: done
owner: t1540-cannot-start
area: os
created: 2026-12-27
updated: 2026-12-27T18:37Z
parent: T1540
---

## Goal

On the test PC 34,304 of the 40,484 lines of one start's journal are the same one: "Parsed PE file … rouge-cannot-start.efi is not a UKI". They push the useful lines out.

The cause: systemd reads every file in EFI/Linux as a possible start file. It tries up to 256 profiles of a file, and goes on to the next one also when the file is not of that kind at all. So each time a program asks the login service for all its properties, 256 lines are written.

Our screen has the section `.osrel` and not `.linux`; systemd's check wants both.

- The screen's program carries a small `.linux` section, so that one reading ends after one try, if nothing else then takes it for a system to start.
- That systemd goes on after "not a UKI" goes on the list of what its project should have. Nobody reports it without the owner's word.

## Done when

- [x] On an image the line is not written at all, over a start, a sign-in and an update
- [x] The screen still comes when no version starts, and only then: the tests of T1540 are green, and bootctl, bootc and rouge-update count the same versions as before
- [x] A computer that has the old file gets the new one with an update, once

## Log

- 2026-12-27T15:31Z started
- 2026-12-27T15:43Z Checked before the change: systemd-boot reads only .osrel, so its list and choice do not change; bootc looks in EFI/Linux/bootc only; rouge-update counts from loader/entries. bootctl and the login service now list the screen as a unified kernel entry (it was already in the loader's own list), after bootc's, never the default while a version has a try left.
  - With bootctl 259 in a Linux machine: 256 lines without the section, none with it.
  - The screen is not part of an ESP boot bundle (those are hardware variants'), so no line in os/files/update/steps.
  - Pushed base/screen-quiet; updates and tamper-2 in run 52132095496.
- 2026-12-27T16:46Z Run 52132095496 (updates and tamper-2): green. G1 reads no 'not a UKI' line after the updates and after a start with a sign-in, lists the screen once and never as the default, and an older screen file is replaced by one start; C1 to C7 and G4 to G7 pass.
  - The same G1 against main's image (run 52138046091) is red with 1792 such lines.
  - Branch base/screen-quiet; the full run waits for the coordinator's word.
- 2026-12-27T16:46Z checked: On an image the line is not written at all, over a start, a sign-in and an update
- 2026-12-27T16:46Z checked: The screen still comes when no version starts, and only then: the tests of T1540 are green, and bootctl, bootc and rouge-update count the same versions as before
- 2026-12-27T16:46Z checked: A computer that has the old file gets the new one with an update, once
- 2026-12-27T16:46Z Waits for the thirteenth joint branch (run 52138384319). The page now says a restart's choice of entries includes the screen.
- 2026-12-27T17:52Z blocked: Built and accepted; waits for the thirteenth joint branch (run 52138384319) to land.
- 2026-12-27T18:37Z done

## Result

Lands with the thirteenth joint branch. Its full run, 52138384319, is green: 63 jobs, 407 tests, 402 passed and 5 that only record.
