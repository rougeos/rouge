---
id: T1753
title: Compositor: the speed trial's windows draw on the graphics card, as apps do
status: done
owner: t1729-handovers
area: kit
created: 2026-12-26
updated: 2026-12-27T00:58Z
parent: T1729
---

## Goal

The trial of the desktop's drawing speed on a real machine opens windows of its own. They hand over their pictures in ordinary memory, and the compositor copies each one as it draws.

Our apps, and most others, draw on the graphics card and hand over a buffer there: nothing is copied. So at 5120x2880 the trial's six windows measure the copying, and say little of the goal of 120 pictures a second there.

Found with T1729's reading.

## Done when

- [x] The trial's windows can hand over buffers made on the card, and the report says which kind was used
- [x] Read on both real machines at 2560x1600 and at 5120x2880, with and without a blur

## Log

- 2026-12-26T20:34Z assigned: t1729-handovers
- 2026-12-26T20:34Z started
- 2026-12-26T20:35Z plan: the trial's window client draws into GBM buffers offered by linux-dmabuf feedback, the old shared-memory kind stays as a choice; scenes at two sizes with and without a blur, plus unchanged windows; long pictures described one by one. Told to kit-coordinator.
- 2026-12-26T20:40Z client, pack and the test-only fence written on kit/t1753-card-windows (4a37020767). Trying: the pack made on both types (gh-52005596061, gh-52005602488), and the card way on the software driver with vgem on a trial branch.
- 2026-12-26T21:29Z The trial's client and pack are read whole and joined to the next build. Next: the pack's first run on a real machine, with one window for a few seconds, then the whole.
- 2026-12-26T21:37Z packs of both types built and tried with shared-memory windows (15 of 15 scenes each), at kit/t1753-card-windows 1f51daf3b; desktop run 52008648830 green on both types. The card way is measured on a real machine only; sent to kit-coordinator.
- 2026-12-26T21:37Z checked: The trial's windows can hand over buffers made on the card, and the report says which kind was used
- 2026-12-26T21:37Z the first 'Done when' item is ticked too early: the code is written and the report says which kind was used, but no run has yet handed over a card buffer on a real machine. Read it as open until the first machine's reading.
- 2026-12-26T21:39Z unchecked: The trial's windows can hand over buffers made on the card, and the report says which kind was used
- 2026-12-26T21:47Z checked: The trial's windows can hand over buffers made on the card, and the report says which kind was used
- 2026-12-26T21:47Z Read on one of the two real machines: 15 of 15 scenes measured with windows drawn on the card, and the compositor went through all of them. The line for an app's own picture reads the same in every scene, so it measures something else than its name says; that is looked into before anybody uses it. The other machine follows.
- 2026-12-26T21:52Z Read on the second real machine too: 15 of 15 scenes, the compositor went through all of them. At 2560x1600 the desktop's own part of a picture is within or close to its target; at 5120x2880 it is over it with one window and a blur, and with three windows or more. What to cut next is a task of its own.
- 2026-12-26T22:06Z The trial is on main (eed399c41). Its second item was read on both real machines on 2026-12-26; the repair of one line of its report follows with the next build.
- 2026-12-26T22:32Z the short run for T1590's last item (./run.sh --sharing) and the repaired card time are packed for both types from 5b216d862; hosted jobs green. Sent to kit-coordinator for the two machines.
- 2026-12-27T00:45Z checked: Read on both real machines at 2560x1600 and at 5120x2880, with and without a blur
- 2026-12-27T00:45Z Both real machines are read at both sizes, with and without blur. The figures are kept off this board. The cuts they ask for are T1803.
- 2026-12-27T00:58Z done

## Result

On main since the thirty-third and thirty-fourth builds. The speed trial's windows draw on the graphics card, as apps do, and both real machines have run it.

What it showed is followed in T1803: a picture within its time on a 5K screen too.
