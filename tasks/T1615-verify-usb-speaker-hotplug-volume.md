---
id: T1615
title: Verify USB speaker hotplug, volume control, and mute on Apple Silicon
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-26
updated: 2026-12-26T11:17Z
---

## Goal

Verify full end-to-end USB audio speaker support on Apple Silicon (M1) and coordinate any PipeWire, WirePlumber, or desktop volume/mute fixes with os-coordinator and kit-coordinator.

Owner direction (2026-12-26):
'Some tests we'll have to do at some point: that rouge has proper support for volume control/mute on USB speakers like the ones connected to my mac right now.'

Confirm that USB Audio Class speakers enumerate cleanly via snd-usb-audio without interference from RougeSpkLoop or macaudio-acp.lua, become the default sink on hotplug, respond accurately to keyboard and UI volume/mute controls (including smooth scaling across hardware or software mixers and clean mute/unmute, plus HID volume buttons if present), and recover cleanly across unplug/replug and sleep/wake.

## Done when

- [ ] USB speakers enumerate cleanly via snd-usb-audio on bare-metal M1 without interfering with built-in speaker protection (RougeSpkLoop / macaudio-acp.lua)
- [ ] Hotplug switches default output cleanly and keyboard + UI volume up/down and mute/unmute work smoothly and accurately (zero full-volume jumps or stuck mute)
- [ ] Unplug/replug and sleep/wake restore USB speaker routing and volume/mute state cleanly, with any PipeWire/WirePlumber or desktop gaps filed and resolved
