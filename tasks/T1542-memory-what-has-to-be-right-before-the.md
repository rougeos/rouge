---
id: T1542
title: Memory: what has to be right before the guard may pause an app
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-30T03:19Z
parent: T1308
---

## Goal

The memory guard is built with pausing switched off: it watches and logs. Before it may pause a person's apps, what the trials showed is put right.

- On a healthy computer that moves memory in and out of the compressed swap, it takes up to about 1 GB too much off the room it believes is left. A cure is measured, not built: count the compressed size, and count only while little is read back. It leaves about 16 MB of that error with three programs in turn, and changes nothing for a runaway program.
- In 2 of 9 runs with swap on disk, systemd's own limit ended a program before the guard paused anything. Why is not known.
- With swap on disk the rule has to count what is free there, with a margin of more than the 10 % at which systemd's limit acts.

## Done when

- [ ] The cure for the estimate is built, with its unit test from the recorded series
- [ ] Why the guard was late in those runs is known, and it is first in repeated runs, on compressed swap and on swap on disk; the longest silences came in the runs where it paused late or never
- [ ] What the computer does while an app is paused is seen on the test PC, with the desktop's dialog (T1485)
- [ ] The owner has seen the dialog and the two defaults, and says that pausing may be switched on

## Log

- 2026-12-25T11:22Z reworded item 2 of 'Done when'; it was: Why the guard was late in those runs is known, and it is first in repeated runs
- 2026-12-25T11:22Z From T1520, which is closed: what this task takes over.
  - A person who signs in or unlocks while the memory is full waits for the password check: at worst 18 s with swap on disk and 8 s with compressed swap, against 0.8 s usually. The kernel makes the check free memory itself before it gets any.
  - The session's own programs are protected already, and kept answering in all six runs.
  - A candidate: a ceiling on the memory of all apps together (6.4 of 8 GB was tried), so that the app that fills the memory frees it. Worst 2 s on disk and 4 s compressed, once each; the figures swing too much to call that proof. It needs repeats, a rule for its size on other computers, and a look at what it does to the guard's own estimate.
  - Order: first the guard in time, then the ceiling if the check is still slow.
- 2026-12-29T10:36Z started
- 2026-12-29T11:14Z The estimate: reading back no longer moves it since T1622. It now counts the compressed size too, with tests from the recorded series (local commit, not pushed, not yet run on an image).
- 2026-12-29T11:14Z Why the guard was late in the two runs with swap on disk is read from the recordings, without new runs; the details are with the coordinator.
- 2026-12-29T11:15Z The guard's estimate of what is left counts again what compressed memory really costs, without being fooled by memory that comes back. Tried on four recordings; an image run is next.
- 2026-12-29T22:55Z Small computers: started on branch base/guard-small; the guard is to only watch where the whole memory is too small for its fixed limits (seen on a 2 GB virtual machine).
- 2026-12-29T22:59Z Small computers: under 3072 MiB of memory the guard now only watches and says so in the journal. Unit tests red then green (88). A trial on a hosted runner (2048 MiB, and MG1 at 4096) is running.
- 2026-12-29T23:32Z Small computers, tried at 2048 MiB (run 52635666611): the old program paused the apps at 1022 MiB of room, the new one paused nothing and wrote 'would pause'. MG1 at 4 GiB passed, 45 checks (run 52632367148). Branch base/guard-small, to be read.
- 2026-12-29T23:32Z Under 3072 MiB of memory the guard only watches, and the system's own limits act as in an image without pausing. Read and accepted for image 31.
  - In a trial with 2048 MiB the old program paused at sign-in and the new one did not. With 4 GiB every row passed as before.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
