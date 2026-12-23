# rouge-touchpad-record

**A development tool, never a file of an image.** It reads an input device's raw events, which
only a person recording their own strokes on a development machine should do. No element builds
it, no install rule copies it, and nothing in the session starts it. It needs read access to the
device node (root, or the `input` group), and it is run by hand, for a recording, and stopped.

```sh
rouge-touchpad-record DEVICE OUT [--lib] [--tap on|off] [--tap-drag on|off] [--natural on|off] [--speed S] [--seconds N]
```

- `DEVICE` is the one node it reads (`/dev/input/eventN`). Nothing else is opened.
- It refuses a node that is not a multitouch touchpad: one without slots or positions, a
  touchscreen, or one that has any key of a keyboard.
- It does not grab the device. The kernel gives each reader its own queue, so the session goes
  on as before while it records.
- `OUT` is a new file (an existing one is never overwritten): the trace, in the format of
  [../docs/trace-format.md](../docs/trace-format.md). Each line is written as it comes, so a
  recording cut short is still read up to its last line.
- `--lib` opens the node a second time for a stock input library of the recorder's own, with the
  settings given, and writes its events beside the contacts. This is what the replay sends at
  stage 1. The library is the same crate and version that the compositor links.
- A line typed on its input, then Return, is a mark at that moment ("stroke 3: 80 mm up, fast").
  **Type nothing private**: a trace may be shared between people and agents.
- `--seconds N` ends the recording after N seconds; Ctrl-C ends it at any time.

The header holds the device's figures (its axes, their resolution, its slots) and never its name,
its maker's or model's numbers, its path or its serial number. Those figures are a device's own:
a trace recorded on real hardware stays untracked (under `build/`) until the coordinator has said
where such traces may live, and its figures are never copied into a tracked file, a task or a
message.

The decoder (`src/lib.rs`) follows the kernel's public documentation of its multitouch protocol
(type B, with slots) and of its event interface, and no other reader's code. It is tested with
events made by hand; reading a real device needs one, and a person.
