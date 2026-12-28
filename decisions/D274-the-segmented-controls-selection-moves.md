---
id: D274
title: The selection of a segmented control moves to the chosen segment
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D62, D229]
specs:
  - specs/13-app-framework.md
---

# D274: The selection of a segmented control moves to the chosen segment

In a segmented control the raised selection moves to the segment that was chosen: it stretches across to it, in 0.2 seconds. With Reduce Motion on, nothing travels.

**Status:** decided by the owner on 2026-12-28, in task T1893. It is built.

## Context

The selection was gone from one place and at the next at once. Ordinary controls had no motion ([D62](D062-design-language-first-choices.md)), and the standard motion is taken up place by place ([D229](D229-motion-standard.md)). On 2026-12-27 the owner asked:

> Unrelated: let's have another agent work on animating segmented controls.

## The options

Four were shown, each at 0.3 and at 0.2 seconds:

- **As before,** with no motion.
- **A:** the selection travels. The agent recommended it, at 0.2 seconds.
- **B:** the selection stretches to the new segment. Chosen.
- **C:** the old selection fades out and the new one in.

## The owner's answer

> Yes for: 0.2s, option B.

## Why

The owner gave no reason for B or for the time.

## What it costs

- The labels' color changes faster than the selection moves, on the same spring. It is a fault of how colors move in the framework, to be repaired on its own.

## Links

- [13-app-framework.md](../specs/13-app-framework.md), section 8
