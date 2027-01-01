---
id: T1608
title: Material: a window past the most blurs shows the desktop through it
status: done
owner: t614-notch-title
area: kit
created: 2026-12-26
updated: 2027-01-01T05:42Z
parent: T828
---

## Goal

At most 32 materials are blurred in one picture. A window of ours past that shows the desktop sharp through its see-through color, on both renderers. Seen in T828's trial.

The bar over other makers' apps has the cure already: an opaque color in a picture without its blur. A window's own color has none to fall back on, because the app tells only one.

Either the app tells a second, opaque color, or the compositor makes one. The colors are being picked again in T1604, so this waits for them.

## Done when

- [x] It is decided where the opaque color comes from, after T1604
- [x] A window past the cap is drawn opaque, in the tone of a window without a blur, on both renderers
- [x] A check with more windows than the cap, seen to fail without the repair

## Log

- 2026-12-26T16:27Z Worked out on T1604's four pairs: no one fixed opaque tone fits them all. What is seen through a blurred window is mostly the wallpaper, so a gray that is right over a light wallpaper is wrong over a dark one.
  - Proposal: the compositor makes the color, from the average of the wallpaper behind the window, with the material's own fill and saturation put over it as the blur does. An app then has nothing more to tell.
  - Over a middle gray the four pairs give, light and dark: 1 #e5e5e5 and #373737; 2 #dbdbdb and #202020; 3 #e0e0e0 and #2b2b2b; 4 #eeeeee and #2a2a2a.
  - It is built once the owner has picked the pair in T1604.
- 2026-12-29T00:19Z assigned: t614-notch-title
- 2026-12-29T00:19Z Decided by the coordinator: the compositor makes the opaque color from the wallpaper behind the window, as proposed on 2026-12-26. For the desktop's 69th build.
- 2026-12-29T00:19Z started
- 2026-12-29T00:26Z How it is built, after reading what a window without a blur shows today:
  - Three cases today. Past the cap, or in a frame whose blur failed: the sharp desktop through the color. A bar of ours over another maker's app in such a frame: the design's flat opaque gray. The blur off for the whole desktop: the apps are told, and give that flat gray themselves.
  - One rule in the compositor for the first two, on both renderers: where a material has no blur in a frame, it is filled with one even color, the mean of the wallpaper behind it as a blur would mix it (in the same values, the saturation raised the same), with the window's own tinted color over it. Menus and apps that paint their own see-through color get the even color under it.
  - The wallpaper's means are a grid of 16 by 16, made once with the picture. A window's color is the mean over its own place and a blur's reach round it, so it changes a little when the window moves a little: no easing in time, and no frame of its own.
  - The blur off for the whole desktop stays as it is told today: the design's opaque form, which costs less to draw. No rule turns it off for a battery today; one that comes later can leave the blur out with nothing told, and gets the even color.
- 2026-12-29T00:27Z checked: It is decided where the opaque color comes from, after T1604
- 2026-12-29T00:50Z First run (gh-52417507777, arm64, both renderers): it builds; 655 unit tests and clippy clean; the steps on materials, fills, popups' and windows' exits pass with their new expectations.
  - A window past the blurs is within 0.3 of 255 of the mean of its own blur over the wallpaper alone.
  - One fault of mine, repaired: after a blur that failed comes back, the bar of another maker's app kept the opaque gray, as nothing asked for a frame once the apps were told.
  - The new step's own faults (it left the wallpaper's tint out of what it expects) are corrected and run again: gh-52420116836. The framework's parts and the pictures: gh-52420137575.
- 2026-12-29T00:56Z Second run (gh-52420116836, arm64, both renderers): the bar of another maker's app has its material again after a failed blur comes back; bar_grounds is green, 81 of 81.
  - The new step: 48 lines pass, 4 are red, all the same one. The window it asks to fill the screen was refused that, as it had just been moved by the keys and not pressed in since. Corrected in the step (03f44710dd).
  - On hosted runners now: sixteen steps on arm64 (gh-52420888112) and x86_64 (gh-52420904734), and eight faults put back one at a time (gh-52420923445, gh-52420937936).
- 2026-12-29T01:10Z The framework's parts with this compositor (gh-52420137575, arm64): material 64, surface-material 22, popup-blur 56, several-windows 114, switcher 13 and questions 50 pass, none fails.
  - The launcher's part did not run, as my job had not built the system helper.
  - The pictures of that run show nothing: the small surfaces that were to take every blur took none, so the windows kept theirs. Both are made again: gh-52422841922, now with a third picture of each, the windows with their blur.
