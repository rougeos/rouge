---
id: T268
title: Display scale: full support of high-density displays, the options for the owner to choose from
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T01:39Z
---

## Goal

Owner, 2026-12-21: 'One thing to write down for DE work: we need full support of hidpi displays. Let's make sure you explore different options so that I can pick based on pros and cons. I know some DEs do fractional scaling, whereas others do the macOS approach of 2x scaling and then scale down of the resulting image.' The desktop environment must be right on high-density displays of every kind (a 2x laptop panel, a panel between 1x and 2x, a 4K desktop screen, two screens of different densities). The ways to do it are laid out for the owner to choose from, with what each costs, measured on our own renderer and compositor where it can be.

## Done when

- [ ] The options laid out with pros and cons for each kind of app (ours, Wayland apps that render at a fractional scale, those that cannot, X11 apps, games), from what other systems do and from measurements of ours
- [ ] Pictures the owner can judge: our own interface drawn at a fractional scale, beside the same drawn at 2x and scaled down
- [ ] The choice put to the owner, with a recommendation
- [ ] The choice recorded as a decision and placed in the plan as the work it implies

## Log

- 2026-12-21T01:18Z started
- 2026-12-21T01:19Z Started: snapshots of five canvas entries (Tasks window, button sizes, window corners, icons, text) at scales 1, 1.25, 1.5, 1.75, 2 with the Mac's off-screen snapshot; web research on what other systems and toolkits do runs in parallel.
- 2026-12-21T01:24Z Pictures made: five canvas entries rendered at scales 1, 1.25, 1.5, 1.75, 2 and 3 with the Mac's off-screen snapshot; for 1.25, 1.5 and 1.75, native against 2x scaled down (GPU bilinear and Lanczos-3), with magnified crops and a contact sheet per scale. First reading: at 1.5 a 1 pt border is drawn natively as one crisp device pixel, and as two soft rows when 2x is scaled down; 13 pt text keeps 80% of native edge energy with bilinear, 94% with Lanczos-3. Frame times on the CPU painter (list scrolling, 800x600 and 1400x900 pt, scales 1 to 2) started on the remote machine.
- 2026-12-21T01:33Z Research on other systems done (protocols, macOS, GNOME 50 making fractional scaling default, KDE, wlroots, COSMIC, niri, Smithay, toolkits, Xwayland, text, cursors). No one has published a controlled power or frame-time measurement of native fractional against 2x scaled down. Measured on ours: at 1.25, 1.5 and 1.75 the renderer draws a 1 pt border as one whole device pixel (floored; 2 px at scale 2) and puts text baselines on whole device pixels at every scale from 1 to 3.
- 2026-12-21T01:39Z Frame cost on the CPU painter (remote machine, list scrolling, 800x600 and 1400x900 pt at scales 1 to 2, 3 repeats): results bimodal within the same scale (the main thread's time halves in some runs), so no clean ratio yet; a second run alternating 1.5 and 2 at 1200x800 started to settle it. Proposal drafted in desktop/compositor/docs/proposals/display-scale.md.
