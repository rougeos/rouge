---
id: T1518
title: Sign-out: the Bluetooth helper is ended at once, not after 3 s
status: in-progress
owner: t1335-pin
area: os
created: 2026-12-24
updated: 2026-12-25T01:27Z
parent: T1482
---

## Goal

Now and then a sign-out takes 3 s longer than the usual 0.1 to 0.2 s.

The cause, seen on the test PC in the journal of such a sign-out: BlueZ's mpris-proxy did not end when it was told to, and was ended after its limit of 3 s. The limit is ours (T213). It was thought to happen only just after a start; this session was a minute old.

It keeps no state, so it can be ended at once.

## Done when

- [ ] mpris-proxy is ended at once at a sign-out, and its unit does not count that as a failure
- [ ] The tests' limit for a person's service manager to stop is lowered to match, and holds in a full run
- [ ] Twenty sign-outs on the test PC with the desktop on, none over 1 s

## Log

- 2026-12-24T23:49Z started
- 2026-12-24T23:49Z Committed locally on base/desktop-pin14: KillSignal=SIGKILL and SuccessExitStatus=SIGKILL in the drop-in, in place of the 3 s; STOP_SLOW 4.5 to 2.0 s. Tried with systemd 259 on a unit that ignores SIGTERM: stopped in 0.01 s, inactive, result success; without SuccessExitStatus it is failed (result signal). The image itself and the test PC not tried yet.
- 2026-12-24T23:53Z The change is ready on the fourteenth desktop build's branch and read by the coordinator: the helper is ended at once, and that counts as a success. In a trial with a program that ignores the request to end, the stop took 0.01 s.
  - The tests' limit for such a stop goes from 4.5 s to 2 s.
- 2026-12-25T00:10Z base/desktop-pin14 merged origin/main (ab7a8fe60) and is pushed at 91840365d, once, with no job word; one full run, 51691765923, is in progress.
- 2026-12-25T01:27Z Run 51691765923 is green. The thirty quick stops (SV10): 0 over 2 s, longest 0.2 s; main's run 51691488671: longest 0.3 s, so neither run met the hang itself.
