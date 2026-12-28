---
id: T2027
title: Shut-down: it sometimes hangs for minutes with three services waiting
status: done
owner: t178-room
area: os
created: 2026-12-27
updated: 2026-12-27T19:35Z
---

## Goal

Now and then a shut-down of the test machine hangs. It was seen once, in the accounts part B-restart of run 52088590563, among the reports of some dozens of runs.

What is known:
- The account service had signed everybody out and ended cleanly within 0.1 s. No folder was being resized.
- After that three stop jobs stood still: the memory guard (its step after the stop), the rule on programs from outside the system (its stop command), and the idle sleep guard.
- 20 s after the shut-down began the login service did not answer the idle guard any more.
- After 120 s the test gave up, so the kernel's own report on blocked tasks had not come yet.

A person would see a computer that takes three minutes to switch off. Nobody knows the cause.

## Done when

- [x] When a shut-down hangs in a test, the test's report holds what every task of the machine waits for (the kernel's own list), taken before the test gives up
- [x] Part B-restart is repeated on one image often enough to say how often it hangs, on the landing branch and on an image of main without T178
- [x] The cause is named with evidence and repaired, or, if it never comes again, the task says so with the number of tries

## Log

- 2026-12-27T10:40Z started
- 2026-12-27T11:09Z A machine still on its way down (30 s and 100 s; a restart 60 s and 130 s) is now asked over the serial line for what its tasks wait for, in every VM test.
  - Shown in a small VM with a stop made to hang: the blocked tasks and all stacks are in the serial log.
  - On base/stop-hang (from main) and base/stop-hang-land (from the landing branch), test code only, for the repeats.
- 2026-12-27T11:12Z Six repeats of part B-restart on the landing branch's image: none hung, each shut-down took 1.5 to 1.9 s (runs 52096340149 to 52096353855). So it is one in eight there so far. Ten more run with the new record of what every task waits for, five on this image and five on main's.
- 2026-12-27T11:45Z Repeats of part B-restart so far, none hung:
  - 6 on the landing branch's image without the capture (runs 52096340149 to 52096353855).
  - 10 with it, 5 on each image. One (52099526147) failed only RT-B-restart: a 6.0 s sign-in on a slow runner disk, not a hang.
  - Ten more are started.
