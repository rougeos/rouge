---
id: T1604
title: Materials: pick the window material's color and opacity again, as the desktop shows it
status: done
owner: t061-frost
area: kit
created: 2026-12-26
updated: 2026-12-27T05:42Z
parent: T490
preview: canvas kit/t1604-look: Material: four choices; Material: on the whole screen
---

## Goal

The see-through material of a window (sidebar, toolbar, title bar, the dock and the menus that share it) is chosen again, on a canvas that shows exactly what the desktop shows.

The owner, 2026-12-26, answering T490 ("May I take the veil away?"): "Yes, take it away; Yes, the canvas needs to show exactly what the desktop will show BUT that means we need to re-do a round of picking the material color/opacity, since the design will change. Present choices to me."

The material was chosen while the canvas painted a window's own shadow under it, a gray veil of up to 22 levels in light and 45 in dark. The desktop never had that veil. So the look the owner chose and the look the desktop has are two different ones, and dark differs most.

A design round: the choices side by side in the focused canvas, over several wallpapers, light and dark, each named with its color and opacity. Among them today's desktop as it is, and the one that gives back what the owner saw when they chose.

## Thread

- 2026-12-26T11:15Z agent, iteration 1: The window's material, to pick again. The canvas now shows what the desktop shows.
  - When you chose this material, the canvas painted each window's own shadow under it: a gray veil that the desktop never had. That is gone, so here are four materials to choose from, side by side.
  - 1, Today's desktop: the lightest and the most see-through. In dark, a white page behind a sidebar shows as a pale patch.
  - 2, As you saw it: grayer in light, and in dark almost solid. The wallpaper is hardly there.
  - 3, In between: a little gray in light, so the sidebar stands apart from the white panel. In dark, darker and calmer than today, with the wallpaper still in it.
  - 4, Same color, more solid: as white as today, with less of the wallpaper in it.
  - In dark, 3 and 4 look nearly the same; they differ in light. You can take one for light and another for dark.
  - I would take 3.
  - To try: "Material: four choices" has them beside each other over six wallpapers. "Material: on the whole screen" shows one at a time at full size; drag a dark sidebar over the white page, where they differ most.
  - Good to know:
  - "As you saw it" is worked out from the veil over a front window's sidebar, where it was strongest. Your title bars looked more like 3.
  - Menus and the dock take the same material, as you decided. They never had the veil, so 2 makes them more solid than you have ever seen them.
  - The gray texts are the ones proposed in T862, which waits for you. In dark over a white page, 1 needs the stronger gray proposed there to be readable; 2, 3 and 4 mostly do not.
  - The figures, light and dark:
  - 1: #ffffff at 80%, #1e1e1e at 76%
  - 2: #e7e7e7 at 88%, #191919 at 93%
  - 3: #f2f2f2 at 84%, #1b1b1b at 85%
  - 4: #ffffff at 88%, #1e1e1e at 88%
  - Your turn: which one, for light and for dark?
- 2026-12-27T02:29Z owner: Let's go with the in-between option.
- 2026-12-27T02:29Z agent, state: seen
- 2026-12-27T02:29Z agent: In between it is, for light and dark. I put it into the framework and the desktop now, together with the fix that takes the gray veil away.

## Done when

