---
id: T1068
title: Framework — a surface of the desktop can have the material, first the launcher
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
---

## Goal

The launcher's panel (T972) is opaque. Every other window and menu of ours has the one material (D226), with a blur of what is behind it.

The compositor can already blur behind a surface of the shell. The framework asks for it for windows and menus only.

Needed first by the launcher, then by the notification column and the dock.

The blur's own cost is part of it: the launcher must stay on the screen one refresh after the key.

## Done when

- [x] A shell surface can take the material, with its shape and its corners, and says so in one place of the page on shell surfaces
- [x] The launcher uses it; opaque where nothing is blurred, as everywhere
- [x] Measured: from the key to the screen, with and without, on a runner without a graphics card, and on the list for the test PC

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
- 2026-12-24T00:48Z The plan for carrying this onto kit/t820-on-f, once that is in the seventh tree (asked for by the coordinator; read against b9a3c246a). Nothing is started.
  - 1. One table: `MADE: PerWindow<Made>` holds a surface's material, a shell surface's too. `OURS` in `mod wl`, and my `SURFACES` and `PARTS` with `Part::slot`, go.
  - 2. The kind is asked of the program, `shell::active()`, as drawers.rs does: a program has windows or shell surfaces, never both. No rule asks whether there is a slot.
  - 3. A window only: the outline's corners (radius 0), the ground beside the material, the opaque region, and the frame between opaque and translucent. A shell surface only: its own corners, or the opaque form and one line.
  - 4. `Link` once for the program: the connection, the manager, the reading thread, the compositor's answer, and "gave up". `Told` in each `Made`: the rectangles, the background, `late`. A window has its opaque region and the form last handed to its view beside it.
  - 5. The answer changes: every drawer with a marked element draws again, by `drawers::of_slot`, in place of one slot per thread.
  - 6. Which surface: a window's from `windows::native`, let go by the `released` hook as there; a shell surface's from the renderer with its number, asked before every use, as it has no such hook. Both behind one function.
  - 7. `before_build` goes into `is_translucent` and `ground`, which view.rs already calls. A shell surface that closes is forgotten as a window is.
  - 8. material/shell.rs goes: what is left of it is points 3 and 6. The words on `is_window_material` go where T566 has the property.
  - 9. Checks: `material`, `surface-material` (renumbered: 557 is window-parent's there), `several-windows`, `launcher`, and the four faults again.
  - 10. New in the check: two windows of one app with the material, the blur off and on in both, one closed and the other still told, one `kit-material` thread. Its fault: the answer handed to one window only.
- 2026-12-24T00:49Z Answers to the plan: neither T1070 (t641-rename) nor T820's later steps (t258-painter) speak against one connection, one reading thread and one remembered refusal for the program. Two things from t258-painter go into the port:
  - A window the app took away may stay on the screen for up to 500 ms, and is released only when it goes. So the compositor's answer goes to every slot that has our objects, never to the list of open windows (point 5), and the material lives until `released`.
  - An app that runs without a window may have none for hours. Then nothing of a window's may be left but the thread and the connection: the check of point 10 also closes the last window and reads that.
- 2026-12-24T00:49Z blocked: The coordinator's commit: kit/t820-on-f goes into the seventh tree first, then this is carried onto it.
- 2026-12-24T01:00Z started
- 2026-12-24T01:00Z The seventh tree is there (kit/joint-g0, 9afc139f0): the port begins, on kit/t1068-on-g, by the ten points.
- 2026-12-24T01:13Z The port onto the seventh tree is written (kit/t1068-on-g, on the coordinator's 2b8fae0a8), by the ten points: one table for windows and shell surfaces, one connection and one reading thread for the program, the kind asked of the program.
  - A new series in the check several-windows: two windows with the material, the blur off and on in both, one closed, then the other, then one opened again.
  - One hosted job compiles it and runs its parts.
- 2026-12-24T01:33Z The port compiles and its parts ran on a hosted arm64 runner (gh-51480425302, at 0cdaae213).
  - Green: surface-material, material, launcher, several-surfaces, shell-menus, desktop-program, and the older lines of several-windows.
  - From the key to the screen, 500 apps: 17.3 ms at the median with the blur and with it off, 17.7 at the 95th percentile.
  - Red: the new series of two windows, by the check's own fault (the windows' frames were not the material in that app). Repaired.
  - The crate's own tests did not compile there, by the tree's fault that b0a37d6cf repairs. That tree is merged now.
  - Found, and older than the port: at another scale the launcher's hidden panel does not hear that the blur is off, so its first picture is the translucent form with nothing blurred. The check passed over it. A trace of it, the five breaks and the crate's tests are in the second job (gh-51483505422).
- 2026-12-24T02:09Z Merged the seventh joint tree again (b6bda7b5b, with T820's later steps) into kit/t1068-on-g: a04afc32a.
  - Read before it, both on hosted arm64 runners:
  - gh-51480425302: every line of the material in a window and in a shell surface, the launcher, several surfaces and the desktop program pass. From the key to the screen with 500 apps: 17.3 ms at the median, 17.7 at the 95th percentile, the same with the blur off.
  - gh-51483505422: the backend's own tests (58) and the new check of two windows with the material pass, and the five breaks put in on purpose are each seen by their line.
  - A third job runs on the merged head: compile, those parts again, clippy, which is a gate of the tree now, and one break whose line of the check was made stricter.
- 2026-12-24T02:28Z Finished on my side: head c9d304e48 on kit/t1068-on-g, on the seventh tree at b6bda7b5b. Only the checks' page changed after the job.
  - The job on the merged head is green (gh-51488872368, hosted arm64, at a04afc32a): 234 lines pass in material, surface-material, several-windows, launcher, several-surfaces and desktop-program; the backend's own tests, 62; clippy finds nothing in the backend and core crates.
  - The answer handed to one window only is still seen by its line, which is stricter now. The other four breaks were seen on the head before the merge (gh-51483505422) and were not run again.
  - To land it, the proposed renderer patch (overlay-wayland-surface) has to be on the fork and the pin moved first.
  - Not run: the whole headless check, x86_64, a graphics card, scale 2 for the times. No line judges that a closed shell surface's entry in the table is let go, only that nothing breaks over closings.
  - An older fault of the launcher's, not made here and not repaired: when the scale changes so that the screen is shorter than its panel (680 points), the hidden panel does not draw again until it has been opened once. Its first picture can then be out of date.
  - A correction to what I took it for: a screen that is that short from the start is not affected in its start. There the panel is ready, and the key opens it.
- 2026-12-24T02:28Z blocked: The coordinator's landing: the renderer patch on the fork and the pin moved first, then the whole check.
- 2026-12-24T02:35Z The coordinator has the head (c9d304e48): it goes in with the renderer's next pin, which has the proposed patch already.
  - The launcher's older fault at a change of scale is T1185, with an agent of its own.
- 2026-12-24T02:39Z Merged the seventh joint tree at d2bd2d65c into kit/t1068-on-g: 2cf05c8d1. One conflict, in the text of the checks' page.
  - Nothing in the merge touches the material. The merged head was not compiled: the types and the plain test of the window's report pass.
  - T1185's agent has the script of the hosted job and the trace of the launcher's fault.
- 2026-12-24T05:05Z checked: Measured: from the key to the screen, with and without, on a runner without a graphics card, and on the list for the test PC
- 2026-12-24T05:05Z done

## Result

On main in 1ff9e9428: a surface of the desktop can have the material, the launcher first; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). The reading on a machine with a graphics card is on the test PC's list.
