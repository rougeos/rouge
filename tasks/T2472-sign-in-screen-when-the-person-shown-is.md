---
id: T2472
title: Sign-in screen: when the person shown is removed, another one is chosen
status: done
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
parent: T2326
---

## Goal

Seen on the test PC on 2026-12-28 with image 1.20261228.8253 (the desktop's 64th).

The sign-in screen showed the account that had signed in last. That account was then removed. The screen kept both arrows, with no name and no password field, and typing did nothing. Its journal says "the accounts: 1".

An arrow key brought the other account, and signing in worked.

Rare for a person, since an account is usually removed from Settings. But whoever sees it has no hint what to press.

## Done when

- [x] When the account that the sign-in screen shows is removed, the next account is shown with its password field, and what is typed reaches it
- [x] The same at a start where the account that signed in last is gone
- [x] Seen red without the repair

## Log

- 2026-12-28T21:00Z assigned: t2315-between-people
- 2026-12-28T21:01Z started
- 2026-12-28T21:06Z t2315-between-people: Built on kit/t2472-try, from the branch of the 66th build. The rule until now was that nobody is chosen where the chosen person goes, until the next arrow; it is replaced.
  - Now the next of the list is chosen, or else the one before, with an empty field. What was typed is wiped, and a sign-in that runs for the one who went is given up, as before.
  - With nobody left the screen is as with no account at all; when somebody is there again it begins as at the start.
  - At a start where the last one who signed in is gone, the first of the list was chosen already. It has a check of its own now.
  - Running: the clean round (gh-52385620601) and five faults (gh-52385629865), with the compositor's cover and with the kit's program.
- 2026-12-28T21:36Z t2315-between-people: One commit on the branch of the 66th build, 2f49088a5 on kit/t2472-next-person. Its whole desktop run on both processor types is started.
  - Clean on a hosted machine (gh-52385620601, gh-52389359727, arm64): the kit's lock 32, sign-in 32 and between 11 lines; the steps 'greeter' 102 and 'between_people' 100; 614 unit tests; clippy both ways.
  - Red without the repair, with the compositor's own cover and with the kit's program (gh-52385629865, gh-52389031802): no name, no field, and what is typed goes nowhere, as on the test PC.
  - The other faults, each caught: what was typed is kept for the next one; the first of the list forgotten at a start where the last one has gone; the one before put in front of the next; nobody chosen once the one who was picked is waited for no more.
  - The start where the last one has gone worked before this too; it had a unit test and now has a line of its own.
- 2026-12-28T21:38Z t2315-between-people: Accepted by Kit's coordinator for the 67th build on its whole run (#17281), with a second commit: d610dadba.
  - One place still had nobody chosen while there are people: somebody is picked on a locked screen and is not in the sign-in screen's list. That wait now ends after 2 s, as the wait for who was picked does, and somebody is chosen as at the start.
  - Known and left, in lock-and-sign-in.md: whoever is in the middle of a password as the account goes types the rest into the next one's field, as dots; Return makes it one wrong try.
  - Running on it: the kit's three parts, the two steps, unit tests, clippy, and the wait without an end put back (gh-52391004738).
- 2026-12-28T22:06Z checked: When the account that the sign-in screen shows is removed, the next account is shown with its password field, and what is typed reaches it
- 2026-12-28T22:06Z checked: The same at a start where the account that signed in last is gone
- 2026-12-28T22:06Z checked: Seen red without the repair
- 2026-12-28T22:06Z t2315-between-people: Done, for the 67th build: 210e99262 on kit/t2472-next-person, three commits.
  - The whole desktop run of the first (52390755825) is green on both processor types: 8 of 8 parts and 10,634 lines on each, 618 unit tests, no red line.
  - The second and third give the wait for one who was picked its end. On them (gh-52391004738, gh-52393976910, arm64): the kit's lock 32, sign-in 32 and between 11 lines, 'greeter' 102, 'between_people' 101, 618 unit tests, clippy both ways. The wait without an end, put back, is caught: nobody after 5.6 s.
  - Not seen on a real machine: the test PC, where it was found, has not had this yet.
- 2026-12-28T22:07Z On the tree of the 67th build (210e99262), read by the coordinator. The whole desktop run was green on both processors.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). When the person shown on the sign-in screen is removed, the next one is there with a password field.
