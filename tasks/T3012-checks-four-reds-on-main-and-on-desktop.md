---
id: T3012
title: Checks: four reds on main and on desktop 90 that are not the work's own
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T11:15Z
---

## Goal

Main's runs of 58d9383cfd (kit 53109324273, desktop 53109324291) and desktop 90's kit run (53109323320) have four reds that are not the work's own. Each is to be explained and repaired, so that a red on main means something.

- password-call.ends.each-as-the-service's-examples: both processors, every time. Main's os/accounts/examples.jsonl has one example more (refused-value-personal-setup), and the check does not know that field. The library answers rightly.
- menus.its-own-that-does-not-answer: once, arm64. The second answer never came.
- menus.a-menu-that-is-left-is-closed: once, arm64, on desktop 90. The check read before the app had heard that its menu is closed, or the app was never told: to be found out.
- The compositor's check, arm64 part 4, step buffers_held: a helper thread of the check printed a traceback (recv: Invalid argument).

## Done when

- [x] The password check is green on main's tree, with the example in
- [x] For each of the two menus checks it is shown whether the program or the check is wrong, and that one is repaired
- [x] The helper thread's traceback is explained and does not come again

## Log

- 2027-01-01T08:33Z started: kit/main-reds: the four reds, one commit each
- 2027-01-01T08:33Z Password check: the library renames signed_in, administrator and personal_setup in ways camel case does not give; the check listed none of the three. All are in now, compared with every field in the service's examples (09fde6a820, pushed). Starting hosted jobs on both processors.
- 2027-01-01T08:38Z Password check green on both processors on 09fde6a820 (the head to land for this one): hosted jobs 53113776909 (arm64) and 53113783250 (x86_64), part password-call, every end as the service's examples have it, personal setup included. No FAIL, no UNJUDGED.
- 2027-01-01T08:38Z Compositor check, buffers_held: cause found and seen. Each stand-in session leaves a thread waiting on a socket that the step then closes. A signal nothing takes (a child's end while another process is started) makes the kernel start the wait again on the same fd number, which by then is another, listening socket: Invalid argument. Done with the check's own code: 20 of 20 red before, 0 of 20 with the thread reading a duplicate that only it holds. Menus: repeats with a logging copy running as hosted jobs 53113978258 and 53113983298.
- 2027-01-01T09:03Z Both menu reds have one cause, and it is in the check, not the program. The check's relay between the program and the bus passed on whatever one read gave, with its files at the front: when two messages had waited, the descriptor of the bus's credentials answer moved to the message before it. The program then could not know whose connection it was, said 'no menu' (so nothing was read and nothing closed) or kept the declared menus and never said 'silent'.
  - Seen with a logging copy: the closed check red in 156 of 1734 runs on arm64 and 185 of 1698 on x86_64, every time after that answer failed (jobs 53113978258, 53113983298).
  - Relay repaired (273d5c8b0a). Compositor thread repaired too (a6b002893e). Proof with the relay made slow on purpose, before and after, plus repeats: jobs 53116723494 (arm64) and 53116732704 (x86_64).
- 2027-01-01T09:36Z Menu cause proven on both processors (jobs 53116723494 arm64, 53116732704 x86_64): with the relay made slow, before the repair both checks red 10 of 10, the program's own error 'File descriptor not in the given FD index'; after it 0 of 10, and 0 red in about 930 closed and 180 silent repeats on each. The one red of the whole check in those jobs (a-line-for-each-reason) came from the logging line the job added. Running the whole check as committed, and the compositor steps that use the changed function: jobs 53120268307 (arm64) and 53120278431 (x86_64).
- 2027-01-01T10:11Z All green on a6b002893e, both processors: whole menus check as committed 3 of 3 runs, 145 of 145 (jobs 53120268307, 53120278431); the compositor's dark_wake, declared_press, lock_moves, lock_line and buffers_held twice, no fail and no traceback (jobs 53122228227, 53122237394). Ready to land: kit/main-reds at a6b002893e. The desktop program is unchanged, so no whole run was started.
- 2027-01-01T10:11Z checked: The password check is green on main's tree, with the example in
- 2027-01-01T10:11Z checked: For each of the two menus checks it is shown whether the program or the check is wrong, and that one is repaired
- 2027-01-01T10:11Z checked: The helper thread's traceback is explained and does not come again
- 2027-01-01T10:12Z Read by the coordinator: all three repairs are right, and every fault was in the checks, not in the system. They are in desktop 90's tree now (kit/joint-90 5891289f5d) and land on main with it.
- 2027-01-01T10:58Z assigned: kit-coordinator
- 2027-01-01T11:15Z done

## Result

All four reds on main were faults in the checks, not in the system. Each is repaired.

They are on main with desktop 90 (411d25c039). Before the landing the kit run 53109323320 and the desktop run 53109325631 were green in every job.
