---
id: D480
title: Our apps can keep a window out of captures, and kept pictures of windows are deleted at once
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D161, D242]
specs:
  - kit/docs/proposals/hidden-from-captures.md
  - kit/docs/proposals/restoring-apps.md
---

# D480: Keeping a window out of captures

An app of ours can say that a window, or a part of one, stays out of screenshots, recordings and shared screens. It says so with a small protocol of our own, until a public one is agreed. All other windows can be captured.

The desktop also keeps a picture of each window for the moment after a restart (D242). Those pictures are deleted as soon as they are not needed, and no other app can see them.

**Status:** decided on 2026-12-27 and 2026-12-30 by the owner, answering task T1139. Nothing of it is in an image yet.

## Context

On a Mac or on Windows an app can ask to be left out of captures. Linux has no agreed way. A public proposal, `ext-surface-capture-control`, has been open since October 2025. So the desktop cannot tell a browser's private window from an ordinary one.

## What was decided

1. **A word of our own now,** for our own apps, in the shape of the public proposal. Once it works here, we join the public discussion with what we learned, and ask Firefox's makers to leave private windows out of what they ask to have restored.
2. **Pictures for a restart are kept of all windows but those of browsers and password managers,** which come back behind a plain gray frame. They are taken only as the computer shuts down or restarts, and are cleared at the next start.
3. **Two rules for these pictures.** Each is deleted the moment it is not needed any more. No other app ever sees one.

## The options

1. **Our own word now, and ask the makers of the public proposal and of Firefox once it works** (chosen).
2. Our own word now, and write to nobody yet.
3. Wait until the public proposal is agreed.

## Why

The coordinator recommended the first, and the owner took it. Our own apps and password fields need not wait for others, and one shape for both makes the later change small. On the pictures the owner said: "I think it's fine as long as we are very strict about deleting these images as soon as they're not needed anymore, and never letting any other app see them."

## What it costs

- There are two ways to say the same thing for as long as the public proposal is open. Ours is promised to no other maker, and goes when the public one is there.
- Until browsers use a public protocol, their private windows can be seen in a screenshot or a recording, unless the person hides the window from its menu.
- Messengers and terminals are pictured for a restart like all other apps.

## Open

- How the pictures are kept from a program that runs outside a sandbox under the person's own account (T2695).
- What stands in the place of a hidden window, and how the gray pictures look: each a design round with the owner.
