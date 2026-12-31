---
id: T2316
title: Several people: the locked screen shows the others, and the change is one movement
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-31T03:47Z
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
- [x] On main, and off in an image for people until the base's pieces are in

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
- 2026-12-28T16:43Z t2315-between-people: T2398's second round (ef42ac8f3) is merged: 5a8fa88f1, pushed. Types, 21 plain tests and the messages in seven languages are clean.
  - Three hosted jobs run with the compositor built from the branch: the clean round with the pictures (gh-52339661293), and the 15 faults again, as the merge touched the code under most of them (gh-52339673100, gh-52339687249).
- 2026-12-28T16:51Z t2315-between-people: Clean round of 5a8fa88f1 on arm64 (gh-52339661293), with the compositor built from the branch: lock 17, sign-in 32, between 11 lines, 0 failed, 0 unjudged; 37 pictures, the six approved ones with 0 pixels of difference.
  - The head is with kit-coordinator for the 65th build. The 15 faults still run.
- 2026-12-28T16:52Z Kit coordinator: the first part is read and accepted for the 65th build.
- 2026-12-28T16:52Z t2315-between-people: kit-coordinator has accepted the first part at 5a8fa88f1 for the 65th build, as one piece with T2398's ef42ac8f3.
  - Next, when the 64th build is on main (about 17:15Z): merge main once, change the `busy` row of between-people-line.md, and run lock, sign-in and between again on that head. Heads close about 21:00Z.
- 2026-12-28T16:58Z t2315-between-people: All 15 faults were put back on 5a8fa88f1 and each was caught by the line meant for it, in whole rounds (gh-52339673100, gh-52339687249, arm64).
- 2026-12-28T17:23Z t2315-between-people: main with the 64th build is merged in once; the head is ea2720e6a.
  - The battery of the locked screen comes from the power service now (T2223), so the sign-in screen's canvas and the checks sign-in and between follow it.
  - The page of the line says what the program says where another change runs: "Try again in a moment."
  - Running: one round of lock, sign-in and between on this head (gh-52346479015).
- 2026-12-28T17:29Z t2315-between-people: the head for the 65th is 2163780a4. The round on ea2720e6a (gh-52346479015, arm64, with the branch's compositor): lock 18, sign-in 32, between 11, 0 failed, 0 unjudged, the six approved pictures without a different pixel.
  - Only the page of the line changed after it: it says what spec 26, section 18.4 says, and what the program says at `busy`.
  - The 15 faults were caught on 5a8fa88f1 and not run again, as nothing under them changed. x86_64 is left to the joint run.
- 2026-12-28T19:19Z In the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z. The compositor's run of that tree is green on both processors.
- 2026-12-28T19:56Z checked: On main, and off in an image for people until the base's pieces are in
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). The screen between two people, switched off until the base's pieces are in. Left: the last look at the pictures.
- 2026-12-29T23:35Z The base wants to switch the change between two people on in the TEST image (image 31 or 32), once a sleep and a sign-out in between are built there. Read again here: the compositor and the locked screen take those words since the 76th build. Not yet run with both real halves.
- 2026-12-30T04:01Z The owner on T2595, 2026-12-30: with only one person on the computer there is no icon for somebody else at all.
  - So the button (somebodyElse.tsx) is drawn only when the computer has a second person, not wherever the account service can bring somebody forward. To build and check here.
- 2026-12-31T00:26Z Cleared waiting: the owner (lead-coordinator inbox sweep, 2026-12-30): thread noted 'Nothing waits for it' and lock-screen top-right controls are actively reviewed in T2743.
- 2026-12-31T02:06Z The rule for the icon (none with one person on the computer; the owner on T2595) is being built, on kit/t2316-one-person
- 2026-12-31T02:07Z t2316-one-person: started the one-person rule (T2595): no button for somebody else with only one person. Worktree from kit/joint-83.
- 2026-12-31T02:12Z t2316-one-person: the one-account rule was already built under T2743 (kit/t2743-lock-controls, in build 81's line). What was left: the button showed until the accounts were read. Mended on kit/t2316-one-person (69bd3ffdca); hosted runs: the checks, and two with the rule taken out.
- 2026-12-31T02:32Z t2316-one-person: head b7412f4287. Hosted, compositor built from the branch (arm64): between all pass, lock app's unit tests 89/89 (gh-52885276592); with the rule taken out they go red (gh-52885285680), and with 'another account' assumed before the list is read (gh-52885294504). Canvas drawn off screen for one and two people, light and dark, and looked at. Now running: the other parts of the locked and sign-in screens.
- 2026-12-31T02:41Z t2316-one-person: done on kit/t2316-one-person, b7412f4287, for the coordinator to read. The parts lock-screen, lock, sign-in and lock-moves have 0 failures, types and component structure pass (gh-52886690277, arm64).
- 2026-12-31T02:44Z In the 83rd build: no icon for somebody else where the computer has one person (kit/t2316-one-person, b7412f4287)
  - it comes as soon as a second account is there, and goes with it
  - for one who is no administrator it stays, since the administrator is somebody else
  - changed at the join: it stays too where the list of accounts may be incomplete, so that nobody is shut out
  - not seen: a real computer with two people, a screen reader
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686): one person sees no icon for others
