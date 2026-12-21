---
id: T329
title: Compositor: windows on the image have no shadow (the painter's piece is refused, and the fallback draws nothing)
status: in-progress
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T10:34Z
---

## Goal

Seen in the first pictures of the play set on the image (2026-12-21): no window has a shadow. The compositor's log has one 'could not paint' line: it refused the painter's shadow piece, whose reach (104, the design's shadow token for a window) is over the compositor's own limit for a shadow's reach (48).

Two faults: the limit and the design disagree, and nothing caught it before an image did (the painter's check runs against the compositor in the workflow and passed); and on a refusal the compositor is meant to draw its own plain shadow, and the picture shows none.

Windows on the image have the design's shadow, and a refused piece still leaves a shadow.

## Done when

- [ ] The cause of each fault stated: why the limit is 48 and what the design's shadows need at scale 1 and 2, active and inactive; why the fallback drew nothing
- [ ] The fix, with the memory a shadow piece costs at the new limit stated
- [ ] A check that fails on today's main: the real painter's pieces for the real design tokens are accepted by the compositor's real limits (not a stand-in's), and a refused piece leaves the fallback shadow
- [ ] Seen in a picture from the image

## Log

- 2026-12-21T10:34Z started
