# rouge-power-modes

The power modes of the battery menu, for the whole machine. What a program asks and reads, what each mode writes and who may do what: [os/docs/power-modes.md](../../docs/power-modes.md). The unit, bus rules, polkit action and udev rule are in `os/files/power-modes/`.

Tests: `cargo test` here, over made-up folders in the kernel's shape; G15 in the image. One more, by hand as root on a kernel with control groups, waits for a real kernel file to change: `cargo test -- --ignored`.

## Threats

- **Who reaches it:** every program on the system bus, to read; to change the mode, whom polkit allows (the person in front, and root). A sandboxed app has no system bus.
- **What it can do that its caller cannot:** write the processors' energy settings and the platform profile. A caller chooses one of three words; no path, number or text of a caller's reaches a file.
- **What it reads that a caller controls:** the mode's name, compared with three words; it goes nowhere else.
- **What it reads of the kernel's:** fixed files under `/sys`, and the mode it keeps in `/run/rouge-power-modes`.
- **Signals:** login1's `PrepareForSleep`, taken only from the connection that owns login1's name: the bus delivers a signal addressed to us from anybody.
- **When it cannot tell:** polkit that does not answer is a refusal, and so is a third question of one account while two wait, or a ninth while eight wait; a file that refuses a new mode leaves the old one.
