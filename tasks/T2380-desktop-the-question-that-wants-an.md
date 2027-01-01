---
id: T2380
title: Desktop: the question that wants an administrator's password
status: in-progress
owner: t2380-look
area: kit
created: 2026-12-28
updated: 2026-12-31T10:35Z
waiting: the owner
parent: T878
preview: canvas kit/t2380-look: Desktop/Administrator’s Question/A restart; Desktop/Administrator’s Question/Incorrect password; Desktop/Administrator’s Question/Several administrators; Desktop/Administrator’s Question/A shutdown, with many signed in; Desktop/Administrator’s Question/Another person's network; Desktop/Administrator’s Question/One's own app data; Desktop/Administrator’s Question/Too many attempts
---

## Goal

Some things need an administrator: a restart while somebody else is signed in, forgetting another person's Wi-Fi network or Bluetooth device, or showing one's own app data.

The desktop asks for it. An administrator types their password at the screen, the account service checks it, and the program that asked hears yes or no.

The lines between the compositor and the account service are agreed with the base system (T878). This is the desktop's half: the look, with the owner, and the compositor's part.

It is built after the change between two people (T2315), on the same connection. Until then a restart with somebody else signed in stays a notice with one button (T2200).

## Choice

Is the question that asks for an administrator's password right?

It comes when something needs an administrator: a restart while somebody else is signed in, forgetting another person's network or device, or showing app data. Open Preview on this task shows it, with a wrong password, too many attempts and several administrators.

It is on main already, and shows on no computer yet, so any change is still easy.

1. It is right
2. Change something: I write it in the thread

Lean: 1

## Answer

- 2026-12-31T09:47Z option 2: Change something: I write it in the thread

## Thread

- 2026-12-31T09:47Z owner: Yes. But let's make sure it's a dialog on the window transluscent material. Show me with a wallpaper.
  - For the error state, we already have a standard tooltip, use that.
  - For too many attempts, I don't think we need the second line (1 more admin..).
- 2026-12-31T09:48Z agent, state: Read, all three. A new version is being made, over a wallpaper.
- 2026-12-31T10:35Z agent, iteration 1: The question is now a dialog on the translucent window material, shown over a wallpaper with windows behind it. Errors are in the standard tooltip under the field.
  - Look at "A restart", "Incorrect password" and "Too many attempts", in light and dark.
  - At too many attempts the line about more administrators is gone, as you asked. In the other states it still shows where there is more than one.
  - One rare error is three lines long (not enough memory to check the password); its tooltip covers part of Cancel while it shows. I would shorten that text.
  - Your turn: yes, or what to change?

## Done when

- [ ] The owner has seen the question for a restart, a forgotten network and an app's data, and said that the look is right
- [x] Built in the compositor against a stand-in for the account service: every answer and every ending of the agreed lines, each seen red once
- [ ] No program of the desktop and no app gets a letter of the password, and none can answer or draw over the question
- [ ] Tried on an image with the real account service

## Log

- 2026-12-28T22:32Z assigned: t1922-typing-build
- 2026-12-28T22:36Z started: Planning. The lines with the account service are final. The plan went to kit-coordinator by message: who draws and who reads the keys, every way it can end, the limits, the stand-in, five pieces. No code yet.
- 2026-12-28T22:37Z The plan is accepted by the coordinator; five pieces, for the 68th build at the earliest.
  - The compositor alone reads the password, as at the lock, and the lock's program draws the question. No new program, and no app and no program of the desktop hears a letter.
  - Until the last piece the account service is told that the desktop does not know the question yet, so each piece can land alone.
- 2026-12-28T22:47Z The plan is accepted. Piece 1 is on kit/t2380-words 327badeec6: the words of the question and what follows from each, nothing shown yet, and the service still told version 1.
  - gh-52401736424: unit tests, clippy, four steps.
  - gh-52401760309: ten faults put back, each to be seen red.
  - Both run now.
