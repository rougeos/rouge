---
id: T3149
title: Menu bar overlay: do not show overlay pill when adjusting Control Center sliders
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T00:29Z
---

## Goal

Adjusting volume via the Control Center slider (and similarly brightness slider or Sound menu slider, where the user is already dragging an on-screen slider) should NOT drop down the top menu bar overlay pill (barCenter.tsx / useBarCenter).

The overlay pill should appear for hardware volume/brightness keys (and external/remote changes if appropriate), not redundantly drop down over the top bar while the user is directly adjusting the slider in Control Center.

The owner, 2027-01-01: "Also: updating the volume through the control center slider should not bring down the overlay slider."

## Done when

- [ ] Changing volume via the Control Center slider (or Sound menu slider) does not bring down the top-bar volume overlay pill
- [ ] Changing brightness via the Control Center slider does not bring down the top-bar brightness overlay pill
- [ ] Hardware volume and brightness keys still bring down the top-bar overlay pill as before
- [ ] Verified by unit/shell tests on both architectures

## Log

- 2027-01-01T23:52Z Owner (2027-01-01): '(Same for brightness/mute of course)' — cover volume, mute, and brightness changes made via Control Center / Sound menu sliders & toggles (no top-bar overlay pill when changed on screen; hardware keys still show it).
- 2027-01-01T23:55Z started
- 2027-01-01T23:55Z Made, for Desktop 96. The brightness already followed its keys alone; now the volume and the mute do too. A change on screen, in Settings or by an app shows no pill. One thing goes with it: a headset's own volume buttons, where the headset changes the volume itself, show none either. The check of the bar has a part for it
- 2027-01-02T00:29Z The bar's checks are green on arm64: each volume and mute key shows the pill, and in 90 looks while the volume and the mute changed by no key there was none. The whole run of Desktop 96 is going on both processors