- 2026-12-29T01:19Z Sixteen steps on arm64 (gh-52420888112) and x86_64 (gh-52420904734), at 03f44710dd: fourteen are green on both, with 655 unit tests and clippy clean. Two are red, the same on both.
  - even_color: the pointer stood on the window that fills the screen, so its picture was in the way. A fault of the check.
  - material_shared: it holds that a window whose blur is lost shows the desktop sharp in that frame. It now has the even color there, as meant, and the check says so. A blur over such a window reads it without, in that one frame, as before.
  - Both run again: gh-52424222633.
- 2026-12-29T01:27Z Faults and pictures.
  - Eight faults put back one at a time (gh-52420923445, gh-52420937936): seven are red for their own reason. The eighth, a color that leaves out what lies just beside the window, was held by nothing; a unit test for it is added and is being seen red in gh-52425034073.
  - The launcher's part passes with this compositor, 62 of 62 (gh-52422841922).
  - Pictures of three of our app windows with every blur taken, light and dark, over the default gradient and a bright landscape, beside the same windows as they were before and with their blur. Before, the landscape's hills run sharp through a window's edges; now each window has one color, near its blur's.
  - What the pictures show too: the color is the wallpaper's alone. A window over another, white one is tinted as if it lay on the desktop, where its blur would be nearly white.
- 2026-12-29T01:32Z The new step is green on arm64, 53 of 53 on both renderers, 18 and 20 s (gh-52425013957).
  - kit/joint-68 is merged in once (cb6eeeda65), as its banner's blur (T2491) meets this work in blur.rs. A surface whose blur follows its own pixels gets no even color: it would be seen where the surface paints nothing. Such a banner past the blurs is as T2491 leaves it.
  - The final runs on that head, nineteen steps with the unit tests and clippy: arm64 gh-52425841105, x86_64 gh-52425862898.
- 2026-12-29T01:37Z Red without it (gh-52425034073, arm64): on the compositor as it was before, 44 of the new step's 52 lines are red, on both renderers and both scales. The eight that pass are those that must not change: the app is told nothing, and no frame at rest.
  - The added unit test is red with its fault put back.
- 2026-12-29T01:37Z checked: A check with more windows than the cap, seen to fail without the repair
- 2026-12-29T02:00Z Final runs green on cb6eeeda65, on both renderers: nineteen steps, 665 unit tests and clippy, arm64 (gh-52425841105) and x86_64 (gh-52425862898). Handed in to the coordinator.
- 2026-12-29T02:00Z checked: A window past the cap is drawn opaque, in the tone of a window without a blur, on both renderers
- 2026-12-29T02:01Z Joined with kit/joint-68 at fbe57815e5 once more: 1d5f373728.
  - Two texts met T1534's (the README and docs/check.md); docs/window-frames.md still told the old rule for a bar without a blur and is corrected. No code met.
  - One arm64 job on that head for the steps where the two meet, the unit tests and clippy: gh-52429788213.
- 2026-12-29T02:02Z The coordinator took it for the 69th, behind the renderer's pin. A banner past the most blurs, which still shows the desktop sharp, is now an open point in docs/window-frames.md; that is the only change since 1d5f373728.
- 2026-12-29T02:13Z The job on the joined head is green: nine steps on both renderers, 671 unit tests and clippy, arm64 (gh-52429788213, on 1d5f373728). The head to land is 5d58cb6b78, which adds four lines to docs/window-frames.md and nothing else.
- 2026-12-29T02:13Z Read whole by the coordinator, right. It is the first piece on top of the renderer's new version when the desktop's 69th build opens (branch head 5d58cb6b78).
- 2026-12-29T02:13Z blocked: Done and read by the coordinator; waits for the desktop's 69th build.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:03Z done
- 2027-01-01T03:38Z The check of a blur that gets no picture was red once on main (run 53077814753, x86_64): it photographed a frame drawn just before the failure. The check now waits for the frame that lost the blurs; repeats with such a frame put in are running on both processors. The desktop's own code is not touched.
- 2027-01-01T03:52Z Proved on x86_64, where it was red: with one more frame drawn just before, the old check fails 3 of 3 with the very words of main's run, and the repaired one passes 3 of 3 (gh-53084080340). With the fault left out on purpose the repaired check is red on both processors. On arm64 the old check did not fail this way. In the 89th desktop build.
- 2027-01-01T05:42Z Coordinator of the desktop: this part is on main in the 89th desktop build (e791e30872).

## Result

A window past the most blurs is opaque, in the tone of one without a blur. On main in 74d797e860.