- 2026-12-28T22:58Z Piece 1 on hosted machines: 634 unit tests and both clippy runs green; the step `administrator` stopped at its own lock order, which lacked the press on the menu. Repaired (64ca07d666), both jobs run again: gh-52403912716, gh-52403924319. Piece 2 compiles on a hosted machine now (gh-52403224573).
- 2026-12-28T23:17Z Piece 1 (the words, \`kit/t2380-words\` de4d90562a): green, 634 unit tests, both clippy runs, the steps administrator, between_people, greeter and lock_password (gh-52403912716), and each of its ten faults is seen (gh-52403924319).
  - The lock's other steps run on it alone now (gh-52406142205). Then it is handed in.
  - Pieces 2 and 3 (what is typed, and the question over the desktop) and the first draft of piece 4 (its drawing) are on \`kit/t2380-keys\`, and their first whole runs are going.
  - Found while drawing: the compositor looked for the question's surface under a name that the real program does not have. Repaired, and the stand-in in the step now has the real name.
- 2026-12-28T23:29Z Piece 1, the words, is handed in: `kit/t2380-words` a9c33015ce.
  - The lock's other steps found one red, in `lock_check`: it sent an answer of 300 bytes as too long, and a line may have 8 KiB now. The check sends more than that (gh-52407528566, green; red with the limit raised).
  - Pieces 2 to 4 are written, on `kit/t2380-keys`. The drawing's 13 faults are all seen (gh-52408082491). The step for the question on the screen was red in one line, by its own fault, and runs again with 20 faults.
- 2026-12-28T23:31Z The words between the compositor and the account service are read by the coordinator and in the 68th's joint tree. Nothing can show a question yet; one that comes is declined.
- 2026-12-28T23:54Z Pieces 2 and 3 (`kit/t2380-keys`) are joined with the desktop's 68th, and not handed in yet.
  - 650 unit tests, both clippy runs and 25 steps of the headless check are green on arm64 (gh-52409686878, gh-52409707656).
  - The checks with the real program and 21 faults put back are running; both outside readings are under way.
- 2026-12-29T00:47Z Pieces 2, 3 and 4 are read by the coordinator, and changed after the reading. The head is `kit/t2380-keys` dd51077817, with the 68th's joint tree merged. It is not handed in yet.
  - After a question that ended by itself, keys are nobody's until none was pressed for 0.7 s, or until a press of the pointer.
  - One that comes while an answer is still owed, or with no place for a password, is declined.
  - The first run of that found a unit test that did not compile. It is mended, and the step runs again on both processors (gh-52419319462, gh-52419337369).
  - With the real program, all ten faults put back are seen (gh-52416762302).
  - One line of the lock's part was red once on x86_64: a display that comes at the program's start (gh-52415229263). It runs three times more there (gh-52417942415).
- 2026-12-29T01:25Z Pieces 2, 3 and 4 are handed in on `kit/t2380-keys` 140006cbf1, green on both processors. What ran:
  - | What | arm64 | x86_64 |
  - | --- | --- | --- |
  - | 652 unit tests, clippy twice, 11 steps (dd51077817) | gh-52419319462 | gh-52419337369 |
  - | 14 more steps | gh-52416605064 (e41a683463) | gh-52421235064 |
  - | With the real program: parts question, between, sign-in | gh-52421201436 | gh-52417955993 (46ed745d5b) |
  - | With the real program: part lock | gh-52421201436 | gh-52421180343, three times |
  - | Types, the program's tests, pictures in English and German | gh-52421249741 | not run |
  - All 33 faults of the compositor and all 10 of the program are seen.
  - The 68th's joint tree, which has the layouts at the lock (T2485) now, had 18 conflicts with it. They are resolved in 850e1eb534.
  - A question has the account's own layout, and no other is chosen while it stands.
  - The merged head runs again on arm64: gh-52424936504, gh-52424957699, gh-52424979062, gh-52425000877.
- 2026-12-29T01:41Z The merged head `kit/t2380-keys` 0688420495 is ready to join. On arm64, at 850e1eb534:
  - 662 unit tests, clippy twice and 12 steps are green (gh-52424936504), and so are 14 more steps (gh-52425000877).
  - With the real program the parts question, between and sign-in are green (gh-52424957699).
  - In the part lock one line was red, `lock.the-microphones-sign-is-in-the-bar`. It is known from another branch's run too, and is repaired in `kit/T110-pictures`.
  - Five faults put back on the merged head are all seen (gh-52425053756).
  - Next is the layouts at the question's field.
- 2026-12-29T01:42Z Pieces 2, 3 and 4 are read by the coordinator, with the merge of the lock's keyboard layouts, and joined into the desktop's 68th build (branch head 0688420495).
  - The check of the fourteen steps and the five faults on the merged head are green on arm64; x86_64 runs with the whole joint tree.
  - Left: a picture of the screen without the question (piece 5), and the layouts at the question's field.
- 2026-12-29T01:47Z Both halves have run together for the first time, the account service's and the compositor's at 140006cbf1: all 15 steps pass, and no fault was found in this half. Not on an image yet. The desktop says that it can do it only once the service's half is on main.
- 2026-12-29T01:58Z Pieces 2, 3 and 4 are in the 68th's joint tree (`kit/joint-68` 5bcc2b3a99).
  - The part lock is green three times on arm64 on the merged head, 0688420495 (gh-52426579505).
  - The layouts at the question's field are on `kit/t2380-layouts` 25a387a2e4, for the 69th:
  - A person with several keyboard layouts reads in the question which one is on, and Control-Space goes to the next. They are those of the person in front, whoever's password is wanted.
  - Types, the program's tests and the pictures are green (gh-52427417273), and so are 666 unit tests, clippy twice and 11 steps (gh-52427399515).
  - The step `question_stands` stopped there on the test's own lock key, which is another key on the French layout. It is mended and runs again: gh-52429307068, x86_64 gh-52429318861, faults gh-52429331268.
  - Last comes the word to the account service that questions are drawn.
- 2026-12-29T02:16Z The layouts at the question's field are handed in for the 69th: `kit/t2380-layouts` 3a2f7e971d, over 5bcc2b3a99.
  - 666 unit tests, clippy twice and 12 steps are green on arm64 (gh-52429307068) and x86_64 (gh-52429318861), at 25a387a2e4. The head after it changes two comments and the step's measured time only.
  - The six faults put back were all seen (gh-52429331268).
  - The real program's four parts are green on arm64 (gh-52427451010).
  - The last piece is on `kit/t2380-last`, with its runs going: gh-52431092025, the fault gh-52431099987, the real program gh-52431106895.
- 2026-12-29T02:17Z The layouts at the question's field are read whole by the coordinator, right (branch head 3a2f7e971d). They are for the desktop's 69th build.
- 2026-12-29T02:36Z The last piece is two now.
  - `kit/t2380-captures` ab3382e34b, for the 69th: what takes a picture of the screen has the desktop without the question and not dimmed. Its runs are going: gh-52434387915, and its fault gh-52434401883.
  - `kit/t2380-last` ce9ae052a6: the word to the account service that questions are drawn. It waits until the service's half is on `main`.
  - The layouts are `kit/t2380-layouts` bdba31f9aa now, with the joint tree f4a56d9a3b merged in: both had added a part to the question's step.
- 2026-12-29T02:51Z Handed in for the 69th: `kit/t2380-captures` ab3382e34b, over the layouts.
  - Green on arm64: 666 unit tests, clippy twice and 12 steps (gh-52434387915), and its fault was seen (gh-52434401883).
  - On x86_64 the same change was green together with the last word to the account service (gh-52433361948, the real program gh-52433380032).
  - That word waits on `kit/t2380-last` ce9ae052a6 until the service's half is on `main`.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T18:24Z The service's half is on main (image 25). The held last piece is in the seventy-fifth's joint branch: the desktop says that it knows the question, so the service may put it. Both sides have the same example lines.
  - The parts and steps it touches run on both processors now.
- 2026-12-29T18:47Z The last piece is green on both processors, joined in the 75th (gh-52585174064, gh-52585204843).
  - 747 unit tests; the parts question, between, sign-in and lock (103 lines); the six steps it touches.
  - Left: the owner's word on the look, and a trial on an image with the real account service (os takes it with T1607).
- 2026-12-29T19:28Z On main (cbceefe867). Left: the owner's word on the look, and the trial on image 30 with the real account service.
- 2026-12-29T20:37Z One check of the administrator's prompt was red twice on arm64 today (whether its button may ask): it judged before the stand-in service had the password in hand, unlike its neighbours. It waits for that now (kit/joint-76); proof on both processors under way.
- 2026-12-29T20:59Z The cause of the red check is proven: with a stand-in service that notes the password 50 ms late the old check is red three times of three in that very place, and the repaired one is green (gh-52610878393); without the delay it is green five times of five on both processors and red when the button is never pressed (gh-52608614833, gh-52608639089). Two neighbouring checks do not take such a delay either; why is being looked at.
- 2026-12-29T22:09Z On main with the 76th: whether the button asks is judged once the service has the password in hand.
- 2026-12-29T23:49Z preview: canvas kit/t2658-link-look: Desktop/Administrator’s Question/A restart; Desktop/Administrator’s Question/Incorrect password; Desktop/Administrator’s Question/Several administrators; Desktop/Administrator’s Question/A shutdown, with many signed in; Desktop/Administrator’s Question/Another person's network; Desktop/Administrator’s Question/One's own app data; Desktop/Administrator’s Question/Too many attempts
- 2026-12-29T23:50Z asked: Is the question that asks for an administrator's password right? It comes when something needs an administrator: a restart while somebody else is signed in, forgetting another person's network or device, or showing app data. Open Preview on this task shows it, with a wrong password, too many attempts and several administrators. It is on main already, and shows on no computer yet, so any change is still easy. (1: It is right; 2: Change something: I write it in the thread)
- 2026-12-29T23:50Z checked: Built in the compositor against a stand-in for the account service: every answer and every ending of the agreed lines, each seen red once
- 2026-12-29T23:58Z checked: Built in the compositor against a stand-in for the account service: every answer and every ending of the agreed lines, each seen red once
- 2026-12-31T09:47Z answered: option 2 (Change something: I write it in the thread)
- 2026-12-31T09:48Z assigned: t2380-look
- 2026-12-31T09:48Z The owner in the thread, 2026-12-31: "Yes. But let's make sure it's a dialog on the window transluscent material. Show me with a wallpaper. For the error state, we already have a standard tooltip, use that. For too many attempts, I don't think we need the second line (1 more admin..)."
  - So the question itself is right; three changes are made, and shown again over a wallpaper.
- 2026-12-31T10:15Z preview: canvas kit/t2380-look: Desktop/Administrator’s Question/A restart; Desktop/Administrator’s Question/Incorrect password; Desktop/Administrator’s Question/Several administrators; Desktop/Administrator’s Question/A shutdown, with many signed in; Desktop/Administrator’s Question/Another person's network; Desktop/Administrator’s Question/One's own app data; Desktop/Administrator’s Question/Too many attempts
- 2026-12-31T10:15Z The new look is on kit/t2380-look, not yet posted to the thread: kit-coordinator looks first.
  - The card is on the window material, over a wallpaper in the preview; the compositor draws the material for this question now.
  - Errors are in the field's own bubble. At too many attempts the line about more administrators is gone.
- 2026-12-31T10:33Z Checked on kit/t2380-look 2f2cf62546:
  - types, the lock program's 91 tests, the compositor's unit tests, clippy, four headless steps, and the question's part with the real program (gh-52947169066).
  - On the headless compositor, a red window behind the question shows through the card, blurred (gh-52948042513; that run's one FAIL is from the sleep the picture script added).
  - The iteration goes to the thread after kit-coordinator has looked.
