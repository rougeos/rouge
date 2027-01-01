---
id: T3020
title: Wallpaper: with Reduce Motion a third color was seen between two pictures
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T09:59Z
---

## Goal

With Reduce Motion on, choosing another wallpaper shows the old picture and then the new one, with nothing between. In run 53115413265 (arm64, part 3, gles, first attempt) the check saw a third color for a moment: blue 92, where the old picture has 40 and the new one 200. No fade had run.

It was seen once and was green when it ran again. It may be a frame in which neither picture was drawn, which a person would see as a flash. The line: with reduced motion it is the old or the new, at once (step chosen_wallpaper).

## Done when

- [x] It is known what was drawn in that frame, and whether the compositor or the check is wrong
- [ ] That side is repaired, and the check is green over many repeats on both processors

## Log

- 2027-01-01T09:44Z started
- 2027-01-01T09:44Z t3020-wall begins: finding what was drawn in the frame with blue 92.
- 2027-01-01T09:46Z Blue 92 is the blue of the startup gradient at (5,5). The log of the red run says makes 1: no gradient was drawn after the first picture frame. So the suspect is the startup frame, still the last one drawn when the first look read it. Forcing it with a 1 Hz headless screen next.
- 2027-01-01T09:59Z Made to happen on purpose on both processors and both renderers with a 1 Hz headless screen (gh-53121693129, gh-53121698968): the first look read 92, and the kept picture is the whole startup gradient.
  - The compositor is right (gradient until the session's first picture is drawn; none drawn after). The check chose the next picture before that frame was on screen. Repaired in the check on kit/wall-third-color.
- 2027-01-01T09:59Z checked: It is known what was drawn in that frame, and whether the compositor or the check is wrong
