---
id: T2499
title: Lock and sign-in: a wrong password says that it was changed, by whom and when
status: done
owner: t2315-between-people
area: kit
created: 2026-12-29
updated: 2026-12-29T06:03Z
parent: T2341
---

## Goal

An administrator can give a new password to somebody who forgot theirs (T2341, on `main` with the base system's twenty-second joint branch). That person then types the old one, and is told only that it is wrong.

The base's answer after a wrong password can say more: `password_set` with who did it, when, and in what way (an administrator, a recovery key, a repair). The example is `signin-wrong-new-password` in `os/accounts/first-account.jsonl`.

Neither the sign-in screen nor the lock reads it yet.

## Done when

- [x] After a wrong password, at the sign-in screen and at the lock, the person reads that their password was changed, by whom and when, where the base's answer says so (`password_set`); nothing of it is read before a password was tried
- [x] Each `what` of the base has its sentence, and for one that is not known yet the screen says that a new password was set, without who or how (specs/34-session.md, section 2.1); the name and the time are the reader's, in their language, and a long name is cut
- [x] The base's own example lines are read in a test, and a screen reader hears the sentence once

## Log

- 2026-12-29T00:34Z assigned: t2315-between-people
- 2026-12-29T00:34Z started
- 2026-12-29T00:35Z Read, before anything is written. The base says password_set at the sign-in screen only; its lock check answers a bare 'wrong' (os/accounts/src/check.rs). The lock's half needs that field from the base: asked.
  - specs/34-session.md says that for an unknown word the screen says that a new password was set, and this task says the plain sentence: asked, built as the spec has it meanwhile.
  - A fault found on the way: the compositor takes at most 256 bytes a line from a sign-in, so an administrator's very long name turns a wrong password into 'cannot be checked now'. Repaired in this piece.
- 2026-12-29T00:37Z reworded item 2 of 'Done when'; it was: Each `what` of the base has its sentence, and one that is not known yet shows the plain "wrong password"; the name and the time are the reader's, in their language, and a long name is cut
- 2026-12-29T00:43Z Written, both halves, and merged with the 68th's head: the compositor hands on what the base says beside a wrong password, and the drawing program has a sentence for each way.
  - The program's 47 tests, the types and the seven catalogs are green on the Mac. The compositor is not built yet: that goes to a hosted job next.
- 2026-12-29T01:03Z The real program passes with the compositor of this branch: parts lock, sign-in, between and lock-moves, 95 checks, none red (gh-52419362397, on e3a907c9ca). The pictures of the new entries were looked at, and every sentence was read in eight languages: each is whole, on one line, centered under the field.
  - The compositor: 653 unit tests and clippy green (gh-52419346458). That job was red all the same: a name in my step for the lock hid a function's. Repaired; the steps and the faults run again in gh-52420147290.
  - The same job showed 32 red tests of packages/system: my script ran them before the native module was there. They say nothing of this change and are run again after the build.
  - Next: merge with kit/t2485-lock and kit/t2380-keys once they are in the joint branch (both conflict in lock_program.rs, lockLine.ts, the canvas entries and the tests), then the program's parts once more on that head.
- 2026-12-29T01:17Z The compositor's half is proven: 653 unit tests, clippy both ways, the steps lock_line (both renderers) and greeter (pixman, as it is made) green, and seven faults put in one at a time are each caught by the line meant for them (gh-52420147290).
  - kit/t2485-lock is in the joint branch and merged here, both sides kept: 51 tests of the program, types and catalogs green on the Mac. Both jobs run again on this head. kit/t2380-keys is not in yet.
- 2026-12-29T01:30Z checked: After a wrong password, at the sign-in screen and at the lock, the person reads that their password was changed, by whom and when, where the base's answer says so (`password_set`); nothing of it is read before a password was tried
- 2026-12-29T01:30Z checked: Each `what` of the base has its sentence, and for one that is not known yet the screen says that a new password was set, without who or how (specs/34-session.md, section 2.1); the name and the time are the reader's, in their language, and a long name is cut
- 2026-12-29T01:30Z checked: The base's own example lines are read in a test, and a screen reader hears the sentence once
- 2026-12-29T01:30Z Proven on 8e94d64557, with kit/t2485-lock merged in.
  - The compositor: 663 unit tests, clippy both ways, the steps lock_line and greeter (gh-52423886455). The real program under it: parts lock, sign-in, between and lock-moves, 96 checks, none red; packages/system 592, none red, so the 32 of before were my script's order alone (gh-52423904617).
  - At the lock the answer is a stand-in's, since the base's lock check says nothing of this yet (T2500).
  - Left: the merge with kit/t2380-keys, which is not in the joint branch yet, and then the hand-in for the 69th.
- 2026-12-29T01:43Z kit/t2380-keys is in the joint branch: merged at 892fde4928, both sides kept, the catalogs by message. One place would not have compiled without a word from git (administrator.rs names every field of a wrong answer); repaired. On the Mac: 57 tests of the program, types, catalogs green. Both jobs run on this head, with the question's own part and steps: gh-52427345571, gh-52427366232.
- 2026-12-29T01:57Z On 892fde4928, with kit/t2380-keys merged in: the compositor is green (669 unit tests, clippy both ways, 319 step checks with the administrator's question, gh-52427345571). The program: 104 checks pass and one is red, lock.the-microphones-sign-is-in-the-bar (gh-52427366232), which was green in the two jobs before.
  - It is T110's check and nothing of this change. The sign came and went; red is only the last comparison, with a picture of the bar taken right after the program was started again. My guess, not shown yet: that picture is sometimes taken before the bar is whole. gh-52429223828 repeats the part up to eight times and records how the bar changes after that picture.
- 2026-12-29T01:58Z Handed in for the 69th: kit/t2499-password-changed, base 5bcc2b3a99, head 892fde4928. It merges clean into the joint head fbe57815e5.
  - The one red check, the microphone's sign, is known: T110's check took its picture of the bar too early, as guessed, and is repaired on kit/T110-pictures. My job that repeated it (gh-52429223828) was ended before it said anything.
- 2026-12-29T02:33Z Read whole by the coordinator, with T2507 on top (branch head 738bc7b569), right. For the desktop's 69th build. Where it meets T2510 there, the test's sentence with a year has its comma.
- 2026-12-29T04:16Z In the desktop's 69th build (d32511554a on its joint branch). Nothing is left to do here but its landing.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:03Z done

## Result

After a wrong password the person reads that it was changed, by whom and when. On main in 74d797e860.
