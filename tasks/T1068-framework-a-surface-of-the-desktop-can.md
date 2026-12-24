---
id: T1068
title: Framework — a surface of the desktop can have the material, first the launcher
status: in-progress
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-24T00:28Z
---

## Goal

The launcher's panel (T972) is opaque. Every other window and menu of ours has the one material (D226), with a blur of what is behind it.

The compositor can already blur behind a surface of the shell. The framework asks for it for windows and menus only.

Needed first by the launcher, then by the notification column and the dock.

The blur's own cost is part of it: the launcher must stay on the screen one refresh after the key.

## Done when

- [x] A shell surface can take the material, with its shape and its corners, and says so in one place of the page on shell surfaces
- [x] The launcher uses it; opaque where nothing is blurred, as everywhere
- [ ] Measured: from the key to the screen, with and without, on a runner without a graphics card, and on the list for the test PC

## Log

- 2026-12-23T22:44Z assigned: t310-lock
- 2026-12-23T22:46Z started
- 2026-12-23T22:49Z Read first. The compositor and its protocol already take the material of a shell surface, so no new request is needed.
  - What is missing: the framework keeps the material's state for one window only, and the renderer gives no call for a shell surface's own Wayland surface.
  - A second thing in the renderer: it paints a shadow under a see-through box too, which would darken the launcher's plate.
  - The plan and both small renderer patches are told to the coordinator; the agents of the launcher and of the blur know what changes in their files.
- 2026-12-23T22:49Z Correction: one renderer patch, not two. The renderer leaves a box with a see-through fill clear of its own shadow, and has a switch for a box with no fill (shadow_outside), already in the pin.
- 2026-12-23T23:02Z First form written: kit/t1068-shell-material 8b7e3a8cf, on kit/t972-framework e010c9bb6. Nothing of it has been compiled or run before this trial.
  - An element in a shell surface marked isWindowMaterial has the material, in the words a window has; the launcher's plate is marked. The compositor and its protocol are unchanged.
  - One proposed renderer patch: overlay-wayland-surface.patch. It applies at both pins.
  - A new check, surface-material, and the launcher's timing now measures with the blur and without it, by turns.
  - A hosted trial builds and runs it (gh-51459212056) on a branch of its own, kit/t1068-trial, with T1061's blur and T1047's shadow, as in the sixth tree. That branch is not to be merged.
- 2026-12-23T23:17Z The first trial (hosted job gh-51459212056, arm64, no graphics card) compiles and runs.
  - The parts material, several-surfaces, shell-menus and surface-gap pass, and the crate's 47 tests.
  - From the key to the screen with the blur: 17.2 ms at the median and 17.7 at the most, with 40 apps; 17.3 and 17.6 with 500. With the blur off: 17.3 and 17.7; 17.2 and 17.6. So the blur does not cost a refresh there.
  - The twelve pictures of the panel are made and looked at.
  - Two of the checks were wrong and are repaired (dc92831ee): the new part asked the compositor before its socket was there, and the launcher's check judged the plate's edges by one color, which a blurred plate does not have. It now does that with the blur off, and judges the material in the first picture by itself.
- 2026-12-23T23:18Z The contrast of the panel's faint text, asked for by the coordinator, from the pictures of gh-51459212056: computed from the theme's color over the background read beside the text; the strongest pixel of the text agrees within 0.1.
  - "Search" in the empty field (the placeholder's gray, 22 points; large text needs 3 to 1):
  - Dark, over the light wallpaper: 2.85 to 2.99, so under 3. Over a white window it would be 2.27; in the pictures no window lies under the field, so this is that gray on the color the plate has in its middle.
  - Dark, over the dark wallpaper: 4.28 to 4.49. Dark and opaque: 5.30.
  - Light, over the light wallpaper: 3.94 to 4.03; over the dark one: 3.13 to 3.20; over a white window: 4.5. Light and opaque: 3.60.
  - "Apps" over the results (the second gray, 12 points; needs 4.5):
  - Dark, over the light wallpaper: 4.59 to 4.63; over the dark one: 5.63 to 5.71. Over a white window it would be 3.81.
  - Light: 5.10 over the light wallpaper, 4.80 over the dark one, 5.3 over a white window.
  - No color is changed here: T862 has the question of the faint text, and is told.
- 2026-12-23T23:31Z Two more hosted trials, both on the head before the merge.
  - x86_64, no graphics card (gh-51461811772): from the key to the screen with the blur 17.2 ms at the median and 17.7 at the most with 40 apps, 17.2 and 17.8 with 500; with the blur off 17.1 and 17.7, 17.3 and 17.8. So no refresh is lost there either.
  - The launcher's part is green on both, its material and its edges in the first picture included.
  - The new part surface-material: nine of its ten lines pass at both scales. The tenth, on-a-curve, looked at a place that the moved plate had left; what was told and what was seen were right. Repaired in 4cd1bb00b: it now looks where the plate was, where it is, and past its old end.
  - The branch stands on the launcher's new head (ee09c6e93) by a merge, 5d87daa8e.
  - Running: the four faults (gh-51463941627), and the last job on the merged head.
- 2026-12-23T23:47Z The merged head is green in one hosted job (gh-51464130960, arm64, the renderer at main's pin with the proposed patch): it compiles, the crate's 47 tests pass, and so do the parts surface-material (32 s), material, launcher, several-surfaces, shell-menus and desktop-program.
  - With 500 apps, from the key to the screen: 17.2 ms at the median and 17.7 at the most with the blur, 17.1 and 17.8 with it off.
  - The panel's pictures were made again on it and are as before.
  - Still running: the four faults (gh-51463941627).
- 2026-12-24T00:00Z The faults (gh-51463941627): three of the four are seen by their lines at both scales: the shadow left under the plate, the corners not told, and corners told that the compositor does not draw.
  - The fourth is not: with the surface's number ignored, no line failed. The line "again" closes the panel and shows it again, and each time that is another element with a handle of its own, so the number is not asked there.
  - The number counts where one element is shown by another surface, as when it goes to another display. The check has a new line for that, another-surface (names the display, then names none; the plate is pushed aside each time), and the inspect interface's report has the surface's number.
  - Running: the part with the new line, and that fault again.
- 2026-12-24T00:13Z The surface's number, second try (gh-51468827980): the new line passes, and with the number ignored it still passed. The reason is in the renderer: a surface of its content's size is measured before it is shown again, so the view is built while there is no surface, and the old one is forgotten there.
  - A surface of the display's size is not measured, so nothing is built between the two. The line now uses one of those. The part and its fault run again.
- 2026-12-24T00:28Z checked: A shell surface can take the material, with its shape and its corners, and says so in one place of the page on shell surfaces
- 2026-12-24T00:28Z checked: The launcher uses it; opaque where nothing is blurred, as everywhere
- 2026-12-24T00:28Z Finished on my side: head 4bc68a61a on kit/t1068-shell-material, on the launcher's ee09c6e93.
  - The surface's number is needed, and the check now shows it (gh-51470971148, arm64). In a surface of the display's size that is shown by another surface, the part passes; with the number ignored it fails at both scales, the material is missing on the new surface, and the first change after that ends the program with a protocol error. So all four faults are seen by their lines.
  - Not run: the whole headless check, a graphics card, scale 2 for the times.
  - To land it: the proposed renderer patch has to be on the fork and the pin moved first, as the framework does not compile without it.
  - Open under Done when: the test PC's list, which is the OS coordinator's.
