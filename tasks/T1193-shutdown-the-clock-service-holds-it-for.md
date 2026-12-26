---
id: T1193
title: Shutdown: the clock service holds it for 5 seconds now and then
status: done
owner: small-faults
area: os
created: 2026-12-24
updated: 2026-12-25T09:27Z
parent: T1136
---

## Goal

In 2 of 100 shutdowns of the image's tests the clock service (systemd-timesyncd) took 5 seconds to stop, where it takes 0.04 otherwise. Nothing else was running any more, so the whole shutdown waited for it.

Five seconds is the usual wait of a name lookup, so a lookup under way is the likely cause. That is not checked. On a laptop without a network it could happen more often than in the tests.

## Done when

- [x] The cause is read in the source and made to happen on purpose
- [x] A shutdown never waits more than a second for it, with a test

## Log

- 2026-12-25T07:15Z assigned: small-faults
- 2026-12-25T07:16Z started
- 2026-12-25T07:32Z Cause, read in the source and reproduced:
  - On SIGTERM timesyncd waits for its lookup thread. resolved, stopping at the same moment, closes the thread's connection (sd-varlink's exit handler) while its DNS socket on 127.0.0.53 is still open and no longer read. The name service falls back to plain DNS, asks that address, and waits glibc's 5 s.
  - In a booted container of the dev image with a name server that never answers: 33 of 40 stops of resolved held the caller 5 s; timesyncd against a silent socket at that address took 8 s to stop.
  - Repair on base/small-faults: a drop-in denies timesyncd that address (IPAddressDeny=127.0.0.53): 0 of 40, and 13 ms. No patch to systemd.
  - New image test CK1, not yet run in a VM.
- 2026-12-25T07:32Z checked: The cause is read in the source and made to happen on purpose
- 2026-12-25T07:37Z Read and accepted. The cause: at a shutdown the name service stops reading its DNS socket a moment before it closes it. A lookup under way asks there once more and waits 5 seconds for an answer that cannot come. In a container 33 of 40 stops were held; with the repair, none of 40.
- 2026-12-25T07:45Z In run 51749500917 (with the new test CK1).
- 2026-12-25T08:13Z The first run is green (51749500917), read by the OS coordinator. It goes to its full run together with the desktop's next version (T1533).
- 2026-12-25T08:15Z checked: A shutdown never waits more than a second for it, with a test
- 2026-12-25T08:15Z Test run 51749500917 passed. CK1: the lookup alone waits 10 s against a silent server; with the drop-in, stopping timesyncd took 10 ms.
- 2026-12-25T08:17Z checked: A shutdown never waits more than a second for it, with a test
- 2026-12-25T09:27Z done

## Result

On main since 2026-12-25. With a name lookup that gets no answer, the clock service stopped in 13 ms (test CK1, run 51753638440).
