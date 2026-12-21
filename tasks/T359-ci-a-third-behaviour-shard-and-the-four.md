---
id: T359
title: CI: a third behaviour shard, and the four slowest groups of checks read for waiting time
status: in-progress
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-21T17:11Z
---

## Goal

Every kit run's verdict waits for the slowest job, and that job has grown from 14 to 15 minutes to about 21.

Measured by the coordinator on 2026-12-21 from the log of behaviour-2 (arm64) in main's run 50832421139: 1305 s in all, 20 s of set-up, the rest in the parts. By group of checks: lists 302 s, selection-shape 156 s, window-motion 155 s, motion-set 120 s, selection-lines 73 s, fade 57 s, reload 49 s, animated-number 46 s, and about 325 s over twenty smaller groups. The shard has gained about ten parts since the 14 to 15 minutes were measured on 2026-12-18.

The cut: a third shard, so that no behaviour job runs longer than the conformance job (about 13 minutes), and a look at the four slowest groups for time that is waiting and not checking.

## Done when

- [ ] The parts of shard 2 split over two shards by measured time, the partition check passing, the new job in the workflow's behaviour matrix on both architectures
- [ ] A run on the branch where no behaviour job takes more than 13 minutes; the verdict's time before and after, in the log
- [ ] For lists, selection-shape, window-motion and motion-set: where their time goes (starts of the app, fixed sleeps, renders), and any cut that changes no check, each with its saving measured
- [ ] kit/docs/ci.md and the working rules' figure corrected by the coordinator at landing

## Log

- 2026-12-21T16:51Z started
- 2026-12-21T17:04Z Per-part times measured from behaviour-2 (arm64) of main's run 50842047245 on 94a99040. The job took 21 min; behaviour-2's stage ran 1225 s. A part's time runs from the last line of the part before it to its own last line. - lists 280 s, caret 272 s (caret_height and selection_shape), windows 131 s, motion-set 117 s, desktop 71 s (with the builds and the session), fade 56 s, animated-number 50 s, canvas-reload 46 s, cross-fade 28 s, canvas-pan 26 s, table-columns 25 s, focus-at-start 19 s, switch 18 s, shell-appearance 13 s, painter 12 s, shape 11 s, min-size 11 s, shell 10 s; the rest 4 to 8 s or less. - x86_64 gives the same order within a few seconds. - The caret checks sent one key per call, each followed by a fixed 0.25 s (408 keys in selection-shape alone). They now send each list of keys in one call, 30 ms apart. The caret part goes from 291.1 s to 172.8 s on the remote machine, with the same 84 PASS and no FAIL (remote run 20261221-165439-03d8).
- 2026-12-21T17:11Z Pushed 62e32b11 on kit/t359-third-shard with [x86_64]. - Shard 2 holds lists, switch, windows, painter, motion-set, shape, patches and focus-at-start: about 590 s of parts. It keeps every part that uses our compositor, so the compositor is fetched by one job. - Shard 3 holds the other 21 parts, about 520 s with the caret cut. - lists' 1.2 s settle after each glide is needed: in 46 of 54 glide cases frames were still drawn after the inspect's idle returned, up to about 830 ms later (remote run 20261221-170440-97dc; 253 s, 111 PASS). It is left as is. - Listed and left, as not clearly the same check: motion-set's fixed sleeps after each change of set (about 27 s), and window-motion's label measurement, one edit a row (about 50 s). - The new part fallback-fonts (T356, about 40 s) should go in shard 3 when it lands.
