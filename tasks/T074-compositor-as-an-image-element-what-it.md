---
id: T074
title: Compositor as an image element: what it needs, and a first scene on a real screen
status: done
owner: image agent
area: kit
created: 2026-12-17
updated: 2026-12-22T00:15Z
---

## Goal

For the step where the desktop runs on our own image (not started; the lab machine is not this area's to use yet).

Two parts:
- (1) a checked list of what the compositor and the framework's renderer need from the image (EGL, GBM, Vulkan with a software driver, libseat, libinput, xkbcommon and its data, fonts, a cursor theme), against what the image carries;
- (2) the smallest compositor variant that drives one real output with a test scene and one client of ours, built as a BuildStream element.

Findings handed over by the OS coordinator from its graphics work (T069), to be met here:
- Smithay's bindings for libdisplay-info accept only versions below 0.4 and the base ships 0.4.0, so the DRM backend needs the feature off, newer bindings, or an older library as an element of ours (freedesktop-sdk's elements are not patched);
- a deliberate software path is needed for VMs, CI and agent desktops without a GPU (the stock demo compositor refuses a software EGL device; our headless proof draws with pixman);
- the OS side pins Smithay at 82b88fd (a fix to cursor buffers on real screens), ours is at 18f064c, so move ours;
- the image has no cursor theme, and libinput comes in only with the demo compositor for now.

## Done when

- [ ] The list, checked against the image, with each gap as a task for the right area.
- [ ] One output, a test scene and one client on a real screen, from an element; the software path proven in a VM.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T08:06Z assigned: kit coordinator
- 2026-12-17T22:07Z From the OS coordinator, for the kit coordinator. The owner, 2026-12-17, answering the order of the OS work (D167): "We also want to test the bare compositor, let's not forget about that.
  - The sooner that works, the sooner we can test our DE."
  - Where the OS side stands: Smithay's anvil runs accelerated on the lab desktop's real screen from our TEST image on the open-source driver (shared memory, OpenGL ES, Vulkan and wgpu clients, by dmabuf, at scale 1.5 too);
  - the same run on Nvidia's driver is next, the image is building.
  - The image side is ready to take the compositor as an element: os/elements/test/anvil.bst on branch base/graphics shows the pattern (a Rust workspace built as an element of the TEST image, started over SSH by a helper, software path in the VM test G1).
  - What the OS side needs from the kit side to put the compositor on the lab screen:
  - the smallest variant that drives one output, as source that builds with freedesktop-sdk's libraries only (note: its libdisplay-info is 0.4.0, which Smithay's bindings refuse; anvil is built without it), and how to start it.
  - The lab machine stays the OS coordinator's to run; I run the test and send back the logs and pictures
- 2026-12-18T05:45Z From the OS coordinator, for the session's units (memory layout on main since 03caf727, spec 32 section 2.2.1 and spec 24): the compositor, the shell and the portals belong in session.slice (CPUWeight 1000, never ended by oomd);
  - every app in its own scope named app-<something>.scope under app.slice (oomd ends the heaviest scope on swap or sustained pressure; each scope is limited to 4096 tasks);
  - helpers that can wait in background.slice (CPUWeight 30). logind is the only seat owner in the product image: seatd is in the TEST image only and will be removed from the product (T140).
  - Checked on the lab machine on 2026-12-18
- 2026-12-18T08:20Z From the OS coordinator, for starting the compositor on the lab machine: seatd is gone from the product image and logind is the only owner of seats and devices (T140, on main since 6707b4e4).
  - A compositor gets the screen and the input devices by running in a logind session on a virtual terminal.
  - The shape proven today on the lab machine with Nvidia's driver, with Smithay's example compositor (its libseat using the logind backend; picture at 60 frames a second, 11 input devices opened, pointer and keys delivered):
  - systemd-run --unit=NAME --collect -p PAMName=login -p TTYPath=/dev/tty7 -p StandardInput=tty-force -p TTYReset=yes -p TTYVHangup=yes -p TTYVTDisallocate=yes --setenv=XDG_SESSION_TYPE=wayland --setenv=XDG_SESSION_CLASS=user --setenv=LIBSEAT_BACKEND=logind PROGRAM,
  - after switching to that terminal (chvt 7);
  - logind then shows the session active, type wayland, class user, on seat0.
  - For the real session the same with User= set to the account and a PAM service of our own; the detail is in spec 24 section 12.10 and the test tool os/files/test-graphics/rouge-test-graphics.
  - A compositor that opens devices itself, without libseat or logind's TakeDevice, will be refused
