---
id: T182
title: Window animations: the backdrop blur stays on while the window animates
status: in-progress
owner: window animation agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:12Z
parent: T146
---

## Goal

The owner, 2026-12-18, after trying the window animations page on the Mac: "Window animation: the blur isn't active during the animation. That's a problem." While a translucent window opens or closes (a turn in depth, a scale, an opacity change), its backdrop blur is not drawn: the window shows the wallpaper sharp through its chrome and the blur comes back when the animation rests. The page does not switch the material off itself. Wanted: the material stays blurred through the whole animation, on the GPU painter first (the owner's Mac), and on the software painter too.

## Done when

- [ ] The cause found and written down: which of the animation's properties drops the blur (a turn in depth, a scale, an opacity below one, the presence transition, the perspective), on which painter, and where in the renderer or the backend it is decided; shown in pictures of a held intermediate frame on the GPU painter (the macOS test VM)
- [ ] Fixed: the backdrop blur is drawn at every frame of every animation on the page, with the blurred backdrop following the window's transformed shape; a renderer change comes to the coordinator as a patch file against the fork's tip, with what it costs per frame measured
- [ ] A check holds it: at a held point of the opening and of the closing, the chrome's pixels are the blurred wallpaper's and not the sharp one's, light and dark; on the GPU painter in the macOS test VM, and on the software painter where it can draw the animation
- [ ] The workflow run read by the coordinator; landed on main; a held intermediate frame looked at from the Mac's GPU renderer by the coordinator before the owner is told

## Log

- 2026-12-18T09:12Z started
