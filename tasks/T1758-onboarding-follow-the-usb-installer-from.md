---
id: T1758
title: Onboarding — Follow the USB installer from disk choice to restart
status: done
owner: Onboarding integration agent
area: apps
created: 2026-12-26
updated: 2026-12-27T08:00Z
parent: T497
---

## Goal

Use the OS stand-in for T1561 to check what setup can tell a person before and after a disk is chosen. Keep this separate from the T497 design round.

Use generated replies only. The stick has no network. T1757 takes the computer’s answers to the new disk. Account creation and the network choice belong on the installed system.

## Done when

- [x] Trace all four example disks, the required confirmations and each terminal outcome against the stand-in. Record any point where the screen would have to guess.
- [x] Demonstrate a replay with no disk access, including a changed disk and a lost connection. Identify which actions can safely be offered after interruption.

## Log

- 2026-12-26T19:12Z started
- 2026-12-26T19:13Z Read the stand-in at 2c4d6d525 and its interface. Two of the four disks can be selected, one of them with Windows and Linux.
  - Confirmation belongs to the screens. The extra tick for a shared set is specified but none of these four disks belongs to a set. I will distinguish that rule from what runs on the socket.
- 2026-12-26T19:15Z The seven stand-in cases plus a dropped Start reply ran offline in 4.51 s. The two offered plans specified 16 GiB of swap. The 16 GiB stick and the disk in use both returned DiskRefused.
  - The stick reports a 24 GiB minimum in this stage, whereas D428 calls for 64 GB. The current plan has no protection choice or setup answers. Every observed percentage was absent.
  - A changed disk refused Start and left Watch idle. Rejoining during copying returned the same plan. While looking at a new plan, Watch still showed the last successful installation. An interrupted client must compare plan identities before reporting a result.
- 2026-12-26T19:16Z checked: Trace all four example disks, the required confirmations and each terminal outcome against the stand-in. Record any point where the screen would have to guess.
- 2026-12-26T19:16Z checked: Demonstrate a replay with no disk access, including a changed disk and a lost connection. Identify which actions can safely be offered after interruption.
- 2026-12-26T19:16Z Replay and generated results are in build/t1758. A lost Start reply recovered the matching running job and its final result without resending Start. Every late Watch matched the terminal state.
  - Only not_started reported an untouched disk among the five failures. The discard failure requires switching off before reuse. No real device, service, restart, connection to a network or change to T497. Ready for review.
- 2026-12-26T19:16Z To keep the replay independent of the OS working folder, I will rerun with the four installer files read directly from the same local revision into a fresh private folder.
- 2026-12-26T19:16Z OS confirmed T1759 owns the release minimum of 64 GB in D428. Use the service’s verdict and needed_bytes for each disk. The 24 GiB limit is for TEST only.
- 2026-12-26T19:16Z Repeated from the four pinned files with the OS working folder no longer needed. The replay took 4.43 s and every field except timings matched. All seven stand-ins exited and the temporary folders were removed.
- 2026-12-26T19:17Z Independently replayed the four files from 2c4d6d525 in 4.50 seconds. All outcomes matched. Recovery used 26 Watch calls instead of 27. Reconnecting during copying found the same plan. Discard the previous plan’s success when a Start reply is lost and follow the matching operation without repeating Start.
  - With no percentages reported, show the actual step. The shared disk warning was a local check only. T1757 imports suggestions that the person reviews on first start.
- 2026-12-26T19:17Z done
- 2026-12-27T07:41Z OS clarified the installation screen for T1759. Show the required disk size in decimal GB and rely on the service to allow a disk up to 5% under the advertised size.
  - The installer chooses the system and swap space. Neither needs a prompt.
- 2026-12-27T08:00Z OS T1759 can report an unreadable installation source during Watch as well as Plan. Its failure note will say when the disk was already erased. Preserve the complete warning.

## Result

Verified all four simulated disks and seven outcomes, plus a dropped Start reply. A changed disk requires a new plan and confirmation. Only the early failure guaranteed no writes among the five failed installations.
The offline trial touched no real disk and tested no visible setup, restart, protection choice or transfer of answers.
