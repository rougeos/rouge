---
id: T2330
title: App icons: one control draws them everywhere, with the same look
status: done
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-28T19:56Z
parent: T1734
---

## Goal

The owner, 2026-12-28, in the thread of T1734: "Let's make sure we have a single control shared by dock/store/etc to show app icons so they have the same look everywhere."

And on the store, 2026-12-28 (T508): "Make sure the app icons use curvature continuity, like our dock icons."

The library has `AppIcon`, which the launcher and the notifications use. But each place brings its own drawing for an app with no icon, the store clips its icons by a component of its own, and the new pieces (the app switcher, the dock, the question before a restart) each add something: a plate, a veil for an app that does not answer, icons for the canvas.

What an app's icon looks like belongs in one place. A place that shows one says which app and how large, and nothing else.

## Done when

- [x] A list of every place that draws an app's icon today (desktop, first-party apps, prototypes that will be built), with what each does by itself
- [x] One control of the library draws it in all of them: the shape, the icon of an app that has none, an app that does not answer, and the size it is decoded for
- [x] The launcher, the notifications, the app switcher and the permission dialog use it, and the store's own drawing is replaced with its coordinator
- [x] Pictures of the same six apps in every one of these places, side by side, light and dark
- [x] A canvas can show our approved icons as they are, from one shared set

## Log

