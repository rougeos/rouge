---
id: T1136
title: Start, sign-in, sign-out, restart and shut-down: none may become slow without a test failing
status: done
owner: t1136-start-times
area: os
created: 2026-12-24
updated: 2026-12-24T09:22Z
parent: T1117
---

## Goal

The other things a person waits for get a limit too, so that none of them becomes slow without a test failing: the start, the sign-in to the desktop, the sign-out, the restart and the shut-down.

The owner, 2026-12-23, on an account that took 34 s to be made: "Make sure we have very robust testing in place for these things. [...] We need to make sure we don't regress."

What T1117 found in the image's tests:

- A start has a limit only for the system's own part (12 s). The time from power on to the login is written down and not judged.
- The sign-in to the desktop and the sign-out with a desktop running are only waited for, up to 120 s, and not written down.
- A shut-down is timed nowhere. After 120 s every test ends the machine without a word, so a shut-down that hangs passes.

## Done when

- [x] Each of the five has its time written down in every run and a limit judged by the slowest, with the same rule as T1117: none above 10 s without its reason
- [x] A shut-down that hangs fails the test it happens in
- [x] A delay put in on purpose makes each of them fail once
- [x] The same five are measured on the lab PC once, beside the test machine's figures

## Log

- 2026-12-24T02:49Z assigned: t1136-start-times
- 2026-12-24T02:49Z started
- 2026-12-24T02:55Z Times of today read from 4 green runs, no VM started: shut-down 1.4 to 6.6 s (96), power on to login 14.3 to 18.5 s, sign-out of a desktop 0.4 to 0.5 s; sign-in to desktop and an ordinary restart are not timed anywhere
- 2026-12-24T02:55Z Found: two shut-downs of 6.5 s in the accounts part CT are systemd-timesyncd taking 5 s to stop
- 2026-12-24T02:55Z Design page written (build/t1136/design.md) and sent to the OS coordinator; waiting for its word before code
- 2026-12-24T02:57Z Coordinator accepted the design with five remarks; writing the code on base/start-times
- 2026-12-24T03:04Z Code written on base/start-times (local commit on today's main, not pushed): os/tests/person_times.py with its tests, wired into the three programs; 100 machine-less checks pass; lab/person-times.sh rehearsed with stand-ins only. Sent to the coordinator to read; the trial run comes after
- 2026-12-24T03:10Z Coordinator's three points done (timing errors keep the console, PT-<part> ids in updates, person-times.json is in each job's out/). Pushed base/start-times with a trial commit: delays in the guest, [integrity] only; to be reverted.
- 2026-12-24T03:59Z Trial run 51497914023: start, restart, shut-down, sign-in, never-ending shut-down and unordered stop each failed by name. Sign-out failed for the wrong reason (screen area inside the black menu bar, never changed). Fixed; second trial on graphics only is pushed.
- 2026-12-24T04:02Z OS coordinator: the first trial shows that the limits catch what they are for: a slow start, sign-in, restart and shut-down, each delayed on purpose, turned their own test red. The measurement of the sign-out was wrong and is tried again.
  - A real figure is over its limit: a first start without a security chip, 18.3 s against 15, of which 7 s are the making of the test account. The branch takes in today's faster creation before its full run; the limit stays.
