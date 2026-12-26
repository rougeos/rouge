---
id: T1676
title: Web view: a probe for the sandbox trial
status: done
owner: t1659-web-engine
area: kit
created: 2026-12-26
updated: 2026-12-26T14:32Z
parent: T1656
---

## Goal

The sandbox trial of the web engine's page (T1659, section 3, step 3) needs a small program that stands where a web page's process would stand, and shows what it can reach from there.

The OS coordinator runs the whole trial and reads this program's source before it runs. It is a trial tool: it never goes into an image.

A line that says "refused" is worth nothing if the same try would have been refused anyway. So each try is also made with the walls left out.

## Done when

- [x] One small program asks Flatpak's portal once for a smaller sandbox without network, and makes 20 copies of itself there, each under the picture helper's own Landlock rules and system call filter
- [x] From one copy it tries a file of the person's, a file of the app's, a network address, the bus, a signal to another copy, a trace of it and its memory, and prints a line for each
- [x] The same tries with the walls left out succeed where they can, so that each refusal was first seen to be possible
- [x] It touches only what it made itself, and no copy is left when it ends
- [x] The copies' part has run on a hosted runner; the OS coordinator and the Kit coordinator have its path, how it is built and how it is started

## Log

- 2026-12-26T13:50Z Plan sent to the coordinator: each try is made with no walls, with each wall alone and with both, in three places; the walls are the picture helper's own file
- 2026-12-26T13:53Z The probe is written and pushed: desktop/web-runtime-eval/sandbox-probe on kit/t1676-web-probe
  - Two hosted jobs build it and run the copies' part, x86_64 and arm64. They also run it with walls taken out, and kill it at 60 moments to see that no copy stays
- 2026-12-26T13:57Z The copies' part ran on both processors: behind both walls all 12 tries that can be made there are refused, and each was reached with no walls
  - With walls taken out on purpose the lines go red
  - Two things in my check itself are being repeated: one expected result was wrong, and after a kill it counted processes by name, dead ones among them
- 2026-12-26T14:03Z checked: The same tries with the walls left out succeed where they can, so that each refusal was first seen to be possible
- 2026-12-26T14:03Z checked: It touches only what it made itself, and no copy is left when it ends
- 2026-12-26T14:03Z checked: The copies' part has run on a hosted runner; the OS coordinator and the Kit coordinator have its path, how it is built and how it is started
- 2026-12-26T14:03Z The probe is ready and sent to both coordinators: kit/t1676-web-probe at 58bd62230
  - Seen on hosted x86_64 and arm64: behind both walls all 12 tries that can be made without Flatpak are refused, each was reached with no walls, and three faults put in on purpose go red
  - Killed 80 times while its copies lived: none survived
  - Not seen: the portal's part and the package. The first run is the OS coordinator's, so the first two items stay open
- 2026-12-26T14:03Z blocked: Waits for the OS coordinator: they read the source, then run the trial on their test machine. Nothing is left for the probe's author until then.
- 2026-12-26T14:06Z checked: One small program asks Flatpak's portal once for a smaller sandbox without network, and makes 20 copies of itself there, each under the picture helper's own Landlock rules and system call filter
- 2026-12-26T14:06Z checked: From one copy it tries a file of the person's, a file of the app's, a network address, the bus, a signal to another copy, a trace of it and its memory, and prints a line for each
- 2026-12-26T14:06Z Run by the OS coordinator on the x86_64 test computer: 14 PASS, 0 FAIL, 0 UNSEEN, with nothing added to the permission ceiling, and nothing left behind
  - One repair after it: the home folder's top cannot be written on our system, so the person's file now goes to ~/user. Both hosted jobs run again with it
- 2026-12-26T14:09Z The repaired probe, d4afce772, ran green on hosted x86_64 and arm64, also with a home laid out as ours: 12 PASS each, the three faults go red, 40 kills each and no copy survived
  - Its files and their sums are sent to both coordinators
  - Not seen: this head under Flatpak's portal; the run on the test computer was 58bd62230
- 2026-12-26T14:32Z done

## Result

On main in fd232c3db: desktop/web-runtime-eval/sandbox-probe. It passes on hosted machines of both processor types, and an earlier form passed on a real x86_64 machine.
- What stays open: a machine with 16 KiB memory pages, which needs an image that has them (T1674).
