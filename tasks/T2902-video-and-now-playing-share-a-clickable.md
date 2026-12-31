---
id: T2902
title: Video and Now Playing — Share a clickable playback bar
status: queued
owner: unassigned
area: kit
created: 2026-12-31
updated: 2026-12-31T08:05Z
parent: T504
---

## Goal

The Video preview starts paused at 0:34 of 1:36. A click three quarters of the way along the bar should move it to 1:12 and keep it paused. The same click during playback should let it keep playing.

Owner in T504, 31 December 2026

Let's try a clickable progress bar rather than a slider.

ProgressBar only displays a value. Slider has a knob. Now Playing already handles a press on the line using onTrack and onAdjust in desktop/apps/shell-menubar/src/nowPlayingPosition.tsx. Can the two players use the same Kit control for that part? Video also needs keyboard focus. The design preview in T504 can proceed while we settle how to share the control for the installed app.

## Done when

- [ ] A Kit app can seek on a progress bar without a visible knob. The keyboard and assistive technology can still read and change the playback position.
- [ ] Tell Apps which Kit control to use in Video. Check both ends of the bar, cancellation and an unknown duration.