- 2026-12-27T12:23Z Run 52103577839 (main's image), one sign-out with no end in the service's log, looked at:
  - Not a hang: the service stopped and started again in about 2 s, by itself, and the folder was closed.
  - Read from the code and the journal: the service's stop does not wait for the other requests' replies, so one can be lost. Not from T178.
- 2026-12-27T12:24Z 26 repeats, no hang. One red of main's earlier image was looked at: not the hang. The service's stop ended the process in the moment between a sign-out's end and its answer, so the answer and the line in the log were lost; the folder was closed as it should be.
  - Decided: the stop waits, 2 s at most, until every request that had begun is answered. It is built on base/stop-answers, with the recording of what each task waits on for good in the tests.
- 2026-12-27T12:29Z The lost answer at a stop is repaired on base/stop-answers: signout-all waits, 2 s at most, for the requests that had begun (test O34, unit test). The capture of blocked tasks is on the same branch. Unit tests 312 pass, clippy no errors; the VM tests are running.
- 2026-12-27T12:36Z Read by the coordinator: the stop's wait and its corrections (base/stop-answers, 78c2935e6).
  - While everyone is being signed out, a sign-in that waits its turn is refused before its folder is opened.
  - The restart test had noted failed requests and lost the note, so it never failed on one. That is repaired. In 32 earlier runs there was one such failure, the lost answer this branch repairs.
  - Two new tests, O34 and O35. Each is first shown to fail on an image without its repair.
- 2026-12-27T12:45Z The hang came a second time: run 52102315716, part B-frontend, on the eleventh joint branch. It has the same order of events as the first.
  - Probable cause, read in the source and not yet shown: /boot is released after two idle minutes. If that falls into a shut-down, systemd completes the release only after our services have stopped, and their clean-up commands wait for the release.
  - It explains why it is rare: the release has to fall into less than a second.
  - It is not new with this branch: the first case was on an image without it.
  - Next: make it come every time, then repair it. The repeats are ended.
- 2026-12-27T12:46Z The records agree with the probable cause. Of 727 shut-downs in our test journals three hung, all three ordered between 165.7 and 167.0 s after the start; no good one lies in that window.
  - systemd looks every 40 s whether /boot is idle, and the look at about 166 s is the first that finds it so.
- 2026-12-27T13:22Z A fourth hang, on another branch's run (52104604557, part B-frontend), where the explanation said it would be.
  - The shut-down was ordered 165.71 s after the start. The other three: 165.74, 166.10 and 166.96 s.
  - 730 shut-downs are on record. None ordered between 165.70 and 167.40 s ended well, and none outside that window hung.
  - The proof run (52110783364) is still going.
- 2026-12-27T14:05Z The cause of the hang is shown (run 52110783364): the release of /boot when idle falls due just as a shut-down begins; the service manager answers it only after the mount's stop, which waits for services whose stop walks over /boot.
  - Repeated with the normal timing, and every time with a short idle time in a test.
  - With TimeoutIdleSec=0 on boot.automount both end normally.
- 2026-12-27T14:05Z The cause of the hanging shut-down is proven.
  - The folder with the start files (/boot) is mounted when it is needed and let go after two minutes without use. If that moment falls into the first second of a shut-down, the services wait for the folder and the folder waits for the services, until the 90 s limits.
  - Caught in the act with the timing of the four red runs, and made certain in a second test: 186 s.
  - With the repair (the folder is not let go by itself any more) the same two shut-downs take 2.0 s and 5.5 s.
  - The repair and a test that stays go on base/stop-answers now, and into the twelfth joint branch.
- 2026-12-27T14:28Z The base run of the repair (52120153332) is at 8 of 10 with nothing red.
- 2026-12-27T15:08Z The price of keeping the EFI partition mounted, measured in O36 (run 52120153332):
  - after a power cut the partition is now marked as in use; the check at the next start clears the mark (0.09 s) and the partition is usable;
  - fsck.fat also notes a boot sector difference it does not fix (offset 65, 01 against 00): that is the same in-use mark, which Linux writes to the first boot sector only. Noise: not from the installer, and it is one byte that does not grow.
  - The two red runs' RT-O failures are only the request left without an answer by the missing piece (sign-out in one, sign-in in the other).
- 2026-12-27T15:41Z O36 red without the repair (run 52128525791, branch base/stop-answers-red-esp): with the partition still released when idle, the shut-down took 186.5 s, against 5.5 s with the repair (run 52120153332).
  - The partition after the power cut is the same in both: marked as in use, cleared by the check at the start, usable.
  - All three must-fail runs have now failed on their own check: O34, O35, O36.
- 2026-12-27T16:27Z On `main` with the twelfth joint branch: a shut-down no longer waits for the start folder. The cause was shown by the same test without the change (186.5 s) and with it (5.5 s).
- 2026-12-27T16:27Z checked: The cause is named with evidence and repaired, or, if it never comes again, the task says so with the number of tries
- 2026-12-27T16:32Z checked: When a shut-down hangs in a test, the test's report holds what every task of the machine waits for (the kernel's own list), taken before the test gives up
- 2026-12-27T16:32Z Item 1 holds: on the run made to hang (52128525791, O36 without the repair), the report's serial-O36.log has the kernel's list of blocked tasks and of all tasks, asked twice (about 30 s and 100 s into the shut-down), well before the test gave up.
  - It shows the expire thread in autofs_do_expire_multi and a task in autofs_expire_wait.
  - Now: part B-restart ten times on main's image with the change (job short-9, three at a time), once the image run 52137629737 has ended.
- 2026-12-27T18:16Z Waits for the ten repeats of part B-restart on main's image with the change: the first three run since 18:02Z, three at a time. Nothing else is open.
- 2026-12-27T18:16Z blocked: The ten repeats of part B-restart on main's image, three at a time
- 2026-12-27T19:34Z Part B-restart, ten times on main's image with the change (run 52137629737; job short-9, three at a time): none hung, all ten passed.
  - Its own shut-down took 1.73 s at most; the 90 shut-downs of those ten jobs took 2.77 s at most.
  - Runs 52149275397, 52149289539, 52149303746, 52151839067, 52152473757, 52152487047, 52154931491, 52155546391, 52155559074, 52157423749 (tests from main's head of the moment).
  - Before the change, repeats of this part did not hang either: 6 on the landing branch's image and 20 with the capture on both images. So ten clean runs say little alone; the proof is the forced case, 186.5 s without the change and 5.5 s with it.
- 2026-12-27T19:34Z checked: Part B-restart is repeated on one image often enough to say how often it hangs, on the landing branch and on an image of main without T178
- 2026-12-27T19:35Z unblocked
- 2026-12-27T19:35Z done

## Result

The cause of the hanging shut-down is found and repaired on main: the EFI partition's automount waited for a mount that could no longer come.
Forced, such a shut-down took 186.5 s before the change and 5.5 s with it.
Ten runs of the test on main's image passed, none hung; the longest of 90 shut-downs in them took 2.77 s. Repeats before the change had not hung either, so the forced case is the proof.
When a shut-down hangs in a test now, its report says what every task of the machine waits for.