- [x] The repair of T490 (no shadow under a window's own material) is in the round's branch, and the canvas and our compositor are read against each other for each choice: the difference is stated.
- [x] The choices side by side over at least five wallpapers (one very bright, one dark, one gray), light and dark, active window and one behind, with the wallpaper's tint as the desktop has it.
- [x] For each choice the contrast of the primary, second and third text on it is stated for the worst wallpaper, so that the owner sees what a lighter material costs.
- [x] The owner has chosen; the values are in the one place both the framework and the compositor read, with the opaque form for where nothing is blurred, and T490 lands with it.

## Log

- 2026-12-26T10:23Z started
- 2026-12-26T10:25Z The plan is with the coordinator. What it rests on:
  - The veil was the window's own black shadow under its material, so the same picture comes from a plain material that is darker and more solid. The computed veil agrees with the 22 and 45 levels T490 measured.
  - It was uneven: strong over the sidebar, weak over the title bar. The choice "as you saw it" takes the front window's sidebar: #e7e7e7 at 88% in light, #191919 at 93% in dark.
  - The owner chose on the older light shadow, before T155; the difference is one level.
  - The other three: today's desktop (#ffffff 80%, #1e1e1e 76%), halfway (#f2f2f2 84%, #1b1b1b 85%), and today's color more solid (88% in both).
  - Contrast in dark over a white window, primary and second gray: today 6.5 and 3.8, as seen 12.1 and 5.9, halfway 9.1 and 4.8, more solid 9.6 and 5.1. In light all four are much the same, the second gray 4.5 to 4.8.
- 2026-12-26T10:53Z The four choices are drawn, on kit/t1604-material (9e62775a9, over kit/joint-dd with T490's repair and check); rendered off screen, light and dark, over the six wallpapers.
  - Two entries: "Material: four choices" (side by side, one switch for the wallpaper) and "Material: on the whole screen" (one at a time at full size, windows can be dragged).
  - In each: our standard window in front and one behind, a menu, the dock, and small, a window without a blur in the tone that goes with the choice. The whole screen also has another maker's window, its bar on the material.
  - The texts are in T862's proposed grays.
  - Started: the canvas against the compositor for each choice (hosted job gh-51937375425).
- 2026-12-26T10:57Z Canvas and compositor agree for each of the four choices (hosted job gh-51937375425: the same panel over the same blocks, at scale 1, levels of 255; mean, and the worst single channel):
  - 1, today's desktop: light 1.8, worst 6; dark 2.5, worst 8.
  - 2, as you saw it: light 1.7, worst 5; dark 0.7, worst 2.
  - 3, in between: light 1.5, worst 5; dark 1.9, worst 5.
  - 4, same color, more solid: light 1.1, worst 4; dark 1.1, worst 4.
  - These are the GPU painter's; the CPU painter's are a little closer in every case.
  - Not in this comparison: the wallpaper's tint. The panels are compared without it on both sides.
- 2026-12-26T10:57Z The contrast at the worst place, over six wallpapers and over a white or a black window, with T862's proposed grays (text needs 4.5):
  - Light, primary and second gray: 1: 10.9 and 4.5; 2: 11.2 and 4.5; 3: 11.0 and 4.5; 4: 12.9 and 4.8.
  - Dark, primary and second gray at 68%: 1: 6.5 and 4.5; 2: 12.1 and 7.6; 3: 9.1 and 6.0; 4: 9.6 and 6.3.
  - Dark, second gray at today's 58%: 1: 3.8; 2: 5.9; 3: 4.8; 4: 5.1.
  - The hardest text, a chosen sidebar row in a window behind: light 4.3, 4.3, 4.3, 4.6; dark at 68%: 3.5, 5.6, 4.5, 4.7.
  - There is no third gray in T862's proposal. Its disabled gray reads at 2.3 to 2.4 in light; in dark 2.4, 3.2, 2.8, 2.9.
- 2026-12-26T11:15Z preview: canvas kit/t1604-look: Material: four choices; Material: on the whole screen
- 2026-12-26T11:15Z Posted to the owner as iteration 1, after the coordinator's yes. Open Preview names kit/t1604-look (2ffc679e6): the same entries on main, with T490's repair, so that it opens without a compile. That branch is for looking at only and never lands; the work's branch stays kit/t1604-material (4d9389f35).
  - Waiting for the owner: which material, for light and for dark.
- 2026-12-26T11:15Z checked: The repair of T490 (no shadow under a window's own material) is in the round's branch, and the canvas and our compositor are read against each other for each choice: the difference is stated.
- 2026-12-26T11:15Z checked: The choices side by side over at least five wallpapers (one very bright, one dark, one gray), light and dark, active window and one behind, with the wallpaper's tint as the desktop has it.
- 2026-12-27T02:29Z The owner chose (2026-12-27T02:29Z), in their words: "Let's go with the in-between option."
  - That is number 3, for light and for dark: #f2f2f2 at 84%, and #1b1b1b at 85%. The blur, the saturation and the wallpaper's tint stay as they are.
  - Next: find every place that holds the material's values, and a plan to the coordinator for landing them with T490's repair.
- 2026-12-27T02:31Z The values are in: --color-material is #f2f2f2 at 84% and #1b1b1b at 85% (ef51679df on kit/t1604-material, pushed with [skip ci]). It is the one place: the framework reads it, and an app tells the compositor its fill from it.
  - With it: the design notes, the canvas's swatch, the prototypes' copy, the entry in the list of changes, and the four checks that held the old numbers.
  - The opaque dark tone comes out at #181818 again, so the window's opaque chrome does not change. A menu with nothing blurred behind it is #f4f4f4 in light now; it was white.
  - Under way (hosted job gh-52044819167): whether the check of a window's shadow still catches its two faults, since less shows through a more solid material; and the theme's own material against the compositor's.
  - Next: the full runs, once the coordinator has said on which branch it lands.
- 2026-12-27T02:37Z The trial with the new values (gh-52044819167, at ef51679df):
  - The theme's material against the compositor's, levels of 255, mean and worst: light 1.5 and 5, dark 1.9 and 5 with the GPU painter; 1.3 and 4, 1.7 and 4 with the CPU one.
  - The check of a window's shadow passes at both scales. With the shadow put back under the window it fails in all four cases, by 5 to 13 levels, where 1 is allowed.
  - My second fault proved nothing: I made the box clip, and since T1047 a box that clips keeps its shadow. It runs again with the shadow really taken away (gh-52045465046).
  - Two comments still said that clipping loses the shadow; corrected (56b45ebd9).
- 2026-12-27T02:40Z The coordinator's word on the landing: it goes into the thirty-seventh joined landing, on main and not on joint-dd, once the thirty-sixth (with T862's colors) is on main. T490 lands with it. The round's prototype stays out. No whole run of its own; its own checks run as a hosted job after the merge.
  - The text for D226 is with the coordinator.
- 2026-12-27T02:42Z The shadow check's second fault, run again (gh-52045465046 at 56b45ebd9): with the window's shadow taken away, all four "outside" checks fail at scales 1 and 2 (darker by 0.0 where 19 to 70 is expected 4 pt below the window).
  - With the frame as it is, all eight checks pass at both scales, and the material alone is the content's color to the level: 224 in light, 42 in dark.
  - So the check now fails for both faults it is there for: a shadow under the window (gh-52044819167) and no shadow outside it.
  - Next: the landing branch from main, when the coordinator says that the thirty-sixth landing is in.
- 2026-12-27T03:30Z The thirty-sixth landing is on main (2446c6049). The landing branch is kit/t1604-values, made from main: T490's three commits, the values and their two comments; nothing of the round's prototype.
- 2026-12-27T03:32Z The landing branch kit/t1604-values is pushed (83f6be689, on main 2446c6049). The five commits came over with no conflict, and none of them names a text color that T862 took away.
  - One place was added: the website keeps a copy of the theme's colors (web/src/styles/app.css), so its material follows; its token check passes, 102 of 102.
  - Types are clean, and the text color rules, the selection's contrast and the line heights pass on the Mac.
  - Two hosted jobs run now: gh-52051116797 (the theme's tests, the packages' tests, every picture with its checks) and gh-52051135084 (the compositor's match and the parts material, desktop-look and surface-material under our compositor).
- 2026-12-27T03:32Z checked: For each choice the contrast of the primary, second and third text on it is stated for the worst wallpaper, so that the owner sees what a lighter material costs.
- 2026-12-27T03:32Z Item 3 is checked: the contrast of the primary and the second gray at the worst place was stated for all four choices before the owner chose (entry of 2026-12-26T10:57Z). The item's third gray no longer exists since T862; the gray for what cannot be used is stated in its place.
- 2026-12-27T03:42Z Under our compositor (gh-52051135084 at 83f6be689, arm64) everything passes, with nothing unjudged: the parts material, desktop-look and surface-material at scales 1 and 2.
  - The compositor is told #f2f2f2d6 in light and #1b1b1bd9 in dark, and #e5e5e5 or #181818 where nothing is blurred.
  - The theme's material on the compositor against the canvas, out of 255: on the GPU mean 1.5 in light and 1.9 in dark, worst 5; on the processor 1.3 and 1.7, worst 4.
- 2026-12-27T03:49Z My mistake: a picture drawn off screen on the Mac started a compile of the native module there. It ran about 3 minutes before I stopped it. Nothing of it is left running, and no module was replaced.
  - The cause: this branch changes the theme, which is one of the module's inputs, so no ready module fits it. From here on its pictures come from hosted jobs only.
- 2026-12-27T03:50Z The theme's and the packages' tests pass (gh-52051116797). Of the pictures, one entry fails its check, in dark: the notification center B and C, two sliders whose track reads 16 pt thick, not 4.
  - What I take to be the cause: the check compares the track with the page's color, and the panel under these sliders is now further from it than the check allows. The slider itself is not changed.
  - The check now reads the ground 2 pt above the knob (ddb7bc208).
  - gh-52052899198 reads the colors with the old and the new material, puts in a track of 6 pt to see that the check still fails, and draws every picture again: the first job stopped at this failure, so what came after it did not run.
- 2026-12-27T04:02Z Handed in for the thirty-seventh landing: kit/t1604-values at ddb7bc208, with T490's repair and check. It merges with today's main without a conflict.
  - Every picture is drawn and its checks pass (gh-52052899198: 1319 PASS, no failure, nothing unjudged).
  - The slider failure was the check's, as supposed: in dark the panel is now 14 levels from the page, it was 10, and the check allows 12. The same 182 sliders are measured as before, and a track of 6 pt put in on purpose still fails.
  - Not checked: x86_64, the other behaviour parts, the compositor's own headless check, anything in motion, and the website, whose header takes the new material too.
- 2026-12-27T05:42Z checked: The owner has chosen; the values are in the one place both the framework and the compositor read, with the opaque form for where nothing is blurred, and T490 lands with it.
- 2026-12-27T05:42Z done

## Result

On main with the thirty-seventh build (de5dc6aef, 8f1a93309, D226 refined).

The material is #f2f2f2 at 84% in light and #1b1b1b at 85% in dark, the owner's in-between choice, in the one place that the framework and the desktop read. A window's own shadow no longer shows through its material (T490).

Not looked at: the material in motion on a real screen.
