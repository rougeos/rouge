---
id: T476
title: Idle cost: Messages with its message field focused uses 25 to 45% of a processor while nothing moves
status: done
owner: t042-rebase
area: kit
created: 2026-12-22
updated: 2026-12-22T14:28Z
---

## Goal

Found while measuring the list's Range events (T471), on main: the Messages prototype at rest, with its message field focused and nothing moving, uses 25 to 45% of a processor.

Measured by the agent on the remote machine: about 10 frames a second, each taking 5 to 8 ms to encode. With the search field focused instead: 1 to 4% (0.2 ms a frame). A small app with a focused growing field: 0.3 to 1%.

So a focused field keeps frames coming (the caret, most likely), and in Messages each of those frames costs a whole expensive scene. An app left open with the caret in its field would drain a laptop's battery for nothing.

## Done when

- [x] The cause named with measurements: what asks for the frames (the caret's blink, something else), and what makes each frame cost 5 to 8 ms in Messages and 0.2 ms elsewhere (the long list, the translucent header's blur, a whole-window repaint for a caret-sized change).
- [ ] Fixed in the library where the fault is general: a blinking caret repaints what it must and no more; an idle app with a focused field stays near the small app's 1% in Messages too.
- [ ] A check that fails before the fix: CPU time of the app's process over a few idle seconds with a field focused, in Messages or a fixture with the same expensive parts; in a part and a shard, unjudged on a runner the speed gauge finds slow.
- [ ] Checked by the coordinator and on main; the apps' coordinator told.

## Log

