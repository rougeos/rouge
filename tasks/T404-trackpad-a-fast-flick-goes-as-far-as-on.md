---
id: T404
title: Trackpad: a fast flick goes as far as on macOS (growth with speed, and the glide it launches)
status: in-progress
owner: trackpad agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:49Z
---

## Goal

A fast flick on the trackpad goes as far as it does on macOS.

The owner, on the laptop running a trial compositor, 2026-12-21 (relayed by the Mac hardware's coordinator), on the setting that damps slow strokes and leaves fast ones flat:

"Scrolling slow feels good. Scrolling with fast flicks feels WAY slower than macOS. We must be missing something. Work together with the kit agent to understand."

What is known:
- the laptop's pad, as the compositor receives it, gives the same distance per millimeter at every finger speed, up to the fastest flicks measured;
- our mapping can only damp slow strokes: its factor rises with speed toward a ceiling and never goes above it;
- our apps compute the glide after the fingers lift themselves, on every system, from the speed of the last movement they were sent. On macOS that movement arrives already multiplied at high speed by the system, so both the stroke and the glide it launches are larger there.

So the likely missing piece is growth above one at high finger speed, which the glide then multiplies. To be shown by measurement, not assumed: the speed window at the start of a short flick, and what the last movements before the lift are mapped to, may also cost distance.

Clean room, as the owner set it for the trackpad work: values come from behavior seen from outside (what our own app receives on each system for the owner's own strokes), never from another system's tables.

## Done when

- [ ] Measured: for the owner's fast flicks, what our app receives and how far the list travels in all (stroke and glide), on the laptop with our compositor and on macOS; and where the difference comes from (speed growth, the glide's launch speed, the speed window).
- [ ] The compositor's mapping can grow above one with speed, with its parameters changeable on a running session; unit checks; slow strokes keep the feel the owner called good.
- [ ] Tried by the owner on the laptop; their words recorded; the defaults set from what they settle on.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T03:46Z started
- 2026-12-22T03:48Z The owner's words on preset G (a curve that keeps rising with finger speed: about half of flat when slow, 2.5 times at the fastest flicks), relayed by the Mac coordinator, 2026-12-22T03:48Z: "Yeah that's better." So growth with speed is the missing piece, as read. H (a stronger rise) is next, to compare flick distance against slow precision.
- 2026-12-22T03:48Z The owner, 2026-12-21, relayed by the Mac coordinator, after the trials of single presets:
  - "But also, you should be able to demonstrate that without needing my help."
  - So the curve is no longer found by asking the owner to flick each candidate. It is fitted and shown by measurement: the strokes already recorded on the laptop's pad (slow, medium and fast, 9 to 690 mm/s) are replayed with their real timings through the compositor's mapping into a real app of ours, the total travel (stroke and glide) is read from the app, and it is compared with the travel of the owner's own strokes recorded on macOS. The owner is asked again once, with a curve already shown to match for slow strokes and for flicks.
- 2026-12-22T03:49Z Plan changed by the coordinator, from the owner's word ("you should be able to demonstrate that without needing my help"): no more single presets for the owner. A replay rig comes first.
  - The laptop's recorded strokes are replayed with their real timing through the compositor's mapping into our scrolling, and compared with the owner's own strokes on macOS, replayed through the same scrolling. Then a curve is fitted class by class, and the owner gets one command to try with the table.