- 2026-12-28T08:10Z assigned: t2330-app-icon
- 2026-12-28T08:10Z started
- 2026-12-28T08:12Z Part 1 sent to kit-coordinator and apps-coordinator: every place that draws an app's icon (launcher grid and results, notices on main; switcher, dock, session dialog, permission dialogs, store on branches; keep-awake menu and task manager draw a generic glyph) and a ten-line proposal for the control. Waiting for the yes before code.
- 2026-12-28T08:16Z Library control, launcher and notices done on kit/t2330-app-icon; unit test 25/25. Next: canvas entry, shared approved icons, keep-awake menu, docs, one workflow run.
- 2026-12-28T08:22Z Canvas entries, shared approved icons (kit/design/app-icons/pixels.py), app items in menus, docs and the changes entry done; merged main; whole kit run started on the branch at 49a48b8ad.
- 2026-12-28T08:42Z Run 52255967432 on the branch: every job green but conformance-frames (4 of 247), all from the spinners of the new canvas entries; moved to an entry marked as moving. New whole run at d20861e8e. Pictures of that run looked at: full squares in our tile, veils in the icon's shape, 22 and 36 from 48 no different from their own size at scale 1; a dark full square is barely seen on a dark card at 36.
- 2026-12-28T09:05Z Run 52259037160 at d20861e8e: conformance-frames green now; one red, behaviour-8 launchers.window.gio-launch.not-running (4 of 10 starts showed a window within 8 s), a part that starts test apps and draws no icon. Passed in the first run of this branch. Rerunning the failed job once.
- 2026-12-28T09:18Z checked: A list of every place that draws an app's icon today (desktop, first-party apps, prototypes that will be built), with what each does by itself
- 2026-12-28T09:18Z checked: A canvas can show our approved icons as they are, from one shared set
- 2026-12-28T09:18Z Ready for the coordinator: kit/t2330-app-icon at d20861e8e, whole arm64 run 52259037160 passed (behaviour-8 rerun once after a launchers red that passed on rerun and in the first run). Launcher 58 PASS, notices 44 PASS. x86_64 and macOS not run.
- 2026-12-28T09:52Z kit-coordinator accepted the control. It lands after T2208's piece 2. Then: merge main, move the switcher over, one whole run with x86_64 and macOS, hand in; then T2337. A dark full square on a dark card gets no edge.
- 2026-12-28T13:08Z started
- 2026-12-28T13:13Z Merged main (35a49b036): the app switcher and the session's question (unfinishedApp) use <AppIcon>; the switcher's and the system menu's canvases use the shared approved icons. Hosted job gh-52302410491 runs types, plain tests and before/after pictures.
- 2026-12-28T14:02Z gh-52302410491 hit the 45-minute limit and verified nothing: the job had no npm ci, so tsc was missing and npm test hung. Rerun with npm ci and time limits: gh-52310340082.
- 2026-12-28T14:07Z gh-52310340082 passed at 35a49b036: types ok; npm test 2975 tests, 2970 pass, 0 fail, 5 skipped. Pictures before and after: the switcher looks the same; in the session's question an app with no icon now has the plate with a small window sign instead of a bare 32-point glyph.
- 2026-12-28T14:25Z Kit coordinator: on main in the 61st build (bf0ef2b07), with the dock.
- 2026-12-28T16:05Z Kit coordinator: left are the store's own drawing (Software's, with the apps coordinator) and one page of pictures with the same six apps in every place. t2330-app-icon takes both after T2337, for the 65th build.
- 2026-12-28T16:13Z For the 65th, step 1: isPictureIcon removed on kit/t2337-picture-icon (from 69f770a2c, to be moved onto kit/joint-64); the absent-rows entry uses app. Hosted run out for types, tests, pictures and row-icon-ink.
- 2026-12-28T16:16Z Software draws every app icon with AppIcon (kit/t2330-store from main, 3cc963add; store tests 263 green locally), and the page with six apps in every place is written (kit/t2330-page e91bf70c3, over 69f770a2c). Hosted runs out: gh-52334183286 (isPictureIcon), gh-52334772279 (page and Software).
- 2026-12-28T16:23Z Run gh-52334772279 (kit/t2330-page e91bf70c3): types ok for kit and Software, 3295 tests 3288 pass 0 fail, Software's 263 pass, 32 pictures. The six-apps page did not fit the stage (the question cards were cut), so it is laid out again in three columns, and a second entry shows Software with an app that has no icon (9f66a9c9c0, run gh-52336067139).
- 2026-12-28T16:28Z isPictureIcon is gone (kit/t2337-picture-icon 0eddf3d19): run gh-52335480221 green, types ok, 3295 tests 3288 pass 0 fail, the List and Table ink check 167 PASS 0 FAIL at scale 1 and at scale 2.
- 2026-12-28T16:33Z The page with the same six apps in every place (launcher, switcher, dock, banners, the question at a first start, a table's rows, Software), light and dark, is drawn whole (kit/t2330-page 2af746bde, run gh-52337210923; types ok), with a second entry for Software with an app that has no icon (run gh-52336806962). Real components over fakes. Waiting for kit/joint-64's last state to put the three pieces on it.
- 2026-12-28T16:33Z checked: Pictures of the same six apps in every one of these places, side by side, light and dark
- 2026-12-28T17:20Z The three pieces are on main's base as kit/t2330-65, head 7adf80746 (one README conflict). Proof run gh-52346246921 is running.
- 2026-12-28T17:38Z kit/t2330-65 c4de3e74d is green on main's base (gh-52347890344): types ok, 3334 tests 3326 pass 0 fail, Software's tests ok, ink check 167 PASS 0 FAIL at both scales; the six-apps page and Software with no icon drawn. Ready for the coordinator to join.
- 2026-12-28T19:18Z Nothing of mine is running: the work is handed over (kit/t2330-65 c4de3e74d, run gh-52347890344 green, sent to kit-coordinator). The next step is the coordinator's, joining it into the 65th.
- 2026-12-28T19:18Z Joined in the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z.
- 2026-12-28T19:56Z checked: One control of the library draws it in all of them: the shape, the icon of an app that has none, an app that does not answer, and the size it is decoded for
- 2026-12-28T19:56Z checked: The launcher, the notifications, the app switcher and the permission dialog use it, and the store's own drawing is replaced with its coordinator
- 2026-12-28T19:56Z done

## Result

On main with the 65th build (3d698d72c). One control draws an app's icon in every place, Software among them.
