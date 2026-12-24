# The probe log, version 1

The probe log records what an app received from the pointer and the touchpad: scrolls with their
phases, moves, buttons, holds, pinches, swipes, and on macOS the touches. One format is written
on both systems, so that a stroke measured on one can be set beside the same stroke on the other
(D222, T478; the measurement plan is in
[../../compositor/docs/proposals/touchpad.md](../../compositor/docs/proposals/touchpad.md),
section 9.2).

## Writers and levels

Three writers make this log. Each one names itself and its level in its first line, so that a
log is never compared with one of another level by mistake:

| Writer | System | Level | What it sees |
|---|---|---|---|
| `probe-client` (`desktop/compositor/examples/probe-client.rs`, `log FILE`) | ours | `protocol` | What the compositor sent a client, event by event: `wl_pointer` at the version it binds, and the hold gesture |
| `kit`: the framework's own, in any app of ours started with `KIT_PROBE_RECORD=FILE`; the probe app is `kit/apps/demo/src/touchpadProbe.tsx` | ours | `framework` | What an app of ours got through the framework ("The framework's lines", below) |
| `probe.swift` (`probe/macos/`) | macOS | `protocol` | What AppKit gave a window: `NSEvent`'s scroll phases and momentum, gestures, mouse events, and `NSTouch` touches, through public interfaces only |

On macOS, the system's level is AppKit's events. There is no lower public one.

## Lines

The log is JSON lines, one object a line. Every object has its kind in `k`. The first line is
the header:

```
{"k":"probe","v":1,"writer":"probe-client","level":"protocol","clock":"monotonic","times":"ms","wl_pointer":7}
```

| Header field | What it is |
|---|---|
| `v` | The version: 1 |
| `writer`, `level` | As in the table above |
| `clock` | The clock of `arr`: `monotonic` on Linux, `uptime` on macOS (the clock of `NSEvent.timestamp`) |
| `times` | The resolution of each event's own time `t`: `ms` on Wayland, where events carry milliseconds; `us` where they carry more |
| others | What the writer adds about itself (the protocol version it bound). Never anything about the machine: no model, no device name |

Every other line has `t`, the event's own time in microseconds (at the resolution the header
gives), and `arr`, the time in microseconds when the writer read it. The kinds:

| `k` | Fields |
|---|---|
| `scroll` | `dx`, `dy` in points (each left out when the event has none); `unit` (`pt`); `source` (`finger`, `continuous`, `wheel`, `wheel_tilt`, or null when not said); `phase`; `momentum`; on Wayland `stop` (the axes it stopped, `["x"]`, `["y"]` or both) and `discrete_x`, `discrete_y` (a wheel's steps, at `wl_pointer` below version 8), or `v120_x`, `v120_y` (from version 8) |
| `move` | `x`, `y`: where the pointer is, in the window's points |
| `button` | `button`: the kernel's code (`272` left, `273` right, `274` middle; macOS's buttons are written with the same codes); `state`: `press` or `release` |
| `hold` | `phase` (`begin` or `end`); `fingers` at the begin; `cancelled` at the end |
| `pinch` | `phase` (`begin`, `change`, `end`); `scale` (relative to the begin); `angle` in degrees; `dx`, `dy`; `fingers` |
| `swipe` | `phase`; `dx`, `dy`; `fingers` |
| `touch` | macOS only: `id`, `phase` (`begin`, `move`, `rest`, `end`, `cancel`), `x_mm`, `y_mm` from the pad's top-left corner. On Linux, the recorder's trace holds the contacts |

`phase` of a scroll:

- On Wayland: `change` for a frame with amounts, `end` for a frame with a stop. The protocol
  has no begin.
- On macOS: `NSEvent.phase` as `may_begin`, `begin`, `change`, `end`, `cancel`, or `none`
  (a wheel's).

`momentum`:

- On Wayland: always `none`. Before stage 3, a glide is the app's own. From stage 3, the
  compositor's glide comes as finger amounts.
- On macOS: `NSEvent.momentumPhase` as `begin`, `change`, `end`, or `none`.

## The framework's lines

The framework writes `move`, `button`, `scroll` and `pinch`. Each line is one of these events, so that
it can be set beside the macOS probe's:

| Line | The framework's event | Beside `probe.swift`'s |
|---|---|---|
| `move` | The window's pointer move, `x` and `y` in the window's points; `onPointerMove` gets the same | `mouseMoved` and the dragged events |
| `button` | The window's button press or release; `onPress` follows from a pair on one element | `mouseDown`, `mouseUp` and their right and other forms |
| `scroll` with `momentum: none` | The window's scroll event of a finger or a wheel, before the framework moves anything | `scrollWheel` with no momentum phase |
| `scroll` with `momentum: begin` or `change` | What a scroll area's `onScroll` was told after the fingers lifted, as the change from what it was told before. This is our own glide: no window event says it | `scrollWheel` with a momentum phase |
| `pinch` | The window's pinch; `onZoom` gets each step's factor, and `scale` is their product | `magnify` |

- `t` of a finger's scroll is the system's time for it. The framework has no time of their own for
  the others, so theirs is when it got them.
- The signs are the framework's, which are AppKit's: a positive `dy` moves the content down.
  The protocol level's are Wayland's, the other way round.
- `source` is `wheel` for amounts in lines and null for amounts in points: the framework is not
  told whether a finger made them.
- Fingers that rest and lift again come as a finger's `scroll` with `begin` and `end` and no
  amounts: that is how the framework gets our desktop's hold, which stops a glide.
- A glide has no `end`: the framework is not told when it stops. The first `begin` after a lift
  may hold what was left of the finger's last movement, and until the next press, pinch or scroll,
  a scroll that the app's own code asks for would be written as glide too.
- Only scroll areas with an `onScroll` are heard in a glide.
- Left out, since the framework does not get them: `hold`, `swipe`, `touch`, a pinch's `angle`,
  `dx`, `dy` and `fingers`, and a scroll's `stop` and wheel steps. A pinch the system cancels ends
  as any other.

## Comparing two logs

Two logs of the same level are compared without `arr`, with `t` counted from the first event.
The compositor's check `touchpad_replay` compares two logs this way, and finds them equal.

## Where logs live

- A log made by a check is the check's own, in its temporary folder.
- A log of a person's strokes on real hardware stays untracked, as a recorded trace does.
- Numbers measured on macOS stay out of tracked files until the owner has answered Q214.

## Versions

| Version | What changed |
|---|---|
| 1 | The first (T478, 2026-12-22) |
