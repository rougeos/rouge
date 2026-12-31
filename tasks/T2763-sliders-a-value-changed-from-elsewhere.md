---
id: T2763
title: Sliders: a value changed from elsewhere moves the knob smoothly
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "When slider controls change value programmatically (like when using keys to change volume) they should animate."

## Done when

- [x] A slider whose value is changed by the app (a volume key, another program) glides there; under the pointer it follows the hand at once
- [x] Many quick changes, as from a held key, stay smooth and end on the right value; reduced motion moves it at once
- [ ] The owner has seen it

## Log

- 2026-12-30T07:26Z started
- 2026-12-30T09:10Z Took over from the earlier agent. Found on kit/t2763-slider: the library Slider glides and its unit test is written; the arm64 job was red because the new check asked for the bounds of the slider's root, which the accessibility tree does not hold. Its run without the change showed the glide check as not judged instead of red. Repairing both, and giving the Control Center's level bars the same motion.
- 2026-12-30T09:28Z Repaired and green: hosted arm64 job on 2d00280223, desktop part 0 failures; with main's slider, glide and press-mid-glide are red. The Control Center's volume and brightness bars glide too (unit checks red without). Waiting for the coordinator to look; joining is for Build 81.
- 2026-12-30T09:28Z checked: A slider whose value is changed by the app (a volume key, another program) glides there; under the pointer it follows the hand at once
- 2026-12-30T09:28Z checked: Many quick changes, as from a held key, stay smooth and end on the right value; reduced motion moves it at once
- 2026-12-30T09:29Z Read by the coordinator at 2d00280223, with the pictures: right. The checks of the glide are red without the change. In Build 81; not yet seen on the M1 laptop.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
