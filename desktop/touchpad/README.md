# rouge-touchpad

Our own touchpad library and its tools (D222). In time, the library reads a touchpad's contacts
and makes the pointer, clicks, scrolls, the glide and gestures from them, for every app. The
design and its stages are in
[../compositor/docs/proposals/touchpad.md](../compositor/docs/proposals/touchpad.md).

Stage 1 (T478) is the tools that the later stages are built and checked with. Nothing in this
folder changes anything for a person using the desktop yet.

- **The trace format** (`trace/`, [docs/trace-format.md](docs/trace-format.md)): a touchpad's
  contacts, frame by frame, and what the stock input library made of them, as JSON lines. The
  crate has the format's one reader and writer, and the generator of synthetic traces.
- **`rouge-touchpad-trace`**: makes a synthetic trace from a named script (`synth NAME`), and
  reads and checks any trace (`check FILE`).
- **`rouge-touchpad-replay`** (`replay/`): sends a trace's events to the headless compositor at
  their recorded times, through its test requests.
- **`rouge-touchpad-record`** (`record/`, [record/README.md](record/README.md)): a development
  tool, never in an image. It records a touchpad's contacts as a trace on a development machine.
- **The library's core** (`pad/`, from stage 5, T3196): from a pad's frames to the pointer,
  scrolls both ways at once, pinch, swipe and hold. One `Pad` reads one device, any pad with
  contacts and a resolution; it is plain arithmetic, with no file, clock or device. What each
  value is and where it comes from stands beside it in the code; the pointer's curve is in
  `pad/src/pointer.rs`. Clicks, taps, palms, thumbs, typing
  and the lid are part of it (T3197).
- **The probe log** ([docs/probe-log.md](docs/probe-log.md)): what an app received, in one format
  on our desktop and on macOS.
- **The macOS probe** (`probe/macos/probe.swift`): a window that writes what AppKit gives it, in
  the probe log, through public interfaces only. Built with `swiftc -O probe.swift -o
  touchpad-probe` and run as `./touchpad-probe OUT.jsonl [--seconds S]`. It writes nothing about the
  machine. On the owner's Mac it is opened by the owner only. What it measures there stays
  untracked until the owner has answered Q214.

The workspace is its own: its own `Cargo.toml` and lock file, a member of neither the
compositor's workspace nor kit's. So it shares no build with the compositor or the renderer, and
it is built and tested alone. It is GPL-3.0-only, the repository's default (D477).

## What a person's touch means

Each value stands, with its reason, beside the code that uses it.

- **Clicks.** A pad with buttons of its own passes them. A pad that is one button means the
  primary one, or the secondary by two fingers (three: the middle one), or by a bottom corner, as
  set. While it is pressed, the finger that has gone farthest moves the pointer, and nothing
  scrolls or pinches.
- **Taps** with one, two and three fingers click at the lift. With tap and drag, a one-finger
  tap's button stays down a moment for a finger to come back. A touch that stops a glide is no
  tap (the caller says when it glides, `Fact::Glide`).
- **Palms** are what the pad marks as one, what is as long as one, and what lands as heavy; they
  stay out until they lift. **Held back**, until they move as a finger does: on a built-in pad a
  contact begun at a side edge or while somebody types, and on any pad a thumb resting low beside
  a finger.
- **Typing and the lid** concern built-in pads. The caller says of each key whether it writes
  (`Fact::Key { is_typing }`); keys of shortcuts do not stop the pad.

## Clean room

Every value and rule here comes from public documentation and from behavior observed from outside,
through public interfaces (the owner, answering T271: "we can take some inspiration from Google's
and from the macOS timings in a cleanroom fashion"). No code and no table of constants is taken
from the stock input library, the ChromeOS gestures library or any compositor. The kernel's
multitouch protocol is read from the kernel's own public documentation of it.

## Build and check

On a Linux build machine (never on the owner's Mac):

```sh
cd desktop/touchpad
cargo build --locked --profile checked --bins
cargo test --locked --profile checked
cargo clippy --locked --release --all-targets -- -D warnings
```

And the replay into the compositor, from `desktop/compositor` after its own build
(`cargo build --profile checked --features test-hooks --bins --examples`):

```sh
python3 -I test/headless-check.py --only touchpad_replay --target target/checked \
  --touchpad-target ../touchpad/target/checked
```

The check `touchpad_replay` makes the synthetic trace `replay-check` and reads it back. It replays
the trace twice into a headless compositor with test input on, while the compositor's probe
client writes what it receives in the probe log. Then it compares the two logs line by line, and
checks what they hold. The workflow `desktop` runs all of this in its job `touchpad (arm64)`,
beside the compositor's parts.

## The replay

```sh
rouge-touchpad-replay TRACE [--socket PATH] [--dry-run]
```

At stage 1 the compositor still takes a touchpad's events from the stock input library. So the
replay sends the trace's `lib` lines, each as the test request for it:

| Library event | Request |
|---|---|
| scroll | `test_scroll` |
| motion | `test_motion` with `dx`, `dy` |
| button | `test_button` with `still` |
| hold | `test_hold` |
| pinch | `test_pinch` |

Each request is sent when its time comes on the wall clock. Its `time_us` is moved to the
compositor's clock by one offset, a whole number of milliseconds, so that a client sees the
recorded gaps to the millisecond in every replay. Swipes are counted and left out,
because the compositor does not take them from the library yet. The contacts themselves wait for
the stage that reads them (stage 5).

The test requests answer only on the headless backend started with
`ROUGE_COMPOSITOR_TEST_INPUT=1`. The replay cannot move anything on a session in use.

## Status

| Piece | Done |
|---|---|
| Trace format, reader, writer, generator, unit tests | yes |
| The core: pointer, scroll, pinch, swipe, hold | written and tested on synthetic traces; no hand has felt it |
| Clicks, taps, palms, thumbs, typing and the lid | written and tested on synthetic traces; no hand has felt it |
| The compositor's join: one pad per device, read by our reader, off unless switched on (T3198) | yes, checked on made-up pads; no hand has felt it |
| Replay, and the check that replays a trace twice | yes |
| Recorder (reads a device on a development machine) | written; its decoder unit-tested, a device not yet read |
| Probe on macOS (`probe/macos/probe.swift`, AppKit, public interfaces only) | built and smoke-tested on the macOS test VM with synthetic input; touches, pinches and real momentum need a trackpad |
| Probe at the protocol level on our desktop (the compositor's probe client, `log FILE`) | yes, used by the replay's check |
| Probe app on our desktop as a kit app (`kit/apps/demo`, `yarn touchpad-probe` in that folder), and the framework's log | yes, checked by the kit part `probe-log` |
