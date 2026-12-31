# The live visualizer: from the sound the computer plays to a few bars

T1614, step 1, accepted 2026-12-26. Step 2, the helper's part, is `sound.levels` in `desktop/system`.

"Trial" below is hosted job gh-51940512287 (arm64, a sound server of its own, PipeWire 1.6.12,
two null outputs). The image has 1.6.11. No real sound card, speaker or music was used.

## 1. How the sound is read

`kit-system sound` starts the sound server's recording tool as a child, as it starts the monitor:

```
/usr/bin/pw-record --raw --rate 48000 --channels 1 --format f32 --latency 1s
  -P '{ stream.capture.sink = true  node.passive = true  node.name = rouge-levels }' -
```

- **In the image:** yes. `usr/bin/pw-record` (a link to `pw-cat`) and `libsndfile` are in the
  published `rouge-dev` image (trial: its layers listed). Nothing to ask of OS.
- **`node.passive` is required.** With nothing playing, a passive capture gets no bytes and the
  output stays suspended. Without it the capture keeps the output running forever (trial).
- **`--latency` decides the server's own cycle**, which follows the shortest one asked (trial,
  job gh-51943249882). Players here asked 100 ms, 200 ms and 1 s, and the cycle was 2048 samples
  (43 ms). A capture asking 20 ms cut it to 512 (11 ms) for everybody: four times the wakeups.
  Asking 100 ms or 1 s left it at 2048. So the capture asks 1 s. Not tried: a player that asks
  for nothing, whose cycle of 1024 the capture may lengthen to 2048.
- **What arrives:** 2048 samples every 43 ms, 4096 bytes a write (trial). 48 kHz is the server's
  own rate, so it does not resample.
- **The default output changes:** the server moves the capture to the new one by itself (trial).
- **The last output goes:** the tool stays, with no bytes (trial). Started with no output, it
  exits with 1 (trial), so it is started again when `sound.output` shows an output.
- **The server goes or is not there:** the tool exits with 1 (trial). It is started again after
  1 s, doubled to 60 s, as the monitor is. A restart of the session manager or of the server
  under a running capture is read again (the real-server run of step 2, gh-51945217463).
- **Hangs or floods:** no bytes for 200 ms is silence (one line of zeros, then nothing). A hung
  tool therefore looks like silence, which is harmless. The reader keeps only the last window,
  so a flood costs reading it and no memory.

## 2. The numbers

- **Bands:** as many as the app names (`sound.levels.5`, 1 to 8), equally many octaves wide from
  40 Hz to 12 kHz. Five are 40, 125, 392, 1225, 3830, 12000 Hz.
- **Transform:** our own radix-2 FFT (Cooley and Tukey) over 2048 samples (43 ms, 23 Hz a bin)
  with a Hann window. No new crate.
- **At most 25 times a second**, a window each 1920 samples; with lumps of 43 ms about 23. The
  data drives it, not a clock.
- **Loudness:** each band's power in dB below a full-scale sine, `L`, plus 3 dB an octave above
  1 kHz (music has less power up there). One reference `R` for all bands:
  `R = max(R - 2 dB a second, loudest L, -40 dB)`. A band's level is `(L - (R - 30)) / 30`, held
  to 0..1. Below -70 dB it is 0.
  - A quiet song reads well, because `R` comes down to it.
  - Half as loud is 6 dB less, so 0.2 lower at once; `R` then follows over some seconds.
- **Motion:** a level rises at once and falls at most 2.5 a second (full to flat in 0.4 s). The bar
  steps to each reading.
- The 3 dB, the 30 dB and the fall are starting values, to be settled by eye on real music.
- **The line:** a new source, `sound.levels`, served only while watched:
  `{"source":"sound.levels","state":"value","value":{"bands":[0.62,0.4,0.31,0.2,0.05]}}`, two
  decimals, written only when it differs from the last.

## 3. When it runs

The bar watches `sound.levels` only while all of these hold; without a watch there is no tool.

- The player shown is `playing`, and the bar shows the song's level.
- The output is not muted (`sound.output`).
- The screen is not locked. The feed's `locked` (`watchLocked`) says it, and the lock covers sleep
  and another console too; nothing turns screens off yet, so no new word was needed.
- Reduce Motion is off (`appearance.settings`). When it is on: no watch, the still bars.
- The bar's item is seen: not grown into the panel or the new-song moment.

Under a full-screen window the bar is covered and does not know it, so the helper goes on: a known
cost.

**Cost, processor milliseconds a second, a player playing, two turns (trial, gh-51943249882):**

| the capture | none | asking 1 s (ours) | asking 20 ms |
| --- | --- | --- | --- |
| the server's cycle, samples | 2048 | 2048 | 512 |
| sound server | 1.22 to 1.49 | 1.33 to 1.65 | 1.82 to 2.12 |
| `pw-record` | not running | 1.11 to 1.29 | 1.05 to 1.13 |

With nothing playing, the server used 0.01 and `pw-record` 0.00 (gh-51940512287).

- The helper's transform: 31 µs a window of 1024 (trial). For 2048, about 70 µs, so under 2 ms a
  second (worked out).
- Together about 3 to 4 ms a second of one processor: under half a percent.
- **A second of silence:** with nothing playing, nothing (no bytes, no wakeups of the tool). A
  player that plays silent samples costs what music costs, but no lines are written.
- **The bar's frames are the cost** (measured, gh-52080759466: our compositor on the CPU painter,
  the app drawing in software, processor milliseconds a second, a song playing):

| | frames a second | the bar | the compositor |
| --- | --- | --- | --- |
| a spring to each reading | 59.7 | 376 | 99 |
| a step at each reading (built) | 23.3 | 164 | 39 |
| steps, drawn 30 times a second toward the reading | 27.5 | 186 | 45 |

  Every frame tells the compositor the bar's whole surface, not the four bars: a surface the
  processor paints always counts as changed as a whole. On a graphics card an overlay surface names
  only what differs (`PresentDamage`, the renderer's `window/surface/damage.rs`; read, not
  measured). A song paused, silent or with Reduce Motion draws nothing. The app cannot hold a
  spring to 30 a second, and a bar with no spring of its own moves on the item's
  (`crates/core/src/motion.rs`, `flow`), so a bar of another height is a new element.

## 4. How far the bars lag

An estimate, not a measurement: a lump of 43 ms, half the window (21 ms), and a frame to draw:
**about 50 to 100 ms** after the monitor has the sound. The
speaker plays the sound later than the monitor has it, by the output's buffer, which cancels
part of this. Over Bluetooth the bars may run ahead instead. I expect neither to show at a glance.
The first trial's delay figures (92 to 106 ms, at shorter cycles) include the player's start and
do not separate this.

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

## The checks of the helper

`tests/levels.py`: a stand-in `pw-record` writes sounds made by the check (80 Hz moves the lowest
band and not the highest, 6 kHz the other way, silence gives zeros, half the amplitude reads
lower), no tool unwatched, and a tool that exits, hangs, floods or is missing.
`tests/sound-real.sh`: the real server and tool.
