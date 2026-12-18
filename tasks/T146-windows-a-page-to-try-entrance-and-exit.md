---
id: T146
title: Windows: a page to try entrance and exit animations (a subtle 3D arrival, top first)
status: in-progress
owner: window animation agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:29Z
---

## Goal

The owner, 2026-12-18: "Let's have a page to test entrance/exit animations for windows. I want to try something inspired by iOS 27 where we have a subtle 3D effect where the top of the window arrives first. Make sure to do some research to really understand the design first." A page in the canvas where window open and close animations can be tried and tuned. This is a trial for the desktop's windows, not a change to the rule that components have no entrance animation by default (D62).

## Done when

- [x] Research written up before any building: what the reference system's window and sheet transitions actually do (which properties move, in what order, over how long, with what curve, what the 3D part is: a tilt about which axis, how much perspective, how the top leads), from primary descriptions and frame-by-frame study of public recordings, with sources; what is known and what is inferred
- [ ] What our renderer can do today for this (transforms, opacity, perspective, per-frame cost on a translucent window) and what it lacks, measured; if a renderer change is needed, a patch proposed to the coordinator, not pushed
- [ ] A canvas page: a window that opens and closes on demand, with the inspired animation and two or three alternates (none, a plain fade and scale), and controls for duration, tilt, perspective, distance and curve, slow motion, and the reduced-motion case; exit as well as entrance
- [ ] Frame times during the animation measured on Linux at scale 1 and 2, with translucent and opaque chrome; nothing renderer-specific in what a developer writes
- [ ] The workflow run read by the coordinator; landed on main; tried by the coordinator in pictures of intermediate frames from the Mac's renderer

## Log

- 2026-12-18T05:23Z started
- 2026-12-18T05:29Z Research written (kit/docs/proposals/window-animations.md). No vendor source, session or write-up describes a 3D tilt or 'top arrives first' in the current iOS release; the nearest observed thing is the iOS 26 app launch (front-loaded zoom with a slight genie-like warp), which a third-party reconstruction draws as a mesh whose rows settle in turn. The closest documented prior art is KDE Glide (read in source): 3 deg tilt about the top edge with perspective, pushed back 30, opacity 0.4 to 1, 160 ms; closes about the bottom edge. GNOME (150 ms, scale from the bottom centre, ease-out-expo) and KDE Scale (200 ms, 0.8 to 1) also read in source. Page plan: None, Fade and scale, Top first (tilt about the top edge that settles slower than a 12 pt rise, so the top edge lands first), Glide, From the dock. The renderer already draws rotateX with perspective and an origin; the framework lacked style properties for it (adding rotx, persp, origin).
- 2026-12-18T05:29Z checked: Research written up before any building: what the reference system's window and sheet transitions actually do (which properties move, in what order, over how long, with what curve, what the 3D part is: a tilt about which axis, how much perspective, how the top leads), from primary descriptions and frame-by-frame study of public recordings, with sources; what is known and what is inferred
