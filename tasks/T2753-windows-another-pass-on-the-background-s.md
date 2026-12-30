---
id: T2753
title: Windows: another pass on the background's material and tint
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T09:42Z
waiting: the owner
preview: canvas kit/t2753-material: Material: another pass
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "Window background material + tint might need a bit of work. Let's do another pass (another task in inbox to review options)."

The material was last chosen in T1604. First to find out: whether the laptop draws what was chosen then.

## Thread

- 2026-12-30T09:42Z agent, iteration 1: The windows' material: a page with four versions, over seven wallpapers. Start with "Our default", switch between light and dark, and drag one window over the other.
  - A: today's
  - B: more of the wallpaper's color
  - C: more solid
  - D: lighter
  - We compared your desktop with the version you chose last time. It draws the same, with two exceptions: menus do not take the wallpaper's color, and our default wallpaper was not among those you saw then. It is a muted one, so windows over it look pale.
  - What to look for: a window behind makes light or dark patches on the one in front. They are strongest in B and weakest in C.
  - My pick is B for dark and A for light. In light, B's small gray text gets hard to read over something black.
  - Which one for light, and which for dark? Should menus take the wallpaper's color too? And which wallpaper do you use on the laptop?

## Done when

- [ ] The owner has seen options over several wallpapers, light and dark, in front and behind, and chosen one
- [ ] The chosen one is on the desktop, and looks on the M1 laptop as it did in the preview

## Log

- 2026-12-30T09:09Z started
- 2026-12-30T09:20Z Branch kit/t2753-material from kit/joint-80. Comparing the desktop's compositor at scale 2 with the preview approved in T1604 over seven wallpapers, and building the round's entry.
- 2026-12-30T09:42Z preview: canvas kit/t2753-material: Material: another pass
- 2026-12-30T09:42Z First question answered: the compositor draws what T1604's preview showed.
  - At scale 2, seven wallpapers, light and dark, a window over another surface: inside the material the two pictures differ by 0.5 to 1.1 levels of 255 on average, 3 at the worst, and the tint is the same color (gh-52720516139 against the canvas).
  - Two differences from that preview: a menu takes no wallpaper color on the desktop (the preview gave it one), and the preview never showed the desktop's own default wallpaper, whose muted color gives little tint.
  - The round's entry is on kit/t2753-material (8a45208bf3): four materials over seven wallpapers. Not posted to the owner; the coordinator looks first.
