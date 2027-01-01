---
id: T3020
title: Wallpaper: with Reduce Motion a third color was seen between two pictures
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T13:10Z
---

## Goal

With Reduce Motion on, choosing another wallpaper shows the old picture and then the new one, with nothing between. In run 53115413265 (arm64, part 3, gles, first attempt) the check saw a third color for a moment: blue 92, where the old picture has 40 and the new one 200. No fade had run.

It was seen once and was green when it ran again. It may be a frame in which neither picture was drawn, which a person would see as a flash. The line: with reduced motion it is the old or the new, at once (step chosen_wallpaper).

## Done when

- [x] It is known what was drawn in that frame, and whether the compositor or the check is wrong
- [x] That side is repaired, and the check is green over many repeats on both processors

## Log

- 2027-01-01T09:44Z started
- 2027-01-01T09:44Z t3020-wall begins: finding what was drawn in the frame with blue 92.
- 2027-01-01T09:46Z Blue 92 is the blue of the startup gradient at (5,5). The log of the red run says makes 1: no gradient was drawn after the first picture frame. So the suspect is the startup frame, still the last one drawn when the first look read it. Forcing it with a 1 Hz headless screen next.
- 2027-01-01T09:59Z Made to happen on purpose on both processors and both renderers with a 1 Hz headless screen (gh-53121693129, gh-53121698968): the first look read 92, and the kept picture is the whole startup gradient.
  - The compositor is right (gradient until the session's first picture is drawn; none drawn after). The check chose the next picture before that frame was on screen. Repaired in the check on kit/wall-third-color.
- 2027-01-01T09:59Z checked: It is known what was drawn in that frame, and whether the compositor or the check is wrong
- 2027-01-01T10:16Z Checks of the repair, head 1c2b1107dd:
  - desktop run 53122553972 (arm64) green: 0 FAIL; 2 UNJUDGED in portal, not this change.
  - Repeats of the reduced-motion look: 960 of 960 pass (arm64 gh-53122555846, gh-53122565937; x86_64 gh-53122560866, gh-53122570725).
  - With the slow screen forced, the repaired check passes on both (gh-53122576280, gh-53122581456).
- 2027-01-01T10:16Z Seen on the way, a different check, not changed: 'three quick choices' (gles, arm64, in a hosted job's container) reads 181 for a few looks at the end of a fade to 180, and ends on 180 (gh-53123590120). The desktop run passed it.
- 2027-01-01T10:16Z checked: That side is repaired, and the check is green over many repeats on both processors
- 2027-01-01T10:17Z Read by the coordinator: 1c2b1107dd on kit/wall-third-color is right and joins build 91. Nobody sees a flash: the third color was the gradient that stands at the start of a session, and the check looked before the first picture was on the screen. The check is as strict as before once it has begun.
- 2027-01-01T13:10Z done

## Result

The third color was the startup picture, read before the first wallpaper was on the screen: the check was wrong and is repaired. On main with desktop 91 (761176395b).
