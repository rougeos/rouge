---
id: T242
title: Framework: surfaces that are not windows (background, bars, overlays), and a window's app id
status: done
owner: shell surfaces agent
area: kit
created: 2026-12-19
updated: 2026-12-19T09:37Z
---

## Goal

Brick 3 and 5 meet here. A kit app must be able to open a surface that is not a window: the desktop's background, a bar along an edge, a dock, an overlay, a banner.

On Wayland that is a layer-shell surface (our renderer already has support for it underneath); on macOS, where the pieces are only prototyped in the canvas, there is nothing to open.

What a developer writes names no protocol and nothing of the renderer: the kind of surface, the edges it is attached to, the space it reserves, whether it takes the keyboard.

Also here, because it is the same code (T238): a window carries its app's id on Wayland.

## Choice

A small naming choice that will be hard to change later: every app gets an id in reverse-domain form (the dock, the window switcher, desktop files and Flatpak all identify an app by it), and our own apps and services need one prefix.
The base system's account service already calls itself io.rouge.Accounts.
Which prefix should everything of ours use?
Flatpak's convention is a domain the project controls; if there is one I should use, write it in the note.

1. io.rouge (what the account service already uses)
2. A domain the project holds: I'll write it in the note
3. io.github.rougeos (the GitHub organization's)

## Done when

- [x] A written proposal of the interface (TSX and the Rust side), read by the coordinator before it is built: the kinds, the props, what happens on a platform or compositor without it.
- [x] Built: a kit app opens a background surface, a bar with a reserved edge and an overlay; checked on Linux in the workflow against a compositor that offers layer-shell;
  - a window's app id is set from the app's declaration and read back in a check.
- [x] The first shell piece: a small kit app that draws the desktop's background (a wallpaper from a file, or a color), run under our compositor on the dev image in a VM with the canvas's window over it (with T241);
  - pictures read by the coordinator.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-19T04:45Z started
- 2026-12-19T04:50Z Read the framework's window path (a window is opened before the app's script runs, from launch options and KIT_TITLE; no app id is declared anywhere today),
  - the fork's layer-shell overlays at the pinned commit, our compositor's README and spec 02's design of shell processes, and the CI session (sway headless).
  - Writing the stage 1 proposal.
- 2026-12-19T04:52Z Stage 1 proposal written and pushed (adf4ef74 on kit/t242): kit/docs/proposals/shell-surfaces.md.
  - Recommends a Surface element at the top of the tree of an app declared without a window (several per app allowed; one shell piece per process by convention), sizes from the compositor on stretched axes
  - and from layout otherwise, exit 69 where surfaces are not offered (no fallback window), the app id declared once in package.json / Cargo.toml metadata, reverse-DNS.
  - The renderer has layer surfaces with layers, edges, exclusive zones, keyboard policies and pass-through, and honours WAYLAND_SOCKET through winit;
  - it lacks a way to refuse its fallback windows, a CPU painter for surfaces on Linux, and popups from a surface.
  - CI: sway headless already offers the protocol; our compositor's build would add about a minute. Stopped for the coordinator's reading.
- 2026-12-19T04:52Z blocked: Waiting on the coordinator's reading of the stage 1 proposal
- 2026-12-19T04:53Z unblocked
- 2026-12-19T04:53Z Coordinator accepted the model;
  - rulings: ShellSurface (kind shell_surface), namespace one constant (io.rouge for now), exit 69 documented, the fallback-refusing patch proposal now, WAYLAND_SOCKET proven first, checks under sway.
  - Starting with the WAYLAND_SOCKET proof.
