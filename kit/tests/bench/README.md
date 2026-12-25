# Measurements

What something costs, measured by hand when the question comes up. A bench judges nothing: the
checks do ([docs/ci.md](../../docs/ci.md)). Its figures hold for one machine on one day, so two
versions are compared by measuring both, in turns, on the same machine.

Run from `kit/`, on Linux, with the native module built, unless the table says otherwise. A bench
that is a `.sh` starts its own headless session. For a `.py` that drives a window, start one first
with `eval "$(tests/lib/session.sh start 1)"`, and end it with `tests/lib/session.sh stop`. Each
script's first lines have its options and say exactly what is measured. What it writes goes to
`tests/results/` or `tests/run/`, which git ignores.

A new bench gets a line here. A task's number in the last column means that the figures are in that
task's log, in `tasks/`.

## The app as a whole

| Bench | The question | Last figures |
| --- | --- | --- |
| `alone.py` | What programs hold over minutes after they were used, with a setting and without | [app-memory](../../docs/records/app-memory.md) |
| `memory.py` | Where a program's memory goes soon after its start, by kind and by holder | [app-memory](../../docs/records/app-memory.md) |
| `bench.sh` (`bench.py`) | What the demo costs: start, memory, a click, typing, at rest | [perf-review](../../docs/perf-review/2026-12-22.md) |
| `threads.py`, with the app in `threads/` | What a slow handler holds up, by where the app's JavaScript runs | [threads.md](../../docs/threads.md) |
| `typing_frames.py` | How far the app's text is behind the field's while someone types | [threads.md](../../docs/threads.md) |
| `key_cost.sh` (`key_cost.py`) | What a key costs with much else in the window. Run at each port of the renderer | T297 |
| `launches.py` | A launch that reaches an app that is running, against a cold start | [app-lifetime.md](../../docs/proposals/app-lifetime.md) |
| `lifetime.py` | What an app that stays without a window gains, and the memory it keeps | [app-lifetime.md](../../docs/proposals/app-lifetime.md) |
| `several_windows.sh` | What a second and a third window of an app cost, and what they do to the first one's frames. `--pack` packs it for a machine with no checkout | T820 |
| `app_frame.sh` (`app_frame.mjs`) | What an app's own frame costs by its steps, from React to the picture, up to 5120x2880, and how much is done again. Starts its own headless compositor; `--pack` packs it for a machine with no checkout | T1568 |
| `told_check.sh` (`told_check.mjs`) | Whether a window tells the desktop enough: after each step the screen is, to the byte, what a frame told whole gives. Needs the trial's switches in the renderer (`patches/rune/proposed/window-present-damage.patch`) | T1568 |
| `frame_pace.sh` (`frame_pace.mjs`) | How often the windows of an app draw, one to three of them, and what each frame waits for: the app, the card, or the desktop. `--pack` packs it for a machine with no checkout | T1377 |
| `hmr.sh` (`hmr.py`) | Hot reload: from the save to the frame. It edits the demo and puts it back | none kept |
| `live_writes.mjs` | What a write costs through a live query. Node alone, no session | none kept (T394) |
| `shell_memory.py` | What the desktop's programs cost in memory, headless, under our compositor | [D236](../../../decisions/D236-the-desktops-parts-are-one-program.md) |
| `shell_memory_lab.sh`, with `shell_memory_report.mjs` beside it | The same of a real session. It only reads | [D236](../../../decisions/D236-the-desktops-parts-are-one-program.md) |
| `launcher_lab.py` | The launcher's times, its memory and what its apps' icons take of a processor, in a real session, on a real screen, with 40 and with 500 apps. As root, one command, nothing left behind | [launcher](../../docs/proposals/launcher.md) |

## Lists

