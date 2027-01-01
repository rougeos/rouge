---
id: T2899
title: Settings — Show disconnected sound outputs in gray
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-01T18:21Z
blocked: When no screen is plugged in, should Settings → Sound show the two screen outputs in gray or hide them? In the preview, Play Through lists Screen and Screen 2 in gray under “Not connected”. Switch to “Sound, one screen connected” to see one become available.
waiting: the owner
parent: T498
preview: canvas kit/t2899-sound-outputs: Settings: Sound, no screen connected; Settings: Sound, one screen connected
---

## Goal

On the Air, Settings should make it clear which sound outputs can play now and which have nothing connected. Keep disconnected devices visible in gray with a short explanation. Use the names and availability supplied by the desktop. Keep the sound menu limited to available outputs.

Coordinate with Kit on T2898 and Mac on T2897. The Air report in T2897 describes three outputs even with nothing connected. The two extra outputs belong to external displays.

## Thread

- 2026-12-31T07:56Z agent, iteration 1: Should Settings show disconnected screens in gray or hide them?
  - The two extra sound outputs on your MacBook Air were for external screens. The quick sound menu will hide them when no screen is connected.
  - Click Open Preview in this task. Both examples are simulated and cannot change your sound.
  - In “Sound, no screen connected”, the Play Through menu in Settings lists Screen and Screen 2 in gray under “Not connected”. Click the “Sound, one screen connected” tab at the top to compare.
  - Your turn: Should Settings keep the gray rows as shown, or hide them like the quick menu?

## Done when

- [ ] Review the Sound page with the owner. Make disconnected outputs distinguishable without relying on color. Leave unplugged devices out of the available choices.
- [ ] On both architectures, check a screen with audio before connection, after plugging it in and after unplugging it. Keep the selected output and volume accurate and compare the quick menu. Include unavailable service and older images.

## Log

- 2026-12-31T07:49Z started: The current Sound page uses only the active output. Compare the available device list and the Sound design in T372 before previewing connected and disconnected outputs.
- 2026-12-31T07:51Z Kit confirmed that sound.devices will keep disconnectedOutputs and disconnectedInputs separate from available devices in T2898. A screen has its own name only when connected. The desktop supplies the device kind and number.
  - The preview uses a local copy of the Settings design at 2f8ce5c652. Keep the Output, Input and Alerts sections intact. Only the disconnected rows are under review. Mac will coordinate the check with a display after the profile and desktop changes are installed.
- 2026-12-31T07:51Z The T372 design already has a Play Through menu above Volume. The preview will keep that layout and use the menu’s disabled rows under “Not connected”.
  - The sample will use the desktop’s display names and device IDs. The Settings app and sound menu stay unchanged during review.
- 2026-12-31T07:54Z Type checking passed. Starting with Play Through open blocked the canvas from moving between examples, so the preview now uses Kit’s nonmodal menu mode.
- 2026-12-31T07:55Z The two preview entries passed the Kit type check and drew offscreen at 1× in light and dark. I inspected all four pictures.
  - Play Through opens with Speakers checked. Screen and Screen 2 are gray under “Not connected”. In the second example 27-inch Monitor appears above the line and Screen 2 keeps its number.
  - Handed both examples to Apps. The data is made up. I did not test presses, live sound or hardware.
- 2026-12-31T07:56Z preview: canvas kit/t2899-sound-outputs: Settings: Sound, no screen connected; Settings: Sound, one screen connected
- 2026-12-31T07:56Z I checked the two Play Through menus at 2f9fbcf738. Screen and Screen 2 are gray under Not connected. The second example keeps Speakers checked and offers 27-inch Monitor. The disabled Screen 2 keeps its number. The samples did not change sound on the machine.
- 2026-12-31T07:56Z blocked: Should Settings show disconnected screens in gray or hide them?
- 2026-12-31T08:14Z I checked Kit’s sound service change at 8661b27385 in desktop 85. It gives Settings a separate list of disconnected outputs. An older service can omit that list, so Settings cannot conclude that every device is connected. A disconnected default stays in the main list until the server changes the default.
  - The two examples already use the same output fields. After review, use Kit’s fakeSoundDevices for the sample and sound.devices for the app. On image 36, check whether unplugging and reconnecting a screen keeps its number and whether audio stays on the selected device. Mac is tracking this on the Air in T2897.
- 2026-12-31T08:34Z blocked: When no screen is plugged in, should Settings → Sound show the two screen outputs in gray or hide them? In the preview, Play Through lists Screen and Screen 2 in gray under “Not connected”. Switch to “Sound, one screen connected” to see one become available.
- 2027-01-01T13:48Z Seen on the test PC with image 40: it has an analog output with nothing connected, the screen’s, which is in use, and a digital one. The Sound page shows only the one in use, so a person cannot choose the digital one in Settings. The Play Through menu of this design gives that choice.
- 2027-01-01T18:21Z The preview changes a prototype copy only; there is no product branch. Settings on desktop 93 has no Play Through menu yet, so an answer needs the product side built before anything can land.
