---
id: T2316
title: Several people: the locked screen shows the others, and the change is one movement
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-28T15:49Z
waiting: the owner
parent: T1939
preview: canvas kit/t2316-somebody-else: Somebody else can come; Nobody picked it: no field; Somebody else is asked for; The change came to nothing: no answer
---

## Goal

Piece 6 of [several-people.md](desktop/compositor/docs/proposals/several-people.md), section 13. It builds on the program that draws the locked screen (T2218).

The others' pictures stand on the locked screen, the color changes with the person who is picked, and a new picture is there before the change. The words are those of section 2.

In an image for people the others' pictures stay switched off until the base's pieces 7 and 8 are in.

## Thread

- 2026-12-28T15:25Z agent, iteration 1: the locked screen has a way to somebody else: a round button beside the bar, and the sentences around it
  - look at the button at the top right (it is named "Sign In as Someone Else"), at rest and dimmed while somebody is being fetched. The others' pictures take its place later
  - and at the screen that comes back without anybody having picked it: no field, and "Click or press Escape to enter your password."
  - why Escape: on that screen the keys may still be the rest of somebody else's password, so letters, digits and Return do nothing there. Escape is in no password. A click anywhere does the same
  - in no image yet: the button shows only once the system can bring another person forward
  - your turn: yes, or what to change in the button's look, its name or the sentence. Nothing waits for it

## Done when

- [ ] The pictures match the approved look
- [x] With the clock an hour further on while a desktop was behind, its first picture has the right time; seen red once
- [ ] On main, and off in an image for people until the base's pieces are in

## Log

- 2026-12-28T15:16Z assigned: t2315-between-people
- 2026-12-28T15:16Z The first part begins: on a person's own locked screen that nobody picked, the clock and the sentences without a field, and one button for somebody else.
  - It is built on T2398's sign-in screen, which changes the same program, for the 65th build. The names and pictures of the others come later, with the base's list.
- 2026-12-28T15:19Z The plan of the first part is with the Kit coordinator. Nothing is built yet: it waits for T2398's sign-in screen to be proven.
  - A screen that nobody picked has no field, and says how it comes. The sentences of a change stand in the line under the field's place, where a screen reader hears them.
  - The button for somebody else stands where the others' pictures will be, only where the account service offers it.
  - Asked: whether its look and the new sentence go to the owner in a design round first, and whether T2219's Tab reaches it.
- 2026-12-28T15:23Z started
- 2026-12-28T15:23Z The first part is written on kit/t2316-somebody-else, 030b2ac29, on top of T2398's sign-in screen as it is now. Seven new texts, in the seven languages as drafts.
  - A screen that nobody picked says after one second how its field comes. Not at once: a screen that was picked has no field either until its first picture is seen.
  - Run on the Mac: types, the line's tests, the rules of components and colors, the translations' check. All pass. Pictures are being made in a hosted job: gh-52325199417.
  - T2219 writes the list of what Tab reaches; the button gets its line there. Until then only the pointer reaches it.
- 2026-12-28T15:25Z preview: canvas kit/t2316-somebody-else: Somebody else can come; Nobody picked it: no field; Somebody else is asked for; The change came to nothing: no answer
- 2026-12-28T15:33Z The program's own check is written (part `between`, head a5e1417fe): the real program under our compositor, with a stand-in for the account service.
  - Its first whole run, gh-52326049145: 8 lines pass, 2 fail. Both failures were wrong expectations of the check. The quiet note is spoken too, and a screen that was brought back keeps its reason when Escape brings the field, as the compositor's page says.
  - The first picture after an hour behind another session has the right time.
  - New: the button shows its name while the pointer rests on it.
  - Fourteen faults run in gh-52326993315 and gh-52327004898. The name's fault, and the checks of the locked screen and the sign-in screen, run in gh-52327124663.
- 2026-12-28T15:39Z T2398's sign-in screen is proven at 7117a8772 and is merged here, without a conflict: add8f636c. Types and the plain tests pass.
  - Two outside readings of T2398 run still, so one more round may touch the same files. The checks of this head run once the fault jobs have been read.
- 2026-12-28T15:44Z The faults: 14 of 15 are caught, each by the line meant for it (gh-52326993315, gh-52327004898, gh-52327124663), with the clean part green before them.
  - `no_button` turned its line red, but the check then broke off as there was nothing to press, so that round does not count. The check ends by itself there now; it runs again in gh-52328962953.
  - The checks of the locked screen and the sign-in screen, with this part and the comparison with the approved design, run on the merged head in gh-52328205887.
- 2026-12-28T15:48Z Looked at T2398's second outside reading, point 6: this branch has the first part (no field where the compositor says so, and the words of a change, on both screens).
  - The second part, no field while everybody is being signed out also during a check, goes against the compositor's own rule for a sign-in that runs. Said to the Kit coordinator, who decides.
- 2026-12-28T15:49Z All 15 faults are caught, each by the line meant for it, with the clean part green before them; the last, `no_button`, in gh-52328962953.
  - On the head merged with T2398's 7117a8772: the locked screen 17 lines, the sign-in screen 22, this part 11, none failed (gh-52328205887). The locked screen against the approved design: 0 pixels differ in six pictures, the bar's corner left out (gh-52329159501). All on arm64.
  - The two pages are up to date. It waits for T2398's round of repairs, which touches the same files; then one clean round again and the hand-over.
- 2026-12-28T15:49Z checked: With the clock an hour further on while a desktop was behind, its first picture has the right time; seen red once
