---
id: T2952
title: Share an environment’s color across Settings, Terminal and linked app icons
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T2726
---

## Goal

Settings lets the person change the color of each environment’s terminal icon. Terminal needs to show the same color after a rename, restart or change in Settings. The owner wants the color available for linked app icons too (T2726, December 31).

Agree with OS and Apps on the value and the way Settings changes it. A linked app can refer to more than one environment. Agree on where the color appears before changing the desktop.

## Done when

- [ ] Settings and Terminal can read the same color, change it in Settings and observe it in Terminal. Include the fake and an older service.
- [ ] Describe how linked app icons can use the same value and keep the app and environment identifiable without relying on color alone.

## Log

- 2026-12-31T12:19Z Proposed to OS and Apps: the environment keeps a color word beside its name; OS picks it at random when the environment is made, Settings changes it with a call of its own, and Terminal follows without a restart. A missing or unknown word shows the plain icon.
  - How a linked app's icon shows it is a look for the owner, after the round in T2726.
- 2026-12-31T12:19Z Agreed with OS: eight colors, red, orange, yellow, green, teal, blue, purple and pink. A new environment gets one that no other has. The shades for light and dark follow what the owner approves in T2726.
- 2026-12-31T12:46Z Reading and changing the color is built with T2940. How the color looks, on the Terminal's icon and on linked apps, waits for the owner's round in T2726.
- 2026-12-31T13:10Z assigned: t2953-dialog-size
- 2026-12-31T13:10Z The owner approved the eight colors as the preview shows them (T2726, 2026-12-31 12:59Z: "Great. Ship it!"). The library now gets one icon with these colors for Settings and Terminal. How linked apps show it is not decided and gets a look of its own.
- 2026-12-31T13:10Z started
- 2026-12-31T13:11Z The library's icon for an environment, for Apps to build on: EnvironmentIcon from @rouge-kit/components.
  - color: red, orange, yellow, green, teal, blue, purple, pink or undefined (required). The same words as T2940's EnvironmentColor. Undefined or another word draws the plain graphite Terminal tile.
  - size: small (20 pt), medium (28 pt, as the approved preview) or large (40 pt) (required).
  - label: the environment's name, or undefined where the name is written beside the icon (required).
  - testID: optional.
  - environmentColorName(color) gives the color's translated name for the picker.
- 2026-12-31T13:16Z EnvironmentIcon and environmentColorName are on kit/t2953-dialog-size (2001726ad6), names in seven languages (drafts). Pictures against the approved preview are next, once the Mac module is built.
- 2026-12-31T13:25Z EnvironmentIcon drawn off screen beside the approved preview's own tile, all eight colors and none, at 20, 28 and 40 pt: 0 pixels differ in light and in dark.
- 2026-12-31T14:56Z EnvironmentIcon and environmentColorName are in build 87 (56b00b67f3), the icon with no pixel of difference from the approved preview. Settings and Terminal still have to use them; the seven translations of the colors are drafts.
- 2026-12-31T16:17Z No agent is at work on it: the library's part is finished and in build 87 (pushed, e61c9b154a). Its whole run on both processors is 52995873507; the task is looked at again when the build lands on main.
- 2026-12-31T17:57Z No agent is at work on it: the piece is finished and in build 87 (7bc7500e27). Its desktop run 53009610166 is green; its framework run 53009606306 is going, nothing red so far. Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: Settings and Terminal on an image, and how a linked app shows its environment, which gets a look of its own.
