---
id: T676
title: Icons: our own Wi-Fi in the shared set, with its signal levels
status: done
owner: t430-menubar
area: kit
created: 2026-12-23
updated: 2026-12-23T13:01Z
preview: canvas kit/t676-wifi-icon: Wi-Fi icon
---

## Goal

The owner, 2026-12-23: "For the menu bar project we made a new wifi icon. Let's make this a Lucide override so that it is what we use everywhere for Wifi (and also make variants with fewer bars lit up for lower signal indicators)."

The drawing is the one the owner approved in the menu bar's round (T430): a wedge and two bands, solid. It lives in the bar's canvas file only; every other place still shows Lucide's.

Split from T619, which keeps the battery and sound glyphs and the bar's clock.

## Thread

- 2026-12-23T07:27Z agent, iteration 1: Our Wi-Fi as one icon, with its weaker signals and Off
  - Full is the icon you approved for the menu bar, unchanged. Good, Weak and None are the same drawing with fewer bars lit; Off has the slash.
  - Look at them at 16, 20 and 32 pt, on the menu bar's black, on a window, on a selected row and in a list of networks. The switch at the top sets how strong the unlit bars are: 20, 30 or 40%.
  - your turn: are these right, with the unlit bars at 30%?
- 2026-12-23T11:13Z owner: Yes. Good. Ship it.
- 2026-12-23T11:14Z agent: Thank you. The unlit bars stay at 30%. Now the part that makes every place draw it by itself, then its checks, and the coordinator lands it.

## Done when

- [x] wifi in the icon set is the approved drawing, unchanged, and every place that shows a Wi-Fi icon shows it with no change of its own
- [x] wifi-high, wifi-low and wifi-zero are the same drawing with two, one and no bars lit, the others faint; wifi-off matches them; the owner has seen them in the canvas
- [x] The copies in the bar's file and in the prototypes are gone; checked on both processors; the entry in changes.md; landed

## Log

- 2026-12-23T07:20Z started
- 2026-12-23T07:20Z Started on kit/t676-wifi-icon, from main at 1f2c309d4.
- 2026-12-23T07:27Z preview: canvas kit/t676-wifi-icon: Wi-Fi icon
- 2026-12-23T07:27Z First drawings pushed (f94cd14f5, [skip ci]), for the owner to see in the canvas entry "Wi-Fi icon".
  - wifi is the approved drawing: the same path commands as in the menu bar's file, no number off by more than 0.0002 units (the set writes three decimals). The bar's entry with Wi-Fi shown, rendered before and after at scales 1 and 2, light and dark: not one pixel differs.
  - wifi-high, wifi-low and wifi-zero are the same shapes with the bars that are not lit in a faint layer, a new optional path in an icon's data.
  - wifi-off has the set's slash with a gap above it only: with a gap on both sides, three loose dots were left under it at 16 pt.
  - Drawn by a script (kit/design/icons/solid/wifi.mjs), then the set's generator. The menu bar's copy is removed.
  - Checked: the type check; the entry's pictures at scales 1 and 2, looked at. Not done yet: the renderer's side.
- 2026-12-23T11:14Z Owner, in the thread, 2026-12-23: "Yes. Good. Ship it."
  - Said of iteration 1 (f94cd14f5, entry "Wi-Fi icon"), to the question "are these right, with the unlit bars at 30%?".
  - Settled: the five drawings as they stand; the bars that are not lit at 30%.
  - Next: the renderer's side (an icon with no outline drawn filled by itself, the faint layer), the entry on the real icon and list, the tests, one proof run on the remote machine.
- 2026-12-23T11:18Z The renderer's side is written and pushed: an icon with no outline is drawn filled by itself, and its faint parts under it at 30%.
  - The entry now uses the real icon and list, with no knob. A new check reads each bar's tone from the entry's pictures; it fails on pictures drawn without the change, as it should.
  - The type check passes. One proof run is started on the remote machine: the tests of the icons and the core, and all the pictures.
- 2026-12-23T11:18Z Correction to the entry above: the proof run did not start. The remote machine refused it, with 14 GB of free disk where a run needs 15. Nothing of the renderer's side has been compiled or tested yet.
- 2026-12-23T11:18Z Asked the kit coordinator for the workflow run in place of the remote one. Waiting for the answer.
- 2026-12-23T11:21Z The kit coordinator started the full workflow run on 9cb08d562. Nothing is pushed to the branch until it ends.
- 2026-12-23T11:40Z The run's one red so far was in the canvas entry, not in the icon: the picture check took the rounded corners of the accent selection for the first and last rows' text. The words are centered.
  - The entry is fixed and pushed (bd045a639): the selected row's accent as the owner saw it, and a list of networks at rest, no longer cut at its end.
  - The macOS job and the build are green, and the icon's tones pass on the run's scale 1 pictures.
  - A proof run is now going on the remote machine for what that run did not reach: scale 2, the prototypes and the Tasks app.
- 2026-12-23T11:50Z The workflow run ended: every arm64 part is green but the entry's row, already fixed. x86_64 did not run, since an arm64 job had failed.
  - The proof run on the remote machine is second in the line.
- 2026-12-23T11:51Z The kit coordinator merged main into the branch (f60af7a66) and started the full run of the joint branch that holds it. The remote proof run is stopped: that run draws the same pictures.
  - The branch is not pushed to until it ends.
- 2026-12-23T13:01Z checked: wifi in the icon set is the approved drawing, unchanged, and every place that shows a Wi-Fi icon shows it with no change of its own
- 2026-12-23T13:01Z checked: wifi-high, wifi-low and wifi-zero are the same drawing with two, one and no bars lit, the others faint; wifi-off matches them; the owner has seen them in the canvas
- 2026-12-23T13:01Z checked: The copies in the bar's file and in the prototypes are gone; checked on both processors; the entry in changes.md; landed
- 2026-12-23T13:01Z done

## Result

On main as dd8f95933: our own Wi-Fi drawing is the Wi-Fi icon everywhere, with two bars, one bar, none lit, and off. Unlit bars are drawn at 30%, as the owner approved.
Green on arm64, x86_64 and macOS; the coordinator looked at it in light and dark, in the icon's own page and in the Control Center tiles.