- 2026-12-24T04:02Z Coordinator: after the graphics trial, revert the trial commit, merge main (has T1135, 0a80d8021) and push once with no job words. If D3b is still over 15 s, report its parts (kernel's first line, folder made, session up) beside the other two starts; limit stays. Merge checked clean; waiting on run 51505090179.
- 2026-12-24T04:46Z Second trial 51505090179: sign-out is now seen (0.55 s in G3 and G7, G7 green); G3 red on sign-in only. Its sign-out delay never ran (a sign-out kills the compositor), so a third trial on G3 delays the session unit's return to the console.
- 2026-12-24T05:20Z Third trial 51511952955: G3 red on sign-out, but as 'the screen did not change in 180 s' (the account record says ok, vt=tty1), not as a ~8 s figure. Trial changes reverted, main merged (T1135), 106 machine-less tests pass, full run pushed.
- 2026-12-24T05:20Z The third trial is read by the coordinator: a sign-out held up on purpose is red, and a sign-in held up by 12 s is red at 14.9 s, so about 3 s of it are the system's own.
  - With that, each of the five limits has been seen to fail. The delays are taken out; the full run without them is next.
- 2026-12-24T05:21Z Correction of the entry before: the sign-out was red because the screen never changed, not because it was slow. A slow sign-out with its real time is not shown yet.
  - After the full run, one short trial more shows that, and keeps a picture of the screen whenever a wait goes over its limit.
- 2026-12-24T05:22Z Coordinator: keep the screen's pictures on an over-limit wait (stays), then one more G3 trial. Both committed locally, 109 machine-less tests pass; not pushed until full run 51516745282 ends.
- 2026-12-24T06:19Z Read by the coordinator in the full run that is under way (51516745282): one figure over its limit, 15.4 s against 15 s, from the kernel's first line, in the memory group's D1.
  - It is the first start of a test disk, and that start also makes the test account (from about 10.4 to 14.2 s of it). A computer that a person uses does not do that in a start. So this part is to be judged by itself, and the limit of 15 s stays.
- 2026-12-24T06:43Z Full run 51516745282: only the kernel-to-login limit was passed, in 7 starts (D1, F-hang, I2, R1-R4), each a first start that made the machine area and the test account by its console. Those are now their own wait (28 s); 114 machine-less tests pass. Pushed with the G3 sign-out trial and an 8 s delay on N1, words integrity:memory,G3 and updates.
- 2026-12-24T07:27Z checked: Each of the five has its time written down in every run and a limit judged by the slowest, with the same rule as T1117: none above 10 s without its reason
- 2026-12-24T07:27Z checked: A shut-down that hangs fails the test it happens in
- 2026-12-24T07:27Z checked: A delay put in on purpose makes each of them fail once
- 2026-12-24T07:27Z On main. The last trial (51529174508) is read by the coordinator: a sign-out held for 8 s was found at 8.3 s and failed its group; everything else passed.
  - Each of the five has now failed once on purpose. The start that was to be held this time did not: its delay came from outside the machine, which the image refuses (T218). It had failed in the first trial already.
  - With the terminal alone held back, the screen still changed after 0.5 s: the desktop's last picture does not stay after a sign-out.
  - Left: the same five on the lab PC.
- 2026-12-24T07:27Z Run 51529174508: slow sign-out red at 8.3 s; with chvt held 8 s the screen still changed in 0.5 s. N1's delay did not take (my escaping: literal backslash-n in the drop-in, not a refused credential). Updates all green. The unpushed commit f71653a34 (not mine) takes the trials out; its message gives the wrong cause.
- 2026-12-24T07:28Z Correction by the coordinator of the entry before, and of the message of f71653a34: the start that was to be held did not fail because the trial's setting was written wrongly and systemd refused to read it. The image did not refuse it.
  - Read on the lab PC (dev image with the desktop b6fe0bf4): sign-in 2.7 s to the session ready, sign-out 0.5 s, shut-down 0.3 s, restart 47.2 s until it answers again.
  - Its start takes 15.9 s: 9.6 s firmware, 0.5 the boot menu, 0.9 the kernel, 1.0 the first system, 3.9 the rest.
- 2026-12-24T07:28Z checked: The same five are measured on the lab PC once, beside the test machine's figures
- 2026-12-24T07:29Z The limit of an ordinary start, from the kernel's first line, is 18 s and no longer 15. Of 280 starts three took 14.9 to 15.0 s, and a full run makes about ninety, so 15 would have failed by chance now and then.
  - The middle is 10.6 s: a start twice as slow fails, and so does one held up by 8 s.
- 2026-12-24T09:09Z Its work is on main (0f6d); what is left is the reading of main's run 51541895231, which is testing now, and the figures of the test PC after that. Nobody works on it meanwhile.
- 2026-12-24T09:22Z done

## Result

On main and its full run is green (51541895231, 224 passed, none failed). A start, a sign-in, a sign-out, a restart or a shut-down that becomes slow now fails a test. The figures of the test PC follow with its next update.
