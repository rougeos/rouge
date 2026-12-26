# The live visualizer: from the sound the computer plays to a few bars

T1614, step 1. A proposal: nothing is built.

"Trial" below is hosted job gh-51940512287 (arm64, a sound server of its own, PipeWire 1.6.12,
two null outputs). The image has 1.6.11. No real sound card, speaker or music was used.

## 1. How the sound is read

`kit-system sound` starts the sound server's recording tool as a child, as it starts the monitor:

```
/usr/bin/pw-record --raw --rate 48000 --channels 1 --format f32 --latency 20ms
  -P '{ stream.capture.sink = true  node.passive = true  node.name = rouge-levels }' -
```

- **In the image:** yes. `usr/bin/pw-record` (a link to `pw-cat`) and `libsndfile` are in the
  published `rouge-dev` image (trial: its layers listed). Nothing to ask of OS.
- **`node.passive` is required.** With nothing playing, a passive capture gets no bytes and the
  output stays suspended. Without it the capture keeps the output running forever (trial).
- **The tool writes to a pipe 4096 bytes at a time** (trial). At 16 kHz, 16 bit, mono that is a
  128 ms lump, too coarse. At 48 kHz, 16 bit, a lump is 43 ms (trial). At 48 kHz, `f32`, mono it
  is 21 ms (worked out). 48 kHz is also the server's own rate, so it does not resample.
- **The default output changes:** the server moves the capture to the new one by itself (trial).
- **The last output goes:** the tool stays, with no bytes (trial). Started with no output, it
  exits with 1 (trial), so it is started again when `sound.output` shows an output.
- **The server goes or is not there:** the tool exits with 1 (trial). It is started again after
  1 s, doubled to 60 s, as the monitor is. A restart of the session manager alone under a linked
  capture was not tried; the check of step 2 covers it.
- **Hangs or floods:** no bytes for 200 ms is silence (one line of zeros, then nothing). A hung
  tool therefore looks like silence, which is harmless. The reader keeps only the last window,
  so a flood costs reading it and no memory.

## 2. The numbers

- **Five bands:** 40 to 120, 120 to 350, 350 to 1000, 1000 to 3500, 3500 to 12000 Hz. If the look
  of T555 settles on another count, the helper gives that many, spaced the same way.
- **Transform:** our own radix-2 FFT (Cooley and Tukey) over 2048 samples (43 ms, 23 Hz a bin)
  with a Hann window. No new crate.
- **25 times a second**, one window each 1920 samples. The data drives it, not a clock.
- **Loudness:** each band's power in dB below a full-scale sine, `L`, plus 3 dB an octave above
  1 kHz (music has less power up there). One reference `R` for all bands:
  `R = max(R - 2 dB a second, loudest L, -40 dB)`. A band's level is `(L - (R - 30)) / 30`, held
  to 0..1. Below -70 dB it is 0.
  - A quiet song reads well, because `R` comes down to it.
  - Half as loud is 6 dB less, so 0.2 lower at once; `R` then follows over some seconds.
- **Motion:** a level rises at once and falls at most 2.5 a second (full to flat in 0.4 s). The bar
  moves between readings on the look's own spring.
- The 3 dB, the 30 dB and the fall are starting values, to be settled by eye on real music.
- **The line:** a new source, `sound.levels`, served only while watched:
  `{"source":"sound.levels","state":"value","value":{"bands":[0.62,0.4,0.31,0.2,0.05]}}`, two
  decimals, written only when it differs from the last.

## 3. When it runs

The bar watches `sound.levels` only while all of these hold; without a watch there is no tool.

- The player shown is `playing`, and the bar shows the song's level.
- The output is not muted (`sound.output`).
- The desktop is not away. **The bar cannot know this today:** the compositor's feed says nothing
  of the lock. Pick: the feed gains `"away":true` while locked or while another console is shown.
  That is a small change of `desktop/compositor`, in our area. Nothing turns screens off yet.
- Reduce Motion is off. **The system has no such setting yet** (the bar's known limit), so the
  controller takes it as an input, false for now. When true: no watch, a still picture.

Under a full-screen window the bar is covered and does not know it, so the helper goes on.

**Cost, processor milliseconds a second, two turns of 10 s each (trial, 16 and 48 kHz, `s16`):**

| | nothing plays | playing, no capture | playing, capture |
| --- | --- | --- | --- |
| sound server | 0.01 | 1.45 to 1.48 | 1.68 to 1.85 |
| session manager | 0.00 to 0.07 | 0.00 | 0.00 |
| `pw-record` | 0.00 | not running | 0.86 to 1.07 |

- The helper's transform: 31 µs a window of 1024 (trial). For 2048, about 70 µs, so under 2 ms a
  second (worked out).
- Together about 3 to 4 ms a second of one processor: under half a percent.
- **A second of silence:** with nothing playing, nothing (no bytes, no wakeups of the tool). A
  player that plays silent samples costs what music costs, but no lines are written.
- **The bar's frames are not measured**, and are likely the largest part: up to 25 readings a
  second, each animated at the screen's rate. It needs the bar's own look; step 2 measures it in
  a hosted job, by turns with and without.

## 4. How far the bars lag

An estimate, not a measurement: a lump of 21 ms, half the window (21 ms), up to 40 ms until the
next reading, and a frame to draw: **about 50 to 100 ms** after the monitor has the sound. The
speaker plays the sound later than the monitor has it, by the output's buffer, which cancels
part of this. Over Bluetooth the bars may run ahead instead. I expect neither to show at a glance.
The trial's delay figures (92 to 106 ms) include the player's start and do not separate this.

## 5. What an app can learn or do through it

Nothing. No sound is kept, written or sent; only five numbers leave the helper, on the pipe to
the bar. The source starts a tool as the app's own user, so it gives an app nothing it could not
do itself, and it is not promised to apps.

**The microphone sign (T114, D173):** none should show. The capture is a `Stream/Input/Audio` node
linked to the output's monitor (trial), not to an `Audio/Source`. Spec 32, 4.2 already counts only
links to capture sources and says monitors are not the microphone. That monitor is not built. To
tell OS: it must judge by what the stream is linked to, never by the stream's class alone, or the
bar will light the sign at every song.

## 6. Which song it belongs to

The helper hears the whole default output. So a notification's sound or a call moves the bars too.

- **The whole output (my pick):** no matching, works for every player. While the shown player is
  paused the bars rest, whatever else sounds.
- **The player's own stream:** truer with two sounds at once. It needs the player on the bus
  matched to a node of the sound server, by process. A browser plays from another process than
  the one on the bus, and a sandbox's numbers differ. A player that makes a new stream a song
  needs the capture moved. None of this was tried; a wrong match would show still bars.

## Checks of step 2

A stand-in `pw-record` that writes known samples: 80 Hz moves the lowest band and not the
highest, 6 kHz the other way, silence gives zeros, half the amplitude reads lower, muted and
unwatched run no tool, a tool that exits, hangs or floods. One run against the real server
(`sound-real.sh`) for the arguments, the default's change and the server's restart.
