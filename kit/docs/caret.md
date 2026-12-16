# The text caret

The owner asked (2026-12-16): "can we match the macOS cursor: rounded + fade in and out." This
page holds what the insertion point of current macOS AppKit text fields does, as measured, and
how kit draws its own. The tokens are in [`design/theme.css`](../design/theme.css) (`--caret-*`)
and described in [`design/tokens.md`](../design/tokens.md).

## What macOS does (measured)

Measured on 2026-12-16 in the macOS test VM: macOS 27.0.1, one display of 1920 × 1200 at scale
1.0 and 60 Hz, reduced motion off, no caret blink settings of its own (the
`NSTextInsertionPointBlinkPeriodOn` and `…Off` defaults unset). A small AppKit app of ours showed
a focused `NSTextField` and an `NSTextView`, 13 pt system font, in light and dark, and read the
caret three ways:

1. **Its own objects.** AppKit draws the caret with an insertion indicator view (a subview of the
   field's text overlay, or of the text view). The app read that view's layer tree (sizes, corner
   radius and curve, colour) and the animations on it (durations, key times, values, timing
   functions), and drew its layer at 16 × to see the shape.
2. **Its presentation opacity**, sampled every 4 ms from the layer's presentation copy, through
   focus, typing, arrow keys, clicks, selecting, and the window losing and regaining key status
   (keys and clicks sent to the app's own window as synthetic events).
3. **The screen**, captured in bursts of about 30 pictures a second, to confirm that what the
   objects say is what is drawn.

| What | Measured | How, and its error |
|---|---|---|
| Width | 2 pt, centred on the insertion point (x − 1 to x + 1) | layer bounds; exact. Screen: a 2 px column |
| Height | the whole line box: 16 pt for 13 pt system text at its default line height, 18 pt when the paragraph's line height is 18 | layer bounds in both cases; exact |
| Ends | fully round: corner radius 1.1 pt, circular curve (not continuous) | layer properties; exact. The 16 × drawing shows coverage reaching the full width about 1.1 pt from each end; on screen the end pixels are lighter (antialiased) |
| Colour | the system's text insertion point colour, which is the accent colour at full opacity, in light and in dark (blue on the VM: sRGB 0, 0.478, 1.0) | layer background colour resolved in each appearance; screen pixels agree |
| Cycle | 1.000 s, repeating while nothing happens | the animation group's duration; exact |
| Solid | 537.5 ms per cycle (500 ms plus the first held step of each fade) | key times; exact. On screen within one frame (17 ms) |
| Fade out | 1 → 0.75 → 0.5 → 0.25 → 0, each level held 37.5 ms: three in-between levels, at zero 150 ms after the fade starts | key times and values of a discrete keyframe animation; exact. On screen the steps were 32 to 36 ms apart (frame quantization) |
| Hidden | 237.5 ms at zero (200 ms plus the first held step of the fade in) | key times; exact. On screen 248 ms, within one frame |
| Fade in | 0 → 0.25 → 0.5 → 0.75 → 1 in the same 37.5 ms steps | as the fade out |
| Fades are | stepped (held levels), not smooth | discrete calculation mode; the screen shows held levels |
| After activity | solid for 0.65 s, then the cycle starts at the fade out | the animation is added 0.65 s after the last activity, starting 0.65 s into its group. First visible change measured at 0.696 to 0.714 s after the activity (typing 0.711, arrow 0.714, click 0.703, window key again 0.70, focus 0.696), ±17 ms |
| While typing | solid: each key sets it to full opacity at once, even mid-fade; the cycle restarts 0.65 s after the last key | presentation samples; screen |
| Arrow key, click | same as a key | presentation samples |
| Focus, window becomes key, selection collapses | appears with a 250 ms fade (0 → 1, curve cubic-bezier(0.25, 0.1, 0.25, 1), CSS's `ease`), then the cycle 0.65 s later | the opacity animation's duration and timing function; screen burst 0.06, 0.55, 0.83, 1.0 |
| Non-empty selection | hidden at once | the view is hidden; screen constant within one picture (66 ms) |
| Window not key | hidden at once | screen shows nothing |

**System settings** (read, none changed): reduced motion is off; an accessibility preference for
a caret that does not blink exists on this macOS (off here), and the indicator observes it.
Nothing on the indicator refers to reduced motion, so reduced motion is inferred not to change
the caret; this was not tried, since settings were not to be changed.

## Why the renderer needed a change

The renderer's smooth caret was a cosine pulse: opacity between 0.15 and 1, never off, no hold.
It cannot draw macOS's curve. Over one cycle after a key (seconds after the key; macOS opacity;
the cosine pulse with a 1 s period):

| t (s) | macOS | cosine pulse |
|---|---|---|
| 0.00 | 1.00 | 1.00 |
| 0.25 | 1.00 | 0.57 |
| 0.50 | 1.00 | 0.15 |
| 0.65 | 1.00 | 0.33 |
| 0.70 | 0.75 | 0.44 |
| 0.75 | 0.50 | 0.57 |
| 0.80 | 0.00 | 0.71 |
| 0.90 | 0.00 | 0.92 |
| 1.00 | 0.00 | 1.00 |
| 1.05 | 0.25 | 0.98 |
| 1.10 | 0.50 | 0.92 |
| 1.15 | 0.75 | 0.82 |
| 1.20 | 1.00 | 0.71 |
| 1.40 | 1.00 | 0.23 |

The pulse is dim when macOS is solid and visible when macOS is hidden: the eye tells them apart at
once. Our fork of the renderer gained a caret cycle given as on, fade-out, off and fade-in
durations with a number of held steps per fade (one wake-up per step, so it costs what a hard
blink costs), and a caret height given as a share of the line box (its default trims 10 % at the
top and bottom).

## What kit draws

Every text field (`input`: `TextInput`, `TextArea`, the canvas's filter field, the Rust
interface's `input`) draws the caret the tokens describe; nothing in an app sets it.

- 2 pt wide, 1 pt radius (fully round ends; macOS's 1.1 on a 2 pt bar rounds the same), the whole
  line box tall.
- Solid while typing and for 650 ms after any key, click or caret move; then fade out in four
  held steps over 150 ms, hidden 200 ms, fade in the same way, solid 500 ms, once a second.
- Hidden while text is selected and while the window is not focused (the renderer already did).
- Ink: the field's text colour, as before. A field's own `caret-*` class (an invalid field's
  danger caret) still wins. macOS draws it in the accent: which one we use is the owner's to
  decide (`--caret-ink` takes a colour token).
- A system that asks for a caret that does not blink, or for reduced motion, gets a solid caret.
- In the canvas (Components / Text input / "Text caret", and the same field magnified eight
  times), click the field to see the caret: a field takes focus there only from a click.
- Not built: macOS's 250 ms fade when the caret first appears (focus, the window becoming key, a
  selection collapsing). It is an entrance animation, which the design rules leave out unless the
  owner asks for it.

The core holds the caret as a plain description (`kit_core::theme::caret()`, read from the
tokens); the renderer backend maps it to the renderer. The same caret is drawn on Linux and macOS.

## How it is checked

- `crates/core/tests/caret.rs`: the tokens give the measured caret, and the cycle's opacity at the
  times AppKit's was sampled.
- `packages/components/test/behaviour.sh` (`caret.*`): types into a real field in the headless
  session and takes pictures of the field through the inspect interface (`snapshot`), about one
  every 2 to 5 ms for three seconds after the last key. It checks that the caret is solid in every
  picture taken while typing; that it is 2 pt wide (summed coverage 2.0), 18 pt tall in an 18 pt
  line box, with end rows lighter than the middle (round ends); that every picture's opacity is one
  the cycle takes in the window the picture was taken in (widened by 0.1 s, so a slow machine
  loosens the check and never fails it); that some pictures show in-between levels; and that it
  hides. On Linux it drew, after the last key: 0.75, 0.5, 0.25 at 37.5 ms steps, hidden for
  236 ms, the same steps back, solid for 537 ms, a period of 1.000 s, as measured on macOS.
- The renderer's own unit tests for the cycle (in our fork) were type-checked; they were not run
  (the test build needs more memory than the build machine has to spare).

The renderer's inspect socket has a virtual clock, but in kit's app host advancing it did not move
the clock the caret blinks by (that clock kept following wall time), so the check reads wall time
with the tolerance above instead.

## Differences from macOS that remain

- Reduced motion: macOS keeps its caret blinking (inferred above); ours turns solid, as the
  renderer always has. Kept, since our rule is that reduced motion stops what moves on its own.
- Long idle: the renderer rests the caret solid after 60 s without activity, to stop waking the
  machine; macOS keeps blinking.
- The renderer's macOS backend does not yet read macOS's "caret that does not blink" accessibility
  preference; it reads the blink period defaults only.