- 2026-12-19T04:53Z The coordinator read the proposal (kit/docs/proposals/shell-surfaces.md on kit/t242) and accepted the model: a ShellSurface element (not 'Surface': a 'surface' kind already exists for the web view) at the top of a windowless app;
  - props level, edge, align, offset, isSpaceReserved, keyboard, pointer, display, onClose; no size prop; one shell piece per process;
  - where surfaces cannot be had the app exits 69 with a reason and never opens a window in their place;
  - an app's id declared once and reverse-DNS, its namespace one constant ('io.rouge' until the owner answers).
  - The renderer lacks a way to refuse its fallbacks (a patch for the coordinator to apply to the fork), a CPU painter for surfaces on Linux (measured first, fixed before the shell's speed is judged) and popups from a surface (before the menu bar).
  - Stage 2 (build, with checks under the headless compositor the workflow already uses) started.
- 2026-12-19T04:53Z asked: A small naming choice that will be hard to change later: every app gets an id in reverse-domain form (the dock, the window switcher, desktop files and Flatpak all identify an app by it), and our own apps and services need one prefix.
  - The base system's account service already calls itself io.rouge.Accounts. Which prefix should everything of ours use?
  - Flatpak's convention is a domain the project controls; if there is one I should use, write it in the note.
  - (1: io.rouge (what the account service already uses); 2: A domain the project holds: I'll write it in the note; 3: io.github.rougeos (the GitHub organization's))
- 2026-12-19T04:54Z WAYLAND_SOCKET proven (remote run 20261219-045327-73da, headless sway):
  - the components test app started with only WAYLAND_SOCKET set (kit/tests/lib/wayland_socket.py hands it a connected descriptor; no WAYLAND_DISPLAY), its window listed by sway at 1000x760 and visible, 4 frames drawn, first frame 37 ms after launch.
  - Its app_id is empty today, as expected. No renderer patch needed for this.
- 2026-12-19T06:46Z The stall: a local check that the patch applies (a scratch git repo under build/t242) was waiting on a permission prompt that nobody answered;
  - from now on the check runs against the fork clone with git apply --check, read only.
- 2026-12-19T06:46Z Bottleneck, found by the coordinator reading the worktree: the agent had been hung in one call since 04:55 UTC (no changed file, no log entry, a message unread for 30 minutes);
  - stopped and resumed at 06:47, 110 minutes lost. Nothing of stage 2 was written.
  - From here it works in pushes (the renderer patch alone first, then core and protocol, the backend, React and Rust, the behaviour checks, the doc), each judged by the workflow as it lands, with a log line at least every 30 minutes and every wait bounded and written down.
  - The coordinator asked at 80 minutes and forced it at 110; its own rule is 45.
- 2026-12-19T06:46Z Merged origin/main (3c33ea6e).
  - Renderer patch pushed for review: kit/patches/rune/proposed/overlay-layer-only.patch (WaylandSurface::LayerOnly: fail with Unavailable instead of an XWayland window, toplevel or panel; applies to ecae9f02, dry-run checked).
  - Building stage 2 (a) core and protocol now; the backend uses Layer until the patched pin exists, then one line changes.
- 2026-12-19T06:48Z Pushed a124e1c7, stage 2 (a): Kind::ShellSurface (shell_surface), kit_core::shell (level, edge, align, offset, reserves, keyboard, pointer, display; reserved space and the namespace worked out; exit 69 constant),
  - the tree refuses a shell surface under another node and lists them, the shell prop on the wire and in protocol.md, unit tests.
  - Workflow run started by the push; core tests and a backend type-check started on the remote, read by 07:20 UTC.
- 2026-12-19T06:49Z Stage 2 (a) passes on the remote: kit-core's tests, the new shell surface tests included (one test fix pushed, a patch op is u).
  - Now (b), the backend: one Host drawn in a layer overlay instead of a window.
