---
id: T1925
title: Progress ring: the spinner's ring fills as work goes on
status: done
owner: t1925-progress-ring
area: kit
created: 2026-12-27
updated: 2026-12-28T07:14Z
parent: T1609
---

## Goal

The standard spinner can also show how far something is.

The owner chose the ring for this reason, 2026-12-27 (T1609): "I like with D that it can also be used as a progress bar that fills over time."

It starts when T1609's spinner is on main.

## Thread

- 2026-12-27T15:28Z agent, iteration 1: Software's Updates page with made-up downloads: the ring takes the place of the Update button, turns while it prepares and then fills, with the percentage under the name.
  - Press Update or Update All; Slower and Start Again are under the window.
  - your turn: is this the ring for an app that updates? (answer in the inbox)

## Done when

- [x] The library has a ring that fills from 0 to 1 in the spinner's drawing and sizes, and moves evenly between values
- [x] It says its value to a screen reader, and the page says when a ring is used and when a bar
- [x] Going from not knowing how long to knowing it is one movement, without a jump

## Log

- 2026-12-27T13:09Z assigned: t1925-progress-ring
- 2026-12-27T13:09Z Starts now: the owner asked for it on the store's Updates page (T508, 2026-12-27): "Let's have a spinner with progress or something (or new standard spinner supports progress)." The way of drawing is planned first, then a round with the owner.
- 2026-12-27T13:09Z started
- 2026-12-27T13:10Z Read the renderer (pin fe146d9): an icon is a fixed raster, but a canvas stroke can be trimmed by a live value on the drawing thread (El::live_trim), and turned by live_rotation. So no renderer patch is needed; plan sent to kit-coordinator, waiting before code.
- 2026-12-27T13:10Z Plan sent. Waiting for kit-coordinator's answer before code.
- 2026-12-27T13:14Z First build of the design is pushed (kit/t1925-progress-ring): backend arc.rs draws both the turning and the measured arc, Spinner takes a value, the bar's motion rule moved to useShareMotion.ts, canvas entry 'Spinner: progress'. Not compiled yet; a hosted job does that, takes pictures and a film and compares with today's spinner.
- 2026-12-27T13:26Z First hosted run gh-52114068293: compiles, core tests pass, the change from turning to a share has no hop in the off-screen film. Drawing the turning arc ourselves cost up to 2.7 times more CPU per frame than today's loop and was about half a pixel heavier, so by the coordinator's rule the unknown state is today's icons again and the arc takes over from the loop's place. Second build pushed.
- 2026-12-27T13:46Z Pictures and a film are ready for the coordinator (hosted runs gh-52115439057, gh-52116689156, gh-52117271582).
  - Unknown state is today's spinner: same element, same CPU per frame; a known ring at rest draws no frames.
  - Turning to share and back: no hop in the film.
  - Short of done the ring now keeps a gap, so 99% does not read as done.
  - Not yet: behaviour checks with faults, documents, change note, the owner's round; nothing built on the owner's Mac.
