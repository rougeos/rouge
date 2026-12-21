---
id: T295
title: Design loop: a preview window with hot reload for visual work, verification only after the design is right
status: queued
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T04:31Z
---

## Goal

The owner, 2026-12-21:

"Not something we need right this second, but we're going to need a way for quick feedback iterations when it's things more visual like the lockscreen. I want the ability to have an agent work on something, see the result maybe in a new window through HMR, and have changes land in a matter of seconds, without needing CI/main/merge/etc."

"That way we can validate the design and only THEN do the verification work."

So, for visual work, two phases in this order: the design is settled with the owner in a loop of seconds, and only then come the checks, the workflow run and the landing.

What exists already:

- The canvas hot-reloads TSX and CSS in about a second, from the checkout it was opened from.
- A git worktree gets a canvas of its own on the Mac (its own native module, run folder, state and log), so a window opened from an agent's worktree shows that agent's edits as it saves them, beside the owner's canvas and without touching it.

What is missing:

- A rule and a command for it: who opens the preview window (until now agents may open no window on the owner's Mac, and the owner had asked for no second canvas beside theirs; this request changes that for this use), on which entry, and how it is closed.
- A way for the owner's remarks to reach the agent in seconds (through the coordinator today).
- What is drawn in Rust (the lock screen's scene, the liquid pill) does not hot-reload: a change is a native build of one to several minutes. It needs its values adjustable live (sliders in the entry, written back to the code when settled) and, if it can be done, shaders loaded again without a rebuild.
- The switch from the first phase to the second: what 'the design is right' hands to the verification work.

## Done when

- [ ] A written way of working for visual tasks: design in a preview window first, checks and landing after the owner says the design is right
- [ ] One command opens a preview canvas from an agent's worktree on a named entry, and closes it
- [ ] A Rust-drawn scene's values can be adjusted live in the preview, without a rebuild
- [ ] Tried on one real round (the lock screen), with the time from a remark to the change on screen measured
- [ ] The owner has used it
