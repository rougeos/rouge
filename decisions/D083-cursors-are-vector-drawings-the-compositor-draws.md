---
id: D83
title: Cursors are vector drawings that the compositor draws; apps choose a kind, and supply a picture only when it is not a standard cursor
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D218]
specs:
  - specs/13-app-framework.md
---

# D83: Cursors are vector drawings that the compositor draws; apps choose a kind, and supply a picture only when it is not a standard cursor

On our desktop the pointer cursors are vector drawings (SVG sources), drawn by the compositor itself at each display's scale, and a moving cursor such as the busy spinner is an animation of our renderer that runs at the display's rate, not a strip of frames. An app chooses a standard cursor by its kind; it may supply its own picture only for a cursor that is not one of the standard kinds. Programs that send a picture of a standard cursor are recognised, and the vector cursor is drawn in its place.

**Status:** decided on 2026-12-17 by the owner.

## Context

The owner reviewed the open cursor sets (task T093: eighteen sets beside the cursors of macOS and Windows) and found them dated; a set of our own is being drawn in SVG (T101). Every Linux cursor set reviewed is delivered as bitmap files at a few fixed sizes (24, 32, 48 px and so on), which a program loads by itself and sends to the compositor as pixels; an animated cursor is a list of frames with a delay each (the sets reviewed hold 12 to 77 frames, 10 to 40 ms apart). A set looks right at a scale only if it happens to ship that size. A newer protocol (cursor-shape) lets a program ask the compositor for a cursor by name instead, and leaves the drawing to the compositor. The compositor of this desktop is ours.

## Options considered

- **Bitmap files at fixed sizes, as other desktops ship them,** built from our SVGs. What every reviewed set does. Still needed in part: see below.
- **Vector cursors drawn by the compositor, animated in time** (chosen).
- For programs that send pixels instead of asking by name:
  - show whatever they send (so those programs get the bitmap form);
  - **recognise the standard cursors among what they send and draw the vector cursor instead** (chosen; proposed by the owner).
- For an app's own cursor pictures: refuse them all; allow them always; **allow them only where the cursor is not a standard one** (chosen).

## Why this option

The owner, 2026-12-17: "for our own DE, we can just use SVG cursors everywhere, and even beyond that: not use limited framerate animations. We could use real SVG animations for the spinners for example so that they render at 120hz on supported screens. We also don't need to allow apps to override cursors."

On the three points the coordinator raised, the owner the same day:

1. Programs that load a bitmap theme and send pixels (X11 programs, older toolkits): "can we provide a set that's actually very easy to identify squares (like red square, blue square, etc) and we detect if it's one of the known cursors and just draw the SVG version in that case? That way we only draw their own custom cursors if it's not part of the set?"
2. An app's own picture: "We can allow override when it's not a standard cursor."
3. The animation: "It doesn't have to be a native SVG animation, it can just be a Rune animaton." (Rune is the renderer under our framework; the animation is one of our renderer's, driven by the frame clock, and no SVG animation engine is needed.)

## Costs and consequences accepted

- The compositor has a pointer path of its own to build: drawing a kind from its drawing at any scale, animating it, and recognising the pictures of standard cursors sent by programs that do not ask by name.
- A bitmap cursor theme is still built and installed for those programs, because they will load one whatever we do. Its only job is to be recognised.
- Hiding the pointer stays possible for every program (games, video, pointer lock): an empty cursor is not a picture.
- The framework's cursor style (T100) offers kinds only; an app built with the framework has no way to set a picture for a standard cursor.
- On other platforms, where the framework's apps also run, the system's cursors are used: this decision is about our desktop.

## Open

How the recognisable set is made (Q98): flat coloured squares, one colour a kind, as the owner proposed, which survive a program rescaling them but show the user a coloured square wherever recognition fails or a program draws the cursor into its own window; or the real cursors rendered to bitmaps and recognised by their exact pixels, which fail soft (the bitmap of the same cursor is shown) but are not recognised once a program rescales them. Which programs rescale is not measured yet.

## Refinement, 2026-12-18: our cursors are for our own desktop only

The owner, when the first version of our own cursor set landed (T101): "Our own cursors should only be used in our compositor/DE of course. On other platforms we'll follow that platform's cursors." And: "on linux we'll accept cursor themes to use the system's", "(Linux outside of rouge that is)".

So the set under `kit/design/cursors/ours` is drawn by our compositor and nowhere else. An app built with the framework and run on another system asks that system for a cursor kind and gets that system's cursor: on macOS and Windows the platform's own, and on a Linux desktop that is not ours the cursor theme the user has set there, through the cursor-shape protocol where the compositor has it and the theme's files otherwise. The framework does not carry our cursors to those systems and does not draw a cursor itself there.

No reason was given beyond "of course"; the record's original text already said that other platforms use the system's cursors. What this adds is that it holds for Linux outside our desktop too, and that it is a rule for the set, not only a default.

## Links

- [specs/13-app-framework.md](../specs/13-app-framework.md): the framework and its cursor style.
- `kit/design/cursors.md`: the review of open cursor sets.
- Tasks T093 (the review), T101 (our own set), T100 (the cursor style), T106 (the compositor's pointer path).
