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
  appearance switch. Loops (spinner, shimmer, dots) are outside the set. The
  spinner is one component (`Spinner`): it turns once in 0.96 s, fades in place with reduced motion
  and shows after 0.3 s (T1609).
- **One exception for hover: tabs.** The owner, 2026-12-31: "And let's have the same animation curve
  for the opacity of the button and the tab itself on hover." A tab's fill, its ink and its close
  button fade together on State (`motion-state`), coming and going; under Reduce Motion they keep a
  short fade, as State's color does. Selecting a tab is still at once.

## The purposes

| Purpose | For | Class | Spring (bounce 0) | Under reduced motion |
| --- | --- | --- | --- | --- |
| **Appear** | something appearing or leaving in place: a popover, a menu that animates, a tooltip, a banner's content; a fade with a small scale (4%) from where it comes from | `enter-standard`, `exit-standard`, each with `-blur` for a blur (below); `motion-appear`, `motion-appear-out` for a change of something that stays | 0.25 s in, 0.2 s out | a fade at its place, no scale, no blur |
| **Move** | a panel, sheet or column travelling across the screen; travel, no fade | `motion-move`, `motion-move-out` | 0.4 s in, 0.3 s back | no travel: it fades in at its new place; out of sight, it is gone at once ([below](#reduced-motion-and-travel)) |
| **Resize** | something changing size or place within a layout, and what it pushes (which follows on the same class) | `motion-resize` | 0.3 s both ways | lands at once |
| **State** | a change in place: a color, a check, a selection (the switch excepted) | `motion-state` | 0.2 s both ways | the color fades; a thumb lands at once |
| **Follow** | the release of something under the finger, from the speed the gesture had | `motion-follow` | 0.3 s | follows the finger as before; the release has no bounce |
| **Dismiss** | something leaving for good: a removed row, a cleared notification; the gap it leaves closes on Resize | `motion-dismiss`, `motion-dismiss-out` | 0.4 s brought back, 0.25 s out | a fade out; the gap closes at once |

A spring's duration is its perceptual one, as SwiftUI's `Spring(duration:bounce:)`: with no bounce,
a motion is 90% of its way at about 0.62 times the duration and at rest at about 1.5 times it
(Appear: 155 ms and 368 ms).

Under reduced motion the renderer applies the rule itself: travel, scale, shape and blur land at
once; opacity, color and entrances take a fade of at most 180 ms on ease-in-out.

### Reduced motion and travel

The renderer starts no fade for what it lands, so for Move the framework does (T1724). An element on
`motion-move` or `motion-move-out` whose place changes is at the new one at once, the old picture
gone, and its opacity rises there from nothing to its own in 180 ms.

- **Its place** is its own `top-*`, `left-*` and the other insets, and its `translate-*`. One that
  is moved only by a neighbor's layout, or whose margin or size changes, lands at once with no fade.
- **Out of sight** it is simply gone: the fade is at the new place, where nothing is seen.
- **A place that goes on changing** fades once, at its first change, and is then seen to follow. It
  fades again after it has been still for 180 ms.
- **While it enters** (`enter-*`), a change of place adds no second fade.
- **A drag** follows the pointer as before, and so does everything a finger moves.
- **Switched on while something moves**, that movement goes to its end; the setting holds for every
  movement that begins after.
- No other purpose does this: Resize lands at once, and State is as above.

Say the class on the element in every state that it travels between: one that gets `motion-move`
only with its new place fades only if it moved on a spring of its own before.

### Knowing that it is on

`useIsMotionReduced()` (`@rouge-kit/react`) is true while the person has Reduce Motion on, on Linux
and on macOS, and the component renders again when it changes. Most apps never need it: the classes
above and the components follow the setting themselves. It is for motion that uses none of them,
computed frame by frame or timed by a timer: a picture that pans by itself, a page that scrolls on
its own.

## Writing it

```tsx
const Popover = tiwi.view`
  enter-standard
  exit-standard
`;

const Notice = tiwi.view`
  enter-standard-blur
  exit-standard-blur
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
    Popover = view "enter-standard exit-standard"
    Notice = view "enter-standard-blur exit-standard-blur"
    Panel = view "absolute end-0 motion-move"
    Card = view "motion-resize"
}
```

The class alone is all the element needs to move. A `transition` beside it says nothing more: the
spring wins, whatever the order (T614). A `duration-*` or an `ease-*` beside it is an error, as the
spring has a time and a curve of its own.

The class sets the element's spring for the changes of an animated batch. A change that takes the
thing away while it stays mounted (a panel slid shut by an offset) uses the `-out` class for that
change.

### The standard entrance and exit

Something that appears or leaves takes them by name (T1596; the owner, 2026-12-26: "let's actually
expand the standard animation library to have entrance/exit standard animations with and without blur
so that other apps can benefit."):

| Take | When |
| --- | --- |
| `enter-standard`, `exit-standard` | what opens from a control and is read at once: a menu, a popover |
| `enter-standard-blur`, `exit-standard-blur` | what comes by itself or with a larger change: a notice, a banner, a panel's content |

- Both move alike: in over 0.25 s from 96% of the size, out over 0.2 s back to it, with a fade. The
  blur is by the element's size, an eighth of its smaller side, from 2 to 12 pt, and goes with the
  fade. Which of the two is a choice of each design; the table says where each is used today.
- Take the exit alone for something that is there from the start, or that opens at once and leaves
  softly, as a menu does.
- The exit belongs to the element that is taken away. Inside a parent that is removed, it goes at once
  with it: keep the parent, or give the parent the exit.
- Both ways take the same one. The blur is one value for an element, so with one of the two on
  `-blur` both blur.
- They name no spring. An element that has one (`motion-resize`) enters and leaves on that spring
  instead ("One spring per element", below): put it on the box around it, whose spring carries what
  it pushes, as the notification column does.
- Under reduced motion neither moves nor blurs; both fade.
- Content that changes in place takes `CrossFade`, not these. It leaves in 0.25 s, not 0.2: a written
  exception, as its two layers cross and a shorter exit would leave the content under half (T1596).

The scale of both turns about the element's center. For something that comes from its trigger,
give the point in `style`: `transformOrigin: "top left"` for a popover under its trigger's left
edge. The entrance and the exit both follow it (measured 2026-12-23). There is no class for it:
`origin-*` is an error.

`enter-delay-40` starts the entrance 40 milliseconds after the element mounts (T744). It is for
what follows something else that moves, as a panel's content follows its edge:

```tsx
const PanelContent = tiwi.view`
  enter-standard-blur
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

The notification column, its notices and the banners take the names with the blur (the owner,
2026-12-26: "In terms of standard animation I was talking about the motion. I do want the blur.").

A box on `motion-resize` that is sized by its content and holds nothing has no size, so its first
child comes in with the box growing from zero, from the side. Give such a box its own width or height.

## What the framework cannot do yet

These limit how fully a purpose can be written today; none changes the values.

- **One spring per element.** An element's entrance and exit play Appear, 0.25 s in and 0.2 s out,
  unless it has a spring, and it has one spring for both ways: an exit on another purpose's `-out`
  spring needs the core to take an exit curve per element (`crates/core/src/motion.rs`, `plan`).
- **A gesture's speed** cannot be handed to a spring from app code; the `drag` prop's release keeps
  it inside the renderer.
- **No delay but an entrance's** (`enter-delay-*`, above): not on an exit, nor on a change of
  something that stays (`delay-*` is an error). A list whose rows enter one after another gives
  each row its own `enter-delay-*`; there is no class that counts them.

## Checks

- `crates/core/tests/motion.rs`, `the_defaults_are_the_standard_motion`: the core's own defaults
  (an entrance, an exit, the `layout` prop, a drag's return) are the set's.
- `packages/style/test/resolve.test.mjs`, "the standard motion": every class resolves to its
  token's spring with no bounce, the tokens hold the values the owner chose, and the switch's
  values are unchanged.
- `packages/components/test/motion-one-offs.test.mjs`: no curve and no duration of its own is left in
  the framework's product code, the shell, the prototypes and the apps, but for the places it lists
  one by one, each with its reason. A new one fails, and so does a listed one that is gone. It reads
  sources: a motion computed frame by frame, or timed by a timer alone, it does not see. It also fails
  on an entrance or an exit put together by hand (any `enter-*`, `exit-*` or `blur-fade` that is not
  one of the standard's names), on a blurred name beside a plain one, and on a standard name beside a
  spring or a time, in TSX and in `tiwi!`.
- `apps/canvas/test/motion-set.test.mjs`: the canvas's set A is the tokens, and the standard never
  passes its target.
- `tests/conformance/run.py --only enter-delay`: an entrance's delay, read from every frame drawn.
  It starts within one frame of the time asked while the app is busy, and the same content put
  there by a timer does not. The same group reads the standard's names (`standard-motion.*`): their
  springs, their size and their blur, frame by frame, and with reduced motion a fade alone.
- The canvas, Foundations / Motion: "Motion: the standard set (compare)" plays each purpose on a
  real motion beside the other sets and the references; "Motion: the curves, plotted (compare)"
  draws them. "The standard entrance and exit" shows the two on a small, a middle and a large panel,
  on plain ground and on the material; the two entries after it, "…, with a blur" and "…, with a
  blur on the material", show them with the blur.

## Appendix: where motion is today

Every motion of the library, the shell and the prototypes the owner has seen, read on 2026-12-23
(after `main` at dc9c90e9), with the purpose of the set it would take. Which places move onto the
set is the owner's to say, place by place. Canvas pages and the demo apps are left out; loops
(spinner, shimmer, dots, `loop-*`, the caret's blink) are outside the set.

**On the set** (T291; the owner, 2026-12-23: "2. For appearing and leaving, yes let's move to the
spring. For dropdowns and menus: instant entrance, and standard exit." / "3. Motion: yes." / "4.
Resize: yes."), marked "on the set" in the tables, with what they were:

- an entrance or an exit with no spring of its own: Appear;
- a drag's return when it names none, and the `layout` prop's default: Follow and Resize;
- CrossFade's box and the bar item's title width: Resize;
- a menu, a context menu and a select's list leave as Appear does and open at once; a popover appears
  and leaves (T760; [overlays.md](overlays.md), "Leaving").

**Settled, left as they are** (not reopened): the switch (T147; D229, the owner: "Don't update the
current switch animation"); the now-playing panel and the shell bar's overlay pill, on their
"Current" motion (T313, T344, the owner: "0.3s is the right duration, with bounce 0.15 and 50%
overlap"); the animated number, its spring, queue and blur trail (T283; on Resize the roll takes
longer to come to rest, 0.28 s against 0.24, and its leaving digit, gone at 0.1 s on both, is seen
for a smaller part of it); CrossFade's queue (T342). The
lock screen's timings and the window animation are listed by the coordinator as settled; not
changed here. What the code shows for those two: the lock screen's leaving is a spring of 0.7 s,
the default of a knob of three (0.5, 0.7, 1 s); the window page's values are its own defaults.

### The framework's defaults and tokens

| Place | Where | Today | Would take |
| --- | --- | --- | --- |
| An entrance or exit with no spring of its own | `crates/core/src/theme.rs` (`ENTER_CURVE`, `EXIT_CURVE`), `design/theme.css` | 0.25 s in, 0.2 s out (was 150 ms ease-out (0, 0, 0.2, 1) in, 120 ms ease-in (0.4, 0, 1, 1) out); the scrim's token 140 ms | on the set: Appear |
| The `layout` prop's default | `theme.rs` (`LAYOUT_SPRING`) | 0.3 s, no bounce (was 0.45 s, bounce 0.2; used by no product code) | on the set: Resize |
| A drag's return when it names none | `theme.rs` (`DRAG_RETURN_SPRING`) | 0.3 s, no bounce (was 0.5 s, bounce 0.35, about 7% past) | on the set: Follow |
| A bound value's smoothing; a shared-element morph | `theme.rs` (`BIND_SMOOTHING`, `MATCHED_SPRING`) | 0.35 s; 0.4 s; no bounce | Follow; Move |
| A bare `transition` | both resolvers | a spring of 0.15 s, no bounce | State |
| The named springs | `theme.css`, `utilities.css` | `spring-expand` 0.35 s / 0.25; `spring-settle` 0.35 s / 0.15 (the animated number alone uses it now) | Resize |
| The spring classes | `utilities.css` | `spring` 0.5 / 0.25, `-smooth` 0.5 / 0, `-snappy` 0.3 / 0.1, `-bouncy` 0.55 / 0.45, `-slow` 0.9 / 0.2 | Resize or Move |
| The toggle and morph tokens | `theme.css` | 250 ms; 300 ms ease-morph | State; Resize |
| The scroll bar: fade out, widen, a page's glide | `theme.css`, the backend's `scroll_bar.rs` | 240 ms ease-in-out; 85 ms; 0.24 s spring (fitted to AppKit) | left: fitted to the platform |
| Reduced motion's fade | the renderer | at most 180 ms ease-in-out | the rule above |

### The components

| Place | Where | Today | Would take |
| --- | --- | --- | --- |
| The switch's thumb and track | `switch.tsx` | 250 ms overshoot, played exactly; track 250 ms | settled: left |
| The animated number's roll and places | `animatedNumber.tsx` | `spring-settle`; the queue 120 ms into a roll | settled: left |
| CrossFade's fade and box | `crossFade.tsx` | 250 ms ease-out, run as a 0.25 s spring; the box 0.3 s, no bounce (was `spring-settle`) | the fade: left, in as Appear's, out 0.25 s where the standard's is 0.2 (a written exception, T1596); the box, on the set: Resize |
| Menu, context menu, menu bar's menu, select's list | `menuList.tsx` | opens at once; leaves in 0.2 s (was no motion, D70) | on the set: Appear, its way out alone |
| Popover | `popover.tsx` | 0.25 s in, 0.2 s out (was no motion, D70) | on the set: Appear |
| Dialog, tooltip, the launcher's panel | `dialog.tsx`, `tooltip.tsx` | no motion (D70) | Appear, if ever given one |
| Sidebar disclosure, segmented control, checkbox, radio, buttons | the components | no motion (D62) | State or Resize, if ever |
| A slider's knob and fill, when the app or a key changes the value; the Control Center's level bars | `slider.tsx`, `levelBar.tsx` | 0.2 s; under the pointer, at a release and at a press on the track they land at once (T2763; the owner, 2026-12-29: "When slider controls change value programmatically (like when using keys to change volume) they should animate.") | on the set: State |

### The shell and the prototypes

| Place | Where | Today | Would take |
| --- | --- | --- | --- |
| The notification column's edge | `apps/prototypes/desktop/desktop.tsx` | 0.4 s in, 0.3 s back (was a spring of 0.45 s both ways) | on the set: Move |
| The notification column's content | the same | 0.25 s in, 40 ms behind the edge, 0.2 s out, with a blur (was on the edge's spring, 60 ms behind) | on the set: Appear; the delay and the blur the owner's (T203) |
| Banners, and the notices of the column on black | `notificationBanners.tsx`, `notificationCard.tsx`, `notificationCenter.tsx` | 0.25 s in, 0.2 s out, with a blur; what they push 0.3 s (was no motion) | on the set: Appear, Resize |
| The side panel's center (a candidate not taken), quick tiles | `notificationCenter.tsx`, `quickTile.tsx` | no motion | Appear, Dismiss, State |
| The overlay pill in the shell's bar; its content | `desktop/apps/shell-menubar` (`overlay.ts`, `barCenter.tsx`) | spring 0.3 s / 0.15 both ways; content 0.2 s with blur, 50% overlap | settled: left |
| The now-playing panel ("Current") | `apps/prototypes/desktop/nowPlaying.ts` | spring 0.3 s / 0.15; fades 200 ms | settled: left |
| Now playing in the notch | `nowPlaying.ts`, `nowPlayingMover.tsx` | 0.3 s ease-in-out (0.8, −0.001, 0.2, 1), played exactly | Move (the owner: "pretty good for now") |
| The notch's title pill | `nowPlayingNotch.tsx`, `barFillet.tsx` | `transition`, 0.15 s with no bounce (it was written on `spring-smooth`, 0.5 s, which T614 found overridden) | Resize, Appear |
| The bar item's title width; the item appearing and leaving | `nowPlayingIndicator.tsx`, `nowPlayingTitle.tsx` | 0.3 s, no bounce (was `spring-settle`); the core's default entrance and exit, with blur | on the set: Resize; Appear |
| The album art's flip | `nowPlayingArtwork.tsx` | 2 × 160 ms, each a 0.15 s ease-in-out run as a spring | State |
| The level bars | `nowPlayingLevel.tsx` | a spring of one sample's time, following data | none: driven by data |
| The lock screen leaving at sign-in; the desktop behind it | `packages/lock-look` (`leavingScreen.tsx`, `desktopTransition.tsx`) | spring 0.7 s (a knob: 0.5, 0.7, 1); the desktop from 94% on it | listed by the coordinator as settled; not changed here |
| Window open and close, five kinds | `apps/prototypes/windows/motion.ts` | open 0.3 s / 0.1, close 0.24 s / 0; fades 90 to 216 ms; other kinds 0.16 to 0.32 s | listed by the coordinator as settled; not changed here |
| The launcher, the app grid | `launcherPanel.tsx`, `combinedLauncher.tsx` | no motion | Appear, if ever |
| Our compositor's windows | `desktop/compositor` | the standard Appear, from 96% and transparent; reduced motion a fade in 0.15 s | settled (D254, T1116) |
| The icon at a minimized window's small picture | `desktop/compositor` (`to_dock.rs`), `desktop/apps/shell-dock` (`windowPicture.tsx`) | the standard Appear, from when the window is 2.5 times its place in the dock; on the way back it goes at once with its item | on the set: Appear (the owner: "only at the end, when the window is already pretty small", T1941) |
| A screen's row of desktops | `desktop/compositor` (`row.rs`) | 0.3 s, no bounce, from the place and the speed it has; with reduced motion a fade in place, 0.18 s | on the set: Follow |
