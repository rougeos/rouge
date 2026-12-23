# Motion: the standard set

One small set of motions for the system and for apps, so that nobody chooses a curve or a duration
again for each piece (T291, D229). The research behind it, what other systems publish and what we
used before, is in [design/motion.md](../design/motion.md).

The owner, 2026-12-23, choosing it in T291's design round: "Let's go for option A for now (springs
no bounce). We'll see after some use if a little bounce can be useful. Don't update the current
switch animation, I like it as-is."

## The rule

- **Everything that moves is a spring with no bounce**, the framework's own (docs/protocol.md,
  "Motion"): it ends softly, and when it is interrupted it turns from where it is drawn, keeping its
  speed, with no jump.
- **A developer names the purpose, never a number:** one class, the same in TSX and in Rust's
  `tiwi!`. The numbers are tokens in `design/theme.css` (`--motion-*`).
- **The way away is shorter.** A purpose with an `-out` class has a shorter spring for leaving,
  closing or sliding shut; use it on the change that takes the thing away.
- **Nothing bounces.** A design that wants a bounce asks the owner first (the canvas keeps "A+", A
  with a bounce on a slider, to try it).
- **The switch keeps its own motion**: its thumb on the 250 ms overshoot curve (`ease-overshoot`,
  played exactly), its track's color in 250 ms. It is the one exception.
- What has **no motion** stays so: the ordinary controls' state where macOS has none (buttons,
  menu rows: D62), hover, an app's first frame, rows a list brings in while scrolling, the
  appearance switch. Loops (spinner, shimmer, dots) are outside the set.

## The purposes

| Purpose | For | Class | Spring (bounce 0) | Under reduced motion |
| --- | --- | --- | --- | --- |
| **Appear** | something appearing or leaving in place: a popover, a menu that animates, a tooltip, a banner's content; a fade with a small scale (4%) from where it comes from | `motion-appear`, `motion-appear-out` | 0.25 s in, 0.2 s out | a fade at its place, no scale, no blur |
| **Move** | a panel, sheet or column travelling across the screen; travel, no fade | `motion-move`, `motion-move-out` | 0.4 s in, 0.3 s back | a fade at its destination, no travel |
| **Resize** | something changing size or place within a layout, and what it pushes (which follows on the same class) | `motion-resize` | 0.3 s both ways | lands at once |
| **State** | a change in place: a color, a check, a selection (the switch excepted) | `motion-state` | 0.2 s both ways | the color fades; a thumb lands at once |
| **Follow** | the release of something under the finger, from the speed the gesture had | `motion-follow` | 0.3 s | follows the finger as before; the release has no bounce |
| **Dismiss** | something leaving for good: a removed row, a cleared notification; the gap it leaves closes on Resize | `motion-dismiss`, `motion-dismiss-out` | 0.4 s brought back, 0.25 s out | a fade out; the gap closes at once |

A spring's duration is its perceptual one, as SwiftUI's `Spring(duration:bounce:)`: with no bounce,
a motion is 90% of its way at about 0.62 times the duration and at rest at about 1.5 times it
(Appear: 155 ms and 368 ms).

Under reduced motion the renderer applies the rule itself: travel, scale, shape and blur land at
once; opacity, color and entrances take a fade of at most 180 ms on ease-in-out. An app cannot yet
know that reduced motion is on (design/motion.md, section 4).

## Writing it

```tsx
const Popover = tiwi.view`
  motion-appear
  enter-scale
  exit-fade
`;

const Panel = tiwi.view`
  absolute
  end-0
  motion-move
`;

const Card = tiwi.view`
  motion-resize
`;
```

```rust
tiwi! {
    Popover = view "motion-appear enter-scale exit-fade"
    Panel = view "absolute end-0 motion-move"
    Card = view "motion-resize"
}
```

The class sets the element's spring for the changes of an animated batch. A change that takes the
thing away while it stays mounted (a panel slid shut by an offset) uses the `-out` class for that
change.

## What the framework cannot do yet

These limit how fully a purpose can be written today; none changes the values.

- **One spring per element.** An element's entrance and exit play the core's default curves (the
  dialog's 150 ms ease-out in, 120 ms ease-in out) unless it has a spring, and it has one spring
  for both ways: an exit on a purpose's `-out` spring needs the core to take an exit curve per
  element (`crates/core/src/motion.rs`, `plan`).
- **A gesture's speed** cannot be handed to a spring from app code; the `drag` prop's release keeps
  it inside the renderer.
- **No delay or stagger** (`delay-*` is an error).
- **The core's own defaults are not the set yet**: the `layout` prop's spring (0.45 s, bounce 0.2),
  a drag's return (0.5 s, bounce 0.35), the entrance and exit curves above. Moving them is the next
  stage, place by place, with the owner.

## Checks

- `packages/style/test/resolve.test.mjs`, "the standard motion": every class resolves to its
  token's spring with no bounce, the tokens hold the values the owner chose, and the switch's
  values are unchanged.
- `apps/canvas/test/motion-set.test.mjs`: the canvas's set A is the tokens, and the standard never
  passes its target.
- The canvas, Foundations / Motion: "Motion: the standard set (compare)" plays each purpose on a
  real motion beside the other sets and the references; "Motion: the curves, plotted (compare)"
  draws them.