| Bench | The question | Last figures |
| --- | --- | --- |
| `lists.sh` (`lists.py`) | Empty rows, frame times and waits while 10,000 rows scroll. `lists_table.py` makes the table from its results | [lists.md](../../docs/lists.md) |
| `lists_mac.sh` (`lists_mac.py`) | The same on macOS, off screen, with no input sent to the system | [lists.md](../../docs/lists.md) |
| `list_edit.py`, with the app in `list_edit/` | One edit in a long list, from the press to the frame, against another commit's List | T926 |
| `edge_fade.py` | What the fade at a list's edges costs while it scrolls | T315 |
| `scroll_fade.py` | What the scroll fade costs while a list scrolls | T149 |
| `truncate_fade.py` | What cut titles cost while a list of them scrolls (`--cut fade`, `--cut middle`) | T315, T861 |

The last three need the components' test app, which `packages/components/test/behaviour.sh` builds.

## The canvas and what is drawn

| Bench | The question | Last figures |
| --- | --- | --- |
| `switch.py` | From the press on an entry to its frame, in a running canvas | T075 |
| `switch_load.sh` (`switch_load.py`) | How much load makes `canvas.switch` answer UNJUDGED: its calibration | `tests/conformance/switch_checks.py` |
| `switches-report.py` | What the canvas's own recorder saw: the slowest switches, by stage. Needs only its file | none kept |
| `images_ab.py` | The canvas's switches with and without the Images entries | T252 |
| `blur_frames.mjs` | What a blur behind a bar or a popup costs a frame, by size, scale and radius | T061 |
| `lock_frames.mjs` | What the lock screen's moving backgrounds cost a frame | T205 |
| `window_frames.mjs` | What a window's open and close animation costs a frame | [window-animations.md](../../docs/proposals/window-animations.md) |
| `window_drag.py` | How far a dragged window is behind the pointer | [drags.md](../../docs/drags.md) |

The three `*_frames.mjs` start a headless canvas of their own.

## Pictures and Quick Look

| Bench | The question | Last figures |
| --- | --- | --- |
| `picture_facts.mjs` | How soon a picture's own size is known. On the base's image: Node and the picture helper alone | T912 |
| `quick_look/` | From the key to the picture on the screen, on a real one. `pack.sh` packs it for a machine with no checkout; there, `run.sh` prints the two commands: `table.py` measures, and `keys.py`, as root, presses the keys | T102 |

## Scrolling, against a Mac's

These turn recordings into numbers or into the checks' fixtures, and need no session. What they
gave is in [scrolling.md](../../docs/scrolling.md).

| Tool | What it does |
| --- | --- |
| `scroll_analyze.py` | A recording, gesture by gesture, beside what our physics does with the same fingers |
| `scroll_fixture.py` | A recording of the AppKit reference into a fixture of `scroll-replay` |
| `scroll_native_flicks.py` | A native list's flicks into fixtures (`tests/data/scroll/`) |
| `scroll_lift_fixture.py` | Real lifts of the fingers into a fixture (`tests/data/scroll-lifts/`) |
| `scroll_edge_lifts.py` | Lifts past the top of a list, as a table or a fixture (`tests/data/scroll-edge/`) |

`appkit/` holds small Mac programs that show what AppKit itself does. Each is compiled with
`swiftc`; the command is in its first lines. `akref`, `caret` and `selection` open a window, which an
agent does not do on the owner's Mac.

| Program | What it answers | Where it is used |
| --- | --- | --- |
| `akref.swift` | How a native list scrolls, frame by frame (`apps/canvas/dev/open-appkit-ref` opens it) | [scrolling.md](../../docs/scrolling.md) |
| `caret.swift`, `selection.swift` | Where the insertion point and the selection are drawn | [caret.md](../../docs/caret.md) |
| `lines.swift` | A font's line height at each size | [tokens.md](../../design/tokens.md) |
| `symbols.swift` | How AppKit draws its symbols at scale 1 and 2 | [icons-at-1x.md](../../docs/icons-at-1x.md) |

## Autocorrect

[autocorrect/README.md](autocorrect/README.md) describes its files: the rule measured with one word
list at a time, and the scripts that make the lists that ship.

## What a check uses

These are not only benches, so a change to them changes a check: `threads/` (the conformance suite,
and the canvas's `test/worker.py`), `onepass/` (the conformance suite's `one-pass`) and `switch.py`
(`canvas.switch`).
