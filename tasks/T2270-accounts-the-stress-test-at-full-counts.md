---
id: T2270
title: Accounts: the stress test at full counts ends within its limit again
status: done
owner: t2270-full-counts
area: os
created: 2026-12-28
updated: 2026-12-28T06:04Z
parent: T1500
---

## Goal

The account service's stress test at its full counts ends again, with every count as it is.

On 2026-12-28 a run at full counts (accounts run 52191402074, on the images of base run 52185682085) lost 6 of its 12 jobs to the limit of 75 minutes: `F` at 70 of 100, the three `P-power` jobs at 50 to 60 of 100, `B-power` at about 60 attempts, and `O`.

Nothing it had reached was wrong. But a test that cannot end proves nothing, and this is the one that shows that a power cut never loses an account.

- The jobs are cut smaller. The counts of spec 04 section 14.1 are not lowered, and the limit is not simply raised.
- What takes the time is measured: how long one attempt takes now, against the last full run that ended.

## Done when

- [x] One attempt of P-power, B-power and F is timed by its steps, now and in the last full run that ended
- [x] Every job of the full counts ends in 50 minutes or less on an ordinary runner, and the counts together are those of spec 04 section 14.1
- [x] One run at full counts is green on an image of the fifteenth joint branch or later, and its results are in spec 26 section 13
- [x] os/docs/ci.md says when the full counts run: at least before an account change that touches how a folder is opened, closed or re-keyed lands

## Log

- 2026-12-28T01:28Z started
- 2026-12-28T01:28Z assigned: afcfcc9b917173724
- 2026-12-28T01:28Z assigned: t2270-full-counts
- 2026-12-28T01:31Z Measured, runs 49717331294 (2026-12-16) and 52191402074: a power-cut attempt took 45 s and takes 62 s. Most of the growth is the harness: the guest driver grew from 81 to 305 KB and is typed over the serial console after every boot (about 25 s now, about 10 s then). Boot is faster (10.8 to 6.8 s to the console), so is a password change up to its commit (4.9 to 3.8 s).
  - Sign-in alone, single calibrated request: 1.08 s then, 1.50 to 1.83 s in the two short runs of today; sign-out 0.06 to about 0.24 s. That is the part a person would feel.
- 2026-12-28T01:37Z Sign-in's growth is the decided 12 passes (T1135), not a regression: opening the key slot now takes 1.42 to 1.72 s of a 1.50 to 1.81 s sign-in alone, then at most about 1.0 of 1.08 s; nothing above 0.1 s is left over. Under two at once it is 3.1 s: one derivation 1.71 s and the rest mostly behind the other.
  - Sign-out 0.06 to 0.24 s: the growth is in its systemctl calls (0.16 to 0.18 s of the request), new since 2026-12-24: the sign-in screen put forward first (T1306, 0.07 s of them) and the session's unit stopped (T1317), later the terminal's note (T1980). Expected work, not a regression.
- 2026-12-28T02:22Z Two commits on base/full-counts: the file push is gzipped and checked by sha256 (short jobs on the images of run 52198118399: a boot costs about 20 s less, the ten jobs 168 runner-minutes against 197; run 52203446643 green); the full counts are split into 24 jobs, the short test as before, and the verdict step is red when any one job is missing. The run at full counts is started.
- 2026-12-28T03:11Z Full counts, run 52209001053: 24 jobs, the longest 45 minutes; every stress line passes with every count as in spec 04 section 14.1. The run is red on PT alone: in the 10 jobs with 40 or more starts, the 40th start stalls 37 to 52 s before the firmware loads (44 to 65 s, limit 30). No account failure. Not green, so that item stays open; results are in spec 26 section 13 on base/full-counts.
- 2026-12-28T03:16Z Found by the coordinator: from f86e196bc the short test's P-power and P-kill rows could not start (they passed a name where a job's number is taken). Fixed, with a test that starts every row of the table up to its first machine; it is red on the old head for both rows. A short run on the new head is started.
- 2026-12-28T03:17Z The 40th start: a probe (branch base/vars-probe, not to land) starts one machine 41 times and counts the firmware's variable store's entries by name and state after each, through accounts.yml with one job of its own.
- 2026-12-28T03:41Z The 40th start is the test firmware's (run 52215718385, one machine started 41 times): each start appends 21 entries, 5,296 bytes, to its variable store (6 ConOut, 4 ConIn, 4 ErrOut, 4 BootOrder, the boot entries of its own shell and grub, its counter); used bytes 25,092 after start 1, 46,276 after 5, 226,340 after 39; the 40th start rewrote it to 17,340 and took 55 s against 13. Nothing of systemd-boot's or ours grows. The test now tidies the store before a machine's 31st start and every 30th after; the limit is unchanged. The ten red parts are running again.
- 2026-12-28T03:41Z Short run 52215582529 (head 4ce0fd97f, images of 52198118399's base): green, read whole: 227 pass and 2 recorded of 229 results, 10 of 10 stress lines pass, all 43 request and person time checks pass.
- 2026-12-28T04:07Z Merged into the sixteenth joint branch (6dd1f0161). Every definition compared after the split: the same. Full run 52221675647.
- 2026-12-28T04:29Z The ten parts that were red are green (run 52218648761, head 5a71e305b, images of 52198118399's base): 30 of 30 results pass, every count exact, no start of the ten jobs over the limit. With the short run 52215582529 this is what the coordinator asked a green run to be. The probe branch base/vars-probe is not to land.
- 2026-12-28T04:30Z checked: One attempt of P-power, B-power and F is timed by its steps, now and in the last full run that ended
- 2026-12-28T04:30Z checked: Every job of the full counts ends in 50 minutes or less on an ordinary runner, and the counts together are those of spec 04 section 14.1
- 2026-12-28T04:30Z Read by the coordinator: the ten parts' results are 30 of 30. The 24 jobs of run 52209001053 without the 40th start's stall, these ten, and the short run together are the green full counts this task asks for.
  - Items 3 and 4 are ticked when the sixteenth is on main: spec 26 section 13 and os/docs/ci.md come with it.
- 2026-12-28T06:04Z checked: One run at full counts is green on an image of the fifteenth joint branch or later, and its results are in spec 26 section 13
- 2026-12-28T06:04Z checked: os/docs/ci.md says when the full counts run: at least before an account change that touches how a folder is opened, closed or re-keyed lands
- 2026-12-28T06:04Z done

## Result

On main with the sixteenth joint branch. The full counts run in parts of 50 minutes or less, were green on the fifteenth's image, and the documents say when they run.