- 2026-12-22T13:02Z started
- 2026-12-22T13:02Z Started on kit/T476-idle-caret (from origin/main).
  - What is known before measuring:
  - The caret's blink is a 1 s cycle with four held steps in each fade (docs/caret.md): about 10 changes a second, which matches the 10 frames a second seen in both fields. So the frames are most likely the caret's, in either field; what differs is the cost of each.
  - The T471 measurements used the CPU painter (the checks' default). Part of the question is whether the shipped painter pays the same.
  - First measurement (remote run 20261222-130239-3dab): Messages at rest, message field or search field focused, long or short thread, nothing focused; CPU, GPU and shipped painters. Each frame recorded with the renderer's path, damage, paint hits and misses, through a scratch line in the probe on the remote only.
- 2026-12-22T13:11Z What asks for the frames: the caret. 10 frames a second with a field focused (the blink's 1 s cycle, four held steps in each fade), none with nothing focused; no run of the view in them (views 0, update 0.02 ms).
  - What makes them cost: the header's backdrop blur (remote 20261222-130801-2949, Messages with one line changed at a time, CPU painter):
  - as it is: message field focused 38.5% CPU, 7.95 ms of encoding a frame; search field 0.8%, 0.76 ms.
  - the header without backdrop-blur-[12px]: message field 1.0%, 0.6 ms.
  - the field not growing: 41.3%, unchanged. The long thread against a short one: unchanged (run 20261222-130239-3dab).
  - So each blink step of a caret in the header's column redoes the header's 12 pt blur, though the caret is far below the header; a caret in the other column (the search field) does not.
  - Painters (20261222-130239-3dab): CPU and shipped (on Linux, the CPU path) 20 to 24%; GPU (a software GPU on the remote) 13 to 14% against 2.2% for the search field.
  - Next: a small fixture (a blurred header over a column, a field under it or in the other column) to confirm, then where in the renderer the blur's dependency is decided (remote 20261222-131148-ad30).
- 2026-12-22T13:33Z My remote runs that waited for a slot were lost ("KR_SCRATCH_DAYS: unbound variable" in the machine's job script): I was starting them with an old copy of kit/tests/tools/remote, from before T456, which does not pass that variable. Mine to fix: runs now start from main's copy of the tool.
  - Not reproduced in a small fixture (a column of 60 bubbles under a header with the same 12 pt backdrop blur, a field under it or in another column, a growing text area or a one-line input, inside a clipping rounded card or not): 0.2 to 1.8% in every case (remote 20261222-131628-33be, 20261222-131900-a37c, 20261222-132120-6c3e).
  - In Messages, a one-line field in place of the text area costs the same (17.9%, 6.65 ms a frame), and drops to 0.6% without the blur (20261222-132139-eaf7). So: the blur, a caret in the blur's column, and something else of Messages' structure. Now: the blur's kept result switched off (RUNE_CPU_BLUR_KEEP=0), and the fixture's card drawn as a layer of its own (20261222-133308-f1b0, 20261222-133310-b6b3).
- 2026-12-22T13:41Z The cause, named (remote, Messages and the fixture, CPU painter):
  - Messages' content column is a window card (WindowContent in the unified layout): rounded continuous corners and overflow-hidden. Without the clip, or without the corners, the message field at rest costs 0.4 to 0.6% (from 38%; 20261222-133707-f6e7). Without the card's ring: unchanged.
  - The fixture reproduces it once the column is drawn as a layer of its own (a card at opacity 0.99): caret in the column 42.9% and 8.89 ms a frame; caret in the other column 0.8%; no blur 1.2% (20261222-133308-f1b0).
  - The blur's kept result changes nothing: RUNE_CPU_BLUR_KEEP=0 gives 20% against 35% kept, the search field 0.8% either way (20261222-133310-b6b3).
  - So in the renderer's CPU painter, a layer drawn through a buffer of its own that holds a backdrop blur (the blur's backdrop root, bin.rs and bin/cold.rs) is drawn again whole, its blur with it, when anything inside it changes: here each of the caret's ten blink steps a second. A caret outside the layer costs only its tiles.
  - The cause is in the renderer, not in kit: stopped here, as the brief says, and told the coordinator. A kit-side way round exists (the window card without its clip or corners), but it changes the card's look.
- 2026-12-22T13:41Z checked: The cause named with measurements: what asks for the frames (the caret's blink, something else), and what makes each frame cost 5 to 8 ms in Messages and 0.2 ms elsewhere (the long list, the translucent header's blur, a whole-window repaint for a caret-sized change).
- 2026-12-22T13:41Z blocked: the cause is in the renderer's CPU painter; the coordinator chooses a fork commit or a kit-side change
- 2026-12-22T13:42Z Cause named by the agent, in the renderer: a layer drawn through a buffer of its own that holds a backdrop blur is redrawn whole, blur included, whenever anything inside it changes; a blinking caret does that ten times a second.
  - In Messages that layer is the window's card (continuous corners with clipping) holding the blurred header: 38% of a processor, 7.9 ms a frame. Without the clip or the corners 0.4 to 0.6%; with the caret outside the card 1%. Reproduced in a fixture (42.9% near, 0.8% far, 1.2% without blur). On the GPU painter (software GPU on the remote machine) 13.7% against 2.2%.
  - The coordinator's decision: fix it in the renderer (damage tracked inside such a layer, or the blurred result kept while what is under it has not changed), not by changing the card's look. Every window with a blurred header and a focused field pays this, so it goes ahead of polish.
- 2026-12-22T13:43Z unblocked
- 2026-12-22T13:43Z The coordinator's decision (agentcom, 13:42Z): the renderer is fixed, and the card keeps its look (the owner has seen and accepted it; every window with a blurred header and a focused field pays this).
  - The patch is a proposal under kit/patches/rune/proposed/, written against the fork's f3f5be97 (tag pin-2026-12-22k), for the coordinator to push. Its proof is a counter of blur passes, not a CPU percentage: the fixture's caret blinking inside the card bounds the count; content scrolling under the header still blurs every frame.
- 2026-12-22T14:00Z Where a blink step's 8.5 ms go (fixture, the card drawn as a layer, CPU painter, a timing line on the remote only, 62 frames; remote 20261222-135449-8ca4 and 20261222-134800-f481):
  - 247 of the window's 304 tiles dirty at every step: a layer drawn through a buffer of its own is hashed as one (its end stands for its whole scope, damage.rs), so the caret dirties the whole card.
  - The layer's buffer painted again whole (raster/turn.rs, prerender_one: all 228 of its tiles, into a new buffer, with no blur scratch, so the blur's kept result is never used there): 4.6 ms median, of which the blur about 2 ms.
  - The 247 tiles composited from it: about 2.9 ms. Hashing: 0.9 ms.
  - So shape (b), the blur's result kept in that buffer, would save about 2 ms of 8.5: about 25% CPU left, not under 2%. Shape (a) is needed: damage tracked inside the layer, so a blink step repaints and composites the caret's tiles only.
- 2026-12-22T14:00Z The agent measured one blink step in its fixture, 8.5 ms: the card's own buffer repainted whole 4.6 ms (of which the blur about 2 ms), compositing its 247 of 304 tiles 2.9 ms, hashing 0.9 ms. Keeping the blurred result alone would remove about 2 ms and leave about a quarter of a processor.
  - The coordinator's decision: damage tracked inside a layer that has its own buffer (the general fix, about 200 to 300 lines in the renderer fork), since anything that changes inside a window's card pays the same, not only a caret. First, within the hour: whether upstream has done this since our pin, and which painter draws on each of our targets. Conditions on the patch: a counter and a check that fails on the unpatched pin, the whole picture suite byte-identical, a scroll under the header not slower, the kept buffers' memory measured and their release stated.
- 2026-12-22T14:03Z The short look the coordinator asked for, before writing the patch:
  - Upstream: the costly CPU path is ours, the fork's commit 93be2be1 (the CPU painter draws a backdrop blur inside a layer through a buffer of its own, T061). Upstream's CPU painter has no such path, and upstream's head (7f958c37) changed those files once since our base, unrelated.
  - Painters: kit ships the renderer's default (CpuFirst::Auto). It hands over to a hardware GPU after the first frame, and stays on the CPU painter at idle only with a software GPU. So the image on real GPU hardware and the Mac build draw on the GPU painter, which this patch does not touch; a VM without a GPU and all our checks draw on the CPU painter.
  - The GPU painter's 13.7% against 2.2% is the same structure in other code (rune-render-fx layers): a second patch. Upstream's 7dfd412e (12-22) reuses unchanged layers' GPU targets but not those holding a backdrop blur.
  - Asked the coordinator which to write first.
- 2026-12-22T14:04Z A correction to the entry above. The agent's short look found that the 38% is the CPU painter's cost, and a machine with a real GPU leaves the CPU painter after its first frame (the renderer's default, which neither the framework nor the image changes). So on a laptop with a real GPU, and in the Mac build, the CPU fix would give nothing; it helps a VM without a GPU and our own checks, which draw on the CPU.
  - The GPU painter's 13.7% was read on a software GPU, so what a real GPU machine pays is not known.
  - The CPU path that costs is our own fork commit (the CPU painter drawing a backdrop blur inside a layer), not upstream's; upstream has since added reuse of an unchanged layer's GPU target, though not for a layer holding a backdrop blur.
  - The coordinator's changed decision: measure on a real GPU first (the macOS test VM's Metal device by the agent; one reading on real Linux hardware asked of the other coordinators), then design the GPU fix if it costs real time. The CPU fix is not written now.
- 2026-12-22T14:11Z The coordinator's new order (13:04Z): the GPU first, and the CPU patch is not written now. Measure on a real GPU before designing anything (the macOS test VM, through Metal), write the reading a coordinator with real Linux hardware can take on the image, and design the GPU fix only if a blinking caret costs real time there.
  - Started on the macOS test VM, in a folder of its own: the module built from kit/T476-idle-caret with the probe's scratch line (the frame's path, damage, GPU time). The fixture (card clipped, card drawn as a layer; caret inside or outside), the Messages test entry (drawn window frame) and the Messages app window (main.tsx, what the image ships), 30 s each.
  - Found meanwhile, from the remote's earlier readings: the Messages app window (main.tsx) does not pay on the CPU painter. With its field focused and the caret blinking, 10 frames a second: 0.4 to 0.5% (run 20261222-122309-47b4). Only the test entry, whose window frame is drawn inside a stage as on the canvas, pays 25 to 45%.
