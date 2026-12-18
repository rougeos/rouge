---
id: T177
title: Controls: an inventory of SwiftUI's standard and fancier controls against the library, for the owner to pick from
status: in-progress
owner: inventory agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:04Z
---

## Goal

The owner, 2026-12-18: "Do an inventory of standard SwiftUI controls, and tell me what we're missing. You can create a task that asks me which ones to implement of that. I think we could also from some 'fancier' SwiftUI-type controls, like the animated numbers (when counting down a time for example)." An inventory of SwiftUI's standard controls and views, each set against what the component library has today, so that the owner can pick what to build; and a second list of the fancier pieces SwiftUI gives (animated number changes, symbol effects, gauges and the like), each with what it would take in our framework.

## Done when

- [ ] A document lists every standard SwiftUI control and container a desktop app uses (macOS first, iPad where it adds something), grouped, each with: what it is, whether we have it (the component's name), have it in part (what is missing), or lack it; and what building it would take (size, and whether the renderer already offers the piece)
- [ ] A second list: the fancier SwiftUI pieces (numeric text transitions, symbol effects, content transitions, gauges, progress styles, matched geometry, phase and keyframe animation, haptic-like feedback, and others found), same columns, with how each would be written in our interface
- [ ] A recommendation: which to build first and why, in a few groups the owner can say yes or no to
- [ ] The question put to the owner in the inbox with those groups as options; their answer turned into tasks

## Log

- 2026-12-18T09:04Z started
- 2026-12-18T09:04Z assigned: inventory agent