- 2026-12-18T22:43Z From the OS coordinator, 2026-12-18:
  - the owner re-ordered the OS work (specs/os-plan.md on main):
  - 'the priority is to get to a point where the fundamental bricks are in place so that other parts can start to be built on top of it (running the DE on top our own OS, doing some mac hardware support integration on top of our images, and so on).'
  - This task is now on the critical path, with the OS side's T208 (a signed-in user's graphical session, one named user unit that is the compositor; contract to come as specs/34-session.md),
  - T209 (our OS in a VM with a screen on an Apple Silicon Mac) and T210 (a quick way to put a desktop build on a running machine, then the desktop as an image element).
  - Asked to be measured early: the renderer's 14 GB compile inside a BuildStream build on a 16 GB runner. Started by the kit coordinator the same hour, given to an agent.
- 2026-12-18T22:43Z started
- 2026-12-18T22:44Z assigned: image agent
- 2026-12-18T22:45Z From the OS coordinator, answers for this task. (a) T209's tool makes the VM's disk from the image-aarch64 artifact of any green base run on main, in minutes, no build;
  - a line will be written in T209's log when the VM starts by its command. (b) Until T210 defines the quick loop: a folder under the test user's own folder, started over SSH.
  - On the TEST image, /home/USER/user (and apps, config) are writable, executable and kept (btrfs, nosuid, nodev); the root of /home/USER is read-only by design;
  - /tmp and /var are in memory and gone at restart; /usr and /etc are read-only.
  - The folder exists only while the user is signed in. Run in the user's session environment (systemd-run --user as that user, as os/tests/flatpak-guest.py's as_user does), not from a bare root shell.
  - Until T208 lands the test compositor runs as root and its socket has to be opened to the user by hand (its runtime folder and socket); T208 removes that. (c) Node is not in the image.
  - A Node element is accepted as a dependency of kit's element if it comes from freedesktop-sdk's own elements, or else as an element of ours built from pinned source;
  - a prebuilt runtime bundled inside an element is not accepted. Whether freedesktop-sdk at our pin has a nodejs element is to be read through the junction.
  - Whether the product carries Node in the long run is the desktop's design question: its size and start-up cost to be measured. (d) Rootless Podman is brick 7 of the OS plan (T215): the desktop's terminal will open in a container, since the main system has no terminal.
