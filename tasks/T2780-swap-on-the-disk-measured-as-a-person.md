---
id: T2780
title: Swap on the disk: measured as a person uses a computer, and swap files as on macOS
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T01:25Z
parent: T086
---

## Goal

Swap on the disk was measured in one case only: a single program that fills the memory with random data as fast as it can. That is the worst case, and in it the disk gave no more room before the biggest app is paused.

A person's day is another case: many apps open, most of them idle. The owner points to laptops with 8 GB that stay usable because they swap to a fast disk. This was never measured here.

Owner, 2026-12-30: "I don't understand how disk swap doesn't give more advantages with the speed of SSDs these days."

## Done when

- [x] Measured on a real SSD with 8 GB of memory, or memory held to 8 GB: many apps open and most of them idle, how many stay open, and how long going back to one takes, with compressed memory only and with swap on the disk behind it
- [x] The same with what is unused written to the disk while the computer has time, not only when memory is full
- [ ] It is written down what swap files on the main partition would take, encrypted by the swap code itself as macOS does it: the size of the change to Linux, what the file system asks for, and how it grows
- [ ] The owner has the figures and a recommendation: a partition, files, or both

## Log

- 2026-12-30T14:39Z The test PC runs image 31 and is free: the measurement with many idle apps comes next there.
- 2026-12-30T14:42Z The way to measure: the test PC with its memory held to 8 GB, real web pages and office documents, most of them left idle, in four set-ups from compressed memory only to a swap file that idle apps are sent to ahead of time. A script for it is being written and tried in a virtual machine first.
- 2026-12-30T14:42Z started
- 2026-12-30T14:50Z The measuring script is written; its trial in a virtual machine starts.
- 2026-12-30T19:29Z The measuring script ran all four set-ups in a virtual machine and put everything back; it is ready for the test PC. Its figures from the virtual machine mean nothing.
- 2026-12-30T19:32Z The script is read and the measurement runs on the test PC now, at most 40 minutes: four set-ups with the memory held to 7.8 GB.
- 2026-12-30T20:58Z Measuring script repaired after the first run on the test PC (dd37135d55 on base/idle-apps): task limit named and lifted for its own apps, out-of-memory kills read, pages that stop loading end a set-up, more pages. Tried in short hosted VM runs; ready for B, C and D to run again with --limit-s 600.
- 2026-12-31T00:09Z Coordinator: measured on the test PC with its memory held to 8 GB, most apps and pages left idle.
  - With compressed memory alone, as today, 144 stayed open; then all pages of the browser were ended together.
  - With a swap file on the SSD behind it 157 to 171 stayed open and nothing was ended; the measurement stopped where the computer began to stall.
  - Going back to the oldest page took under a tenth of a second in every set-up.
  - The SSD was hardly used in this: nearly all of it stayed in compressed memory. Two more set-ups that send idle pages to the SSD are measured next.
  - Our memory guard does not count room on the SSD yet and would pause apps far too early there (at 44 to 59). That has to change with the swap.
- 2026-12-31T00:51Z Measuring script has two more set-ups where the disk carries the load (small compressed pool; idle browser pages sent ahead) and records what the waiting is made of (9011081eae on base/idle-apps). Tried in short hosted VM runs; ready to run B, E and F on the test PC.
- 2026-12-31T01:19Z checked: Measured on a real SSD with 8 GB of memory, or memory held to 8 GB: many apps open and most of them idle, how many stay open, and how long going back to one takes, with compressed memory only and with swap on the disk behind it
- 2026-12-31T01:19Z checked: The same with what is unused written to the disk while the computer has time, not only when memory is full
- 2026-12-31T01:19Z Coordinator: the third measurement, on the test PC with memory held to 8 GB. The owner was right that a fast SSD matters, once it carries the load.
  - With a small pool of compressed memory and the rest on the SSD, 241 apps and pages stayed open. The ten minutes ended before memory did. Today's set-up stopped at 144.
  - About 12 GB lay on the SSD alone. Going back to the oldest page took 0.2 seconds in the middle and 0.6 at most, one page of middle age 1.0.
  - Sending idle apps ahead added nothing to how many stay open (224), and brought old pages back somewhat faster. It is left out for now.
  - The price: about 21 GB were written in those ten minutes of opening a page every two and a half seconds, far more than in ordinary use.
  - Single runs, not encrypted, on a fast PC. The first Mac is measured with the encrypted swap before the settings are final.
  - Our memory guard would still pause apps at 44. Without a change there, none of this reaches a person.
- 2026-12-31T01:25Z Results of the three runs written into os/docs/idle-apps.md (3925552c54 on base/idle-apps), and the proposal for the guard with swap on the disk (T2841) handed to the coordinator to read; no code.
