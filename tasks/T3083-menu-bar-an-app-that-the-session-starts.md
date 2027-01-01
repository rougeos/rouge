---
id: T3083
title: Menu bar: an app that the session starts by itself has no Quit under its name
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T19:06Z
parent: T3030
---

## Goal

Seen on the test PC with image 41: the menu under Demo's name has Hide, Hide Others and Show All, but no Quit. Control-Q does quit it.

Demo was started by the dev image's session at the sign-in, in a unit of its own (`app-com.rougeos.Demo@63d8cdf2.service`), and was in front.

The bar leaves Quit out where the compositor names the app in front without an id (`useAppNameMenu.ts`). By reading, the compositor does understand a unit's name of this form (`awake.rs`, its tests). So the cause is somewhere else, for example that Demo has no entry among the installed apps.

Today only our two test apps start like this. An app that a person lets open at the sign-in would matter.

## Done when

- [x] The cause is known, and it is known whether an app that a person lets open at the sign-in is concerned
- [ ] An app in a unit of its own has Quit under its name, however it was started, in a check that is red before
- [ ] Where a program truly cannot be asked to quit, the menu says so or the reason is written down

## Log

- 2027-01-01T18:29Z started
- 2027-01-01T18:30Z Read of the code: the compositor gives a program its app by its unit only where the image has a desktop entry of that id; the dev image's Demo, Tasks and Messages have a declaration and no entry. A unit test of the compositor for this is pushed (d0a942ddd2) and running.
- 2027-01-01T18:35Z Cause shown by the compositor's own test (hosted run, green): a unit app-ID@….service or @autostart gives the id only with a desktop entry; without one it gives none. The dev image's three apps have no entry. No person's app is concerned today: nothing lets one open at the sign-in yet, and apps that come back are installed ones.
- 2027-01-01T18:35Z checked: The cause is known, and it is known whether an app that a person lets open at the sign-in is concerned
- 2027-01-01T18:41Z Correction to the goal: no app of a person's is concerned; only the dev image's three apps, which have a declaration and no desktop entry.
  - Repair, pushed as 242780ba28: the compositor also takes an app that the image declares with a window (kit.hasWindow true), so the desktop's own pieces stay what they were. Checks: compositor unit tests, a headless step, and the bar's menu check with an app that is only declared. Hosted runs on both processors are under way.
- 2027-01-01T19:06Z Green on both processors (hosted runs at 242780ba28): the compositor's unit tests and the headless step, each condition broken on purpose and red. The desktop run is green on arm64 (no FAIL, no UNJUDGED). The kit run's two red jobs fail the same test on the base branch's run too. The bar's menu check is running on both processors, as committed and broken.
