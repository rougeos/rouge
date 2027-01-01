---
id: T3044
title: Terminal: with no environment left, say how to add one
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:09Z
parent: T3041
---

## Goal

When an account has no development environment, Terminal says “No development environments found.” and sends the person to Settings, Account, to check that Developer Mode is on. Read in the code, 2027-01-01.

That is the wrong cause when Developer Mode is on and the last environment was removed. Terminal is then to say that an environment is needed, and to lead to Settings, Environments, where one can be added. With Developer Mode off, or for a person who may not turn it on, today’s words stay.

It joins with the words for downloads that wait for the owner (T2987).

## Done when

- [x] With Developer Mode on and no environment, Terminal leads to the place where one is added
- [x] With Developer Mode off, and without an administrator account, the words are those of today
- [x] Seen on an installed image

## Log

- 2027-01-01T12:04Z blocked: Terminal cannot tell whether Developer Mode is on: its one call, List, answers the same either way, and it has no other source. Needs the system to say it (a field in List's reply), or other words. Nothing changed yet.
- 2027-01-01T12:04Z Terminal cannot know today whether Developer Mode is on: the system’s answer is the same either way. Asked of OS: T3047.
  - The words are ready: “No development environments found.” and “Add one in Settings → Environments.”
- 2027-01-01T12:05Z Coordinator chose a dev_mode field in List's reply, to be asked of OS. Terminal waits for it. Words agreed: 'No development environments found.' / 'Add one in Settings → Environments.', no button.
- 2027-01-01T12:05Z OS makes its part for image 41: the list says whether Developer Mode is on, and leaves it out where that is not known (T3047). Kit’s reader follows the same day, then Terminal can use it.
- 2027-01-01T12:24Z The system's half is accepted for image 41: the list of environments says whether Developer Mode is on, and leaves it out where that is not known (T3047). Kit hands it on in desktop 92; then Terminal's half is built.
- 2027-01-01T12:27Z started: Kit's half is on a branch (T3047), so Terminal's half is being built on it, for desktop 92. It shows itself from image 41 on, as older systems do not say whether Developer Mode is on.
- 2027-01-01T12:37Z Built: kit/t3044-no-environment at 240e778bca, on T3047's head.
  - Terminal tests 84 of 84 here and on hosted arm64 (53138600743) and x86_64 (53138615008); types clean.
  - Merges with kit/t2987-offline with two small conflicts, both keeping both sides; with that, 108 tests pass.
  - Not seen on an installed image.
- 2027-01-01T12:37Z Read, looked at and accepted by the coordinator: kit/t3044-no-environment, 240e778bca, for desktop 92. 84 of 84 tests on both processors (53138600743, 53138615008).
  - With Developer Mode on and no environment: “No development environments found.” and “Add one in Settings → Environments.” Otherwise today’s words.
  - Coming back from Settings, the new environment is there, with Start and Open Shell, without a press on Refresh.
  - Left: seen on an installed image, from image 41 with desktop 92 on.
- 2027-01-01T12:37Z checked: With Developer Mode on and no environment, Terminal leads to the place where one is added
- 2027-01-01T12:37Z checked: With Developer Mode off, and without an administrator account, the words are those of today
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760), in image 42. Left: seen on an installed image.
- 2027-01-01T17:46Z Image 42, x86_64 hosted (run 53173215669): with Developer Mode on and the last environment removed Terminal says 'No development environments found. Add one in Settings → Environments.'; with it off, today's words. A non-administrator account reads today's words (run 53171716428). Right.
- 2027-01-01T17:46Z checked: Seen on an installed image
- 2027-01-01T18:09Z done

## Result

With Developer Mode on and no environment, Terminal leads to the place where one is added. With it off, and without an administrator’s account, the words are as before. Seen on an installed image 42, x86_64.
