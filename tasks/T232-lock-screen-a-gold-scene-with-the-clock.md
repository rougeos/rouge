---
id: T232
title: Lock screen: a gold scene with the clock inside it, moving rays, and a zoom through the grains at sign-in
status: in-progress
owner: scenes agent
area: kit
created: 2026-12-19
updated: 2026-12-19T01:34Z
parent: T223
---

## Goal

The owner, 2026-12-18, on seeing the dust (T223): "Dust animation is MUCH better than first try. Let's keep this one around and let's try another with: More of a gold look. More shinny particles. Integrate the time in the 3D scene so that it reacts to the particles and they're in front and behind. The rays of light should also animate. Look at this for reference: https://www.youtube.com/watch?v=32WxbXS1YQI. When logging in, we should slightly zoom through the particles as it fades out and the desktop zooms in."

The sign-in motion is asked for by the owner, so it is a named exception to "no entrance animation by default".

## Done when

- [ ] A second scene beside the dust, which stays as it is: gold, with shinier grains (glints), drawn by our own GPU code at the display's rate; shown in the lock screen's background switch with knobs
- [ ] The clock is part of the scene: grains pass in front of it and behind it and react to it; the time stays readable and stays in the accessibility tree
- [ ] The rays of light move; the reference the owner gave is studied and what was taken from it is written down
- [ ] At sign-in the view moves slightly forward through the grains while the lock screen fades and the desktop zooms in; tried in the live entry; no per-frame work in the interface; reduced motion and no GPU have a plain form
- [ ] Stills at fixed moments, frame cost on a GPU, checks; the dust and the entries already shown unchanged; looked at by the coordinator on main and put to the owner

## Log

- 2026-12-19T01:34Z started
