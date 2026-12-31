---
id: T2899
title: Settings — Show disconnected sound outputs in gray
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T07:51Z
parent: T498
---

## Goal

On the Air, Settings should make it clear which sound outputs can play now and which have nothing connected. Keep disconnected devices visible in gray with a short explanation. Use the names and availability supplied by the desktop. Keep the sound menu limited to available outputs.

Coordinate with Kit on T2898 and Mac on T2897. The Air report in T2897 describes three outputs even with nothing connected. The two extra outputs belong to external displays.

## Done when

- [ ] Review the Sound page with the owner. Make disconnected outputs distinguishable without relying on color. Leave unplugged devices out of the available choices.
- [ ] On both architectures, check a screen with audio before connection, after plugging it in and after unplugging it. Keep the selected output and volume accurate and compare the quick menu. Include unavailable service and older images.

## Log

- 2026-12-31T07:49Z started: The current Sound page uses only the active output. Compare the available device list and the Sound design in T372 before previewing connected and disconnected outputs.
- 2026-12-31T07:51Z Kit confirmed that sound.devices will keep disconnectedOutputs and disconnectedInputs separate from available devices in T2898. A screen has its own name only when connected. The desktop supplies the device kind and number.
  - The preview uses a local copy of the Settings design at 2f8ce5c652. Keep the Output, Input and Alerts sections intact. Only the disconnected rows are under review. Mac will coordinate the check with a display after the profile and desktop changes are installed.
