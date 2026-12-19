---
id: T226
title: System overlay: a black pill that comes out of the black bar like a liquid
status: in-progress
owner: liquid overlay agent
area: kit
created: 2026-12-19
updated: 2026-12-19T00:35Z
parent: T194
---

## Goal

The owner, 2026-12-18, after seeing the desktop with the black menu bar (T133) and the overlay candidates (T194): "Continuing with these theme of having the menu bar be black and 'outside' the main area: could we try the sound overlay be a rounded pill that is centered on screen and 'comes out' of the black area with a sort of fluid animation (a little like what Apple does with liquid glass, but black instead) where it looks like the two shapes start merged, but then separate in a way that reminds of a liquid."

A motion asked for by the owner, so it is a named exception to "no entrance animation by default"; the reason is the owner's request and the idea that the bar and what comes out of it are one black material outside the desktop.

## Done when

- [ ] How the liquid look is drawn, decided on evidence and logged before the large part: the two shapes (the black bar's edge and the pill) as one surface that separates, drawn by the GPU at the display's rate with no per-frame work in the interface; a fallback without a GPU and with reduced motion
- [ ] A live entry in the canvas under Prototypes / Desktop, on the desktop with the black menu bar: a volume change brings a black rounded pill, centered across the screen, out of the bar; it starts merged with the bar and separates like a liquid; it goes back the same way; knobs for the timing and the amount of stretch
- [ ] Stills of the motion at fixed moments and the motion's numbers (duration, frame cost on a GPU); the overlay's content (icon and level) legible throughout; a behaviour check for what it announces and that it never takes the focus; the candidates already shown unchanged
- [ ] Looked at by the coordinator on main and put to the owner

## Log

- 2026-12-19T00:19Z started
- 2026-12-19T00:22Z Stage 1, read at the renderer's pin and on kit/t223 at fff3d0e9, nothing built yet. Chosen: (a), a signed-distance shader drawn as a second built-in scene, 'liquid', beside the dust. Evidence: (b) the renderer has no element for an arbitrary filled outline that changes each frame (icons are fixed glyph paths), so an outline per frame would need the interface to rebuild every frame, which is the per-frame work we rule out; (c) the renderer blurs only what is behind an element (backdrop blur); there is no blur of a layer's own shapes nor an alpha threshold, so the gooey trick would need a renderer patch and two extra full passes, and its edge is only as good as the blur's precision. (a) needs no renderer change: the scene element kind of T223 already hands our code the device and a place in paint order. The shape: the bar's lower edge (a half plane at the bar's height) united with a rounded rectangle (the pill) and a small bulge of the bar, by a polynomial smooth minimum whose radius makes the neck; the pill's place, its stretch and the smoothing radius are closed-form functions of the time since the change (springs written as damped cosines, no state), so any moment can be drawn alone (stills, a 'hold at' slider) and the interface does no work per frame. Antialiased from the distance in device pixels. Only the part below the bar is drawn (the bar's own pixels, its items included, are never covered), in the bar's black (#000), so the two read as one material. What the scene interface lacks, added in the smallest way inside backend-rune: a per-element start (the clock when the element first draws, and again when its 'shown' number flips, so the way back has its own start), drawing with transparency in one pass (the dust draws an opaque float target; the liquid needs neither the target nor opacity), and a still on a software adapter that is the pill at rest. The content (icon and level, our ordinary elements in white) is not inside the shape: it appears at the pill's resting place when the neck breaks, with a short fade, and fades out before the pill goes back up, so it never swims in a stretching blob. Reduced motion and no GPU: an ordinary black pill element in place, no scene.
- 2026-12-19T00:35Z Built the first version on kit/t226, from kit/t223 at fff3d0e9: the liquid scene (crates/core/src/liquid.rs: its motion as closed forms of the time, with unit tests, in the core so that CI runs them; crates/backend-rune/src/scene/liquid.rs and liquid.wgsl: drawn in one pass with transparency, registered in scene.rs beside the dust without changing it), the prototype (desktop/liquidOverlay.tsx, liquid-motion.ts, liquidOverlay.canvas.tsx: a live entry with knobs and a hold slider, and an entry of stills), a behaviour check (test/app/liquidOverlay.tsx, liquid_checks) and the scene's section in docs/scenes.md. First remote build and pictures running.