- 2026-12-22T14:19Z Readings on the macOS test VM, through Metal (the renderer's default; kit prints "drawn on: gpu (GPU: Apple Paravirtual device)"). 30 s each, the process's CPU time and the backend's frames:
  - Fixture, card clipped: caret inside 1.17%, outside 1.23%. Card drawn as a layer: inside 1.27%, outside 1.37%. Nothing focused: 0.13%, no frames.
  - Messages test entry (drawn frame): message field 2.43%, search field 2.23%.
  - Messages app window (main.tsx, as the image ships it): message field 2.36%, search field 2.96%.
  - Every case: 10 frames a second, all on the LoopOnly path, 0.15 to 0.6 ms of encoding a frame. No GPU time: the device gives no timestamps (gpu_us empty in every frame).
  - So on this GPU a caret inside the card costs what a caret anywhere costs, about 1 to 3% of one of the VM's six processors. The 25 to 45% is the CPU painter's alone.
  - What the VM is evidence of: the renderer's Metal path and its CPU cost (encode, present, the frame loop), on a paravirtual Metal device over an Apple Silicon host (6 virtual processors). It is not evidence of GPU time or power (no timestamp queries, and the GPU's work runs on the host through the paravirtual layer), nor of Vulkan or Linux drivers.
- 2026-12-22T14:19Z Measured by the agent on a GPU (the macOS test VM, drawn through Metal on its paravirtual device; 30 s each, the process's CPU time): the fixture's caret inside the card 1.17%, outside 1.23%, nothing focused 0.13%. The Messages test entry: field 2.43%, search 2.23%. The Messages app's own window, which is what the image ships: field 2.36%, search 2.96%. Ten frames a second, 0.15 to 0.6 ms to encode each. GPU time could not be read on that device.
  - And on the CPU painter the Messages app's own window does not pay either (0.4 to 0.5%, an earlier remote run): only a frame drawn inside a stage does, which is the canvas and the test entry this task's first reading came from.
  - So: the 38% was the canvas's entry on the CPU painter. A person's Messages window with its field focused costs about what a caret costs anywhere, 1 to 3% of one processor on a GPU. No fix is written for this task. The CPU painter's path is T517, queued behind the bricks. One reading on real Linux hardware is still asked, to close the gap the VM leaves (Vulkan and real drivers).
- 2026-12-22T14:19Z The reading for a machine with a real GPU on the image, nothing built, sent to the coordinator to relay:
  - Open Messages with rouge-dev-app (its message field is focused at start), and read which painter drew from its unit's journal.
  - Read its cgroup's CPU time (cpu.stat, usage_usec) over 30 s three times: message field focused, search field focused, no field focused.
  - With an Nvidia GPU, nvidia-smi's use and power once a second meanwhile.
  - The image's Messages is an app window, which does not have the costly card even on the CPU painter, so this measures what a blinking caret costs that hardware: the question the coordinator's rule asks.
- 2026-12-22T14:21Z The coordinator's ruling (14:19Z): no patch is written. The 38% was the canvas's entry on the CPU painter; the app's own window pays on neither painter. The CPU painter's path (a blurred layer inside a stage) is queued as T517.
  - Sent to the coordinator:
  - the reading for real Linux hardware, in a form to forward;
  - the answer on the blink's rate (below).
  - The blink's rate, from the code:
  - Ten frames a second come from our theme's cycle: on 500 ms, two fades of 150 ms in 4 steps, off 200 ms, a 1 s period. The renderer wakes once per part and once per step.
  - Two of the ten wakes change nothing: the fade out's first step is held at full opacity, and the fade in's first at zero. Skipping a wake whose opacity is unchanged is about 10 lines in the renderer (blink.rs) and saves 20% of the blink's frames.
  - Fades at the display's rate would draw more: 18 frames a cycle against 8.
  - The renderer rests the caret solid 60 s after the last activity, so a field left focused costs nothing after a minute.
  - The macOS test VM is tidy: my session is ended; my folder there is kept (11 GB).
- 2026-12-22T14:22Z The agent's last points, 2026-12-22: the blink is ten wakes a cycle of which two change nothing (T520 queued for that, about ten lines in the fork); a caret rests solid 60 s after the last activity, so a field left focused costs nothing after a minute; its test VM session is ended, its folder kept (~/rouge-test/t476, about 11 GB as du counts it, mostly a copy-on-write clone).
  - The reading on real Linux hardware is sent to the OS and Mac coordinators as a script that builds nothing.
- 2026-12-22T14:28Z Read on real Linux hardware by the base system's coordinator (the lab PC, x86_64, main's development image, Messages started as the image ships it, the app's own control group, 30 s each): painter gpu; message field focused 1.74% of one processor; search field focused 1.65%; no field focused 0.01%. The card's use read 0.0% in all three; its power about 2 W higher while a caret blinks, on one reading each, which the coordinator there reads as small, not zero.
  - So on a real GPU on Linux a blinking caret costs under 2% of one processor, as on the macOS test VM (1 to 3%).
- 2026-12-22T14:28Z done
- 2026-12-22T14:28Z A second reading on real hardware after the task closed, by the Mac coordinator on the laptop (painter gpu, the app's own control group, 30 s each): message field focused 2.54% of one processor, search field focused 3.25%, no field focused 0.00%. The compositor drew 300 frames in the 30 s with the caret blinking (ten a second) and none with nothing focused. It agrees with the lab PC's reading and with the closing result; the ten frames a second are what T520 would cut to eight.

## Result

Not a product fault. The 38% of a processor first read was the canvas's Messages entry on the CPU painter, where a blurred layer inside a stage is redrawn whole at each blink.

Measured where a person would meet it: the Messages window on a real GPU on Linux costs 1.74% of one processor with its field focused and 0.01% with nothing focused (the lab PC, read by the base system's coordinator); 1 to 3% on the macOS test VM through Metal; 0.4 to 0.5% for the app's own window even on the CPU painter. A caret rests solid after 60 s, so a field left focused costs nothing after a minute.

No fix was written. Two follow-ups are queued behind the bricks: T517 (the CPU painter's path, which is the speed of our checks and of the canvas without a GPU) and T520 (two of a blink's ten wakes change nothing).