- 2026-12-18T22:47Z Part 1 under way. Read freedesktop-sdk at our pin (26.08.6) through a local copy of its source: it has no Node element (only gyp-next);
  - glibc 2.44, gcc 16.2, Rust 1.100.0 (kit pins 1.99.1), Mesa 26.2.8 with llvmpipe and lavapipe on both architectures, wayland 1.26, xkbcommon 1.13.2, libinput 1.32, libseat 0.9.3, libdisplay-info 0.4.0.
  - The native module built on Fedora 44 links only libc, libm and libgcc_s (newest symbol GLIBC_2.43, below the image's 2.44) and loads Wayland, xkbcommon, EGL, Vulkan and fontconfig at run time.
  - Measuring Node 26.15's size and start time on a build machine.
- 2026-12-18T22:52Z Part 1 written: kit/docs/on-our-image.md on kit/t074 (8844d3e5).
  - Gaps found: no Node element in freedesktop-sdk at our pin (an element of ours from source is needed; Node 26.15's official binary is 153 MB, starts in 10 to 20 ms, 51 to 55 MB resident);
  - no cursor theme; Noto Sans and Noto CJK not in the image though freedesktop-sdk has them; libinput and libseat only in the TEST image (an element of ours can list them);
  - libdisplay-info 0.4.0 refused by Smithay's bindings.
  - Part 2 drafted, unpushed, for the kit coordinator: os/elements/kit/node-host.bst with its sources (kit's Cargo.lock as a cargo2 list, the renderer as git crates), a sampler of memory inside the sandbox, and a one-job aarch64 workflow that only restores the cache. bst resolves the element;
  - its source fetch is running on a build machine.
- 2026-12-18T22:57Z The session contract (the OS side's draft of specs/34-session.md, T208) read by the kit coordinator and agreed on its four points: one user unit rouge-compositor.service (BindsTo= and Before=graphical-session.target, Wants= and After=graphical-session-pre.target, Slice=session.slice, Type=notify);
  - ready means the socket exists, WAYLAND_DISPLAY is in the user manager's environment, then READY=1; the seat through libseat's logind backend, the session found by XDG_SESSION_ID, no seatd;
  - every other process of ours a user unit PartOf, After and WantedBy graphical-session.target in session.slice; XDG_CURRENT_DESKTOP=Rouge.
  - Asked for by the kit side: the unit takes WAYLAND_DISPLAY out of the manager's environment when it stops;
  - the contract does not require a shell unit (whether the shell is its own process is not decided);
  - Restart=on-failure with a start limit, to be proven by a test that kills the compositor (same logind session and seat afterwards, the target down and up again).
  - Names reserved: rouge-shell.service, helpers prefixed rouge-. Apps and a separate shell do not outlive a compositor crash today; clients that do are a later goal of the toolkit.
- 2026-12-18T23:06Z From the OS coordinator, for the compositor's design (part 4's plan), nothing decided: the owner asked for a full-resolution picture early in start-up;
  - the study is specs/35-early-picture.md, and its section 3, 'Driver to compositor', is what it asks of us: at start, read the connector's, CRTC's and plane's current state before changing anything;
  - if the mode is already the wanted one, make the first atomic commit without allowing a mode set; never show a black or empty buffer first;
  - the first frame holds the same start-up picture (same file, centered in physical pixels, unscaled, same background) so that the change of owner is invisible and the desktop can fade from it.
  - On Nvidia's driver the screen blanks for about 4 s when the driver loads, so there the compositor's first frame closes the gap and starting early matters.
- 2026-12-18T23:12Z The VM (the OS side's T209) is on main: os/tools/mac-vm.
  - This task's agent gets a VM of its own, not the OS side's: MAC_VM_DIR=build/mac-vm-kit of the main checkout and MAC_VM_SSH_PORT=2291 (its own disk, variable store, TPM state and key, about 5 GB under the project's build folder; agreed with the OS coordinator).
- 2026-12-18T23:26Z Part 2 checked as far as it can be without a runner: the draft element's sources fetch and stage on a build machine, and cargo resolves kit's workspace offline from them (the renderer's wgpu from the fork, all 473 packages).
  - On the way, freedesktop-sdk's pinned cargo2 source (plugins 2.5.0, unchanged in 2.6.0) failed twice on our fork:
  - it looks for git crates only among workspace members (the fork keeps its patched crates in vendor/, excluded), and it does not resolve workspace inheritance in a target's dev- and build-dependencies.
  - A local copy with both fixed (os/plugins/cargo2-tree, kind cargo2_tree) works;
  - unpushed, for the OS coordinator, with the element, its sources, the memory sampler and a one-job aarch64 measurement workflow.
  - Doc updated on kit/t074 (88915f57), with part 4's plan (the compositor's smallest variant and what each of spec 35's five hand-over asks needs in Smithay's DRM backend).
  - Part 3 next: the native module for aarch64 is built (146 s, 39.8 MB) and a payload staged (kit with node_modules, Node 26.15, the module; 369 MB).
  - Outside the repository's tracked files: build/t074 (about 1 GB: BuildStream cache, staged sources, payload).
- 2026-12-18T23:26Z Correction to the last entry: build/t074 was 4.2 GB;
  - the compile's target folder and the staged sources removed, it is now 1.6G (BuildStream cache with the fetched crates and fork, the payload, the module, Node's tarball).
- 2026-12-18T23:27Z Part 3 started: making my own VM (build/mac-vm-kit, SSH port 2291) from base run 50328970116's image-aarch64.
- 2026-12-18T23:27Z Parts 1, 2 and 4 reported (kit/docs/on-our-image.md on kit/t074). Part 3, the first run in the agent's own VM, started.
  - The five points for the base system (the measurement run and its draft element, the source plugin's two faults on our fork and the copied plugin's licence, the project root, Noto fonts and a cursor theme, a Node element) sent to the OS coordinator;
  - the drafts under os/ and the workflows stay unpushed until it answers. The copied plugin is LGPL: the owner's call (D122), not taken as it is.
- 2026-12-19T00:00Z Part 3, first run done: the canvas drew on our aarch64 TEST image (base run 50328970116) in my own VM (build/mac-vm-kit, 5.4 GB; make took 20 min, start 31 s), as user kit, as a client of anvil, software rendering.
  - Health from inside the VM: 162 entries from 37 files, every file loaded. By hand, for T208 to remove: user@1000.service started with systemctl (signin starts no session);
  - anvil's socket opened (chmod 711 /run/user/0, socket writable by all, WAYLAND_DISPLAY by full path); the environment set by hand;
  - the portal failed after 120 s ('graphical user session is inactive'). Numbers (single runs, 4 vCPUs, ~75 Hz output): first frame 1.8 to 3.0 s on the software painter (one 30 s outlier);
  - scrolling the 10,000-row table 36 fps software, 17 Vulkan/lavapipe, 12.5 OpenGL/llvmpipe; dragging a window over the blurred materials desktop 5 to 8 fps on every painter (blur drawn on lavapipe);
  - canvas 641 to 782 MB resident, anvil 147 to 163 MB. On screen: our fonts right; anvil's fallback cursor (no theme); anvil places the screen-sized window off-centre and adds its green title bar.
  - Warnings: Mesa's amdgpu-virtio probe errors (8 per start, harmless), a React missing-key warning from a prototype's WindowFrame (ours). Pictures under build/t074/shots.
  - Write-up: kit/docs/on-our-image.md section 5 on kit/t074 (9546a4e1), which also replaces the plugin copy with the cargo vendor staging step (copy deleted from the worktree).
  - VM stopped; anvil's socket change undone. Next: part 2's measurement branch as the OS coordinator agreed.
- 2026-12-19T00:03Z Part 2 reworked as the OS coordinator asked:
  - os/tools/stage-kit-sources runs 'cargo vendor --locked --versioned-dirs' on kit at the checked-out commit into gitignored os/build/kit-src (473 crates, 816 MB, 30 s on the build machine; the fork's vendor/ folder did not break it) with kit/ beside it and a cargo config pointing at ../vendor;
  - cargo metadata and cargo tree resolve offline from it alone (wgpu from the fork). The element takes that folder as a plain local source; bst show resolves it.
  - It now also records rustc and cargo versions, processors, max-jobs, the CARGO/RUST/flags environment, kit's release profile and any cargo config (build-settings.txt).
  - Pushed branch base/kit-element at e4b39292 (four new files only: the workflow, the element, the memory sampler, the script; os/project.conf untouched, no plugin copy, nothing saved to the cache).
  - Run 50415043560, waiting with os/tools/ci-wait.
- 2026-12-19T00:07Z Coordinator: looked at the first run's pictures from the VM's own screen (build/t074/shots): the canvas on our TEST image shows the Files prototype with 10,000 rows on the software painter and the materials desktop with its blurred window and menu bar on the Vulkan software driver;
  - our fonts, icons, corners and blur draw as on the Mac.
  - Seen: the test compositor's own green title bar above the window, the window wider than the 1280 by 800 screen (cut at the right), the compositor's fallback pointer.
  - This is brick 1 of specs/kit-plan.md reached in its hand-made form; what was done by hand is with the OS coordinator for T208.
  - The measurement branch base/kit-element (e4b39292, run 50415043560) announced to the OS coordinator.
- 2026-12-19T00:23Z Measurement run 50415043560 (base/kit-element at e4b39292) passed in 14.5 min: the element (framework's native module with the renderer) built inside BuildStream on ubuntu-24.04-arm (4 processors, 15.6 GiB, 3 GiB swap unused) in 573 s with 4 jobs;
  - the runner's lowest MemAvailable was 6.4 GiB, so the compile fit with about 9 GiB to spare (not the 14 GB seen on our build machine). The vendoring step took 19 s (473 crates, 839 MB, cargo 1.100.1).
  - The sandbox's own record (peak rustc, settings) was lost: the artifact checkout ran integration commands, which need sh ('Staged artifacts do not provide command sh');
  - now checked out with --deps none --no-integrate.
  - Moved the element to the OS side's cargo-vendor source on the same branch after merging main: sources are our repository at d58ef0b3 plus cargo-vendor (manifest kit/Cargo.toml, ref 81633bae...);
  - the staging script is deleted.
  - Locally: track 40 s, fetch 24 s; the staged tree has .cargo-home/config.toml and 473 crates (805 MB), and cargo metadata and cargo tree resolve offline from it (wgpu from the fork).
  - Pushed be75cce4, run 50417611676.
- 2026-12-19T00:44Z Second run 50417611676 (base/kit-element at be75cce4, element on the cargo-vendor source) passed in 20.1 min:
  - fetch of the element 59 s on the runner (cargo vendor of kit/Cargo.toml), compile 14.5 min (891 s for bst build, against 573 s in the first run; same flags, cause not known), runner's lowest MemAvailable 6.4 GiB of 15.6 again.
  - No misbehaviour of the plugin. The sandbox's own measurement files were again not read back: the checkout wrote to /src-relative 'out' inside the container instead of the runner's folder.
  - Fixed locally on base/kit-element (fb64ba06, checkout into /src/kit-out = os/kit-out), not pushed: a third run waits for the coordinator's word.
  - Doc updated on kit/t074 (727fc3f7 and after): 3.1 now says the vendoring step, then the cargo-vendor source; 3.4 has both runs.
- 2026-12-19T00:46Z The doc landed on main as 07182abf (kit/docs/on-our-image.md, docs only: no run).
  - Coordinator's decisions: no third measurement run now (the question it was for, whether the compile fits a hosted runner, is answered: about 9 GiB of 15.6);
  - the fix that captures the sandbox's record is pushed marked to build nothing and rides with the next real push to base/kit-element. The first run is repeated once the session work (T208) lands.
  - The missing-key warning from a prototype's WindowFrame is the desktop part's to fix.
- 2026-12-19T00:48Z Coordinator's follow-ups: (1) fb64ba06 (message already ends in [skip ci]) pushed to base/kit-element after checking no run was in progress; head is fb64ba06, it started no run.
  - (2) The modified plugin copy is deleted: absent from my worktree (os/plugins holds only file-owners) and from build/t074, where the unpacked upstream plugin packages I had read from were deleted too.
  - (3) build/t074 trimmed from 12.2 GB to 442 MB: deleted the local BuildStream cache (12 GB), the upstream plugin packages and the fetch logs;
  - kept the payload (369 MB), the native module (38 MB), the Node tarball (32 MB), the pictures, the measurement JSON, the helper scripts and the two runs' logs. build/mac-vm-kit left stopped (5.3 GB).
  - (4) os/tools/cargo2-ref exists on no branch (never pushed; deleted with the move); kit/docs/on-our-image.md still names it in 3.1, to drop at the next doc touch.
  - (5) The warning, exactly as the user journal printed it (two lines, React's format placeholders unfilled): 'Each child in a list should have a unique "key" prop.%s%s See https://react.dev/link/warning-keys for more information.' then 'Check the render method of `tiwi.view`.
  - It was passed a child from WindowFrame.' It came once per canvas start, at the first render, before I opened any entry, so it is the entry the canvas restores at start;
  - which entry that was I did not record, and the VM stays stopped, so it is not identified.
  - Candidates by use of WindowFrame: apps/prototypes/files/files.tsx (the last entry I had open, Files: 10,000 photos), messages.tsx, sidebar-fade. Not fixed. Standing by for T208.
- 2026-12-19T00:48Z The missing-key warning fixed on main (ce3705dd): the window frame's three lights were an array without keys. os/tools/cargo2-ref named in section 3.1 of the doc never existed on a branch: to drop at the next doc touch.
- 2026-12-19T01:29Z The OS coordinator: the session brick (T208) is on main (335b21cd); the image is not pullable yet (main's base run 50425448809 in progress, then its check on the lab desktop).
  - When it says green: repeat the first run under 'rouge-session start dev' with a drop-in for rouge-compositor.service, on the dev image (root SSH from a key on the ESP, an account dev signed in), and shrink the by-hand list in section 5 of the doc.
  - Asked of us and answered: XDG_CURRENT_DESKTOP=Rouge is the value our portal configuration keys on. What blocks first, told to it: Node in the image, then fonts, then a cursor theme.
- 2026-12-19T01:35Z The owner, 2026-12-18, to the kit coordinator: "Yeah let's build node from source. And make sure it's properly cached so that we don't pay the cache price every time."
  - Relayed to the OS coordinator, whose task it is (T231).
- 2026-12-19T02:26Z The OS coordinator: the session and the dev image are in main's base run 50425448809 (green, checked on a real machine).
  - The agent repeats the first run under 'rouge-session start dev' in its own VM, with the same payload as the first run so the numbers compare, and rewrites the by-hand list.
- 2026-12-19T02:26Z Repeat of the first run under the real session started: remaking my VM from main's base run 50425448809.
- 2026-12-19T02:45Z Second run, under the real session (main's base run 50425448809, my VM build/mac-vm-kit remade: 14 min, SSH in 22 s; same payload):
  - rouge-session start dev --software, then the canvas as dev with systemd-run -M dev@ --user, nothing set by hand:
  - the unit got WAYLAND_DISPLAY=wayland-1, XDG_RUNTIME_DIR=/run/user/1000, XDG_SESSION_TYPE=wayland, XDG_CURRENT_DESKTOP=Rouge, session id, seat, VT, bus and the folder's XDG_*_HOME.
  - Health: 162 entries from 37 files, every file loaded. Still by hand: --software in a VM, copying the payload, dragging anvil's misplaced window.
  - Portal: the frontend starts in about 60 ms (no more 120 s timeout); no backend: Settings and FileChooser fail at once with 'No such interface'.
  - Numbers (software / Vulkan-lavapipe / GL-llvmpipe): first frame 0.54 / 1.9 / 4.4 s; scroll 75 / 63 / 30 fps; materials drag 9 / 14.5 / 17 fps; canvas RSS 655 / 900 / 851 MB; anvil 152-160 MB.
  - About twice the first run's, but an A/B in the same VM at the same time with the first run's root anvil gave 62 fps on the software scroll, so the gain is host load at the time, not the session.
  - Compositor SIGKILLed: canvas exits at once with 'the display connection failed: Broken pipe', status 1, no reconnect; anvil back in 1.4 s, a new canvas starts fine.
  - Found: graphical-session.target stopped and reached again 2 ms later with no compositor running (portal and a11y bus stopped and not restarted);
  - after rouge-session stop the compositor unit ends 'failed' (anvil exits 143 on SIGTERM) and the dead wayland-1 socket and lock stay in /run/user/1000.
  - The React key warning comes 60 ms after opening 'Files: 10,000 photos' (apps/prototypes/files/files.canvas.tsx), not with the type specimen.
  - Doc section 5 rewritten on kit/t074 (84b4e768): the by-hand list as it is now, both runs' numbers, cargo2-ref mention dropped. VM stopped; anvil's socket change from the A/B undone.
  - Shots build/t074/shots/s2-*.
- 2026-12-19T02:51Z The second run's doc landed on main as 88555dd6 (read and scanned by the coordinator). Under the real session the canvas ran as a transient user unit with nothing set by hand;
  - three by-hand steps are left (--software in a VM, copying the payload, dragging the window under the example compositor). The six points the contract leaves open went to the base system's coordinator.
  - Next for this task: the framework as elements of the image (part 2), with the base system's T210; the compositor's first stage is T236.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
What the desktop needs from the image is listed in kit/docs/on-our-image.md, with each gap given to a task.
The compositor became an image element (T236, T240) and ran on a real screen in the lab. The framework became elements in T257.
The canvas ran under the real session on our image in a VM.