- 2026-12-27T13:51Z Coordinator's four changes made (11a21d831): share spread over the ring to the last percent, an updates page entry (Spinner: progress) with the table moved to Spinner: shares, list's ink on selected rows in yellow and blue. Pictures and film in hosted job gh-52118301473.
- 2026-12-27T13:59Z Pictures and a film of the updates entry sent to kit-coordinator (11a21d831; gh-52118301473 types and canvas, gh-52118907102 film). Seen in the film: the button's place is empty ~0.6 s after the press (the spinner's wait and fade); asked how to treat it.
- 2026-12-27T14:09Z isImmediate added and the made-up download reports twice a second (03b334886). Film gh-52119946827: ring behind the words by up to 9.7 points with steps of up to 8; a travelling ring is one step behind when a report lands. Sent to the coordinator with choices for the travel rule.
- 2026-12-27T14:18Z Made-up download now steps 1-4 points (82dbd1af0); stills sent to the coordinator. Words minus ring at most 6.8 (gh-52121072597). Waiting for the coordinator's word for the Mac build.
- 2026-12-27T14:57Z Coordinator: the owner is asleep; hand in when done. Waiting for hosted job gh-52124214622 (checks after the fix), then handing in. The owner's round still needs the preview's module (T2087) or the Mac build.
- 2026-12-27T15:03Z Handed in at 2c800af09. Spinner checks 9 PASS (gh-52126577382), seven faults each caught. Not landable until the owner has seen it: the round waits for the preview's module (T2087) or the Mac build.
- 2026-12-27T15:15Z Pictures of both entries at 100% and 200%, light and dark, drawn on the Mac with the branch's hosted module (41b2c5be6, nothing compiled). Sent to the coordinator to look at before the round is posted.
- 2026-12-27T15:28Z preview: canvas kit/t1925-progress-ring: Spinner: progress
- 2026-12-27T15:28Z asked: Is this the ring for an app that updates? (1: Yes, with the percentage under the name; 2: Yes, the ring alone; 3: Not yet)
- 2026-12-27T15:28Z Round 1 posted: preview Spinner: progress (kit/t1925-progress-ring at ba54d1cae), iteration 1 and the question in the owner's inbox. Pressed through in the inspect tree (gh-52129495110): Update, Update All (disabled once all are queued), Start Again; typecheck 0.
- 2026-12-28T05:43Z The owner asked for this ring in Software's round (T508, 2026-12-28T05:37Z): "Update flow is good. Let's have history of recently updated apps under. Also, let's use the spinner as a progress bar when we know the total download size (and it can revert to indeterminate during the unknown phases like installing)."
  - So it is finished for the library now, and the question of this task is taken back: the owner sees the real ring in Software's own Updates page, with its percentage as it stands there, and judges it there.
- 2026-12-28T05:43Z unblocked
- 2026-12-28T05:44Z Restarted for the owner's round in Software (T508): origin/main merged (2562f7767), pushed; module run 52233886780. Next: the way back to turning, 0 and backwards, what a reader hears, docs and change note.
- 2026-12-28T05:45Z preview cleared
- 2026-12-28T05:47Z 75449576f: way back to turning holds mid-movement; checks spinner.back, .midway, .zero, .reader; percent rounded; updates page removed; page and change note written. Hosted jobs gh-52234255584 (checks), -268210 and -279683 (faults), -290728 (x86_64), and one on macOS.
- 2026-12-28T06:30Z checked: The library has a ring that fills from 0 to 1 in the spinner's drawing and sizes, and moves evenly between values
- 2026-12-28T06:30Z checked: It says its value to a screen reader, and the page says when a ring is used and when a bar
- 2026-12-28T06:30Z checked: Going from not knowing how long to knowing it is one movement, without a jump
- 2026-12-28T06:30Z Ready to hand in: kit/t1925-progress-ring at b0c643a4a; merges origin/main without conflicts.
  - spinner.py clean: 13 pass on x86_64 (gh-52238906977); exit 0 on aarch64 (gh-52238893890).
  - 12 faults each turned their check red (gh-52236058881, gh-52236080058; kind's two again in gh-52238893890).
  - My kind check read the value before the new share arrived (x86_64 saw 42 twice); it now waits for the change.
  - npm test 2862 pass, 0 fail, 5 skipped; types; kit tests and clippy on Linux, both feature sets (gh-52234255584); interface test (gh-52236106014).
  - macOS: Rust tests pass except the then-stale interface list; canvas pictures light and dark.
  - macOS clippy fails on unused code in files I did not change (held.rs, then popups.rs, launches.rs, shape.rs and others); none in mine.
  - Not run: the full kit workflow, a screen reader.
- 2026-12-28T07:14Z done

## Result

On main: 651375f88. The spinner's ring fills from 0 to 1, moves evenly between values, and goes from not knowing to knowing in one movement. It says its value to a screen reader. Software's updates page (T508) is its first use.
