---
id: T555
title: Desktop: the bar's overlay and now playing as a real shell piece
status: in-progress
owner: overlays agent
area: kit
created: 2026-12-22
updated: 2026-12-23T04:58Z
waiting: the owner
preview: canvas kit/t555-now-playing: Menu bar: now playing, real data; Menu bar: now playing; Menu bar: now playing panel; Menu bar: on the laptop's screen
---

## Goal

The overlay for volume, brightness and the like, and the now playing indicator, exist as prototypes in the canvas (T194, T313), settled with the owner. On the desktop they are part of the black bar's center.

This task makes them real: drawn by the menu bar's shell piece (T430) on a running session, fed by real values.

What is not known yet and comes first, as a short written design: where each value comes from (the volume and its mute, the brightness, the keyboard's light, Caps Lock; the player's title, artist and state; the sound's spectrum for the visualizer, T313), which of those the base system already offers and which need a task in area os, who hears the volume and brightness keys (the compositor, since no app may take them), and how the bar's center grows below the bar's 28 points without taking the keyboard or the pointer where it draws nothing (T535 touches this).

## Thread

- 2026-12-23T03:45Z agent, iteration 1: Iteration 1: now playing in the running bar, from the system's player. Head b599a176.
  - Look at "Menu bar: now playing, real data" first: the prototype you settled, beside the bar's, the same made-up track.
  - What differs from the prototype, because the system gives less:
  - Artwork: the system gives none, so its place is a plain square with a disc outline.
  - No tiny level after the title until the spectrum comes (a later step).
  - A stream, with no length: the panel's lower row says the player's name.
  - No artist: the title alone, centered.
  - A button the player cannot use (no previous on a first track): quieter, takes no press.
  - Also: a long title now fades over its whole 16 pt as soon as it is cut; before, a title a few points too long read as cut.
  - Other entries: "Menu bar: now playing" (each case in the bar, dark and light), "Menu bar: now playing panel" (each panel, and a volume change in its lower row), and the laptop entry's new Now playing switch, where the pointer opens the panel.
  - Not judged here: the motion against a real player; that is checked after you say the look is right.
  - Your turn: is the artwork's placeholder right, and the quieter button?

## Done when

- [x] A short design: each value's source, what is asked of the OS coordinator as tasks, who takes the keys, how the center's surface grows; read by the coordinator before anything is built
- [ ] The overlay shows on a running session when the volume or the brightness changes, with the motion and the rules of the prototype (exclusive with the expanded now playing)
- [ ] Now playing shows a real player's title and artist; the visualizer follows when its feed exists

## Log

- 2026-12-22T17:43Z assigned: overlays agent
- 2026-12-22T17:43Z started
- 2026-12-22T17:43Z started
- 2026-12-22T17:43Z Started the design (first part only). Branch kit/t555-bar-center-design from origin/main. Asked the OS coordinator what the base offers for each value and the keys, and t535-overlay-surfaces what T535 decides for surfaces below a piece.
- 2026-12-22T17:44Z The OS coordinator's answers on what the base system offers today (read on a running session of main's image; nothing checked on aarch64 or a laptop):
  - Volume, mute, the default output and the microphone: PipeWire with WirePlumber; an unsandboxed session process reads, sets and hears every change, with no extra permission. No D-Bus interface for volume.
  - Screen brightness: logind sets it for the active session without root; the value is read from the backlight device and its changes come as udev events. Not tried on hardware with a backlight.
  - Keyboard light: UPower's interface where the kernel names such a light, or logind. Not tried.
  - Caps Lock: the compositor's own keyboard state.
  - Players: MPRIS on the session bus; a sandboxed app may own its player name with no grant, and the shell sees and calls them.
  - A spectrum: an unsandboxed session process can capture the default output's monitor; shell only, never a sandboxed app. Not tried.
  - The volume and brightness keys: nothing in the base takes them; they are the compositor's.
  - Asked in return: if the shell links the PipeWire libraries, the image's agent is told, since the shell's element then needs them at build time (both are in the base's source set already).
- 2026-12-22T17:47Z The design is written: kit/docs/proposals/bar-center-piece.md on kit/t555-bar-center-design (52da3ed2, [skip ci]), 109 lines.
  - Sources: PipeWire/WirePlumber for the sound, logind and sysfs for the brightness, UPower for the keyboard light, the compositor for Caps Lock, MPRIS for the player, a monitor capture for the spectrum (from the OS coordinator's answer).
  - Keys: kept by the compositor, written to the bar's feed, repeated by it; the bar applies them.
  - Surface: the menu bar's made taller, its reserved space kept at 28, the pointer by regions.
  - Order: Caps Lock, volume, now playing, the spectrum, brightness.
  - Sent to the coordinator to read before anything is built.
- 2026-12-22T17:49Z The design is written (kit/docs/proposals/bar-center-piece.md on branch kit/t555-bar-center-design) and read by the coordinator. It stands, with these rulings:
  - The renderer at our pin has no pointer mode by region (the coordinator read it): the backend sets the surface's input region itself, which needs the renderer's accessor to its Wayland surface, coming with the next pin. Step 1 (Caps Lock) waits for that pin.
  - The bar's surface is made taller and always there, as the first form: its 28 points declared opaque, and the compositor's frame time measured against today's bar in step 1; if it costs, the surface grows only while something is out.
  - A key pressed while the bar is away is lost for that moment. No service of ours owns the levels; the bar's native code is a crate that Settings can use too.
  - The keys on a piece's feed go to both outside readers before they merge; only a piece file in the root-owned folder may ask for them.
  - The asks of the base are filed when their step starts; none now.
- 2026-12-22T17:50Z The coordinator read the design and ruled; its rulings are written in (2f0951e5):
  - Regions are ours to build (input region set by the backend); step 1 waits for the renderer's next pin and its surface accessor (asked t535-overlay-surfaces for its shape).
  - The taller surface is the first form, with the bar's 28 pt opaque, and a measure of the compositor's frame time before it lands; t530-blur told about the empty part.
  - A key while the bar is away is lost; no service owns the levels; the native code is one crate, rouge-system (desktop/system/), shared with Settings.
  - Nothing ships an app's own Rust in the image yet: a brick of its own before step 2 (tied to hybrid-components.md section 7).
  - keys = system only from root-owned shell.d; the feed change goes to both outside readers before merging.
  - Deleted build/t194 (346 MB). Next: the compositor's side of step 1 on kit/t555-caps-lock once the accessor's shape is known.
- 2026-12-22T17:51Z Design corrected per D224 (an app is all TSX or all Rust for now): how the bar reads and sets values is open, T556, a brick before step 2; no crate named. Head ab972750, handed to the coordinator to land. t530-blur: no conflict. Starting the compositor's side of step 1 (keys kept, the capsLock line, keys = system) on kit/t555-caps-lock.
- 2026-12-22T17:52Z checked: A short design: each value's source, what is asked of the OS coordinator as tasks, who takes the keys, how the center's surface grows; read by the coordinator before anything is built
- 2026-12-22T17:52Z The proposal is on main (kit/docs/proposals/bar-center-piece.md). How the bar reads and sets the values is left open in it, as a brick before step 2 with its own task (T556), since the owner's decision D224 keeps an app all TSX or all Rust for now. Step 1 (Caps Lock) started with the compositor's side: the keys kept, the Caps Lock line on the feed, and which piece may ask for keys.
- 2026-12-22T17:59Z Step 1, the compositor's side, on kit/t555-caps-lock (598ca5ff, [skip ci], main merged):
  - keys = system in a piece file (needs feed = yes); while one is declared, the eleven system keys reach no client and go to its feed as event lines, in order, at once; a held level repeats from the compositor (600 ms, 25 a second);
  - its state line carries capsLock (one line instead of a line of its own: the state stays the latest, and the bar's reader already ignores keys it does not know);
  - key lines waiting for a piece that does not read: at most 32, the oldest dropped, one log line;
  - unit tests (parsing, queue order and bound) and a headless step system_keys; README updated.
  - Remote job 20261222-175913-16d0: build, unit tests, clippy, focus_feed and system_keys on both renderers.
  - Renderer half: t530-blur says rune::wayland_surface() covers winit windows only; the layer surface's accessor is mine to write, folded into their proposed patch.
- 2026-12-22T18:04Z Finding: the renderer at our pin (0642cfaf) already sets a layer surface's input region (OverlayInput::Regions, elements marked hit(), committed with the frame). So pointer=regions is framework work only, with no patch and no pin.
  - Not there: an opaque region for a layer surface. Proposed to the coordinator to hold it until the frame-time measure; if needed, an element flag set with the frame.
  - Told t530-blur: no layer-surface hunk from T555 for their patch.
- 2026-12-22T18:05Z A correction, the coordinator's own: the renderer at our pin does limit where a shell piece's surface takes the pointer (its layer surface's input region, set from the elements marked as taking the pointer). The agent read it at the pin; the coordinator's first search had been cut short and read as nothing. So pointer regions are framework work only and step 1 does not wait for the next pin.
  - The compositor's side of step 1 is written (kit/t555-caps-lock): a piece file may ask for the system keys, eleven level and media keys that then reach no client and go to that piece in order; held level keys repeat from the compositor; Caps Lock travels on the piece's state line. Its remote job is running. Both outside readers read it before it merges.
- 2026-12-22T18:06Z Coordinator's rulings (#2699): regions are framework work, no pin; opaque region held until the measure; Caps Lock on the state line; keys = system accepted from the command line's folders too; one piece has the keys.
  - e577a1f0: the first piece by order that asks has the keys, a later one is refused in one log line.
  - Proposal corrected, head 1dc4fe7e, for the coordinator to land. Renderer copy deleted.
- 2026-12-22T18:07Z The proposal on main is corrected (d73253f0): pointer regions are in the renderer at our pin, Caps Lock travels on the piece's state line, and one piece has the system keys: the first that asks, in the order the pieces start.
- 2026-12-22T18:08Z Remote job 20261222-175913-16d0 stopped after 8 s: the container has no rustfmt (my fmt step, not the change). Main merged (cf65b48e); job 20261222-180755-0168 runs build, unit tests, clippy, focus_feed and system_keys on both renderers.
- 2026-12-22T18:18Z Remote job 20261222-180755-0168 (cf65b48e): build passes; headless system_keys passes on both renderers (3.6 s pixman, 3.5 s gles), focus_feed passes too.
  - Unit tests did not compile: three older queue tests built Queue without the new fields. Fixed in 14d641c7.
  - Job 20261222-181829-0b83 runs the unit tests and clippy again.
- 2026-12-22T18:23Z Step 1, compositor's side: checks pass on the remote.
  - Job 20261222-181829-0b83 (14d641c7): unit tests 103 passed, clippy clean.
  - Earlier job: headless system_keys and focus_feed pass on both renderers.
  - The readers' prompt and diff are prepared in the worktree's gitignored build/t555-review/ and handed to the coordinator, who starts both outside readers.
- 2026-12-22T18:29Z Framework's half on kit/t555-bar-regions (4f07b36a, main merged, [skip ci]):
  - ShellSurface pointer="regions" with takesPointer on elements (maps to the renderer's regions input);
  - reservedThickness: windows kept out of only that part of the thickness;
  - declaration takesSystemKeys writes keys = system in the piece file (needs readsShellFeed);
  - the menu bar's feed reader moved to shellFeed.ts, reading capsLock and key lines; useSystemKeys is the controller for the bar's center (no component calls it yet: the pill's work);
  - tests: core unit tests, CLI tests, a regions mode in the shell test under sway; docs and changes.md.
  - Remote job 20261222-182945-1ed4 runs them. Lands after the compositor's change: an older compositor refuses a piece file with keys.
- 2026-12-22T18:30Z Both outside readers read the compositor's side of the keys (head 14d641c7). One gave the correctness and the security reading; the other gave the correctness reading and declined the security one, which is recorded and not worked around.
  - To fix before it merges, each with a check: a kept key no longer records an input serial for the focused client (confirmed by the coordinator in the code); a keyed piece that is left stopped no longer keeps the keys, so they go to the focused window again instead of nowhere, brightness included; no repeat for a press that reached no connection, and a repeat ends with its connection; a system key is recognized by its first-level symbol, so Shift with the play key does not hand it to the app; at a session pause, kept VT keys' releases are not forwarded and Caps Lock is read again; a repeat ends when a keyboard is removed and after 10 s at most; a check for a held system key across a change of focus.
  - Dismissed with its reason: two keyboards holding the same key (the dispatcher already passes only the first press and the last release). Kept as designed and written down: key lines go before a pending state; the developer's folders option, never filled from anything a user's process can write.
  - The fixed diff goes once more to the reader that gave the security reading, for the four items that change what a client can get.
- 2026-12-22T18:36Z Outside readings, the coordinator's eight items, on kit/t555-caps-lock (2cbfb3ba, [skip ci]):
  - 1: a kept key records no serial of input (note_input only when forwarded);
  - 2: keys kept only while the keyed piece runs with its feed open or is between starts; given back in one log line when left stopped or when its feed closes while it lives (it lives on without a feed, not restarted);
  - 3: no repeat for a press no open feed took; the repeat ends with the feed;
  - 4: ownership by the key's first-level symbol (Shift+Play stays the bar's);
  - 5: the pause path shares the release rule (kept VT keys too), Caps Lock read after;
  - 6: repeat ends on keyboard unplug and after 10 s, one log line;
  - 7: headless check of the held keys in keyboard enters (result pending);
  - 8: comments; the plain state line built only when a reader needs it.
  - README: the rulings not changed, stated.
  - Checks: a headless case for 1, 2, 3, 4, 6 and 7, each failing without its fix; 5 and the unplug are the screen backend's and not headless. The remote job waits for the framework job to end (one at a time).
- 2026-12-22T18:40Z Framework job 20261222-182945-1ed4 (4f07b36a) passes:
  - addon build, kit-core tests (72 and more), CLI tests, typecheck;
  - shell regions: window at 28 under a 300-point surface, press under the transparent part reaches the window, press on the takesPointer strip is the surface's;
  - menubar behaviour all pass.
  - Compositor job 20261222-184043-0337 (2cbfb3ba) running.
- 2026-12-22T18:49Z Compositor job on 2cbfb3ba: build, 103 unit tests and the headless steps passed on both renderers, readings 1, 2, 3, 4, 6 and 7 included.
  - Clippy refused one line of the probe (chunks_exact): fixed in 16d5ec13, with the system keys step's measured time (13.7 s, 13.8 s).
  - Main merged (2ccbfeac); one job on that head is running: build, unit tests, clippy and the headless steps the keys touch, popup grabs included.
- 2026-12-22T19:03Z Remote job 20261222-184911-ca3e on kit/t555-caps-lock at 2ccbfeac passed.
  - --locked build, 105 unit tests (release_decision's two new ones included), clippy -D warnings.
  - Headless on pixman and gles: system_keys (readings 1, 2, 3, 4, 6, 7), focus_feed, popup_grabs, focus_after_menu, pieces, shell, protocol: 0 failed.
  - Head and lines sent to the coordinator for the security reader's second look.
- 2026-12-22T19:05Z The coordinator accepted the eight findings as checked (remote job 20261222-184911-ca3e).
  - README: a held key is in no enter at the Smithay pin; the headless check is the proof (93c5539d).
  - The second look's prompt for items 1, 2, 3 and 7 is prepared, scrubbed and scanned, and handed to the coordinator, who starts the reader.
  - Next: the pill in the running bar, on kit/t555-bar-regions.
- 2026-12-22T19:12Z The security reader's second look, read whole by the coordinator: the four findings it was asked about are closed, each with its reason; the repeat, the feed's privacy and the callbacks came back clean. One new fault, opened by the fix that gives the keys back when the bar stops, and confirmed in the code by the coordinator: a kept key whose release never came (its keyboard unplugged while held) left a record that swallowed the release of a later press that went to a window, so the window saw a key stuck down. Ruled: one record of where each press went, written at every press and read at its release, so that a press and its release always go the same way; the ping to a window moves to forwarded keys only. Unit tests of the four cases and one headless case. No third outside round: the coordinator reads the diff.
- 2026-12-22T19:16Z Second look: items 1, 2, 3 and 7 closed; one new finding, a stale kept record could swallow the release of a later forwarded press (a stuck key).
  - The coordinator's ruling: one record of where each press went, written at every press, taken at its release.
  - Done in 53dbbd1d: KeyFate (forwarded, VT, system key) in one map; release_decision stays pure over it; a kept key pings no window either.
  - Unit tests (a) to (d), and a headless case of (a): a kept press never released, the feed closed, the key pressed again reaches the window with its release.
  - Remote job 20261222-191629-9022 on b11b92d2 is running.
  - Framework side, f229e3cf on kit/t555-bar-regions: the Caps Lock pill in the running bar (surface 126 pt, 28 reserved, pointer by regions), with a canvas entry; type check clean, rendered off-screen.
- 2026-12-22T19:39Z The press record passed remote job 20261222-193400-cb84 at 1d37c235: build, 109 unit tests, clippy and the headless steps on both renderers.
  - At our Smithay pin the seat absorbs a second press of a held key before our filter runs, so the reader's case (a) cannot arise there. The unit tests are what show the fix; the headless case checks what the seat does.
  - Head 74dd2c5d sent to the coordinator.
- 2026-12-22T19:39Z Correction: the compositor branch's head is 983b3aff.
- 2026-12-22T19:40Z The second security reading's new fault (a stale record of a kept key swallowing a later release) is fixed by construction: one record of where each press went, written at every press and read at its release. The coordinator read the change in the key handling whole; four unit tests fail without it. At today's Smithay pin the seat itself absorbs the second press, so the fault could not occur through it; the record keeps that true if Smithay changes. Job passed: 109 unit tests, headless on both painters. The desktop workflow is started on 983b3aff for the landing.
- 2026-12-22T19:42Z Framework side: the Caps Lock pill in the running bar, kit/t555-bar-regions at 76f9bf5a, main merged.
  - Remote job 20261222-194032-f817 passed: npm ci, the addon, tsc, and the behaviour checks shell and menubar.
  - New checks: menubar.passes-presses-under-the-bar and menubar.caps-lock-pill; menubar.shown reads the 126 pt surface.
  - Not done: the frame-time measure of the taller surface, and the owner's look on the real desktop.
- 2026-12-22T19:42Z The framework side is written: the Caps Lock pill shows in the running bar, centered under it, growing out of the bar as in the prototype the owner accepted; the bar's surface is taller with presses passing through under the bar. Its remote job passed (the pill shown, changed in place and gone; a button under the surface still pressed). Before its run the coordinator asked for the frame-time cost of the taller surface on both painters, and for the pill's place rounded to a whole point. Known limit: the bar cannot read Reduce Motion yet.
- 2026-12-22T19:51Z The compositor's side is on main as 939fa83e, after the coordinator read the desktop run 51151782600 (109 unit tests, the key steps on both painters, 2,524 PASS, 0 FAIL). No piece on main takes the keys yet, so nothing changes for a person until the bar's half lands.
- 2026-12-22T19:57Z Fault of mine on the remote build machine: job 20261222-194907-2129 ran 'git worktree prune' inside slot 2's container.
  - That pruned slot 2's own worktree metadata: every job since then on slot 2 fails at once with 'gitfile does not point to a valid repository' (three other agents' jobs included).
  - Reported to the coordinator with the cause and the repair (recreate the slot's worktree on the host); no more remote jobs from me until it is repaired.
  - The frame-cost measure is not yet run.
- 2026-12-22T20:05Z The frame-cost measure, remote job 20261222-195944-ebf1, at 2560x1600 and scale 1.75, a window moving under the bar's clear part; median / worst ms a frame:
  - pixman: 28 pt bar 4.05 / 7.84, 126 pt bar 7.42 / 11.89.
  - gles on llvmpipe: 28 pt bar 0.23 / 5.75, 126 pt bar 0.27 / 3.06.
  - Drawn in full, the medians: pixman 4.38 against 4.81, gles 3.32 against 4.09.
  - The bar's buffer: 502 KB against 2.26 MB, worked out.
  - Sent to the coordinator to decide; on the CPU painter the clear part costs.
- 2026-12-22T20:06Z The bar's taller surface, measured (2560x1600 at scale 1.75, a window moving under its clear part): on the CPU painter 4.05 ms a frame with the 28 pt bar and 7.42 ms with the 126 pt one; on the GPU painter 0.23 against 0.27 ms, within noise.
  - Decided by the coordinator: the bar lands with its 126 pt surface and the cost said in its README; the compositor is to draw only the part of a piece's surface that it has drawn into (T573). The grow-on-show alternative is not taken: it would put a wait in every overlay's first frame.
  - The pill now sits on a whole point.
- 2026-12-22T20:08Z The coordinator's decision: the bar keeps its 126 pt surface and lands with the cost said; T573 removes the cost in the compositor.
  - README updated with the four figures.
  - Main merged, pushed at 92b9cbf1; kit run 51157398396 started with the coordinator's word.
- 2026-12-22T20:08Z Kit run 51157398396 on 92b9cbf1 started with the coordinator's word.
  - T573's design (a private shell-piece protocol for the drawn part, cropping in the compositor) sent to the coordinator for review before any code.
- 2026-12-22T20:10Z Coordinator on T573's design: yes, but the piece declares its drawn part itself (a ShellSurface prop, proposed as drawnAreas), with no renderer patch.
  - Nothing of T573 starts before the bar's half has landed.
- 2026-12-22T20:26Z Run 51157398396: one failure, menubar.caps-lock-pill. The pill's point read white though its words were in the tree; the same check passed on the remote machine.
  - The check now reads until the pill's black is there (up to 1.5 s) and reports where it read and the pill's bounds: cebfd573, [skip ci].
  - Waiting for the coordinator's word for another run.
- 2026-12-22T20:26Z The bar's run 51157398396 failed on one line, the new Caps Lock pill check on arm64: the words were in the bar's tree, but 0.6 s later the screen at the pill's point was not yet black. It had passed on the remote machine. Asked by the coordinator before any new run: twenty rounds pinned at 2 and 4 CPUs with the time to black, and a picture of a failing round, to tell late from absent from misplaced; a bound only if argued from those.
- 2026-12-22T20:30Z Coordinator: a remote job first, not a run. Started remote job 20261222-202958-4243 at 8f08a081.
  - The Caps Lock pill's timing, ten fresh-bar rounds at 2 CPUs and ten at 4.
  - Each round records the times from the feed line to the tree, the first drawn frame, the point covered and black on screen, plus the pill's box at the old 0.6 s reading.
- 2026-12-22T20:39Z Twenty pinned rounds (ten at 2 CPUs, ten at 4) did not reproduce the runner's failure: the pill was in place and black at the check's point every time, covering it 0.17 to 0.21 s after the change, its first frame 12 to 31 ms after. The coordinator's reading, not proven: the old check read the bar's tree first (0.63 s when cold, more on a loaded runner) and then waited a fixed 0.6 s, which can fall after the pill's 2 s stay. The check now times from the change, reads the screen first and polls until black within 1.5 s (worst good time 0.77 s); it prints both times. A run follows the agent's last remote job.
- 2026-12-22T20:46Z Remote timing job 20261222-202958-4243, twenty fresh bars at 2 and 4 CPUs: the pill is on time and in place in every round.
  - It covers the check's point 0.17 to 0.21 s after the change, and its first frame comes 12 to 31 ms after.
  - The old check read the tree (0.63 s cold) and then waited a fixed 0.6 s, inside the pill's 2 s stay.
  - The check now times from the change, reads the screen first, and polls up to 1.5 s. That this was the runner's failure is not proven.
  - Remote job db26 passed (black after 0.81 s). Kit run 51165580935 started at 674fce9d.
- 2026-12-22T20:47Z The last remote job before the run changed the coordinator's reading: with no tree read before it, black still came 0.81 s after the key. So the first pill of a session is itself late (later ones take about 0.2 s). The check's 1.5 s bound stands for this landing; the lateness is T577, placed before T573. Run 51165580935 at 674fce9d is going.
- 2026-12-22T21:07Z Run 51165580935 at 674fce9d failed, read by the coordinator: behaviour-1 (arm64) 415 PASS and one failing line, menubar.caps-lock-pill: the pill's point still white at 1.51 s, the words in the tree after 1.83 s, still white after that. Every other job and every other bar line passed.
  - On the hosted runner the first pill is more than 1.8 s late or not drawn at all. The check's bound stays. T577 now blocks the bar's landing: the cause is found and removed first.
- 2026-12-22T21:32Z The bar's landing no longer waits on T577: the Caps Lock check is split into 'drawn' (must pass) and 'on time' (KNOWN on the hosted runner, cause proven: T577). One more run, which the coordinator reads.
- 2026-12-22T21:36Z The coordinator decided the bar lands with the Caps Lock check split in two:
  - menubar.caps-lock-pill: the pill is drawn within 6 s.
  - menubar.caps-lock-pill.on-time: within 1.5 s, KNOWN on an empty shader cache until T577.
  - Commit 7e15979c; remote check passed (drawn at 0.79 s). Kit run 51176018916 on e061bf55 started, with x86_64 after arm64.
- 2026-12-22T22:00Z Run 51176018916 (e061bf55), arm64 behaviour-1 green. On the hosted runner the pill is late, not never: black at 1.91 s, words at 1.82 s; on-time KNOWN. The rest of the run was still going when read.
- 2026-12-22T22:18Z The bar's framework half is on main as 91b544f6, from run 51176018916 read by the coordinator: both architectures green, no failure; the pill is drawn (1.9 s after the key on the hosted runner) and its on-time line is KNOWN there with T577.
  - One correction to that commit's message, which cannot be rewritten: its last clause is wrong. What landed is a piece's takesSystemKeys declaration, not anything about app ids; changes.md has it right.
  - The merge with main's reconciler was clean but no run had seen it: a kit run and a desktop run on main are started for the day's landings.
- 2026-12-22T23:58Z The coordinator, 2026-12-22T23:58Z: nobody is at work on this task now, by the coordinator's word. Its bar half is on main. Step 2, the bar's volume, waits for three follow-ups to the sound family that the system-values agent lands first (T570: a bound on the volume tool's run, a smaller model, a comment), since the bar would be its first user. Its agent spent the evening on T573, closed with a measurement, and holds nothing until the brief for step 2.
- 2026-12-23T01:38Z The coordinator, 2026-12-23T01:38Z: quiet by design, not stuck. Step 2 (the bar's volume overlay) is briefed and its agent waits for the sound source's follow-up to be on main, since it starts from main. That follow-up's first hosted run failed on two things outside the sound code (a check that misread a new table, and the engine's own threads counted as wakeups); both are fixed and its second run is green on arm64 and on its x86_64 half now. The agent starts when I say it has landed.
- 2026-12-23T01:55Z Step 2 started (the bar's volume overlay), as the coordinator briefed: branch kit/t555-bar-volume from main at ed7230fc.
- 2026-12-23T02:05Z Step 2, first build pushed: kit/t555-bar-volume at 8f093f82 (1bb97343 and a merge of main).
  - The volume keys on the feed set the output through useSystemWrite(sound.output); the pill shows what is read back.
  - The look is the prototype's (icon by step, the faint level when muted, the 16 steps, 1.5 s stay).
  - The stand-in sound server follows every write; the menubar part builds the helper and checks keys, mute, a held key, a change from elsewhere and no service.
  - A remote run of the menubar part is under way.
- 2026-12-23T02:17Z Step 2 checked on the remote machine (run 20261223-021540-2749, branch head 09cae7f7): the menubar part passed, every line.
  - Volume keys, mute, a held key with quick writes (every step written, 94% to 50% in 0.27 s) and with half-second writes (only the first and last written, the words 50%, 44%, 6%), a change from elsewhere (gone 1.6 s after), no service (nothing shown or written).
  - The part now builds the system helper: 10 to 11 s on the remote machine with its crates already fetched, 217 MB of build.
  - No hosted run: that is the coordinator's word.
- 2026-12-23T02:18Z The coordinator, 2026-12-23: step 2 (the bar's volume) is written on kit/t555-bar-volume (09cae7f7): the three volume keys set the default output through the system value's write, and the pill shows the level read back, whoever changed it, with the prototype's look. The coordinator looked at the canvas entry's picture (56%, muted, full, silent) and read the controller; the menubar part passes on the build machine by its agent; a hosted run on both architectures is started.
  - The agent's choices where the prototype says nothing, by the classic behaviour (D63): steps of a sixteenth from the nearest step, the keys never amplify, up or down while muted unmutes, a key at the limit still shows the pill; no service or no output: nothing shows.
  - Not yet seen on real hardware: a held key at the real tool's speed.
- 2026-12-23T02:39Z The coordinator, 2026-12-23: hosted run 51226706214 on 09cae7f7 failed in the first behaviour shard, and not on the overlay: the menu bar's part now builds the sound helper, and the shards' container has no Rust (cargo not found, exit 127, after 22 s). Every other job of the run is green, 0 FAIL.
  - The fix, with the agent: the build job, which has Rust, builds the helper and hands it to the shards with the other built files; the part only looks for it. One path added to the workflow; the OS coordinator is told.
- 2026-12-23T02:44Z Hosted run 51226706214 failed in the menubar part's own build: the behaviour shards' box has no cargo. Fixed at 54915db5, as the coordinator set it:
  - the build job builds the helper (stage system-helper) and puts it beside the native module, kit/target/addon/kit-system; the hand-over step carries it, and the shards set its execute bit with vinput's;
  - the part takes the helper from there or a checkout's build, builds it only where cargo is, and otherwise menubar.py says so in one FAIL line.
  - Remote run 20261223-024103-06a2, cargo off the PATH: with the helper beside the addon every line passed; with neither, only FAIL menubar.system-helper, the other lines passing. The helper's stage took 11 s there.
- 2026-12-23T03:28Z Docs follow-up pushed: kit/t555-docs at f2b28538, Markdown only.
  - kit/docs/ci.md: the system-helper stage in the build job's row, 32 s arm64 and 29 s x86_64 (hosted run 51231011661), and the menubar part's helper in the shards' notes.
  - The bar's README: where the checks' helper comes from; reduced motion has no source in the system's values or the framework yet.
  - Scratch removed in my worktree and on remote slot 2.
- 2026-12-23T03:29Z The coordinator, 2026-12-23: step 2, the volume, landed on main as c42f49d1 (one signed commit, 14 files), on hosted run 51231011661 read by the coordinator: both architectures green, 0 FAIL, no failed stage, the 12 volume lines passing on each.
  - The keys: one sixteenth from the nearest step, never past full; mute keeps the level; up or down while muted unmutes; a change made elsewhere shows the same pill; no sound service, nothing shown.
  - The first hosted run had failed: the bar's checks built the helper in a test box with no Rust. The build job now builds it (32 s arm64, 29 s x86_64) and hands it over; the OS coordinator was told the figures before the workflow change landed and saw no reason to hold it.
  - Docs follow-up landed as f5e8a415.
  - Left of this task: the brightness (waits for the base's value), now playing from the player value (on main since 61507078), and the held key at the real tool's write speed, for the laptop's trial. The coordinator's own look at the pill is in progress.
- 2026-12-23T03:30Z Step 3 started (now playing in the running bar, from player.current): branch kit/t555-now-playing from main at a8d638da. A design note goes to the coordinator before any build.
- 2026-12-23T03:32Z Step 3 design note sent to the coordinator, before any build.
  - Four places where the real data forces a difference: no artwork, no position, no spectrum, and buttons the player cannot use.
  - Proposed for each: the placeholder square, the player's name in the panel's lower row, the level left out until step 4, and quieter unpressable buttons. All go behind a compare entry.
  - Also proposed: the media keys act on the shown player.
  - Waiting for the coordinator's rulings.
- 2026-12-23T03:42Z Step 3, components over fakes pushed for the design round: kit/t555-now-playing at 9b1b8ca1 [skip ci].
  - The item and its panel ported from the prototype (T313, T194 values unchanged), in kit/apps/shell-menubar/src: nowPlayingItem, nowPlayingExpanded, nowPlayingPanel, nowPlayingTitle, nowPlayingPosition, nowPlayingSource, nowPlayingArtwork; useNowPlaying (player.current, the writes, the media keys); useNowPlayingHover; useBarCenter takes the panel's inputs.
  - The coordinator's rulings built: the artwork's place (plain square, disc outline); no level until step 4; the position row against T610's fields, the player's name where length or position is unknown; title alone with no artist; a button the player cannot use quieter, no press, named unavailable.
  - Canvas entries: Menu bar: now playing; Menu bar: now playing panel; Menu bar: now playing, real data (the prototype's item and panel beside the bar's, same track). The laptop entry has a Now playing switch.
  - Checked: type check clean; off-screen pictures at scale 2, light and dark, read. Not checked: the motion live, the writes and the keys against a player (that is the checks, after the owner's word).
- 2026-12-23T03:43Z preview: canvas kit/t555-now-playing: Menu bar: now playing, real data; Menu bar: now playing; Menu bar: now playing panel; Menu bar: on the laptop's screen
- 2026-12-23T03:45Z Iteration 1 posted in T555's thread (head b599a176).
  - Changed before posting, at the coordinator's remark: a cut text takes its whole 16 pt end fade as soon as it is cut (scroll-fade-reveal-e-[1px], scroll-fade-[100%]); the default grows the fade over the last 96 pt still hidden, so a title a few points too long read as cut.
- 2026-12-23T03:49Z T610's fields are on kit/t610-player-position (not landed): MediaPlayer.length, MediaPlayer.position {seconds, rate, at}, and mediaPositionAt(position, length, now).
  - When T610 is on main, the bar drops its stand-in type in useNowPlaying.ts and uses mediaPositionAt in place of its own formula.
- 2026-12-23T04:58Z Main merged into kit/t555-now-playing (T610 on main as 59f3aee4); head e95ba520 [skip ci].
  - The stand-in type is gone: MediaPlayer.length, .position and mediaPositionAt from @rouge-kit/system.
  - Found while re-rendering: one light picture of three caught the bar before its item was drawn (the item waited for the surface's width, read on a 50 ms retry). The item is now drawn from the first frame and the width is read only as the pointer comes, for the panel.
  - Pictures after it: identical byte for byte to iteration 1's, in three renders running; every bar entry renders. The look is unchanged for the owner.
