# The touchpad trace format, version 1

A trace is what a touchpad's contacts were, frame by frame, and what the stock input library made
of them. The recorder writes traces from a device, and the generator writes synthetic ones from a
script. The replay and, from stage 5 on, our own library read them (D222, T478). The one reader
and writer is the crate `rouge-touchpad-trace` (`trace/src/lib.rs`); this page is its
description, and the reader is what decides.

## Lines

A trace is JSON lines (UTF-8), one object a line. A number is read back as the same number,
to the bit: the reader parses numbers exactly (`serde_json`'s `float_roundtrip`; its default
parser can be one unit off in the last place, which was seen on the first traces). This matters
because a trace must read back to the numbers it was written with, or the check that replays one
trace twice and finds the same events proves less than it says. Blank lines are skipped. Every object has its
kind in `k`. Every time is in microseconds on the kernel's monotonic clock: the recorder asks the
kernel for that clock, and the stock library's events use it too.

The first line is the header (`"k":"trace"`), once. Then come lines of four kinds:

| `k` | What it is | Fields |
|---|---|---|
| `f` | A frame: the pad's whole state when the kernel ended a report (`SYN_REPORT`), so that any frame can be read alone | `t`; `msc`, the device's own time stamp in microseconds, when it has one; `c`, every contact down; `btn`, the buttons held (left out when none); `n`, the fingers the device counts, which can be more than it tracks |
| `drop` | The kernel's queue overflowed (`SYN_DROPPED`). What came between was lost, and the next frame is the state read back from the device | `t` |
| `mark` | A line typed by the person recording ("stroke 3: 80 mm up, fast") | `t`, `text` |
| `lib` | An event of the stock input library's, from its own reading of the same contacts, or the generator's stand-in | `t`, `ev` and the event's fields (below) |

A contact (in a frame's `c`):

| Field | What it is |
|---|---|
| `s` | Its slot, from 0 to the header's `slots` less one; one contact a slot |
| `id` | Its tracking id: the same from its touch to its lift, never negative |
| `x`, `y` | Its position, in the device's units |
| `p` | Pressure, if the header has the axis |
| `maj`, `min` | The contact's size, long and short axes, if the header has them |
| `o` | Its orientation, if the header has the axis |
| `tool` | `pen`, `palm` or `other` when the device says so; left out for a finger |

## The header

| Field | What it is |
|---|---|
| `v` | The version: 1. A reader refuses any other |
| `clock` | `monotonic` |
| `origin` | `recorder` or `generator` |
| `invented` | Whether the device's figures are made up. A generated trace's always are, and must say so |
| `axes` | `x` and `y`, each `{min, max, res}` with `res` in units a millimeter (0 when the device does not say); `pressure` and `orientation` as `{min, max}`, and `touch_major` and `touch_minor` as `{min, max, res}`, when the device reports them |
| `slots` | How many contacts it tracks at once, 1 to 64 |
| `props` | The kernel's properties: `pointer`, `direct`, `buttonpad`, `semi_mt`, `topbuttonpad`, `pressurepad` |
| `buttons` | `left`, `right`, `middle`: the ones it has |
| `fingers` | The most fingers it can count, 1 to 5 |
| `msc` | Whether its reports carry its own time stamp |
| `haptic` | Whether it can give haptic feedback |
| `lib` | When the trace has `lib` lines: `by` (`library` or `generator`) and the settings they were made with, any of `tap_to_click`, `tap_and_drag`, `natural_scrolling`, `speed` |

A header never holds the device's name, its maker's or model's numbers, its path or its serial
number. The recorder does not write them.

## The library's events

`ev` is one of these. Their amounts are in the library's own units, as the compositor receives
them.

| `ev` | Fields |
|---|---|
| `scroll` | `source` (`finger`, `continuous`, `wheel`, `wheel_tilt`), and any of `dx`, `dy`, `v120_x`, `v120_y`. A finger's 0 on an axis is its stop |
| `motion` | `dx`, `dy` accelerated; `ux`, `uy` as the fingers moved |
| `button` | `button`, `pressed` |
| `hold_begin`, `hold_end` | `fingers`; `cancelled` |
| `pinch_begin`, `pinch_update`, `pinch_end` | `fingers`; `dx`, `dy`, `scale`, `angle`; `cancelled` |
| `swipe_begin`, `swipe_update`, `swipe_end` | `fingers`; `dx`, `dy`; `cancelled` |

## What the reader checks

The reader refuses a trace at the first line that breaks one of these rules, and names the line:

- The header comes first and only once, and has version 1.
- A generated trace says `invented`.
- Frame times never go back, and library event times never go back. The two are separate
  streams, written in the order they were read.
- A `drop` or `mark` line is never older than the frame before it.
- Each contact is in one of the header's slots, one contact a slot, with a tracking id.
- A contact has only the axes the header has.
- Buttons held are buttons the header has.
- Library events appear only when the header has `lib`.

## Example

A synthetic trace's first lines. Its pad is invented (`rouge-touchpad-trace synth replay-check`):

```
{"k":"trace","v":1,"clock":"monotonic","origin":"generator","invented":true,"axes":{"x":{"min":0,"max":4000,"res":40},"y":{"min":0,"max":2400,"res":40},"pressure":{"min":0,"max":255}},"slots":5,"props":["pointer","buttonpad"],"buttons":["left"],"fingers":5,"msc":true,"haptic":false,"lib":{"by":"generator","tap_to_click":true,"tap_and_drag":false}}
{"k":"f","t":1000000,"msc":0,"c":[{"s":0,"id":1,"x":1640,"y":1200,"p":40},{"s":1,"id":2,"x":2360,"y":1200,"p":40}],"n":2}
{"k":"lib","t":1000000,"ev":"hold_begin","fingers":2}
```

## Where traces live

- Synthetic traces are made when needed, by the generator, the same to the byte every time, so
  none is kept. Their pad's figures are made up.
- A trace recorded on real hardware holds that device's figures: its axes, resolution and slots.
  Such a trace stays untracked, under `build/`, until the coordinator has said where such traces
  may live. Its figures are never copied into a tracked file, a task or a message.
- Numbers measured on macOS stay out of tracked files until the owner has answered Q214.

## Versions

| Version | What changed |
|---|---|
| 1 | The first (T478, 2026-12-22) |

A change that an older reader would misread is a new version. A new optional field that a
version-1 reader can ignore is not one, but it is written in this page and in the table.
