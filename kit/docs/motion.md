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
  exit-scale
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
    Popover = view "motion-appear enter-scale exit-scale"
    Panel = view "absolute end-0 motion-move"
    Card = view "motion-resize"
}
```

The class sets the element's spring for the changes of an animated batch. A change that takes the
thing away while it stays mounted (a panel slid shut by an offset) uses the `-out` class for that
change.

`enter-scale` fades in from 96% of the element's size, and `exit-scale` fades out back to it:
Appear's 4%. The scale turns about the element's center. For something that comes from its trigger,
give the point in `style`: `transformOrigin: "top left"` for a popover under its trigger's left
edge. The entrance and the exit both follow it (measured 2026-12-23). There is no class for it:
`origin-*` is an error.

`enter-delay-40` starts the entrance 40 milliseconds after the element mounts (T744). It is for
what follows something else that moves, as a panel's content follows its edge:

```tsx
const PanelContent = tiwi.view`
  motion-appear
  enter-scale
  enter-delay-40
`;
```

- The number is in milliseconds, as in `duration-*`; `enter-delay-[40ms]` is the same.
- The element takes its place in the layout at once and can take the focus. It is not seen until
  its time comes; then it plays the whole entrance.
- The renderer keeps the time, so an app that is busy just then does not make it late. Do not use
  a timer for this: it adds the app's own work and a frame to the wait.
- Without an `enter-*` class it does nothing. An exit has no delay, and neither has any other
  change: `delay-*` is an error.
- With reduced motion the wait stays, and the entrance is the short fade.
- Removed while it waits, the element goes without having been seen. Where an entrance does not
  play (a window's first frame, a change made without motion) there is no wait either.
- Brought back while it leaves, the element turns around from where it is drawn, with no jump.
- In a check, wait the delay out before `idle`: `idle` answers while an element waits, as nothing
  is drawn anew until its time comes.

## What the framework cannot do yet

These limit how fully a purpose can be written today; none changes the values.

- **One spring per element.** An element's entrance and exit play the core's default curves (the
  dialog's 150 ms ease-out in, 120 ms ease-in out) unless it has a spring, and it has one spring
  for both ways: an exit on a purpose's `-out` spring needs the core to take an exit curve per
  element (`crates/core/src/motion.rs`, `plan`).
- **A gesture's speed** cannot be handed to a spring from app code; the `drag` prop's release keeps
  it inside the renderer.
- **No delay but an entrance's** (`enter-delay-*`, above): not on an exit, nor on a change of
  something that stays (`delay-*` is an error). A list whose rows enter one after another gives
  each row its own `enter-delay-*`; there is no class that counts them.
- **Known fault (T614): `transition` beside a spring class wins over it**, in both resolvers and
  whatever the order: `transition motion-move` moves on `transition`'s own 0.15 s, not on Move
  (found 2026-12-23; the same for `transition spring-smooth`, which the notch's title pill writes).
  A developer used to CSS would naturally write `transition` with a purpose's class; until T614
  is fixed, write the purpose's class alone (it is all the element needs to move).
- **The core's own defaults are not the set yet**: the `layout` prop's spring (0.45 s, bounce 0.2),
  a drag's return (0.5 s, bounce 0.35), the entrance and exit curves above. Moving them is the next
  stage, place by place, with the owner.

## Checks

- `packages/style/test/resolve.test.mjs`, "the standard motion": every class resolves to its
  token's spring with no bounce, the tokens hold the values the owner chose, and the switch's
  values are unchanged.
- `apps/canvas/test/motion-set.test.mjs`: the canvas's set A is the tokens, and the standard never
  passes its target.
- `tests/conformance/run.py --only enter-delay`: an entrance's delay, read from every frame drawn.
  It starts within one frame of the time asked while the app is busy, and the same content put
  there by a timer does not.
- The canvas, Foundations / Motion: "Motion: the standard set (compare)" plays each purpose on a
  real motion beside the other sets and the references; "Motion: the curves, plotted (compare)"
  draws them.

## Appendix: where motion is today

Every motion of the library, the shell and the prototypes the owner has seen, read on 2026-12-23
(after `main` at dc9c90e9), with the purpose of the set it would take. Nothing here has moved onto
the set yet: which places do is the owner's to say, place by place. Canvas pages and the demo apps
are left out; loops (spinner, shimmer, dots, `loop-*`, the caret's blink) are outside the set.

**Settled, left as they are** (not reopened): the switch (T147; D229, the owner: "Don't update the
current switch animation"); the now-playing panel and the shell bar's overlay pill, on their
"Current" motion (T313, T344, the owner: "0.3s is the right duration, with bounce 0.15 and 50%
overlap"); the animated number's queue and blur trail, and CrossFade's queue (T283, T342). The
lock screen's timings and the window animation are listed by the coordinator as settled; not
changed here. What the code shows for those two: the lock screen's leaving is a spring of 0.7 s,
the default of a knob of three (0.5, 0.7, 1 s); the window page's values are its own defaults.

### The framework's defaults and tokens

| Place | Where | Today | Would take |
| --- | --- | --- | --- |
| An entrance or exit with no spring of its own | `crates/core/src/theme.rs` (`ENTER_CURVE`, `EXIT_CURVE`), `design/theme.css` | 150 ms ease-out (0, 0, 0.2, 1) in, 120 ms ease-in (0.4, 0, 1, 1) out; scrim 140 ms | Appear |
| The `layout` prop's default | `theme.rs` (`LAYOUT_SPRING`) | 0.45 s, bounce 0.2 (used by no product code) | Resize |
| A drag's return when it names none | `theme.rs` (`DRAG_RETURN_SPRING`) | 0.5 s, bounce 0.35, about 7% past | Follow |
| A bound value's smoothing; a shared-element morph | `theme.rs` (`BIND_SMOOTHING`, `MATCHED_SPRING`) | 0.35 s; 0.4 s; no bounce | Follow; Move |
| A bare `transition` | both resolvers | a spring of 0.15 s, no bounce | State |
| The named springs | `theme.css`, `utilities.css` | `spring-expand` 0.35 s / 0.25; `spring-settle` 0.35 s / 0.15 | Resize |
| The spring classes | `utilities.css` | `spring` 0.5 / 0.25, `-smooth` 0.5 / 0, `-snappy` 0.3 / 0.1, `-bouncy` 0.55 / 0.45, `-slow` 0.9 / 0.2 | Resize or Move |
| The toggle and morph tokens | `theme.css` | 250 ms; 300 ms ease-morph | State; Resize |
| The scroll bar: fade out, widen, a page's glide | `theme.css`, the backend's `scroll_bar.rs` | 240 ms ease-in-out; 85 ms; 0.24 s spring (fitted to AppKit) | left: fitted to the platform |
| Reduced motion's fade | the renderer | at most 180 ms ease-in-out | the rule above |

### The components

| Place | Where | Today | Would take |
| --- | --- | --- | --- |
| The switch's thumb and track | `switch.tsx` | 250 ms overshoot, played exactly; track 250 ms | settled: left |
| The animated number's roll and places | `animatedNumber.tsx` | `spring-settle`; the queue 120 ms into a roll | State and Resize (the spring was "a proposal"; the queue is settled) |
| CrossFade's fade and box | `crossFade.tsx` | 250 ms ease-out, run as a 0.25 s spring; the box on `spring-settle` | Appear; Resize |
| Dialog, popover, tooltip, menu, select, the launcher's panel | `dialog.tsx`, `popover.tsx`, `tooltip.tsx`, `menuList.tsx` | no motion (D70) | Appear, if ever given one |
| Sidebar disclosure, segmented control, checkbox, radio, slider, buttons | the components | no motion (D62) | State or Resize, if ever |

### The shell and the prototypes

| Place | Where | Today | Would take |
| --- | --- | --- | --- |
| The notification column's edge | `apps/prototypes/desktop/desktop.tsx` (`CROP_MOTION`) | spring 0.45 s, no bounce, both ways; provisional "until the system's standard curves are set (T291)" | Move: 0.4 s in, 0.3 s back |
| The notification column's content | the same | zoom from 96% and fade, 60 ms behind the edge, on the edge's spring | Appear: 0.25 s in, 0.2 s out |
| Banners, the side panel's center, quick tiles | `notificationCenter.tsx`, `quickTile.tsx` | no motion | Appear, Dismiss, State |
| The overlay pill in the shell's bar; its content | `apps/shell-menubar` (`overlay.ts`, `barCenter.tsx`) | spring 0.3 s / 0.15 both ways; content 0.2 s with blur, 50% overlap | settled: left |
| The now-playing panel ("Current") | `apps/prototypes/desktop/nowPlaying.ts` | spring 0.3 s / 0.15; fades 200 ms | settled: left |
| Now playing in the notch | `nowPlaying.ts`, `nowPlayingMover.tsx` | 0.3 s ease-in-out (0.8, −0.001, 0.2, 1), played exactly | Move (the owner: "pretty good for now") |
| The notch's title pill | `nowPlayingNotch.tsx`, `barFillet.tsx` | `transition spring-smooth`, so 0.15 s (see "`transition` beside a spring class") | Resize, Appear |
| The bar item's title width; the item appearing and leaving | `nowPlayingIndicator.tsx`, `nowPlayingTitle.tsx` | `spring-settle`; the core's default entrance and exit, with blur | Resize; Appear |
| The album art's flip | `nowPlayingArtwork.tsx` | 2 × 160 ms, each a 0.15 s ease-in-out run as a spring | State |
| The level bars | `nowPlayingLevel.tsx` | a spring of one sample's time, following data | none: driven by data |
| The lock screen leaving at sign-in; the desktop behind it | `lockScreen.tsx`, `lockScreen.canvas.tsx` | spring 0.7 s (a knob: 0.5, 0.7, 1); the desktop from 94% on it | listed by the coordinator as settled; not changed here |
| Window open and close, five kinds | `apps/prototypes/windows/motion.ts` | open 0.3 s / 0.1, close 0.24 s / 0; fades 90 to 216 ms; other kinds 0.16 to 0.32 s | listed by the coordinator as settled; not changed here |
| The launcher, the app grid | `launcherPanel.tsx`, `combinedLauncher.tsx` | no motion | Appear, if ever |
| Our compositor's windows | `desktop/compositor` | no animation | the window animation, when it is built |

### Where the difference is largest

Among the places not settled, today against the set, by how much it would change what is seen:

1. **A drag's return** (0.5 s, bounce 0.35, about 7% past; Follow is 0.3 s with none): the most
   bounce in the framework, and two thirds longer.
2. **An entrance or exit with no spring of its own** (150 ms ease-out, 120 ms ease-in; Appear is a
   spring of 0.25 s and 0.2 s): every element that fades in or out without a spring, the bar's
   now-playing item among them; the exit accelerates away today and arrives softly on the set.
3. **`spring-settle`** (0.35 s, bounce 0.15; Resize is 0.3 s with none): CrossFade's box, the
   animated number's places and the bar item's title.
4. **The `layout` prop's default** (0.45 s, bounce 0.2): as large a change, but no product code
   uses it.
5. **The notification column** is among the closest already (0.45 s against Move's 0.4 s); it
   would close faster (0.3 s) and reveal its content on Appear's shorter spring.

Compare entries: the notification column in "Desktop: notifications and controls on black
(compare)", Motion: "The standard motion"; the next three in Foundations / Motion, "Motion:
appearing and leaving, today and the standard (compare)", "Motion: a drag's return, today and the
standard (compare)" and "Motion: changes of size, today and the standard (compare)".