- 2026-12-19T06:54Z Stage 2 (b) pushed (c8b7a50e) and type-checks on the remote (kit-backend-rune, kit-node-host): an app with KIT_SHELL=1 opens no window;
  - the first top-level shell_surface moves the tree into a layer overlay of the renderer (level, edge, align, offset, sizing from the axes the display decides, pointer, keyboard; reserved space set from the element's laid-out size),
  - unmount hides, exit 69 with a reason line off Linux, without a Wayland display, or when the overlay is unavailable;
  - app id given to the renderer; inspect tree shows the surfaces by name, level and size.
  - Limits for now: one surface per process; keyboard to/from onPress and the name are fixed at the first mount; display names not yet. Now (c), React and the launcher.
- 2026-12-19T06:56Z Stage 2 (c) pushed (2cd6bbc5):
  - ShellSurface in @rouge-kit/react (props as accepted; onClose from the display server closing a surface already shown), the declaration (kit.id, kit.name, kit.hasWindow) read by kit-react start/dev
  - and checked at build (Flatpak's id rules; APP_ID_NAMESPACE = io.rouge in packages/cli/node/declaration.mjs, the one place), KIT_APP_ID (.Devel in dev) and KIT_SHELL to the native module.
  - Remote: typecheck passes, the cli's new tests pass, backend and node host type-check. The Rust interface crate is not started (crates/kit/README.md), so its side is the core's types for now.
  - Waiting on the workflow run for 2cd6bbc5 until about 07:30 UTC, then one status call.
- 2026-12-19T06:58Z Stage 2
  - (d) written and pushed with [skip ci] (so the run judging a-c is not cancelled): test/app/shell.tsx and test/shell.py (background under a window, bar reserve and its change, overlay pointer none, panel whileShown and back, app id from swaymsg, inspect tree), the part shell in shard 2.
  - Running it on the remote (20261219-065840-5c8e), read by 07:40 UTC.
- 2026-12-19T07:01Z First remote run of the shell part: app id PASS, inspect tree PASS; the surfaces are laid out but nothing they draw is on screen (background, overlay), and the bar is laid out 0 tall.
  - Fixes for the sizing pushed ([skip ci], so the workflow run judging a-c goes on), with the surface's availability in the inspect tree and its log on failure;
  - second remote run 20261219-070121-51ba, read by 07:45 UTC. Also pushed: docs/shell-surfaces.md, the proposal reduced to a pointer.
- 2026-12-19T07:03Z Workflow run 50457017935 (a-c at 2cd6bbc5): build and the macOS job (Rust changes compile on macOS) passed; unit, conformance and behaviour in progress.
  - Found why surfaces drew nothing: the backend built children only for views and scroll areas; fixed (af8d06de, [skip ci]); remote run 20261219-070331-a0b5 of the shell part, read by 07:50 UTC.
- 2026-12-19T07:10Z Stage 2 (d) passes on the remote (run 20261219-070955-6f83, 8 of 8):
  - app id from swaymsg, inspect tree, background under a window, bar reserves 28 then 44 as its layout grows (a tiled window moves from y 28 to 44), a press through a pointer=none overlay reaches the window, a whileShown panel takes typed keys and the window gets them back after unmount.
  - Fixes found on the way: shell surfaces now build their children, are sized from content, and a whileShown surface asks for the keyboard and focuses its autofocus field once it exists.
  - Waiting for workflow run 50457017935 (a-c) to finish, until 07:35 UTC at most, status every 3 minutes; then one unmarked push so the workflow judges d and e.
- 2026-12-19T07:15Z The proposed renderer patch (a layer surface or nothing) is reviewed by the coordinator against every use of the surface kind and every fallback site in the renderer, and is on the fork: patched at ec0203aa, tag pin-2026-12-19a, one commit on ecae9f02.
  - The agent moves the pin on its branch with stage 2's remaining pushes.
  - Stage 2 since the restart: core and protocol, backend, React and the declaration pushed and judged green (run 50457017935 at 2cd6bbc5); the behaviour checks pass on the remote machine (8 of 8).
- 2026-12-19T07:17Z Workflow run 50457017935 on 2cd6bbc5 (stages a-c) passed:
  - build, macOS job (the Rust changes compile on macOS), unit-pictures, conformance, behaviour 1 and 2. Pin moved to ec0203aa (pin-2026-12-19a; lock checked with cargo metadata --locked on the remote),
  - the patch note moved into patches/rune/README.md, the proposed files deleted, the backend asks for WaylandSurface::LayerOnly;
  - unit test of the refusal path (refused before shown -> exit 69 with the renderer's reason; lost after shown -> onClose) passes on the remote.
  - Pushed 8d50e519; full run started with ci macos (judges a-e).
  - Trying a build of desktop/compositor on the remote machine's checkout (run 20261219-071655-4a49) for the by-hand proof of exit 69; read by 07:45 UTC.
- 2026-12-19T07:17Z The remote machine's container has no compositor build packages and no sudo there (not worked around).
  - Proving exit 69 by hand in the OrbStack kit build machine instead (packages installed inside it), through build/locks/heavy, on this worktree (build/t242/proof.sh): our compositor headless, the shell app as --shell and as an ordinary client.
  - Bound 40 minutes.
- 2026-12-19T07:20Z Exit 69 proved by hand in the OrbStack kit build machine (our compositor from desktop/compositor, debug build, headless, at main's 9772de71 under this branch): the shell app started with --shell showed its background (available on llvmpipe);
  - the same app as an ordinary client of that compositor printed 'kit: no shell surface: the compositor offers no layer-shell to this client' and exited 69. The renderer also prints one line of its own before ours.
  - The full run 50458894210 (a-e, macOS and x86_64 included) is in progress; reading it every 3 minutes, until 07:55 UTC.
- 2026-12-19T07:48Z Run 50458894210 (8d50e519, a-e): everything passed on arm64 and x86_64 (build, macOS job, unit-pictures, conformance, behaviour-1) except shell.background-under-window in behaviour-2. sway's own background (swaybg) sits on the same layer, and which background ends up on top is sway's choice.
  - The check now stops swaybg while it reads ours and starts it again afterwards (2c39e972). On the remote, fade, shell and blur pass with all 8 shell checks.
  - New full run started with ci macos; it gets one status read every 3 minutes, until 08:20 UTC.
- 2026-12-19T08:10Z Run 50461718254 (2c39e972) failed in the second behaviour shard with two shell checks:
  - the background read black outside the window with the test compositor's own background stopped, and the bar's reserved space not yet applied (window at y 0), while the inspect tree in the same run already said the surface was shown.
  - The coordinator's reading, sent to the agent to confirm or refute with times: the checks read before the surface's first frame is on screen, and the framework reports 'shown' too early;
  - the background-order explanation was not the cause.
  - Asked: 'shown' becomes true at the first committed frame after the configure, the checks wait on that state with a bound and read once, the failure reproduced with an injected delay before the fix, and a check that holds the state's meaning.
- 2026-12-19T08:11Z Coordinator's reading taken up: the check may read before the surface's first frame is on screen while inspect already says shown.
  - Reproducing first on the remote machine: traced times of show request, availability, first commit and first presented frame after the show, first 'shown' in inspect, and the check's reads;
  - the first frame held back 1500 ms with a test-only KIT_SHELL_TEST_SHOW_DELAY_MS. The check stops nothing of sway's for this run.
- 2026-12-19T08:16Z Evidence, remote machine, first frame held back 1500 ms (run 20261219-081123-dd36, the old state): show requested at t0, inspect said shown at t0+106 ms, surface available at t0+1672, first frame presented at t0+2075.
  - With the check reading right after shown, no sleep (run 20261219-081245-3018): the background read sway's own background color 5 ms after shown, and the overlay square was not on screen.
  - That reproduces the CI failure. A commit callback answers NotCommitted at once for a surface not yet mapped, so the fix uses the presented frame.
  - The fix (9894b2cb): opening while asked for, shown only after the first frame after the show is presented and, for a surface that reserves space, a frame carrying the reservation too;
  - checks wait on shown (bounded) and read once; the window's move out of the reserved space is one bounded wait on its own configure;
  - a delayed-first-frame check; unit tests of the phase.
  - Run 20261219-081352-b0ce on the remote (unit tests, the delayed run, then fade+shell+blur as the workflow runs them), read by 08:45 UTC.
- 2026-12-19T08:18Z Fixed and shown on the remote (run 20261219-081352-b0ce): 4 unit tests of the phase and the refusal pass;
  - with every show held back 1500 ms, all 9 shell checks pass, and the traces now give shown 0 to 20 ms after the first presented frame (bar: after the reserved space's frame), inspect after that;
  - as the workflow runs it (fade, shell, blur), 9 of 9 pass. With truthful shown, ours reads on top of sway's own background every time, so the check no longer stops it (point 4: dropped).
  - Unmarked push e336362f; run 50464380136 judges stage 2 (a-e). Reading it every 3 minutes until 08:50 UTC.
- 2026-12-19T08:39Z Run 50464380136 on e336362f passed, every job green on arm64 and x86_64, macOS included (behaviour-2 with shell: arm64 13m30s, x86_64 14m39s). Stage 2 (a-e) is ready for review; stage 3 not started.
- 2026-12-19T08:41Z Stage 2 landed on main as a95dccb6 (35 files), after the coordinator read the branch's run 50464380136 (every job green on arm64 and x86_64, macOS included),
  - the React component, the core's new lines and the developer doc, and ran the type-check (0) and the structure, style and declaration tests (14 of 14) on the tree merged with main.
  - Two comments that named a windowing protocol outside the backend were reworded at the landing, and the doc's spelling made American.
  - Not in the workflow: the refusal (exit 69), proven by hand under our own compositor and by a unit test.
  - Limits as the agent states them: one surface per process, no display by name yet, no Rust interface crate, the trace and the test-only delay stay in.
  - Stage 3 (the desktop's background as the first shell piece, on our image) is next.
- 2026-12-19T08:41Z checked: A written proposal of the interface (TSX and the Rust side), read by the coordinator before it is built: the kinds, the props, what happens on a platform or compositor without it.
- 2026-12-19T08:41Z checked: Built: a kit app opens a background surface, a bar with a reserved edge and an overlay; checked on Linux in the workflow against a compositor that offers layer-shell;
  - a window's app id is set from the app's declaration and read back in a check.
- 2026-12-19T08:42Z Stage 3 started: merged origin/main into kit/t242. Reading on-our-image.md, the compositor's README and the prototypes' wallpaper.
- 2026-12-19T08:43Z Stage 3: kit has no image element yet (elements.ts: 'There is no <image> yet'), and the desktop prototypes' wallpaper is not a picture but a gradient of three colours (#3d4a5c, #5b4a6b, #8a6a52; desktop.tsx, lockBackground.tsx).
  - So the background draws that gradient, which fills any size by nature, over a plain colour (its first stop) under it; a picture from a path waits for an image element.
  - Writing kit/apps/shell-background in this worktree.
- 2026-12-19T08:44Z Stage 3, pushed 1ff8ccf1 [skip ci]: kit/apps/shell-background (io.rouge.Background, hasWindow false), its build in behaviour.sh, and the check shell.background-app (shown, display's size, wallpaper colours at two corners, a window over it) in the shell part (second shard).
  - Checking it on the remote machine, run 20261219-084424-45d7 (npm ci, lock check, type-check, shell part), read by 09:05 UTC.
  - Meanwhile: the native module from the workflow's artifact, and the VM's image.
- 2026-12-19T08:47Z Remote run 20261219-084424-45d7 on 1ff8ccf1 passed:
  - npm ci with the lock (15 workspaces), type-check, style tests, and the shell part 10 of 10, with the new shell.background-app (shown, 1920x1080 as the output, top left (61,74,92) for #3d4a5c, bottom right (137,106,82) for #8a6a52, the window white over it).
  - Payload for the VM made under the main checkout's build/t242/payload (kit tree of 1ff8ccf1, npm ci and the background's bundle in the OrbStack machine rouge-de-ts through the shared lock, the native module from run 50464380136's kit-bin-ARM64, Node 26.15.0 from T074's tarball).
  - VM disk being made from base run 50457118931 (compositor at /usr/libexec/rouge-compositor), started 08:45, bound 09:25 UTC.
- 2026-12-19T08:53Z In the VM (build/mac-vm-comp of the main checkout, port 2292; base run 50457118931's TEST image, our compositor by drop-in: --control --shell '<payload>/run.sh background'): rouge-session start dev;
  - compositor ready in 295 ms (pixman, software EGL device found, 1280x800); shell process started 2 ms after ready;
  - the background shown 829 ms after ready (show requested +95 ms, available +311, first frame presented +829). It draws on Vulkan on llvmpipe (the software GPU), not the CPU painter.
  - Background process: 291 MB resident (peak 318 MB); idle 10 s: 2 ticks of CPU (20 ms), and the compositor drew no frame after its first 5 (idle, zero frames).
  - Inspect: background shellSurface 1280x800, states shown, available. Picture: build/t242/shots/background-only.png (the wallpaper fills the screen).
  - Now the canvas as a window.
- 2026-12-19T08:54Z VM, point 3 shown: the canvas started as a window (960x600 asked; placed 192,114, 960x635) over the background;
  - picture build/t242/shots/background-and-canvas.png, windows lists only the canvas (app id empty: the canvas has no declaration).
  - Background SIGKILLed at 08:54:16.536: the compositor logged it, started it again 100 ms later (new pid), shown again 271 ms after the kill;
  - the canvas's window kept its id and rect (picture build/t242/shots/after-kill.png). rouge-session stop dev: 293 ms, rc 0; no compositor, shell or node process of dev left;
  - no wayland socket, lock or control socket in /run/user/1000; WAYLAND_DISPLAY and XDG_SESSION_ID gone from the manager;
  - compositor unit inactive, result success (412.8 MB peak for the unit, the background included: it lives in the compositor's cgroup).
  - The canvas ended with status 1 (display connection lost), as in T074. The compositor's log: build/t242/vm-compositor-log.txt.
  - VM stopped.
- 2026-12-19T08:56Z Pushed 7364d016 (doc: the background's measurement in the limits, the exit 69's present check, the third run's record in on-our-image.md).
  - Asked for a workflow run of the head with ci x86 (the branch changes the lock file); reading it every 3 minutes until 09:40 UTC.
- 2026-12-19T09:10Z Found by stage 3: the framework has no image element, so the background draws the prototypes' gradient and a wallpaper from a file waits (T252, queued; placed in the plan before the dock and the launcher).
  - And a cost to measure on a real card: the background's process is 291 MB resident on the VM's software GPU; one process per shell piece makes that the unit of the shell's memory.
- 2026-12-19T09:13Z Main's own run on the stage 2 landing (50466577089, a95dccb6) is green: all 12 jobs on arm64 and x86_64, macOS included.
- 2026-12-19T09:17Z Run 50467805622 on 7364d016 passed, arm64 and x86_64 (behaviour-2 with shell.background-app: 13m24s arm64, 13m22s x86_64); macOS not run (no Rust changed). Stage 3 ready for review.
- 2026-12-19T09:17Z Stage 3 landed on main as 3ea9dbe1: the background app, its check in the workflow (run 50467805622 on the branch, green) and the record of its run on our image.
  - The coordinator read both pictures from the compositor's control socket in the VM (the wallpaper filling the screen with the canvas's window over it; the same after the background was killed and started again),
  - the app's source, and ran the type-check and the structure and style tests on the tree merged with main.
- 2026-12-19T09:17Z checked: The first shell piece: a small kit app that draws the desktop's background (a wallpaper from a file, or a color), run under our compositor on the dev image in a VM with the canvas's window over it (with T241);
  - pictures read by the coordinator.
- 2026-12-19T09:37Z checked: Checked by the coordinator and on main.
- 2026-12-19T09:37Z done

## Result

A kit app can draw the desktop's own pieces:
- ShellSurface in the framework (levels, edges, reserved space, the keyboard on its own terms, presses passing through),
- an app's declared id,
- a refusal that exits 69 where no such surface can be had,
- and a state that says 'shown' only once the first frame is on screen.

The desktop's background is the first piece (kit/apps/shell-background). On main as a95dccb6 (the element) and 3ea9dbe1 (the background), with the renderer's pin at pin-2026-12-19a.

Proven in the workflow under a headless compositor (10 shell checks) and on our image in a VM under our own compositor with the canvas's window over it (pictures read by the coordinator).

Main's run on the last landing (50469855188) is green on arm64;

its x86_64 unit-and-pictures job failed on a 60 s limit in the inline-text pictures at scale 2, a part this work does not touch (x86_64 does not decide a run; noted for the performance review).

Limits:
- one surface a process, no display by name, no Rust interface crate,
- the refusal proven by hand and by a unit test and not in the workflow,
- the background a gradient until there is an image element (T252),
- 291 MB for the background's process on the VM's software GPU.
