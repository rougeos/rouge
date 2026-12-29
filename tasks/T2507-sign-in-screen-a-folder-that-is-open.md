---
id: T2507
title: Sign-in screen: a folder that is open with no desktop to bring back, and too little memory for a second person
status: done
owner: t2315-between-people
area: kit
created: 2026-12-29
updated: 2026-12-29T06:03Z
parent: T1939
---

## Goal

The base's coordinator told of three things for the change between two people (T1940), on 2026-12-29. They wait for the base's half, which is switched off in every image for now.

- **A new state in the list, `open`:** the person's folder is open, and there is no desktop of theirs that could be brought back, after three crashes for example. That person signs in with their password, as one with the state `inactive` does. Only `active` means that Return without a password brings the desktop.
- **Too little memory:** a sign-in beside somebody who has a desktop needs 1.5 GiB of free memory. With less it is refused with `unavailable`, `memory`, before the password is looked at. A computer with 2 GB never gets a second person beside the first. The number is a first limit; the sentence is ours.
- **The permission file:** without the switch it is still what opens a desktop after a sign-in. So the compositor's reader of it stays until no image is left without the switch, not only until the base's half is on main.

## Done when

- [x] The sign-in screen takes the state open in the list: that person signs in with their password, and Return alone does nothing for them
- [x] A sign-in refused for too little memory says so in one plain sentence, in every language, and names nobody's app
- [x] The reader of the permission file stays until no image is without the switch, and the page of the line says so

## Log

- 2026-12-29T01:24Z Agreed with the base's coordinator (#17805): any state that the screen does not know reads as "with a password". That is a rule of the list, so that a later state needs no new screen first.
  - Both sides do it today, by reading the code: only the word active gives the short way (greet.rs in the compositor, lockLine.ts in the drawing program). No test holds it yet; one on each side comes with this task, and the rule goes on the line's page.
- 2026-12-29T01:58Z started
- 2026-12-29T02:01Z kit/t2507-open-folder at 738bc7b569, on top of T2499's branch. Jobs: gh-52429761937 (compositor, with 2 planted faults), gh-52429776292 (the program, with 1).
  - The rule for the list: only active brings a desktop with Return alone; open and any unknown word ask for the password. Both sides did that already. Each has a test now, and the line's page says it.
  - Too little memory: "There is not enough memory until someone signs out or closes apps." The line under the field does not wrap, so the two sentences of the design page were too long for it. Seven translations, as drafts.
  - With nobody signed in the sentence stays "There is not enough memory to open the desktop.": nobody could make room.
  - The permission file: the page now says that its reader stays until no image has the change between people switched off.
- 2026-12-29T02:15Z checked: A sign-in refused for too little memory says so in one plain sentence, in every language, and names nobody's app
- 2026-12-29T02:15Z checked: The reader of the permission file stays until no image is without the switch, and the page of the line says so
- 2026-12-29T02:15Z The program is green on 738bc7b569 (gh-52429776292, arm64): types, 58 tests of the app, the parts sign-in and between 44 of 44, and the planted fault (any state but inactive counts as signed in) is caught by a test of the line and by the real program.
  - The memory sentence is one line in all eight languages: 266 to 475 points wide, the longest is Spanish. Looked at in English and Spanish.
  - Open: the compositor's job, gh-52429761937.
- 2026-12-29T02:20Z checked: The sign-in screen takes the state open in the list: that person signs in with their password, and Return alone does nothing for them
- 2026-12-29T02:20Z Handed in for the 69th: kit/t2507-open-folder, head 738bc7b569, on top of T2499's head 892fde4928. It merges clean into the joint head 94d2b752d9.
  - The compositor is green (gh-52429761937, arm64): 670 unit tests, clippy both ways, the steps greeter, between_people and lock_line with 317 passes on pixman and 41 on gles, none red.
  - Planted: any state but inactive counts as signed in. The unit test and the step both catch it.
  - Planted: a field only for the states that are known. The unit test catches it; the step does not, as others in its list are inactive.
  - Not shown: a real service that says open, or refuses for memory. The base's half is switched off in every image.
- 2026-12-29T02:33Z Read whole by the coordinator, right (branch head 738bc7b569). For the desktop's 69th build.
- 2026-12-29T04:16Z In the desktop's 69th build (d32511554a on its joint branch). Nothing is left to do here but its landing.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:03Z done

## Result

The sign-in screen takes a folder that is open with no desktop, and says plainly when memory is short. On main in 74d797e860.
