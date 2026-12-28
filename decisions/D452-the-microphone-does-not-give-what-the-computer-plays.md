---
id: D452
title: A yes to the microphone gives an app the microphone alone, never what the computer plays
status: decided
date: 2026-12-27
decided_by: lead coordinator
supersedes: []
superseded_by: []
refined_by: []
refines: [D450]
specs:
  - specs/03-app-model.md
---

# D452: A yes to the microphone gives an app the microphone alone

When a person allows an app to use the microphone, the app gets the microphone and nothing else. What the computer itself plays stays shut to it: music, another app's sound, the other side of a call. An app that wants to record that gets a permission of its own later, with a question of its own.

**Status:** decided on 2026-12-27 by the lead coordinator, who has the owner's authority, on the recommendation of the base system's coordinator. Being built with the microphone's rule.

## Context

On Linux today an app that may play sound may also record: from the microphone, and from everything that the computer plays. The rule that keeps the microphone shut until the person says yes ([D450](D450-a-package-names-the-microphone-in-a-section-of-ours.md)) has to close both, because an app that finds no microphone is otherwise given the computer's own sound in its place.

So the question was what a yes opens again.

## Options considered

1. **The microphone alone.** The computer's sound becomes a permission of its own later.
2. **Both at once.** Simpler, and screen recorders work as they do elsewhere. But the question would have to say both.

## Why

- The person was asked about the microphone. What the computer plays can hold somebody else's voice.
- An app gets the least that it needs. macOS also keeps the microphone and the recording of the system's sound apart.

## What it costs

- Until the separate permission exists, a screen recorder such as OBS records the picture and the microphone, and silence in place of the computer's sound.
- Mumble's echo cancelling, which listens to what is played, loses that.

## Links

- [03-app-model.md](../specs/03-app-model.md), section 5.1.
- Tasks T2299 (the microphone's rule), T2320 (the separate permission) and T2057 (showing the screen to others, beside which it belongs).
