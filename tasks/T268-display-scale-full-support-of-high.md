---
id: T268
title: Display scale: full support of high-density displays, the options for the owner to choose from
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T01:18Z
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
