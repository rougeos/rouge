# Patches we carry on Rune

Rune is the renderer behind `crates/backend-rune` (specs/13-app-framework.md, section 10). Its
source is never committed here. `kit/Cargo.toml` pins it by commit from our own fork,
`rougeos/rune`, branch `patched`: upstream at a chosen commit, plus one commit per patch below.
We make no requests to Rune's maintainers for now (D67).

This folder is the record of what each patch is for: one note per patch, and the file of a patch when it has one. `proposed/` holds patches that are written but not carried on the fork (how to build with one: "Building with a proposed patch" below): a Vulkan fix for the Linux VM (`wgpu-hal-vulkan-no-robust-buffer-access.patch`; spec 13, section 8.1), the fallback fonts' change as the port to a newer upstream needs it (`fallback-fonts-before-drawing-port.patch`; its note is below), what is scaled in a box with a fractional offset (`scaled-in-an-offset.patch`; its note is at the end), and two for emoji, meant for one pin: their size by their text's (`emoji-by-text-size.patch`) and a sharper filter (`emoji-sharper-downscale.patch`), both against `918b033e`, their notes at the end. And a sideways reveal that glides (`sideways-reveal-glides.patch`, against `eace46eb`; note at the end). And the end of a drag whose element has gone (`drag-out-ends-with-its-element-gone.patch`, against `eace46eb`; note at the end).

## Building with a proposed patch

A proposed patch is checked before it is carried: kit is built against the fork at its pin with
the patch applied, on the remote build machine (`docs/remote.md`), with nothing changed in
`Cargo.toml`. The lines below go in a `remote run BRANCH -- '...'` command, which runs from
`kit/`. They were first used for T444's held input and written down in T535.

```sh
set -e
R=$PWD/../build/rune-proposed
PIN=pin-2027-01-01a   # the tag of the commit kit/Cargo.toml pins (git tag --points-at REV)
[ -d $R/.git ] || git clone -q --depth 1 --branch $PIN https://github.com/rougeos/rune $R
git -C $R fetch -q --depth 1 origin tag $PIN
git -C $R checkout -q -f $PIN
git -C $R clean -fdq
git -C $R apply $PWD/patches/rune/proposed/NAME.patch
C=$PWD/../build/rune-proposed.toml
{ echo '[patch."https://github.com/rougeos/rune"]'
  for c in $(grep -oE '^rune[a-z-]* = \{ git' Cargo.toml | cut -d' ' -f1); do   # every one, or two copies meet
    echo "$c = { path = \"$R/crates/$c\" }"; done; } > $C
CARGO_BUILD_JOBS=6 cargo build -q --release -p kit-node-host --config $C > ../build/rune-proposed.log 2>&1 \
  || { grep -E "^error" -A 14 ../build/rune-proposed.log | head -120; exit 1; }
mkdir -p target/addon && cp target/release/libkit_node_host.so target/addon/kit_node_host.node.new \
  && mv -f target/addon/kit_node_host.node.new target/addon/kit_node_host.node
```

What to know:

- The list names every crate of the fork that kit depends on directly (each `rune…` line of a
  `Cargo.toml` under `kit/` with the fork's `git`). Leave one out and cargo builds two copies of
  the shared types and fails on mismatched types. The fork's other crates follow from these by
  their own paths. Check the list against kit's `Cargo.toml` files at your pin.
- Check out the tag the pin names, fetched at depth 1, then `checkout -f` and `clean -fdq`, so
  that a patch an earlier run applied in the same slot is gone. Find the tag with `git tag
  --points-at <rev>` in a clone of the fork.
- A run may get either slot, and a clone in one slot is not seen from the other: the `[ -d … ] ||`
  guard clones once in each.
- The config file goes to that one build with `--config FILE`. Never write it into
  `kit/.cargo/config.toml`: a later plain build in that slot would still use the patched fork.
- The tests load the native module from `target/addon`: copy it there after the build.
- A feature of ours that is off by default and needs the patch is named on the same build:
  `--features kit-backend-rune/NAME`.

## Moving to a newer upstream

Every two to four weeks (D215, 2026-12-21; it was at least once a week before upstream rewrote
its foundations), as a task on the board, and behind a gate: the port is made on a branch, and
the pin on `main` moves only when our full suites are green on it on both architectures and its
binary size, peak build memory, cold build time and pictures are measured, and, while upstream's
accessibility layer for macOS is young, what VoiceOver reads is compared by hand (step 5,
"VoiceOver"). Between moves,
upstream's history is read for security fixes that touch code we run, and those are picked onto
the current base. Each move comes with a dated reading of upstream's direction in
`kit/docs/renderer-upstream/`.

1. In a clone of the fork: fetch upstream, make a new branch `patched-YYYY-MM-DD` from the
   current patches, rebase it onto upstream's head, fix any patch that no longer applies, and
   push the new branch. No branch of the fork is force-pushed; the commits older pins name stay
   reachable under their `pin-` tags. Drop a patch upstream has made unnecessary, and say so in
   its note below.

   The current patches are `patched`'s first-parent line: since the move of 2026-12-21, `patched`
   holds the old line as a merge's second parent (step 8), so a `git rebase` of `patched` would
   also replay the old line's commits onto the new base. Take the first-parent commits only:

   ```sh
   git switch -c patched-YYYY-MM-DD <upstream's head>
   git cherry-pick $(git rev-list --reverse --first-parent --no-merges <Upstream base today>..origin/patched)
   ```
2. In `kit/Cargo.toml`: put the new tip's revision on the twelve lines that name the renderer,
   and run `cargo update -p rune`. The `rune` line lists the renderer's default features but
   `hunspell` (T257): compare it with `default` in the fork's `crates/rune/Cargo.toml` and add
   what is new.
3. Build, and run the full suites (unit tests, behaviour, snapshots, conformance) on Linux, then
   the canvas on macOS, before the pin lands on `main`. "What proves each patch" below names the
   check that fails when each patch is lost: read each of them in the run, and where a patch was
   reworked or dropped, its check is what says the behaviour survived. Changed pictures are
   sorted (noise within the tolerance, upstream's change, a break of ours) and listed before
   any reference moves.
   Build the Metal libraries, and check the first start on macOS (T465). The renderer's precompiled
   shaders are older than their sources since the port of 2026-12-21, so a first start after an
   update compiles them: 540 to 756 ms to the first frame on a hosted runner, 226 to 262 with
   libraries built again. The coordinator left them for the next move (2026-12-23), whose shaders
   they are then built from, as its last commit on the fork. T465 names the command, the check for
   stale libraries and the branch that holds both.
   What a key costs is measured too, on the old pin and the new one, one after the other on one
   machine: `tests/bench/key_cost.sh` types in a field beside nothing, 400 rows and 1,600 rows, and
   prints each phase of a key's frame. The renderer's commit walks every node that a key leaves as it
   was, so the cost grows with the window. On 2026-12-23, at `f17fb003` on a hosted arm64 runner: 0.6 ms
   beside nothing, 1.1 to 1.5 beside 400 rows, 2.5 to 2.9 beside 1,600. A port that no longer grows
   closes T297; macOS has not been measured, and is at the next port, by a macOS job.
4. The accessibility tree: `a11y.tree-unchanged` (conformance group `assistive`) compares what
   an assistive client reads over AT-SPI from the demo's basics tab with
   `tests/data/a11y/basics.txt` (one line an object: its AT-SPI role number, name, state bits
   and interfaces; the same on arm64 and x86_64). A difference is listed and sorted like a picture; the stored
   tree moves only after that (`KIT_A11Y_RECORD=1 bash tests/conformance/run.sh --only
   assistive`). For the accessibility filter's patch, also compare the `.assistive` REPORT lines
   of the same group, old pin against new: the patch is kept only while they show the cost it
   removes.

   The behaviour part `assistive` (`packages/components/test/assistive.py`) does the same over
   richer screens, with values and texts:
   - `tests/data/a11y/controls.txt`: the components test app, with a field holding text;
   - `tests/data/a11y/tables.txt`: a table sorted by a column.

   It also checks three things an assistive client does over AT-SPI: invoking a button's action,
   setting a slider's value, and hearing a focus move by Tab. Its trees are sorted and recorded
   through behaviour.sh, whose session is at scale 1 (`KIT_A11Y_RECORD=1 bash
   packages/components/test/behaviour.sh --only assistive`; at scale 2 the output cuts the windows
   off, and the check refuses it).
5. The macOS checks, which no Linux job can run:
   - **A flick through the system** (`17e0db91`, the own glide; T457): `scroll.mac-flick.glides`
     runs in the workflow's macOS job; read its line in the run. Where it says UNJUDGED there (the
     runner's session did not take the posted input), run it in the macOS test VM before the pin
     moves: build `crates/backend-rune/examples/mac_flick.rs` at the new pin (`cargo build
     --release -p kit-backend-rune --example mac_flick`), then `python3
     tests/conformance/mac_flick.py target/release/examples/mac_flick`; it must PASS. It is the
     only check of ours that lifts fingers in a real macOS window: the port of 2026-12-21 passed
     every other gate and stopped every flick on macOS.
   The rest by hand in the macOS test VM:
   - **Premultiplied surfaces** (`86aa4cdd`): the web view prototype (docs/web-view.md) on a
     page of translucent colour swatches; passes when each swatch matches the browser's own
     drawing of the page within one level in 255. Needs the GPU painter and the Embedded
     Framework's prebuilt binaries (`crates/web-cef/fetch.sh`); no script does it yet.
   - **Backdrop blur behind fading layers** (`backdrop-blur-behind-layers.patch`): `blur-layers`
     on the workflow's macOS job, on that runner's own GPU. The same check runs on Linux, on the
     GPU painter over the software driver. By hand, on a card: `node
     apps/prototypes/test/window-motion.mjs` with `RUNE_CPU_FIRST=off` passes its `blurred-*`
     checks; on the software painter they are known gaps.
   - **Metal libraries** (`5c1ddd2d`): a stale library is not drawn wrong, because the renderer
     compiles the WGSL at run time when a library's source hash is unknown (`rune-gpu`'s
     `metal/shader.rs`), so no picture can fail. What passes: the source hash of each shader
     the corners patch changes is in the libraries' tables (`builtin_table.rs`,
     `metal_table.rs`, `metallib_hash.rs`), after regenerating them as in the corners patch's
     note. Needs Xcode's Metal compiler on a Mac.
   - **Trackpad release from the events' own times** (`e1d0b2a4`): only a window on macOS
     stamps events with the system's time; headless and on Linux the two clocks are the same.
     The live comparison of docs/scrolling.md ("The same gestures posted through the system"),
     with the gesture tools as they were before commit `6c78c4d1` (`tests/bench/appkit/
     gplay.swift`, `gestures.py`, `tests/bench/scrollref`), while a busy frame queues the
     events; passes when the resting places match AppKit's as in that table. Synthetic input,
     in the VM only; no script runs it as one command yet.
   - **VoiceOver** (gate item since T042). The bridge to macOS's accessibility moved from
     AccessKit's adapter, at the old pin, to upstream's own (`rune-a11y/src/macos`, added
     2026-12-15). No Linux job reads it. It was last heard on 2026-12-15, in specs/02 section
     10.28, with the harness on branch `spike/macos-vm-tests`, folder `desktop/macos-vm-tests/`:
     - `dev/vo-seq.sh` drives VoiceOver from a list of steps and captures its caption panel after
       each one.
     - The steps for the framework's demo are the `react-basics`, `react-tasks` and `react-big`
       sequences of `dev/vo-spec-2.txt`.
     - `dev/ax-outside.sh` reads the tree from another process.

     The check runs the demo (`apps/demo`) under those three sequences at the old pin and at the
     new one, in the same VM session. It compares what VoiceOver says for these controls:
     - a tab, with its position ("Tasks, tab, 2 of 8" on 2026-12-15);
     - the plus button, and its activation;
     - the count that it changes;
     - the Name field, with typing into it;
     - a task's checkbox, activated through VoiceOver (on 2026-12-15 that did not toggle it);
     - rows 1, 20, 40 and 60 of the 10,000-row list.

     The demo has no slider today.

     It passes when every caption at the new pin says at least what the old pin's says. A
     caption that says less is a regression of the move and goes to the owner. It is not fixed
     on the fork without the owner's word.
6. A reading of upstream's direction, written to `kit/docs/renderer-upstream/YYYY-MM-DD.md`
   (the first: `2026-12-21.md`). The owner, 2026-12-21: "Let's also be critical of what they've
   changed. If it goes in directions that conflict with the project, we might decide to fork at
   some point." It says what the range did (by commits, files and the people who wrote them),
   what it changed in what we use, its licences, its security posture, what a fork would cost,
   and a verdict, with commit ids for each claim, and ends with D215's tripwires: whether the
   range crossed each. The owner expects a fork of our own at some point (2026-12-24, D215), so
   it also says what following cost this time, and what we would do differently in the renderer
   if it were ours alone.
7. Update "Upstream base today" below.
8. When the pin lands on `main`, `patched` follows the new line without a force-push, by a merge
   that keeps the new line's tree, and the pinned commit gets its tag:

   ```sh
   git switch -c move origin/patched-YYYY-MM-DD       # the commit kit pins
   git merge -s ours --no-edit origin/patched          # parents: the new line, then the old one
   git diff --stat <the pinned commit> HEAD            # must print nothing
   git push origin HEAD:patched                        # a fast-forward
   git tag pin-YYYY-MM-DDx <the pinned commit> && git push origin pin-YYYY-MM-DDx
   ```

   So `patched` keeps meaning what kit pins, a fix between moves is still a commit on `patched`
   and a `pin-` tag, and the old line stays reachable from the merge and by its tags.
9. At once after any landing that moves the pin, a fix between moves included, start a kit run on
   `main`: `gh workflow run kit.yml --ref main`. Other branches take the compiled renderer only
   from `main`, so until that run has kept it, each of them builds it from nothing.
10. In the commit that moves the pin, a fix between moves included, read the fork's `LICENSE`, its
    `THIRD_PARTY_NOTICES.md` and the crates' own notice files at the new commit, and move the commit
    on every `source` and `part` line of `os/files/license-texts/index`, changing what changed. The
    check of the list of notices and the image's build both stop until it is done (T1738).

Upstream base today: `3df7625150d05d5b8a1f9b7b5abf056893e9d7f5` (upstream's head on 2026-12-21; the
fork's branch `patched-2026-12-21`). The base before it was `2276b3dec29c5a7b4e03c38ee813e25e446d3348`.

### The move of 2026-12-21 (T042)

The port is 47 commits on upstream's head, 2,561 commits past the old base.
- **Ported:** every patch the table below proves, each as its own commit. Where upstream's
  crates split or its code moved, a `Port:` commit carries the adjustment.
- **Taken from upstream instead:** a pan's glide now runs through upstream's own fling code (part
  of `65f15ce8`).
- **Dropped:**
  - the accessibility filter pair (`d68e238b`, `bb1be371`): upstream replaced AccessKit with its
    own layer, so the crate it patched is no longer built;
  - the caret hung from the baseline (`fe37b7e2`, ported, then dropped as nothing uses it,
    `0c1d5b3e`);
  - the platform's glide (`78297903`), the release gain (`6b310427`) and the selection as tall as
    the caret (`30d8d9a9`): unused.
- **Held:**
  - the Metal libraries (`5c1ddd2d`): they cannot be regenerated without Xcode's Metal compiler,
    and a stale library is compiled at run time, so nothing draws wrong;
  - the backdrop blur through fading layers on the GPU (`752c5e70`): parked, and written anew in
    T1123 (`backdrop-blur-behind-layers.patch`; its note is below).
- **Added at the move:** taken from `patched` while the port was in flight (T343): `abdd0afa`, the
  spell dictionaries' `accepted_in`, `9f58fe70` and `525c3242`, the spelling corrector for typed words; and `ceb4dedd`, a fallback
  font loaded before drawing (T356).
- **Written at the move:** `8f5f1541`, an instant scroll to the end that commits the rows its
  passes mount at once (the desktop's first frame, D70).
- **Added at the move, from `patched`:** `1ae1efae`, a finger or continuous Wayland scroll in
  surface points, one for one (T369). At the port the factor lives in upstream's own Wayland code
  (`rune-window`'s `unix/wayland/seat/axis.rs`) and in the layer-shell machine (`rune-host`).

What draws a window at the port, read from its source:
- Under the shipped setting (`CpuFirst::Auto`), a machine whose only GPU is a software one
  (lavapipe) keeps a window on the CPU painter. The window moves to that GPU only when a frame
  needs it for something the CPU painter cannot degrade: an element shader, a layer mask, an
  effect (with a compositor installed), an outline glyph it cannot draw, a native surface, Slug
  text, or a window without sRGB blending. This is `rune-cpu-boot`'s `needs_gpu_cause` and the
  software arm of `rune-host`'s `window/cpu_first.rs`.
- Our backend asks for none of these. Its one effect slot is a scene's, and on a software GPU a
  scene is built plain, so that it never moves the window (`crates/backend-rune/src/scene.rs`).
- So an app of ours cannot reach the software GPU by itself today. The GPU path a check runs is
  the forced one (`RUNE_CPU_FIRST=off`): `drawn-on.gpu`, and `gpu-pictures`, which compares three
  screens drawn by lavapipe with the CPU painter's. At the port the largest difference was 1 of 255.
- Seen on the remote machine (the workflow's container): `edgeFade` and the components' test app
  stay on `cpu` under the shipped setting through three appearance changes.

## What we use of the renderer beyond its app interface

A move checks these too: each is used directly, not through `rune`'s app interface, so a change
upstream reaches us without a type error in an app.

- **`rune-dbus`, the session bus client** (T486; `crates/backend-rune/src/bus.rs`, the only file
  that uses it, Linux only): `Connection::session_timeout`, `request_name` with
  `fdo::REQUEST_NAME_DO_NOT_QUEUE`, `release_name`, `serve_at` with the `Interface` trait
  (`call`, `expected_method_signature`, `introspect_methods`) and its `CallContext::sender`,
  `MethodError::custom` for a refusal, `CallContext::defer` and `Reply::send` for an open
  judged off the serving thread (our patch, `dbus-deferred-reply.patch`), `call` (GetNameOwner, GetConnectionCredentials with its
  `ProcessFD` as `Value::Fd`, and the three calls a second start forwards), `pump_incoming` with
  `poll_until`, `PollSource` and `Wakeup` on a thread of ours, `Value` and `VarDict`,
  `Decoder::remaining` (a body's size before it is decoded), `Header::destination`,
  `Connection::unique_name`, and `StartUnit` on the user manager as one more `call`. What a move
  must keep: a method call is handled on the thread that pumps the connection, before anything
  else sees it, and an error returned there is the reply, unless the handler deferred it, and then
  only the deferred reply is sent, once, `Failed` when it is dropped unsent; descriptors are passed
  (`ProcessFD`); a call's body can be measured before it is decoded. What it does not give: a bound below the
  protocol's 128 MiB on a message it reads, which a call is read whole to before it is
  dispatched (proposals/app-lifetime.md, section 4, "What these checks cannot enforce", item 5).
  The checks: `launches` (behaviour, shard 2) and kit-core's `launch` unit tests. We do not use
  the renderer's own single instance (`rune-shell`'s `single_instance`).

## What proves each patch

Upstream moves fast, and a change of theirs can undo one of ours without a conflict. So each
patch has a check of ours that fails when the behaviour it gives us is gone. The owner,
2026-12-21: "We need to make sure we have a strong anti-regression test suite for our changes
by the way, as they may break some of them as they make changes." Made in T042 on the base
above, before the first rebase, so that this table judges it.

How it was proven, in order of preference:

- **Revert**: the patch was taken off the pinned fork (`git revert` on `patched`, or a part of
  it edited out), or kit's one use of it was removed, and the full suites were run on the
  workflow (arm64) or the named groups on the remote machine. The check is the one that failed.
  Batches A, B, D and G ran on the workflow (runs 50782851073, 50782799180, 50788566341 and
  50789520412); C and F on the remote machine. The probe branches (`kit/t042-probe-*`) were deleted
  once this landed.
- **Build**: kit uses an interface the patch adds, so without it kit does not compile. That is
  a regression signal too, the loudest one.
- **Argued**: no Linux job can see it; the macOS check is a step of every rebase (step 5 above).

Two things to know when reading a probe:

- The picture suite (`snapshots.sh`) stops at its first failing script. A probe that breaks an
  early picture check hides every later one: batch A's gradients hid `blur.mjs` and
  `window-edge.mjs`, which batch F then ran alone. A short list of failures is not a full one.
- Several patches can stand behind one check. Each row names what failed with that patch away;
  where batches overlapped, only the failures the other batches did not already explain.

| Patch (fork commit) | What it gives us | The check that fails without it | How we know |
| --- | --- | --- | --- |
| Event loop off the main thread (`a1be6a52`) | the single-context variant (one process, one runtime) | conformance group `single`: `single-context` (in no run until T042: the group was left out of the defaults) | revert, A: the renderer refuses `any_thread` |
| Tunable scrolling physics, glide helpers, native list preset (`1a2b6c35`, `c10f12dc`, `6e3aa6d1`) | a trackpad list that scrolls as a native macOS list | conformance `scroll-replay`, `mac-list`: `scroll.replay.*`, `scroll.mac-list.flick.*`, `.pull.*`, `.return.*`, `.into-top`, `.drawn`, `scroll.launch.default`, `scroll.lift.stays`, `pan.free` | revert (the preset back to the renderer's), C: 38 of 103 fail; each of the preset's parts alone (cubic glide, rubber length, release average, the 20,000 pt/s limit) fails `scroll.mac-list.*` |
| Release velocity from the events' own times (`e1d0b2a4`) | a flick's glide length right when events queue behind a frame | none on Linux: only a macOS window stamps events with the system's time | argued; macOS step 5 |
| A gesture across the only scrollable axis moves nothing (`d210d68b`) | a diagonal swipe over a list does not drift it sideways | conformance `pan-both`: `pan.list-diagonal.locked`, `.free` | revert, C |
| The platform's glide with the renderer's own edges (`78297903`) | nothing: it let macOS's own momentum events move a view, with the renderer's stretch at its ends; kit never turns it on, and drops those events itself in its macOS host (`platform.rs`, `os_momentum`), as `scroll_trace` does in the replay | none. That macOS's momentum is ignored is kit's own code, held on macOS by the live comparison of step 5 | unused; probe D: builds, and the full run passes, with it reverted (with the two below). Dropped at the next rebase |
| Superellipse corners (`2743f23a`, `7d2a0b9a`) | the look's continuous corners | pictures: `checks.button--button` (ring uneven, 1.97 / 1.7) | revert, B (the suite stopped there; the corner scripts after it did not run) |
| Metal libraries for the corners (`5c1ddd2d`) | precompiled shaders on macOS's GPU | none: a stale library is compiled from WGSL at run time, so nothing draws wrong | held: decided by a start-time measurement at the gate. (a) Without the regenerated libraries the picture is the same and only the start is slower: each built-in shader is found in a library by the hash of its WGSL source, and a source that changed never matches, so it is compiled at run time by the same translator the libraries come from. (b) Our patches change the WGSL of the uber and core libraries (the corners' `clip.wgsl`) and of the native surface's video shader. If that run-time compile costs under about 100 ms at start on the Mac, the libraries are dropped as a patch, "compiled at run time, by choice"; if more, a tool that regenerates them is written then |
| Premultiplied surfaces (`86aa4cdd`) | the web view's translucent pixels not darkened twice | none on Linux (no surface producer, GPU only) | argued; macOS step 5 |
| Caret blink cycle and its share of the line (`58feeadb`) | macOS's blink with stepped fades | behaviour `caret`: `caret.follows-cycle`, `caret.fades` | revert of kit's use, B |
| Overlay scroll bar setters (`6534f078`) | the macOS overlay scroller: overlay, strip, edge, widening, groove | conformance `scroll-bar`: `scroll-bar.pointer-alone-shows-nothing`, `.place-near-top`, `.place-mid`, `.widens-under-pointer`, `.horizontal`, `.corner.mat-bar-scroller` | revert of kit's use, C |
| Scroll bar holds, track page, whole points (`1c2be860`) | the bar's timing after a glide and a pointer, a page per track press | `scroll-bar.fades-after-pointer-leaves`, `.track-click`, `.holds-from-lift`, `.place-near-top`, `.shrinks-past-an-end.*` | revert of kit's use, C |
| Scroll bar shrinks past the ends (`fd7c1945`) | the knob shortens as a list stretches | `scroll-bar.shrinks-past-an-end.bar-long.*`, `.bar-short.*` | revert of kit's use, C |
| Scroll bar track ends (`84843923`) | the track leaves room for a header and a corner | `scroll-bar.inset.bar-round`, `.inset.bar-under`, `.corner.*`; prototypes `messages.thread-bar-*`, `list.bar-*-with-*-row` | revert of kit's use, C |
| Presence opt-in (`a95c6675`) | elements without a transition appear and leave at once | conformance `first-frame`: `first-frame.entries` (all 193 entries), `.popover`, `.menu-under-pointer`; behaviour `settled.*` (menus, selects, dialogs, tooltips, the menu bar, the sidebar, the files list) and `landed.sidebar.collapses` | revert of kit's use, C |
| A row that leaves at once gives its space back (`5ebad690`) | lists and sidebars that close their gap at once | behaviour `lists`: `lists.*.remove*`, `lists.*.add-mid*`; `settled.files.search-typing*`, `settled.sidebar.collapses`, `landed.files.search-filters`, `landed.sidebar.collapses`; most likely also the Tasks app's `choice.open-question-shown` (a press landed on the row above) | revert, A (B, which shares `65f15ce8`, has none of these) |
| Always bounce (`97a83b24`) | a list that fits still stretches under a pull | conformance `scroll-bar`: `bounce.always`, `bounce.always.lists` | revert of kit's use, C |
| Release gain (`6b310427`) | nothing: 1.0 in every preset; only `scroll_trace`'s environment variable set it | none | unused; probe D. Dropped at the next rebase |
| Space held reports a press (`247f801a`) | a control drawn pressed while Space is held | behaviour: `checkbox.`, `radios-b.`, `switch.space-held-shows-press`, `joined.sep.*.space-held-0` | revert, A |
| Keep the end in view (`8816a847`) | a conversation stays at its newest message as it grows | prototypes: `messages.end-in-view-as-field-grows`, `-as-window-resizes` | revert of kit's use, B |
| Focus loss keeps the pointer's place (`e9b38704`) | scrolling an inactive window lands under the pointer | behaviour `blur`: `blur.scroll-inactive-window`, `blur.scroll-after-refocus-without-moving` | revert, A |
| Caret hung from the baseline (`fe37b7e2`) | nothing by default: since T207 the caret is the line box, and `--caret-extent: font`, the one way to reach it, is set by nothing | none | revert of kit's use, A: every caret check passes. Dropped at the next rebase, with the core's `font` value |
| Accessibility filter in one walk (`d68e238b`, `bb1be371`) | about 3 to 8 ms less on a first visit with an assistive client reading (T088) | none can see it: the renderer never sets AccessKit's hidden flag (only vendored tests do), so the patched and published filters agree on every tree of ours. The tree is guarded by `a11y.tree-unchanged` (conformance `assistive`) | argued; speed only. Kept at a rebase only if the `.assistive` REPORT lines still show the cost (step 4). **Dropped at the port** (`patched-2026-12-21`): upstream's own accessibility layer replaced AccessKit, so the crate it patches is no longer built. An assistive client reading adds, to a first visit at the port (run 50813559230, the same run's visit with it off): arm64 Bar +2.2 ms, BarInsets +1.0, BounceLists -0.3; x86_64 +1.5, +1.9, +1.5. At the old pin with the pair it added arm64 4.9, 9.0, 3.5 and x86_64 3.9, 7.1, 2.9 ms. These are single runs on hosted runners, so each number carries a few ms of noise. |
| CPU painter draws a layer's blur (`e969bf63`) | element blur and a backdrop blur inside a layer on the software painter | pictures: `blur.self.4`, `.8`, `.20`, `.30`, `blur.cases.layer` | revert, F |
| Free pan (`5132c7ee`) | a two-way view pans on both axes at once | conformance `pan-both`, `scroll-bar`: `pan.free-curve`, `pan.free-curve-flick`, `pan.live.free`, `pan.margin-diagonal`; behaviour `canvas-pan` | revert of kit's use, C |
| CPU painter keeps a backdrop blur (`4ea55727`) | an unchanged blur not redrawn | prototypes: `blur-keep.cheaper` | revert, B |
| Edge fade that grows with the scroll (`94b58ee9`) | the scroll fade's length | behaviour `fade`: `fade.fits`, `.horizontal`, `.inset.*`, `.length.*` | revert of kit's use, B |
| Gradient toward a corner (`f3484354`) | `to bottom right` as CSS draws it | pictures: `gradients.*.grad-wide-to-*` | revert of kit's use, A |
| Crisp shadow on continuous corners (`da7da3d4`) | an even outline round a window's corner | pictures: `window-edge.s1`, `.s2`, `.s3`, light and dark `.outline` | revert, F |
| CPU painter reports presentation (`950b7f0a`) | `present` answers once the compositor has shown the frame | behaviour `patches`: `patches.present-confirmed` (written in T042) | revert, A |
| Selection as tall as the caret (`30d8d9a9`) | nothing: kit never sets `selection_follows` | none | unused; probe D. Dropped at the next rebase |
| Backdrop blur behind fading layers, GPU (`backdrop-blur-behind-layers.patch`; `752c5e70` before the move) | a window's chrome keeps its blur while it opens and closes | behaviour `blur-layers`, on Linux (the GPU painter over the software driver) and on the macOS job | the pin without it: `blur-layers.*` but `.painter` and `.rest`, and `window-motion.blurred-*` with `RUNE_CPU_FIRST=off` |
| Free panning at the edges (`ecae9f02`) | a two-way view stretches at its edges and glides on | conformance `pan-both`: `pan.edge.*`, `pan.corner.*`, `pan.fits.wide`, `scroll.same.drag-past-top`, `.edge-pull`, `.edge-reverse`, `.regrab-bounce` | revert, B (with `65f15ce8`; these are the failures A did not have) |
| A layer surface or nothing (`ec0203aa`) | a desktop piece is never shown as an ordinary window | behaviour `patches`: `patches.layer-only` (written in T042; needs our compositor, so it runs on `main` and with `[painter]`). `shell.unavailable-exits-69` does not see it: with no display at all, the fallback fails too | revert of kit's use, G: the background stays up as a window ("still running after 30 s", its first frame drawn) |
| A view tree painted off screen on the CPU (`e997ebc3`) | the canvas's snapshots and the picture suites | every picture check | build (`picture.rs`) |
| A scope for a windowless runtime (`51400f37`) | pictures that leave the process's headless state alone | none: kit uses none of the services that read that state | build only (`picture.rs`) |
| Selection over several lines as one shape (`64c5dbfc`) | a text view's selection as AppKit draws it | behaviour: `selection-shape.*` | revert of kit's use, B |
| The window's Wayland toplevel (`65c4b770`) | the window shape protocol's handle | behaviour `shape` (with our compositor) | build (`shape.rs`) |
| One scroll path; when a lift glides (`65f15ce8`) | a locked and a free view scroll alike; a lift after a stop does not glide | conformance: `scroll.same.*`, `pan.fits.small`, `pan.fits.small-flick`, `scroll.lift.stays` | revert, A; its minimum lift speed alone fails `scroll.lift.stays` (C) |
| Presence blur by the node's size (`3c837460`) | the blur fade of animated numbers and cross-fades | behaviour: `animated-number.blur.entering`, `.leaving`, `cross-fade.blur.*`, `blur-fade.in`, `.out` | revert of kit's use, A; its rule for content that travels alone fails `animated-number.blur.*` (B) |

Patches added after this base, with the checks their authors named (not reverted in T042):

| Patch (fork commit) | The check | Named by |
| --- | --- | --- |
| A soft clip's inset and bands, a clamp that fades its last line (`c1e61dbb`) | behaviour `edge-fade` (`ef.*`), `truncate-fade` (`tf.*.clamp`) | T315 |
| A lift past an end carries its own share of the speed; only while pulling away (`7a0aeb0b`, `d4eb1a3f`) | conformance `mac-list`: `scroll.edge.lifts` (seen to fail without it). At the port (`patched-2026-12-21`): `d3c6b3cc`, `43560130` | T331 |
| A presence blur can trail the opacity (`fa381538`) | behaviour: `animated-number.trail`, `cross-fade.blur.trail`; `blur-fade.in`, `.out` for the default | T283 |
| Spelling: whether loaded dictionaries accept a list of words (`87c72d6d`) | behaviour `autocorrect` (`autocorrect.*.corrects`: the rule corrects only with the dictionary's answer); at the port it is `abdd0afa`, applied clean | T343 |
| Text editing: a spelling corrector for typed words, Backspace gives the word back (`6e15acfd`) | behaviour `autocorrect` (`autocorrect.*`), seen to fail before the pin carried it; at the port it is `9f58fe70`, applied clean | T343 |
| Text editing: the corrector forgets with its field, an undone correction is not made again (`4aa22e07`) | behaviour `autocorrect.input-undo.not-again-after-undo`, seen to fail before the pin carried it; at the port it is `525c3242`, applied clean | T343 |
| Fallback fonts loaded before drawing (`922c13dc`) | behaviour `fallback-fonts.first-frame` (51 of 60 starts failed without it, 0 of 60 with it); at the port it is `ceb4dedd`, from the patch written for the split crates | T356 |
| An instant scroll to the end commits the rows its passes mount at once (`8f5f1541`, written at the port: upstream's head animated them) | conformance `first-frame.entries`, the entry "Desktop: menus in the window and a taskbar (compare)": seen to fail without it at the port (every run of 4 to 8 tries, both architectures in the workflow), and to pass 4 of 4 with it (remote run 20261221-172546-a8ed) | T042 |
| A finger scroll in surface points, one for one (at today's pin the tag `pin-2026-12-22a`, `8a60ba7f`; at the port `1ae1efae`, the same constant set to one in `rune-window`'s Wayland seat and in `rune-host`'s layer-shell machine): a finger or continuous Wayland scroll moves a view by the points the compositor sent, and the compositor decides how far a finger's travel scrolls (D200). Upstream multiplied it by 12 (a browser's wheel units), about 126 points per millimeter of finger travel on a laptop's trackpad | behaviour `scroll-points`: `scroll.points.1x.finger`, `scroll.points.2x.finger` (12 times the points sent without it); revert: the check failed at the pin before it; at the port, the same factor of 12 was read in both places before `1ae1efae` | T369 |
| A Wayland scroll at the compositor's time for it (`d86d455f`, tag `pin-2026-12-22c`): a flick's glide the same however late a Wayland app reads its movements | behaviour `flick`: `flick.*.paced-travel`, `.frames`, `.burst`; revert: at the pin before it the part failed, its travels changing from run to run (972 to 4747 points for one flick), and with it every reading of each stroke was within 0.1 point of the others (remote machine) | T404 |
| A floating configure of a size the window has since left (`de03c1af`, tag `pin-2026-12-22d`): two sizes asked back to back end at the second, not at the compositor's late answer to the first; a size left more than a second ago is no longer set aside | behaviour `window-size`: `window-size.sway.grow-after-shrink` (5 rounds of a shrink and a grow on the renderer's socket); `later-size` for the bound. It gives the agent canvas's fit of a stage (two fits in a row) and any app's own resize under sway. Revert: at the pin before it, 4 and 5 of 5 rounds ended at the shrink under sway (remote machine, three runs); with the patch 5 of 5 grow. The one-second bound is argued: `later-size` passes with and without it, because sway answers every size (which clears the list) and our compositor sends no later configure of that size that a check can ask for | T410 |
| Two fingers resting on a Wayland touchpad stop a glide (`28df50bc`, tag `pin-2026-12-22f`): a two-finger hold of the pointer-gestures protocol is a touchpad scroll's start with no movement, its end that scroll cancelled, so it reaches the trackpad's catch as a macOS may-begin does | behaviour `hold` (under our compositor): `hold.edge.held`, `hold.two.stops-at-once`, `hold.two.stays`, `hold.one.glides-on`. Revert: at the pin before it 4 of 6 failed (a glide ran on about 340 points after the hold, a return went home under resting fingers); with the patch 6 of 6, four runs in a row (remote machine) | T449 |
| A scroll physics keeps its own glide where the host would take the platform's momentum (`own-glide.patch`, `17e0db91`, tag `pin-2026-12-22h`): on macOS a flick glides on our physics after the lift | `scroll.mac-flick.glides` (`tests/conformance/mac_flick.py`, in the macOS job): a flick posted through the system with its momentum after the lift must go on by our glide's distance for the launch the window measured from the events it took (v0 T / 4, within 5%), with every momentum event dropped. Revert: at pin-2026-12-22f the list stops at the fingers' 240 pt (glide 0, with the window drawing throughout); with the patch it glides as the formula says, within 4 pt, in the macOS test VM (50 in a row) and on GitHub's macOS runner (run 51040061776; with kit's own glide off, run 51041944181 FAILs with glide 0). Kit's use (`with_own_glide` in `platform.rs`) is the same patch's other half: without it the check fails the same way | T457 |
| The script fallback asks for sans-serif (`32f51fd9`, tag `pin-2026-12-22e`): each script drawn in the image's own face for it, at the weight asked | behaviour `image-fonts`: `image-fonts.page.ar`, `.he`, `.th`, `.hi` and `image-fonts.first.*` (DejaVu Sans, FreeSerif, FreeSans without it); revert, on the remote machine with the image's fonts: the same probe at the pin without the patch (T371's log) | T371 |
| A pill's longer, smoother end (`cb0f6aa1`, tag `pin-2026-12-22i`): `El::pill_end(run, exponent)`, drawn by every copy of the corner's distance | pictures: `pill-ends.*` (`packages/components/test/pill-ends.mjs`): the bar's pills' column heights along their ends against the exact end, within 0.3 pt of it where today's end is 1 to 2 pt away; the liquid scene's pill against the element's within a device pixel. Build: kit uses `El::pill_end` | T347 |
| One corner radius for every selection highlight (`9944ebd3`, tag `pin-2026-12-22g`): kit sets it to 0, square highlights in fields and in selectable text | behaviour `caret`: `selection-shape.*` (every corner of a selection within one line, over several lines and of two shapes that do not meet over 90% the highlight); revert: at main's pin before it every case failed on its corners alone, 16 of 16 at scale 1 and at scale 2 (remote run 20261222-091241-ab86) | T207 |
| Discrete input held in order while the app has an answer outstanding (`af8e03d0`, tag `pin-2026-12-22j`; `input-hold.patch`): a click or a key right after another waits for the app's answer to the first, on Linux | behaviour `back-to-back` (`pointer-burst`, `pointer-slow-app`, `keys-slow-app`: 15 of 15 lost without it, 0 with it), `held-typing`, `held-drag`, `held-scroll`, `held-bar`; `held-typing.held-wait-sleeps` seen to fail with a deadline made to spin (remote run 20261222-111405-456e) | T444 |
| A gesture's own motion under Reduce Motion (`glide-under-reduced-motion.patch`, `0642cfaf`, tag `pin-2026-12-22l`): with kit's switch set, a flick glides, stretches, returns and settles onto a snap point as without the setting; what code starts still jumps | behaviour `flick`: `flick.*.reduced-motion` (seen to fail without it: 370, 405 and 244 points against 4,570, 3,178 and 843), `flick.code-scroll.jumps`; conformance `mac-list`: `scroll.reduced.snap-flick-glides`, `scroll.reduced.code-snap-jumps`; macOS `scroll.mac-flick.glides-reduced-motion` | T469 |
| A window's and a popup's Wayland surface for the host (`wayland-surface.patch`, `86dca895`, in the pin from `03710ffd`, tag `pin-2026-12-22m`): two accessors that change no behaviour, so that a protocol of the compositor's can be asked for a surface | none on `main` yet: the material's and the popup surfaces' checks land with their code, which does not compile without it | T530, T535 |
| The host owns a window's opaque region (`host-opaque-region.patch`, `b6b84cf9`, in the pin from `03710ffd`, tag `pin-2026-12-23a`): `rune::wayland_host_owns_opaque_region(true)`, for a window opened transparent, makes the window leave its `wl_surface` opaque region as the host set it, at configures, resizes and corner-radius changes; unset, nothing changes | material `material.divided.scale-*.opaque` and `occludes` after an activation (an idle window keeps occluding), with the backend no longer setting the region again after every frame | T530 |
| A popup's handlers reach its parent window's state while it is lent (`popup-parent-state.patch`, `659b9ffb`, in the pin from `03710ffd`): elements built for the window run in a popup's runtime | none on `main` yet: behaviour `overlay-surfaces` (`os.surface.keys`, `hover`, `press`) lands with the popup path; without the patch every handler in a popup panics on a state mismatch | T535 |
| A popup is painted on the CPU where the host has no live GPU (`popup-cpu-frames.patch`, `e28fbfcf`, in the pin from `03710ffd`): a popup opens under the CPU painter, which the checks run on; with a GPU nothing changes | none on `main` yet: behaviour `overlay-surfaces` on the CPU painter (`os.surface.bound`) lands with the popup path | T535 |
| A popup opened at the size its content lays out to (`popup-fitted-open.patch`, `03710ffd`, tag `pin-2026-12-22m`): `PopupHost::open_fitted`, no measuring copy and no frame spent on it. If `open()` gives another id than the one it predicted, the popup opens without the laid-out runtime; the caller sets its content as after `open()`. | none on `main` yet: behaviour `overlay-surfaces` (`os.surface.steps`: opened within a few ms of the view) lands with the popup path | T535 |
| A method call on the bus answered later (`dbus-deferred-reply.patch`, `c1ac1d45`, tag `pin-2026-12-23b`): `CallContext::defer` and `Reply::send`, a reply dropped unsent answered `Failed` | behaviour `launches`, part `serving`: `launches.serving.slow-open-activate`, `.second-slow-open-busy`, `.busy-sent-again`, `.deferred-at-closing`, `.deferred-panic`, `.deferred-early`; `launches.from-bus.slow-first-open-then-activate`. Without the patch kit does not build (`bus.rs`) | T584 |
| A window's first present held until the app releases it (`first-present-hold.patch`, `f5cda955`, `0a1cf38f`, tag `pin-2026-12-23c`): `App::hold_first_present(bound)` and `AppHandle::release_first_present`, a held window's frames skipped and its motion run once released | behaviour `first-content` (`first-content.*`), macOS `os.mac.first-content.first-shown-holds-content`; its motion after the release: parts `main`, `fade`, `table-columns`, `lists`, `prototypes`. Without the patch kit does not build (`first_content.rs`) | T590 |
| The caret's line stays in view as its field gets shorter (`caret-in-view-when-shorter.patch`, `da108480`, in the pin from `f17fb003`, tag `pin-2026-12-23e`) | behaviour `shorter-field`: `shorter-field.*.at-the-end.its-line-stays`, `.in-the-middle.its-line-stays`, `.a-notice-above.its-line-stays`, `.a-smaller-window.its-line-stays`, `.a-form.its-field-stays`, on both painters | T900 |
| A held window released at a size chosen from its content (`first-present-fitted.patch`, `5da84072`, tag `pin-2026-12-23d`): `AppHandle::release_first_present_fitted(fit)`, the content laid out undrawn, `fit` given the window's size and its screen's room, the size applied before the first frame | behaviour `content-size` (`content-size.*`). Without the patch kit does not build (`first_content.rs`) | T668 |
| A Wayland window hears its own activated state (`window-activated.patch`, `48527b0d`, in the pin from `432b3e09`, tag `pin-2026-12-23d`): `App::on_activated`, sent when the compositor's word changes, whatever the keyboard does | behaviour `active-look`: `active.sway.*` and `active.ours.*` (`front`, `behind`, `behind-comes-forward`, `menu-held`, `menu-taken`). Without the patch kit does not build (`lib.rs`) | T593 |
| A native menu's icons, red, least width and gap on macOS (`popup-menu-items.patch`, `bc1a9012`, in the pin from `432b3e09`): `PopupItem::icon`, `PopupMenu::icon`, `min_width` and `gap`, and a destructive item in red | macOS job: `os.system.place` (the gap and the least width). The icons and the red are in that check's pictures, which a person compares: nothing fails without them. Without the patch kit does not build (`system_menus.rs`) | T624 |
| A linear gradient's parts drawn over their own stretch only (`gradient-segment-quads.patch`, `0e794089`, in the pin from `432b3e09`): the same pixels for less work on the GPU | behaviour `gpu-pictures.gradients` holds the pixels. Nothing fails without the patch: gradients of several stops only cost more | T684 |
| A see-through window opens on the CPU painter on Wayland (`wayland-transparent-cpu-first.patch`, `432b3e09`, tag `pin-2026-12-23d`): its first frame as early as an opaque window's | behaviour `see-through-start.on-cpu` and `.no-later`, which fail without the patch | T766 |
| A macOS window drawn on the CPU says when a frame was shown (`macos-cpu-after-presented.patch`, `34f1f335`, and `macos-cpu-after-presented-unchanged.patch`, `f17fb003`, in the pin from `f17fb003`): one frame asked for is one frame drawn | macOS job `os.mac.present.cpu.*` | T843 |
| A window at rest draws nothing once `after_presented` has answered (`after-presented-quiet.patch`, `378b346e`, in the pin from `378b346e`): one frame for each that somebody waits on | behaviour `presented`: `presented.gpu.window.asked`, `presented.gpu.window.chain` | T1377 |
| A layer surface rests although its compositor draws nothing of its own (`overlay-rests-with-compositor.patch`, `707e8c59`, in the pin from `707e8c59`): the menu bar, the launcher and the dock draw one frame for each that somebody waits on | behaviour `presented`: `presented.strip.asked`, `presented.strip.chain` |
| A popup's runtime takes the app's presence, wheel and text settings (`popup-runtime-settings.patch`, `47666740`, in the pin from `a49ff3f1`): a menu that leaves its window is whole in its first frame, a list in a popup glides, and on macOS its letters are the window's | behaviour `popup-blur`: `blur.*.first`, `flick.glides`; the letters by hand on a macOS runner | T1529 |
| An element can ask for the context-menu and vertical-text pointer shapes (`element-cursor-context-menu-vertical-text.patch`, `a49ff3f1`, in the pin from `a49ff3f1`) | behaviour `cursor-shapes`, those two kinds | T100 |
| An app can keep a held press through the blur its own popup causes (`press-through-popup-blur.patch`, `9d246b59`, in the pin from `d851b8a4`): a click of a person's length leaves a menu in a surface of its own open | shown in a trial with a press held for 0.2 s; its checks come with the last part of T1550 | T1550 |
| A popup's host can run a closure with that popup's own `Tx` (`popup-tx.patch`, `d851b8a4`, in the pin from `d851b8a4`): a menu that scrolls shows its highlighted row in the same frame | behaviour `long-menus`: `long.surface.arrows`, with T1543 | T1543 |
| A window drawn whole tells the compositor only what changed (`window-present-damage.patch`, `320e3eb8`, in the pin from `320e3eb8`) | behaviour `told`: every step's picture is the one of a window that tells all of it, and typing tells a few hundredths of it | T1568 |
| A Wayland app whose connection fails ends its event loop (`wayland-failed-connection-ends-the-loop.patch`, `d6837cfe`, in the pin from `d6837cfe`) | behaviour `compositor-gone`, the case `starting`: an app whose compositor goes as it makes its first window ends, and does not spin | T1583 |
| A range that wraps has one ring around its lines (`text-rings-one-shape.patch`, `463df184`, in the pin from `463df184`) | pictures of the entry "Text: inline runs", and its checks in `packages/components/test/inline-text.mjs`: one outline around a wrapped link, with round outer corners | T284 |
| A window's button or key waits for what a popup was sent before it (`popup-input-before-window-input.patch`, `f1882176`, in the pin from `ed9fbb93`) | behaviour `slow-press.surface-escape`, `.surface-chosen` and `.surface-clicked`: a press right after a menu closes arrives, also on a busy machine | T1617 |
| The software painter's layer blurs narrower than its pyramid's first step are drawn narrow (`cpu-small-layer-blurs.patch`, `ed9fbb93`, in the pin from `ed9fbb93`) | pictures: `small-blurs.*` (`apps/canvas/test/small-blurs.mjs`, on the canvas entry "Small blurs, at rest"): text blurred by 0.1, 0.25 and 0.5 points against 1 point and none, which fails without the patch | T1714, T1791 |
| Off macOS a character pressed with the logo key is never typed (`logo-never-types.patch`, `9b4d3aa8`, in the pin from `918b033e`) | behaviour `command-key.*.a-letter-with-the-logo-key-types-nothing` | T1796 |
| A program can make the logo key its Command key (`command-is-logo.patch`, `918b033e`, in the pin from `918b033e`) | behaviour `command-key.ours.*`: copy, paste, undo, a command and a click that adds a row by the logo key, Control doing none of it, Alt typing nothing and AltGr typing | T1796 |
| An element can ask for a shortest time for its pressed look (`press-hold.patch`, `e3ccc6ce`, in the pin from `4edb758c`) | behaviour `press-hold.tap.*`, `.key.*`, `.action`, `.cancel` and `.replaced.*`: a click over in one turn is drawn pressed for 80 ms | T1592 |
| What a pipe read leaves behind is wiped (`wipe-pipe-reads.patch`, `533db788`, in the pin from `4edb758c`) | no check | T1825 |
| A clipboard read that nobody takes is wiped (`wipe-unread-clipboard.patch`, `cf11e801`, in the pin from `4edb758c`) | no check | T1825 |
| A secure field's paste reads the text alone (`secure-paste-text-alone.patch`, `4edb758c`, in the pin from `4edb758c`) | no check | T1825 |
| A stroke splits its curves a bounded number of times (`svg-stroke-splits.patch`, `a2769a0f`, in the pin from `fe146d9d`) | unit test `renderer_limits::a_stroke_has_a_limit_on_its_pieces` | T1950 |
| Limits on what one font may make a program hold (`font-limits.patch`, `f41c5a6b`, in the pin from `fe146d9d`) | unit tests `renderer_limits::*`, the other four | T1950 |
| A rule that names its sender takes that sender's signals (`signal-senders.patch`, `065b1f0b`, in the pin from `fe146d9d`) | unit tests `renderer_signals::*` and `bus::dialogs::sender_tests`, on a bus of their own | T1950 |
| A surface's frame pushed as the window settles is drawn (`surface-late-frame.patch`, `1100cb8e`, in the pin from `fe146d9d`) | by hand, `surface-late-frame.check.rs`: the fault is a race that no part reaches | T1950 |
| A font that arrives asks for one frame, not one a turn (`font-arrival-asks-once.patch`, `fe146d9d`, in the pin from `fe146d9d`) | unit test `renderer_faults::a_new_face_asks_for_a_frame_once` | T1950 |
| A popup can give up its grab and stay shown (`popup-release-grab.patch`, `c31c8b74`, in the pin from `f20061c2`): `PopupHost::release_grab` | behaviour `shell-menus`, whose `reader.focus` failed now and then without it; a check of its own, `at-once`, is below | T1592 |
| Control with a letter reaches a popup and a layer surface where the logo key is Command (`control-letter-on-surfaces.patch`, `f20061c2`, in the pin from `f20061c2`) | behaviour `command-key`, its two lines of the shell's piece | T1796 |
| The Command key's switch goes both ways while a program runs (`command-switches.patch`, `904cb592`, in the pin from `904cb592`) | by hand on both processor types, until the framework follows the person's choice | T1796 |
| A press is judged against the view as it is (`press-on-the-view-as-it-is.patch`, `9171de1b`, in the pin from `9171de1b`): the window or surface pressed takes what is queued, and builds a changed view, before the press is read | behaviour `shell-menus.at-once`, which failed now and then without it; the measure is presses timed to the menu's close (none of 840 lost, 10 of 840 without it) | T1592 |
| A popup's fields are focused as its runtime says (`popup-field-focus.patch`, `af924499`, in the pin from `af924499`): in a runtime that borrows its state, the focus sync writes the runtime's focus over the fields' `focused` flags before it reads them | behaviour `overlay-surfaces`, `os.surface.field` (`secret`, `row`, `tab`, `plain`), red without it | T2043 |
| A press that activates its window waits where an element says so (`activating-press-waits.patch`, `cd21028d`, with `activating-press-counts.patch`, `3ebe321e`, and `activating-press-order.patch`, `0c146d16`, in the pin from `0c146d16`, and `activating-press-every-button.patch`, `135e97c8`, in the pin from `41ee00b6`): `El::waits_on_activating_press`; on such an element no focus, caret, selection, arming or pressed look follows that press, and a link under it still acts | behaviour `first-click` (`first-click.*`; of the last one, `first-click.late.secondary`), macOS `os.mac.activating-press.*`. Without the first three kit does not build (`view.rs`) | T2210, T2327 |
| A line of Korean breaks at its spaces (`hangul-breaks-at-spaces.patch`, `72a15706`, in the pin from `72a15706`): a Hangul letter breaks as a Latin letter does, so a line is broken inside a word only where the word alone is wider than it and the text may be cut anywhere | behaviour `korean-lines` (`korean-lines.words`, `.latin`, `.area-words` and more), red without it; `.chinese`, `.chinese-comma` and `.japanese` hold without and with it | T2236 |
| A copy keeps the serial of a press the pointer has left (`copy-after-leave.patch`, `d4f2f2dd`, in the pin from `d4f2f2dd`): a copy written after the pointer or the keyboard left the surface of the last press is not dropped | behaviour `edit-menu.surface.pointer-leaves`, red without it | T2293 |
| Fingers that pan both ways go on from where an app scrolled (`free-pan-goes-on-after-a-jump.patch`, `f110fd92`, in the pin from `f110fd92`): their next movement does not take the view back to where they took it | unit test `renderer_faults::fingers_go_on_from_where_an_app_scrolled`, and behaviour `zoom-jump` (`zoom.jump.scrolled …`, "jumped"), red without it | T1118 |
| A virtual grid holds the item that is named when its columns change (`virtual-grid-kept-item.patch`, `749c9af0`, in the pin from `6dc0e9b9`) | unit test `what_the_person_was_at_keeps_its_height_in_the_view` (`kit-backend-rune`), red without it | T2395 |
| A cell of a virtual grid has a row and a column for a reader (`virtual-grid-cell-places.patch`, `d0c59187`, in the pin from `6dc0e9b9`) | behaviour `icon-grid` (`icon-grid.reader`), red without it | T2395 |
| A field's first line can be its document's title, and the field gives the headings' sizes (`title-line.patch`, `2e88e34b`, in the pin from `7070a906`): an emptied title keeps its height | behaviour `document-lists`: `an-empty-title-is-as-tall`, `not-in-the-title` | T791 |
| A task is a third kind of list item, whose box is pressed (`task-items.patch`, `61a4d0fc`, in the pin from `7070a906`); Return in an empty nested item goes up one level | behaviour `document-lists`: `a-press-…`, `return-goes-up-a-level` | T791 |
| A task in a text field is a checkbox for assistive clients (`task-items-accessible.patch`, `d44cdcf4`, in the pin from `7070a906`) | behaviour `document-lists`: `a-task-is-a-checkbox`, `a-reader-presses-…` | T791 |
| A numbered list starts at any number, and keeps it when its first item goes (`list-numbers.patch`, `7070a906`, in the pin from `7070a906`); two lists that meet go on from the upper | behaviour `document-lists`: `another-number…`, `the-first-…`, `two-lists-meet`, `numbers-pasted…` | T791 |
| A one-line field wider than its room starts at its start when it is aligned at its end or centered, and fades at its end at rest (`field-starts-when-too-long.patch`, `831390ff`, in the pin from `831390ff`) | the row field's check: a password and a long value in `TextInput variant="row"` | T2791 |
| A flick lands on a snap point on its own glide, and a fling an app asks for can leave the snap out (`snap-on-glide.patch`, `fc660a83`, in the pin from `eace46eb`, tag `pin-2026-12-31a`) | behaviour `long-menus` | T1543 |
| A fling can wait for the fingers to lift (`fling-after-lift.patch`, `c9818e7a`, in the pin from `eace46eb`) | behaviour `long-menus`: `long.*.held-*`, red without it | T1543 |
| A scroll area left out of the accessibility tree tells its content where it is drawn (`scroll-left-out.patch`, `df36ae95`, in the pin from `eace46eb`) | unit tests `scroll_with_role_none` and `nested_scrolls_tell_each_offset_once` (`kit-backend-rune`), red without it | T2801 |
| A shortened `anchored_fit` box ends on a snap area (`anchored-fit-snap-areas.patch`, `eace46eb`, in the pin from `eace46eb`) | behaviour `long-menus` | T1543 |
| What a popup's own frame queued is handled at once (`popup-hears-what-its-frame-queued.patch`, `9a0fbdb4`, in the pin from `9a0fbdb4`, tag `pin-2026-12-31b`) | behaviour `long-menus`: `long.surface.left-lit`, red without it on x86_64, seldom on arm64 | T2975 |
| A clamp with a kept tail fills the lines before its last (`middle-tail-clamp-last-line.patch`, `e5120854`, in the pin from `f17fb003`): a long name over two lines is cut in the second | behaviour `truncate-middle`, its cases of two lines: the first line whole, the cut in the second | T861 |
| A clamp with a kept tail breaks its earlier lines at words (`middle-tail-clamp-breaks-at-words.patch`, `59caf08a`, in the pin from `59caf08a`): the cut is on the last line | behaviour `truncate-middle` (`tm.*.words.*`), red without it | T1603 |
| A text color moves on its element's own spring (`text-color-on-its-own-spring.patch`, `04443baa`, in the pin from `04443baa`) | behaviour `color-motion`, red without it | T2346 |
| One text asks for a pretty wrap, in either direction (`pretty-wrap-of-one-text.patch`, `687f45ee`, in the pin from `5de192a3`) | behaviour `wrap-style` (`wrap-style.pretty`, `.pretty.right-to-left`), red without it, on Linux and in the macOS job | T1602 |
| A text's lines may be of about equal length (`balanced-lines.patch`, `5de192a3`, in the pin from `5de192a3`): `El::wrap_balanced` | behaviour `wrap-style`, on Linux and in the macOS job, and unit test `wrap_style::many_texts_at_many_widths` | T1602 |
| A popup hears the modifiers it opens with (`popup-modifiers-before-mapped.patch`, `692dc33d`, in the pin from `692dc33d`) | behaviour `dock` (`dock.option-held-as-the-menu-opens`), red without it | T2541 |
| A due input timer draws its frame in a window at rest (`input-timers-at-rest.patch`, `978875d4`, in the pin from `f17fb003`): a press held still is told on time with nothing else moving | behaviour `long-press`, on both painters | T872 |
| A press under a text area's last line goes to the end of the text (`press-under-the-text.patch`, `443d4036`, in the pin from `f17fb003`) | behaviour `text-foot.*` | T901 |
| A centered caret at a line's start hangs into the field's padding (`caret-into-padding.patch`, `6ae5ec77`, in the pin from `f17fb003`): it stands on its insertion point there too | behaviour `caret-place.*`, which fails at every line's start without it | T821 |
| Popups from a layer-shell overlay (`popup-of-layer.patch`, `f809ec8b`, in the pin from `f17fb003`, tag `pin-2026-12-23e`): `PopupHost::bind_overlay`, so that the menu bar's menus are surfaces of their own | behaviour `shell-menus`, once the bar opens its menus that way | T879 |
| The margin of a popup's shadow takes no input on Wayland (`popup-shadow-takes-no-input.patch`, `dd3a534f`, in the pin from `f17fb003`): what lies beside a menu hears the pointer | behaviour `shell-menus`: the pointer slides from one title of the bar to the next | T879 |
| Highlights of neighboring lines touch between whole scales (`selection-lines-touch.patch`, `7f0b72c3`, in the pin from `f17fb003`) | `caret_height.py --between`, at 1.25, 1.5 and 1.75: no bare row, none painted twice | T909 |
| The nine single-character emoji of Unicode 18.0 (`emoji-18-presentation.patch`, `8d541a85`, in the pin from `f17fb003`, tag `pin-2026-12-23e`) draw from the emoji font | behaviour `new-emoji` | T652 |
| Vector color glyphs keep their color at soft edges (`colr-straight-alpha.patch`, `f847c17c`, in the pin from `ebdc7cf0`, tag `pin-2026-12-23f`): no dark rim where a layer is partly see-through | behaviour `emoji-layers`, which fails without it | T945 |
| Emoji are larger than small text, as the Mac draws them (`emoji-by-text-size.patch`, `35f3c26c`, in the pin from `fe146d9d`): `set_emoji_by_text_size` | behaviour `emoji-size`, which fails without it | T131 |
| Emoji pictures are scaled down with a sharper filter (`emoji-sharper-downscale.patch`, `3c1284a5`, in the pin from `fe146d9d`) | none of kit's own: its tests are the renderer's, not run here | T131 |
| A fitted popup is measured at its overlay's current scale (`popup-fitted-scale.patch`, `5121fdc7`, in the pin from `ebdc7cf0`) | behaviour `shell-menus`: a menu's height after a change of scale | T879 |
| A held window laid out and sized before its release (`held-present-fitted.patch`, `28064a12`, in the pin from `ebdc7cf0`): `AppHandle::fit_held_present`, so that content made at the size it is shown can be in the first frame | behaviour `first-size` | T865 |
| A view reads whether the person is resizing its window (`window-being-resized.patch`, `d5a9ccbb`, in the pin from `ebdc7cf0`): `Cx::is_being_resized` | behaviour `kept-size` | T565 |
| Tab types a tab in a field that asks (`tab-types-in-a-text.patch`, `10292ab3`, in the pin from `ebdc7cf0`): `El::tab_inserts`, with Ctrl+Tab as the way out | none on `main` yet: behaviour `document-tab` lands with the document text | T791 |
| Assistive clients read native popups on Linux (`popup-accessibility.patch`, `ebdc7cf0`, tag `pin-2026-12-23f`): an adapter for each popup, and `PopupHost::accessibility_json`, `press_element` and `focus_element` for tools | behaviour `shell-menus` and `assistive` | T535 |
| A window is held to its suggested room once, as it is told (`wayland-bounds-held-to-once.patch`, `743055d7`, in the pin from `24870d5b`, tag `pin-2026-12-23g`): not again at each later configure without a size | behaviour `window-size` (`ours.room-held-once`), which fails without it | T980 |
| A client follows the focus into a popup without a grab (`popup-submenu-focus.patch`, `1ce1ecc7`, in the pin from `24870d5b`): a screen reader hears the submenu's item, not the menu's | behaviour `assistive` and `shell-menus` | T535 |
| An application says its name to assistive clients on Linux (`linux-app-name.patch`, `df9f0069`, in the pin from `24870d5b`): `rune_a11y::linux::set_app_name` | behaviour `description` (`description.window-name`) and `assistive`; conformance `a11y.tree-unchanged` | T981 |
| A password field tells its dots to assistive clients (`password-dots.patch`, `48320a4a`, in the pin from `24870d5b`): one a character, never a letter | behaviour `description` (`password`, `password-typed`) and `lock-screen` (`lock-told`) | T996 |
| The content view hears Control-Tab on macOS (`control-tab-reaches-the-view-macos.patch`, `d81113d7`, in the pin from `24870d5b`) | `os.mac.control-tab`, in the macOS job | T991 |
| A line that ends at a soft hyphen draws a hyphen (`soft-hyphen-drawn.patch`, `121f0ad1`, in the pin from `24870d5b`): of its text's face, and only where it has room | behaviour `soft-hyphens`, and `description` for the reader | T958 |
| No graphics driver is loaded on a Linux machine with no graphics card (`no-driver-without-a-graphics-card.patch`, `923ba6f9`, in the pin from `24870d5b`): some 30 MB, read from the device files before Vulkan is asked | behaviour `drawn-on` (`drawn-on.no-card`) | T420 |
| Assistive clients read native popups on macOS (`popup-accessibility-macos.patch`, `67f4b89f`, in the pin from `24870d5b`): an adapter for a popup's view, and its window's view names the popup's element as the focus | `os.mac.reader.menu`, in the macOS job; heard with VoiceOver | T535 |
| A viewport at its end keeps it when its width and height change in one step (`kept-end-before-layout-shift.patch`, `24870d5b`, in the pin from `24870d5b`) | behaviour `list-ends` | T307 |
| A window that is there can be given a parent, another program's included, and let go of it (`transient-parent-at-run-time.patch`, `5a8a5e42`, tag `pin-2026-12-23h`): `AppHandle::set_transient_for`, before its first frame or later | behaviour `window-parent`: `window-parent.first-frame`, `.modal-changes`, `.another-parent`, `.next-window`. Without the patch kit does not build (`window.rs`) | T1070 |
| VoiceOver says and presses the rows of lists, tables and outlines (`voiceover-list-rows-macos.patch`, `9afc7e95`, in the pin from `44833b14`) | `os.mac.reader-rows`, in the macOS job; heard with VoiceOver | T1084 |
| An overlay shown in a layer surface gives its Wayland surface, with a number that tells it from a later one (`overlay-wayland-surface.patch`, `5e470ddd`, in the pin from `44833b14`) | behaviour `surface-material`. Without the patch kit does not build | T1068 |
| An app answers the compositor's ping itself, from any thread (`wayland-ping-hook.patch`, `06c272d1`, in the pin from `44833b14`) | behaviour `answering`. Without the patch kit does not build (`ping.rs`) | T662 |
| A runtime icon can bring a drawing of its own for a display at scale 1 (`icons-fitted-at-scale-1.patch`, `54211f34`, in the pin from `44833b14`) | `icon-fit.mjs`, in the pictures' part. Without the patch kit does not build (`icons.rs`) | T041 |
| A Wayland dialog leaves the screen while it has its parent (`dialog-unmapped-with-its-parent.patch`, `666801ef`, in the pin from `44833b14`) | behaviour `window-parent` (`leaves-as-a-dialog`), which fails without it | T1070 |
| A virtual row inside boxes of its own keeps its place, and macOS goes by it (`virtual-row-places-in-slots.patch`, `83eae7fa`, in the pin from `44833b14`) | `os.mac.reader-rows`, in lists and tables of 12,000 rows | T1121 |
| VoiceOver says a row with nothing inside by its name alone (`voiceover-bare-rows.patch`, `01210810`, in the pin from `44833b14`) | `os.mac.reader-rows`; heard with VoiceOver | T1121 |
| What leaves is let go as unseen only if it has no ink by now (`unseen-exit-has-ink-by-now.patch`, `79ce3dba`, in the pin from `44833b14`) | behaviour `unseen-exit`: `.stood-still` fails without it; `.clear` and `.inside` fail when it lets too much stay; `.early` has a second rule under it, in the scene, and fails only without both | T442 |
| A table on Linux tells its reader when another row is selected (`linux-table-row-selection.patch`, `f0b62a69`, in the pin from `44833b14`) | behaviour `assistive` (`assistive.table`), which fails without it; heard with Orca | T1122 |
| A table on Linux whose rows state their place is counted without its header (`linux-table-header-apart.patch`, `44833b14`, in the pin from `44833b14`) | behaviour `assistive` (`assistive.table`) and `table-open`; heard with Orca | T1122 |
| A window can launch another app with a token that names it (`window-launch-token.patch`, `bb6af1ef`, in the pin from `be2f9afa`) | behaviour `launch-token`, `system-menu-key` (from a menu of the bar), `packages/apps/test/openFile.test.mjs`. Without the patch kit does not build (`launches.rs`) | T1191 |
| A list box on Linux says the size of its set, also with few rows built (`linux-list-box-size.patch`, `be3eb972`, in the pin from `be2f9afa`) | behaviour `assistive` (`assistive.rows.list`), which fails without it; heard with Orca | T1213 |
| A box that only arranges is a generic container, which readers skip (`generic-boxes.patch`, `ecfb01a3`) | behaviour `assistive` (`assistive.boxes.unnamed`, the stored trees) and conformance `a11y.tree-unchanged` | T2612 |
| A frame that paints nothing keeps what is shown (`shown-through-a-reused-frame.patch`, `2d3ca9f3`): a picture stays after a rest | behaviour `rest-pictures` (our compositor): without it `rest-pictures.shipped.hovered-after-a-scroll` shows one color (hosted run 52742496171) | T2749 |
| The caret's blink wakes only for a change that shows (`caret-blink-unchanged-wakes.patch`, `b034f397`, in the pin from `be2f9afa`) | behaviour `main` (`caret.frames-a-cycle`), which fails without it | T520 |
| VoiceOver says a column header that takes a press as a sort button (`voiceover-sort-button-macos.patch`, `39db39f1`, in the pin from `be2f9afa`) | `os.mac.reader-rows` (`.table.rows`), which fails without it | T1213 |
| A table on Linux says when its row count changes, so a screen reader asks for it again (`linux-table-row-count.patch`, `657d2fc3`, in the pin from `be2f9afa`) | behaviour `assistive` (`assistive.table.count`), which fails without it; heard with Orca | T1226 |
| What is inside a list's row says its place and the size of the list as they are now, also when only other rows changed (`a11y-row-insides-follow-the-list.patch`, `be2f9afa`, in the pin from `be2f9afa`) | behaviour `assistive` (`assistive.table.count`, `assistive.table.places`), which fail without it | T1226 |
| A Wayland window's first commit can be left to the app (`first-commit-hold.patch`, `32f6fcd0`, in the pin from `32f6fcd0`) | behaviour `window-names` (`names.first-commit`). Without the patch kit does not build (`window_names.rs`) | T426 |
| One line of right-to-left text that fits its box stands by the interface and not by its first letter (`one-line-starts-by-the-interface.patch`, `451f0b41`, in the pin from `451f0b41`) | behaviour `text-edge` and the backend's `text_edge_tests`, which fail without it | T1363 |
| On Linux a control says that it opens something, and whether it is open (`linux-says-what-opens.patch`, `7dcd3452`, in the pin from `6dc0e9b9`) | behaviour `assistive` (`assistive.opens.menu`, `.select`, `.row`, and the stored tree `controls.txt`), red without it | T2427 |
| A popup asks for its grab with the latest press, not with an older one (`popup-grab-older-press.patch`, `6fa58996`, in the pin from `6dc0e9b9`) | behaviour `bar-walk` (`bar-walk.after-a-press`), red without it | T1790 |
| A layer surface says that it has the keyboard (`shell-surface-says-its-focus.patch`, `11461fd3`, in the pin from `6dc0e9b9`) | behaviour `launcher` (`launcher.heard.the-field-as-it-opens`, `.each-result-selected`; that it says so too when the keyboard goes: `.nothing-once-it-is-away`), red without it | T2430 |
| A layer surface pastes (`clipboard-on-surfaces.patch`, `6dc0e9b9`, in the pin from `6dc0e9b9`) | behaviour `paste-surfaces` and `launcher` (`launcher.paste.*`), red without it | T2429 |
| A layer surface that is on no screen says so (`layer-surface-off-screen.patch`, `852aa258`, in the pin from `f69051a1`) | behaviour `dock` (`dock.a-screen-reader-is-told-that-it-is-away`), red without it | T2450 |
| A field in a popup copies and pastes (`clipboard-in-popups.patch`, `572bdc92`, in the pin from `f69051a1`) | behaviour `wifi-question` (`*.paste.what-an-app-copied`) and `paste-surfaces` (`paste.*.popover.*`), red without it | T2429 |
| A layer surface says what is live in it as it comes (`surface-says-what-is-live-as-it-comes.patch`, `f69051a1`, in the pin from `f69051a1`) | behaviour `notices` (`notices.heard.the-first`), `questions` (`questions.heard.one-that-comes-by-itself`, `.nothing-of-one-that-goes-at-once`) and `several-surfaces` (`several.display.its-words-once`), red without it | T2431 |
| With Control or the logo key, a layout without Latin letters is read as the American one (`commands-without-latin-letters.patch`, `91a69c6a`, in the pin from `91a69c6a`) | behaviour `place-keys`, red without it | T1797 |
| A screen reader's own command opens a context menu (`assistive-show-menu.patch`, `20fcc443` to `00f47828`, in the pin from `04443baa`) | behaviour `row-menu` and `row-menu-sidebar` (`*.client.show-menu.*`), red without it | T2195 |
| A followed desktop setting may be a color, as the accent is (`desktop-setting-color.patch`, `41ee00b6`, in the pin from `41ee00b6`) | behaviour `accent`, red without it | T1530 |
| A dragged file list over 1 MiB is refused whole (`drag-list-over-the-bound.patch`, `d28a03dd`, tag `pin-2027-01-01e`): the text offered beside the files is not taken in its place | behaviour `drag-out`: `drag-out.too-many.*`, and `drag-out.field.*` after it. Without the patch 8 of these fail on arm64 and on x86_64; with it all pass (hosted, 2027-01-01) | T3172 |

## Worth offering upstream

This is the renderer's part of the running list of patches that their own project should have (AGENTS.md, "Targets and infrastructure"; the base system's part is `os/docs/upstream.md`). Nothing on it is sent or reported anywhere: offering one is the owner's call each time, and we make no requests of upstream's maintainers unless the owner says so (D67). "Yes" means a general fix or feature that any user of the renderer would want; "no" means it gives our own look or macOS's behaviour, or nothing. Each move to a newer upstream reads this list again, because upstream may have fixed the same thing.

| Patch | Offer? | Why |
| --- | --- | --- |
| Event loop off the main thread (`a1be6a52`) | no, unless the port shows it is still needed | upstream's new event loop appears to accept any thread on Unix (read in the reading of 2026-12-21, not run) |
| Tunable scrolling physics, glide helpers (`1a2b6c35`, `c10f12dc`) | yes | tunables for any app's scrolling |
| The native list preset (`6e3aa6d1`) | no | macOS's numbers, ours to keep |
| Release velocity from the events' own times (`e1d0b2a4`) | yes | a general fault: a flick's speed is misread when events queue behind a frame |
| A gesture across the only scrollable axis moves nothing (`d210d68b`) | yes | a general fault: a diagonal swipe drifts a one-axis view |
| Superellipse corners, their Metal libraries, the crisp shadow on them (`2743f23a`, `7d2a0b9a`, `5c1ddd2d`, `da7da3d4`) | no, as they stand | our look; general only as an opt-in corner shape, which they are not |
| Premultiplied surfaces (`86aa4cdd`) | yes | a general fault: translucent surface pixels darkened twice |
| Caret blink cycle (`58feeadb`) | no | macOS's blink |
| Overlay scroll bar and its follow-ups (`6534f078`, `1c2be860`, `fd7c1945`, `84843923`) | no | macOS's overlay scroller |
| Presence opt-in (`a95c6675`) | no | changes a default for everyone, to suit our components |
| A row that leaves at once gives its space back (`5ebad690`) | yes | a general fault: the gap stays until a later layout |
| Space held reports a press (`247f801a`) | yes | keyboard users get the pressed look any control should show |
| Keep the end in view (`8816a847`) | yes | a general feature (a list that stays at its newest item as it grows) |
| Focus loss keeps the pointer's place (`e9b38704`) | yes | a general fault: scrolling an inactive window lands elsewhere |
| Accessibility filter in one walk (`d68e238b`, `bb1be371`) | yes, if the cost still shows at upstream's head | a speed fix with no change of behaviour |
| CPU painter draws a layer's blur; keeps a backdrop blur (`e969bf63`, `4ea55727`) | yes | a gap and a speed fix of the software painter |
| Gradient toward a corner (`f3484354`) | yes | CSS conformance |
| CPU painter reports presentation (`950b7f0a`) | yes | any app that paces its frames wants it |
| Backdrop blur behind fading layers, GPU (`backdrop-blur-behind-layers.patch`) | yes | a general fault: the blur is lost while a layer fades |
| A layer surface or nothing (`ec0203aa`) | yes | an option any shell built on the renderer needs |
| A view tree painted off screen on the CPU; a scope for a windowless runtime (`e997ebc3`, `51400f37`) | yes, if upstream's head has nothing like it | general for tests and thumbnails |
| The window's Wayland toplevel (`65c4b770`) | yes | exposes a handle any Wayland protocol on a window needs |
| Whether loaded dictionaries accept a list of words (`87c72d6d`) | maybe, with the corrector it serves | a small read-only question any correction rule outside the renderer needs; alone it is of little use |
| A spelling corrector for typed words (`6e15acfd`, `4aa22e07`) | maybe | general (any app with its own autocorrect), but it sets a process-wide hook, which upstream may want per field |
| Free pan, its edges, one scroll path (`5132c7ee`, `ecae9f02`, `65f15ce8`) | no | AppKit's model of panning |
| Edge fade that grows with the scroll; the soft clip's inset and bands (`94b58ee9`, `c1e61dbb`) | no | our look |
| Selection over several lines as one shape (`64c5dbfc`) | no | AppKit's look |
| Presence blur by the node's size; a blur that trails the opacity (`3c837460`, `fa381538`) | no | our motion |
| A lift past an end carries its share of the speed (`7a0aeb0b`, `d4eb1a3f`) | no | macOS's physics |
| Always bounce, release gain, platform momentum, selection follows, caret hung from the baseline (`97a83b24`, `6b310427`, `78297903`, `30d8d9a9`, `fe37b7e2`) | no | upstream now has its own always-bounce; the others are unused and dropped at the port |
| A finger scroll in surface points, one for one (`8a60ba7f`) | yes | `wl_pointer.axis` is in surface points: the factor of 12 makes a trackpad scroll 12 times as far as its compositor sent, in every app on Wayland |
| A Wayland scroll at the compositor's time for it (`d86d455f`) | yes | `wl_pointer.axis` carries the compositor's time for it; without it a busy app's flick glides by its own frames, not by the hand |
| A floating configure of a size the window has since left (`de03c1af`) | yes | xdg-shell lets a client choose its floating size; a late answer to a size it left takes its window back under sway |
| A scroll physics keeps its own glide (`own-glide.patch`) | yes | an app that draws its own glide on macOS cannot have it while the host chooses the platform's momentum for every window |
| A gesture's own motion under Reduce Motion (`glide-under-reduced-motion.patch`) | yes | an option, off by default: an app that holds a person's own glide to be no animation it starts cannot have it under the setting |
| The verify code names and compares a soft clip's inset and bands (`verify-clip-inset-bands.patch`, `f3f5be97`, tag `pin-2026-12-22k`, in the pin from `0642cfaf`): a debug build of the renderer compiles (E0027 without it) | the job `debug check (arm64)`, `cargo check --locked -p kit-node-host` in the dev profile (seen to fail without it: run 51070372088, E0027 at `visuals.rs:131`) | T480 |
| The script fallback asks for sans-serif (`32f51fd9`) | yes | without a family in the query, fontconfig's preferences are ignored: on a system with DejaVu Sans and GNU FreeFont, Hebrew falls back to DejaVu Sans and Thai to FreeSerif where `fc-match sans-serif` names Noto |
| One corner radius for every selection highlight (`9944ebd3`) | yes | a small general setting, default unchanged; square highlights are a common look |
| A method call on the bus answered later (`dbus-deferred-reply.patch`, `c1ac1d45`) | yes | any service whose answer waits on slow work needs it; opt-in, nothing changes for a handler that does not defer |
| A window's first present held until the app releases it (`first-present-hold.patch`, `f5cda955`, `0a1cf38f`) | yes, once Windows has it | an option, off by default: any app that would rather open a moment later than open blank needs it |
| A held window released at a size chosen from its content (`first-present-fitted.patch`, `5da84072`) | yes, with the hold it follows | opt-in: any viewer that opens at its document's size needs the room of the screen and what surrounds the content before its first frame |
| A Wayland window hears its own activated state (`window-activated.patch`, `48527b0d`) | yes | a general gap: the state is read and dropped, and an app that draws its active look from the keyboard is wrong while a popup holds it |
| A native menu's icons, red, least width and gap on macOS (`popup-menu-items.patch`, `bc1a9012`) | yes | options for any app with a native menu; a menu that uses none opens as before |
| A linear gradient's parts drawn over their own stretch only (`gradient-segment-quads.patch`, `0e794089`) | yes | the same pixels for less work, no change of interface |
| A see-through window opens on the CPU painter on Wayland (`wayland-transparent-cpu-first.patch`, `432b3e09`) | yes | any see-through window opens earlier; the setting that turns the painter off still holds |
| A macOS window drawn on the CPU answers `after_presented` (`macos-cpu-after-presented.patch`, `34f1f335`, with `macos-cpu-after-presented-unchanged.patch`, `f17fb003`) | yes | a plain fault: the callback is never called, and the window goes on drawing |
| A window at rest draws nothing once `after_presented` has answered (`after-presented-quiet.patch`, `378b346e`) | yes | a plain slip: a method that asks, called where the one that acts was meant |
| A layer surface rests although its compositor draws nothing of its own (`overlay-rests-with-compositor.patch`, `707e8c59`) | yes | an overlay with an effect compositor attached never rests; the rule is the one a window has |
| A popup's runtime takes the app's presence, wheel and text settings (`popup-runtime-settings.patch`, `47666740`) | yes | an option an app sets for its windows is lost in its popups; nothing changes without the call |
| An element can ask for the context-menu and vertical-text pointer shapes (`element-cursor-context-menu-vertical-text.patch`, `a49ff3f1`) | yes | two of CSS's kinds that the window layer already has |
| An app can keep a held press through the blur its own popup causes (`press-through-popup-blur.patch`, `9d246b59`) | yes | with a popup that takes a grab, every click longer than its round trip ends as canceled; nothing changes without the call |
| A popup's host can run a closure with that popup's own `Tx` (`popup-tx.patch`, `d851b8a4`) | yes | a window can be asked from outside its handlers and a popup could not |
| A window drawn whole tells the compositor only what changed (`window-present-damage.patch`, `320e3eb8`) | yes | upstream does it for layer-shell surfaces only (its head of 2026-12-23); without it a caret makes the compositor redraw the whole window wherever no kept picture is used |
| A Wayland app whose connection fails ends its event loop (`wayland-failed-connection-ends-the-loop.patch`, `d6837cfe`) | yes | without it an app whose compositor goes while events are queued spins for ever; not looked for in upstream's newer heads |
| A range that wraps has one ring around its lines (`text-rings-one-shape.patch`, `463df184`) | yes | opt-in, and nothing changes without the call; a wrapped link's rings cross each other where its line boxes overlap |
| A window's button or key waits for what a popup was sent before it (`popup-input-before-window-input.patch`, `f1882176`) | with the input hold | the hold is ours, and this is part of it |
| The software painter's layer blurs narrower than its pyramid's first step are drawn narrow (`cpu-small-layer-blurs.patch`, `ed9fbb93`) | yes | a plain fault: an entrance with a blur snaps sharp at its end |
| Off macOS a character pressed with the logo key is never typed (`logo-never-types.patch`, `9b4d3aa8`) | yes | a plain fault: such a press replaces the selected text with its letter |
| A program can make the logo key its Command key (`command-is-logo.patch`, `918b033e`) | perhaps | opt-in, but only a desktop with a Command key of its own has a use for it |
| An element can ask for a shortest time for its pressed look (`press-hold.patch`, `e3ccc6ce`) | perhaps | opt-in, and nothing changes without the call; how short a click may look is a taste |
| What a pipe read leaves behind is wiped (`wipe-pipe-reads.patch`, `533db788`) | yes | a password pasted into a secure field could stay in freed memory |
| A clipboard read that nobody takes is wiped (`wipe-unread-clipboard.patch`, `cf11e801`) | yes | the same, for an answer that came too late |
| A secure field's paste reads the text alone (`secure-paste-text-alone.patch`, `4edb758c`) | yes | the other forms were read for nothing |
| A stroke splits its curves a bounded number of times (`svg-stroke-splits.patch`, `a2769a0f`) | yes | nothing ordinary changes |
| Limits on what one font may make a program hold (`font-limits.patch`, `f41c5a6b`) | yes | the numbers are ours; real fonts stay far below them |
| A rule that names its sender takes that sender's signals (`signal-senders.patch`, `065b1f0b`) | yes | what the rule says already |
| A surface's frame pushed as the window settles is drawn (`surface-late-frame.patch`, `1100cb8e`) | reported there, with this repair | upstream's newer base looks once more in one case only; ours in both |
| A font that arrives asks for one frame, not one a turn (`font-arrival-asks-once.patch`, `fe146d9d`) | reported there, with this repair | |
| A popup can give up its grab and stay shown (`popup-release-grab.patch`, `c31c8b74`) | perhaps | nothing changes without the call; it is of use only with a compositor that ends a popup's grab and goes on showing it |
| Control with a letter reaches a popup and a layer surface where the logo key is Command (`control-letter-on-surfaces.patch`, `f20061c2`) | yes | a window's host reads the key so already; nothing changes where Control is the primary key |
| The Command key's switch goes both ways while a program runs (`command-switches.patch`, `904cb592`) | with `command-is-logo` | the switch has no other user today |
| A press is judged against the view as it is (`press-on-the-view-as-it-is.patch`, `9171de1b`) | yes | a press could be taken by what a change not yet drawn had already taken away; no change of interface |
| A popup's fields are focused as its runtime says (`popup-field-focus.patch`, `af924499`) | yes | a popup whose element is applied again as built takes focus back from a moved field, or drops it; `AppDriver` gains one method with a default |
| A press that activates its window waits where an element says so (`activating-press-waits.patch`, `cd21028d`, with `activating-press-counts.patch`, `3ebe321e`, `activating-press-order.patch`, `0c146d16`, and `activating-press-every-button.patch`, `135e97c8`) | yes | an option, off by default: any app that would not move a caret or delete something with the click that brings its window forward needs the renderer to hold that press back |
| A line of Korean breaks at its spaces (`hangul-breaks-at-spaces.patch`, `72a15706`) | yes | what Korean readers expect of any app; a tailoring UAX #14 names |
| A copy keeps the serial of a press the pointer has left (`copy-after-leave.patch`, `d4f2f2dd`) | yes | a plain fault: a menu's Copy loses what was copied when the pointer leaves the menu at once |
| Fingers that pan both ways go on from where an app scrolled (`free-pan-goes-on-after-a-jump.patch`, `f110fd92`) | with the free pan | it repairs our own `El::free_pan`; upstream has none |
| A virtual grid holds the item that is named when its columns change (`virtual-grid-kept-item.patch`, `749c9af0`) | yes | it always holds the first visible one, so the keyboard's item can leave the view |
| A cell of a virtual grid has a row and a column for a reader (`virtual-grid-cell-places.patch`, `d0c59187`) | yes | a grid's cells have no place for a reader today |
| A field's first line can be its document's title, and the field gives the headings' sizes (`title-line.patch`, `2e88e34b`) | the sizes and the empty heading's height: yes; the title line: ours | an emptied heading moved the page; a title that is no heading in the model is what our documents ask for |
| A task is a third kind of list item (`task-items.patch`, `61a4d0fc`) | yes | beside bullets and numbers, as every notes app has it |
| A task in a text field is a checkbox for assistive clients (`task-items-accessible.patch`, `d44cdcf4`) | yes, with the one before it | without it only a pointer turns a task |
| A numbered list starts at any number (`list-numbers.patch`, `7070a906`) | yes | an ordered list has a start in HTML and in Markdown, and the editor loses it |
| A one-line field wider than its room starts at its start (`field-starts-when-too-long.patch`, `831390ff`) | yes | a right-aligned field hid its caret and its beginning |
| A flick lands on a snap point on its own glide (`snap-on-glide.patch`, `fc660a83`) | yes | a snapping list loses the feel of its glide; off unless asked for |
| A fling can wait for the fingers to lift (`fling-after-lift.patch`, `c9818e7a`) | yes | a scroll an app starts runs under fingers that hold the view; off unless asked for |
| A presentational scroller does not move its content's place for a reader (`scroll-left-out.patch`, `df36ae95`) | yes | a plain fault: the tree has the content where it is not |
| An anchored_fit box can end on a snap area (`anchored-fit-snap-areas.patch`, `eace46eb`) | perhaps | nothing changes without the call |
| What a popup's own frame queued is handled at once (`popup-hears-what-its-frame-queued.patch`, `9a0fbdb4`) | yes | a plain fault: a popup's row under a resting pointer can stay unlit until something else is drawn |
| A clamp with a kept tail fills the lines before its last (`middle-tail-clamp-last-line.patch`, `e5120854`) | yes | a search that takes for granted what does not hold; no change of interface |
| A clamp with a kept tail breaks its earlier lines at words (`middle-tail-clamp-breaks-at-words.patch`, `59caf08a`) | yes | the longest beginning can end a line with the ellipsis; no change of interface |
| A text color moves on its element's own spring (`text-color-on-its-own-spring.patch`, `04443baa`) | yes, with the rule stated | its half duration is meant for theme crossfades and caught every change |
| One text asks for a pretty wrap, in either direction (`pretty-wrap-of-one-text.patch`, `687f45ee`) | yes | the switch is for all of an app's text, and it leaves out any text with a run from right to left |
| A text's lines may be of about equal length (`balanced-lines.patch`, `5de192a3`) | yes | CSS's `text-wrap-style: balance`, which every web engine has |
| A popup hears the modifiers it opens with (`popup-modifiers-before-mapped.patch`, `692dc33d`) | yes | a plain fault: they are told before the popup is mapped, dropped there, and not told again; no change of interface |
| A due input timer draws its frame in a window at rest (`input-timers-at-rest.patch`, `978875d4`) | yes | a plain fault: a hold or a key sequence's timeout does not fire in a window at rest |
| The caret stays in view when its viewport gets shorter (`caret-in-view-when-shorter.patch`, `da108480`) | yes | a case its own rule leaves out |
| A press under the last line goes to the end of the text (`press-under-the-text.patch`, `443d4036`) | yes, with the rule stated | a choice of behaviour, as most text areas do |
| A centered caret at a line's start hangs into the padding (`caret-into-padding.patch`, `6ae5ec77`) | yes | the default caret is untouched |
| Popups from a layer-shell overlay (`popup-of-layer.patch`, `f809ec8b`) | yes | any bar or panel needs it |
| The margin of a popup's shadow takes no input (`popup-shadow-takes-no-input.patch`, `dd3a534f`) | yes | a plain fault: the margin takes presses meant for what lies under it |
| Highlights of neighboring lines touch between whole scales (`selection-lines-touch.patch`, `7f0b72c3`) | yes | a plain fault at 1.25, 1.5 and 1.75; nothing changes at whole scales |
| The nine single-character emoji of Unicode 18.0 (`emoji-18-presentation.patch`, `8d541a85`) | no | upstream will move its tables to 18.0 as a whole |
| Vector color glyphs keep their color at soft edges (`colr-straight-alpha.patch`, `f847c17c`) | yes | a plain fault: the alpha is applied twice |
| Emoji are larger than small text (`emoji-by-text-size.patch`, `35f3c26c`) | perhaps | opt-in; on macOS it is what every other app shows |
| Emoji pictures are scaled down with a sharper filter (`emoji-sharper-downscale.patch`, `3c1284a5`) | yes | every bitmap emoji font gains by it at text sizes |
| A fitted popup is measured at its overlay's current scale (`popup-fitted-scale.patch`, `5121fdc7`) | yes, with the popups of an overlay | a plain fault, reached only through them |
| A held window laid out and sized before its release (`held-present-fitted.patch`, `28064a12`) | yes, with the hold it follows | opt-in |
| A view reads whether the person is resizing its window (`window-being-resized.patch`, `d5a9ccbb`) | yes | the state is read from the compositor and dropped today |
| Tab types a tab in a field that asks (`tab-types-in-a-text.patch`, `10292ab3`) | yes | off by default; any document editor needs it |
| Assistive clients read native popups on Linux (`popup-accessibility.patch`, `ebdc7cf0`) | yes | a popup is in no tree a client can reach today |
| A window is held to its suggested room once, as it is told (`wayland-bounds-held-to-once.patch`, `743055d7`) | yes | a plain fault; sway gives a size with every configure, so it is not seen there |
| A client follows the focus into a popup without a grab (`popup-submenu-focus.patch`, `1ce1ecc7`) | yes | with the popups' adapter it stands on |
| An application says its name to assistive clients on Linux (`linux-app-name.patch`, `df9f0069`) | yes | every app started by one shared program needs it |
| A password field tells its dots to assistive clients (`password-dots.patch`, `48320a4a`) | yes | other systems tell a dot a character |
| The content view hears Control-Tab on macOS (`control-tab-reaches-the-view-macos.patch`, `d81113d7`) | yes | no private interface is used |
| A line that ends at a soft hyphen draws a hyphen (`soft-hyphen-drawn.patch`, `121f0ad1`) | yes | CSS text asks for it, and nothing is drawn there today |
| No graphics driver is loaded on a Linux machine with no graphics card (`no-driver-without-a-graphics-card.patch`, `923ba6f9`) | yes | only for a host whose windows may start on the CPU painter |
| Assistive clients read native popups on macOS (`popup-accessibility-macos.patch`, `67f4b89f`) | yes | with the popups' adapter it stands on; no private interface is used |
| A viewport at its end keeps it when its width and height change in one step (`kept-end-before-layout-shift.patch`, `24870d5b`) | yes | a plain fault of `keep_end_in_view` with a virtual list |
| A window that is there can be given a parent, and let go of it (`transient-parent-at-run-time.patch`, `5a8a5e42`) | yes | the builders say it only before the app runs; any program of file dialogs needs it later |
| VoiceOver says and presses the rows of lists, tables and outlines (`voiceover-list-rows-macos.patch`, `9afc7e95`) | yes | plain faults of the macOS bridge |
| An overlay shown in a layer surface gives its Wayland surface, with a number that tells it from a later one (`overlay-wayland-surface.patch`, `5e470ddd`) | yes | a window and a popup give theirs already |
| An app answers the compositor's ping itself, from any thread (`wayland-ping-hook.patch`, `06c272d1`) | yes | only for an app whose own code runs off the thread that draws |
| A runtime icon can bring a drawing of its own for a display at scale 1 (`icons-fitted-at-scale-1.patch`, `54211f34`) | yes | as an option: an icon made any other way is drawn as before |
| A Wayland dialog leaves the screen while it has its parent (`dialog-unmapped-with-its-parent.patch`, `666801ef`) | yes | with the parent that can be given at run time |
| A virtual row inside boxes of its own keeps its place, and macOS goes by it (`virtual-row-places-in-slots.patch`, `83eae7fa`) | yes | an app that wraps its rows gets no numbers there today |
| VoiceOver says a row with nothing inside by its name alone (`voiceover-bare-rows.patch`, `01210810`) | yes | small, and only for a row that keeps its contents from readers |
| What leaves is let go as unseen only if it has no ink by now (`unseen-exit-has-ink-by-now.patch`, `79ce3dba`) | yes | a plain fault: an element that was nearly whole vanishes after a late frame |
| A table on Linux tells its reader when another row is selected (`linux-table-row-selection.patch`, `f0b62a69`) | yes | a plain fault: nothing was said as the arrows moved |
| A table on Linux whose rows state their place is counted without its header (`linux-table-header-apart.patch`, `44833b14`) | yes | with the row places it stands on |
| A window can launch another app with a token that names it (`window-launch-token.patch`, `bb6af1ef`) | yes | an overlay has the call already |
| A list box on Linux says the size of its set, also with few rows built (`linux-list-box-size.patch`, `be3eb972`) | yes | a plain fault: a long list was said to have one item |
| A box that only arranges is a generic container (`generic-boxes.patch`, `ecfb01a3`) | yes | every keyed box was read as a panel |
| A frame that paints nothing keeps what is shown (`shown-through-a-reused-frame.patch`, `2d3ca9f3`) | yes | a plain fault: pictures on the screen vanished |
| The caret's blink wakes only for a change that shows (`caret-blink-unchanged-wakes.patch`, `b034f397`) | yes | fewer wakes, nothing to see |
| VoiceOver says a column header that takes a press as a sort button (`voiceover-sort-button-macos.patch`, `39db39f1`) | yes | the system's own tables tell theirs so |
| A table on Linux says when its row count changes, so a screen reader asks for it again (`linux-table-row-count.patch`, `657d2fc3`) | yes | a plain fault: a screen reader goes on saying the count it first read |
| What is inside a list's row says its place and the size of the list as they are now, also when only other rows changed (`a11y-row-insides-follow-the-list.patch`, `be2f9afa`) | yes | a plain fault: a row keeps the old size of its table until it is drawn anew |
| A Wayland window's first commit can be left to the app (`first-commit-hold.patch`, `32f6fcd0`) | yes | any app that names its windows for `xdg-session-management` needs it |
| One line of right-to-left text that fits its box stands by the interface and not by its first letter (`one-line-starts-by-the-interface.patch`, `451f0b41`) | yes | a list of names in several scripts has every name beside its picture, as `text-align: start` has it on the web |
| On Linux a control says that it opens something, and whether it is open (`linux-says-what-opens.patch`, `7dcd3452`) | yes | a plain gap: the elements say it, and the Linux bridge alone does not pass it on |
| A popup asks for its grab with the latest press, not with an older one (`popup-grab-older-press.patch`, `6fa58996`) | yes | a plain fault: after a key, an old press of the pointer counts as the newest again |
| A layer surface says that it has the keyboard (`shell-surface-says-its-focus.patch`, `11461fd3`) | yes | without it a screen reader is told nothing of the focus in a layer surface, a launcher or a panel; windows and popups say it already |
| A layer surface pastes (`clipboard-on-surfaces.patch`, `6dc0e9b9`) | yes | a program of layer surfaces can copy and not paste, on every compositor without data-control |
| A layer surface that is on no screen says so (`layer-surface-off-screen.patch`, `852aa258`) | yes | a plain gap: a surface that its compositor took off the screen is read as showing |
| A field in a popup copies and pastes (`clipboard-in-popups.patch`, `572bdc92`) | yes | a plain fault: a popup's runtime asks for the clipboard and nobody answers |
| A layer surface says what is live in it as it comes (`surface-says-what-is-live-as-it-comes.patch`, `f69051a1`) | yes | a surface that is shown for what it says, as a notification is, is never heard |
| With Control or the logo key, a layout without Latin letters is read as the American one (`commands-without-latin-letters.patch`, `91a69c6a`) | yes | Ctrl+Q was not Ctrl+Q in Greek, Hebrew or Bulgarian, whose Q key types an ASCII mark |
| A screen reader's own command opens a context menu (`assistive-show-menu.patch`, `20fcc443` to `00f47828`) | yes | a plain gap: the action is on the node and no adapter offers it to the system |
| A followed desktop setting may be a color, as the accent is (`desktop-setting-color.patch`, `41ee00b6`) | yes | a plain gap: the call leaves out every structure, so a program of layer surfaces hears of no other accent |
| What a live value moves lands, also in the middle of a glide (a commit of the fork, `1e16e3e98c`) | yes | a general fault with any live width: it follows its value late when it is gliding already |
| The inspect socket answers an action whose frame was dropped as unchanged, and its off-screen fallback keeps a frame that still shows (a commit of the fork, `7416b130`) | yes | since upstream drops unchanged frames on macOS, an action that changes nothing on screen waits for a present that never comes and times out |
| A wheel handler lets a delta scroll and still hears the gesture (`wheel-declined-but-heard.patch`, `65b29115`) | yes | a plain gap: a handler has to claim or give up a stroke at its first delta |

## The patches

### Linux: the event loop off the main thread

- **What**: on Linux, when `RUNE_ANY_THREAD` is set, Rune builds its event loop with winit's
  `with_any_thread(true)`, so the loop may run on a thread other than the process's main
  thread. Seven lines in `crates/rune/src/window/event_loop.rs`, behind
  `#[cfg(target_os = "linux")]`.
- **Why**: the single-context variant (specs/13-app-framework.md, section 4): the app's
  JavaScript runs on Node's main thread and the drawing loop on a thread of the native
  module's own, so a process has one JavaScript context instead of two. The proof measured it
  at about 10 MB less memory per app and a faster start (its `opt/README.md`). Wayland and X11
  allow an event loop off the main thread; macOS does not, so there the two-context model is the
  only one.
- **Who uses it**: `kit-backend-rune`'s `run_detached` sets the variable; `kit-react start
  --single` asks for it. Against an unpatched Rune, the renderer refuses to start and the launcher
  reports that the native module needs the patched renderer.
- **Upstream**: a small, opt-in change; a candidate to offer upstream when we contribute.

### Tunable scrolling physics

- **What**: a process-wide `ScrollPhysics` (`rune::set_scroll_physics`) in place of the
  constants behind touch and trackpad scrolling: the stretch past an end (coefficient and
  asymptote of the rubber band), the return to the edge (rate, the fraction of the speed carried
  into the stretch, and whether the return starts moving at once), and the momentum
  deceleration. `ScrollPhysics::RUNE`, the default, is Rune's behaviour unchanged;
  `ScrollPhysics::APPKIT` is the classic macOS model WebKit published in
  `Source/WebCore/platform/mac/ScrollAnimatorMac.mm` (revision `48bb35e344edb88bdd16767cf1e5db205e9fd3e4`,
  2011: `rubberbandStiffness` 20, `rubberbandAmplitude` 0.31, `rubberbandPeriod` 1.6, a stretch of
  the overscroll divided by the stiffness, and a return `(x0 + amplitude * v0 * t) * exp(-t *
  stiffness / period)`). When momentum crosses an edge the frame is split there, so the return
  starts from the speed at the edge. New file `crates/rune/src/scroll_physics.rs`; the rest is
  the constants read through it in `runtime/scroll/` and the momentum steps that used
  `SCROLL_DECAY`.
- **Why**: the framework's own scrolling follows classic macOS (D63) on every platform; Rune's
  defaults are iOS-like (a loose stretch and a long glide). The values we use and how they were
  fitted are in `kit/docs/backend.md`, "Scrolling physics".
- **Who uses it**: `kit-backend-rune` (`src/platform.rs`), from the core's
  `ScrollPhysics::MacList` (the default, the preset `APPKIT_NATIVE` below;
  `KIT_SCROLL_PHYSICS=renderer` restores Rune's).
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.

### Scrolling: release velocity from the events' own times

- **What**: the trackpad's begin, move and end are stamped with the input event's own time
  (`input_clock`, on macOS the event's timestamp) in place of the time the main thread got to
  them.
- **Why**: events queued behind a frame used to share one time, which skewed the velocity a
  flick is released with, and so the length of the glide.
- **Upstream**: a fix; a candidate to offer upstream.

### Scrolling: a Wayland scroll at the compositor's time for it

- **What**: `wayland-axis-event-time.patch` (this folder; the fork's commit d86d455f, tag
  pin-2026-12-22c). The Wayland seat stamps each axis frame with the moment its newest `wl_pointer.axis`
  or `axis_stop` happened. The event's time is the compositor's `CLOCK_MONOTONIC` in milliseconds
  (the input library's clock), which is the clock `Instant` reads on Linux. A time ahead of that
  clock, or more than a second behind it, is another clock's and gives no stamp.
  - The frame is queued as a timed window event (`QueuedEvent::TimedWindow`; the X11 loop
    delivers it as a plain one). The Wayland loop delivers it with that moment as
    `rune_window::unix::wayland::input_time`.
  - The host's `input::time::native` reads it for a wheel event, so the runtime's `input_clock`,
    which stamps the trackpad's begin, moves and end ("Scrolling: release velocity from the
    events' own times", above), is the event's own time. Nothing else changes: other input keeps
    the moment the host got to it.
  - For whoever ports it next: the host's `native` for Unix calls the window crate's Wayland
    module, which exists only with that crate's Wayland features. The host always turns them on,
    so it builds; a host built without them would need its own `None` there.
- **Why**: T404. The glide after a flick is launched from the speed of the last movements, each
  movement's distance over the time since the one before. On macOS that time is the `NSEvent`'s
  own timestamp (`native` there); iOS and Android have their own. On Linux, Windows and the web
  `native` gave nothing, so the time was when the host got to the event. A Wayland app busy
  drawing reads a flick's movements together, so its glide depended on the app's frames, not on
  the hand. Under our compositor in a container, the same flick, sent the same way, travelled 972,
  1616, 1904 and 4747 points in four runs of the old pin; with the patch, 2099 every time, which
  is what the launch and glide give the movements at their own times.
- **Whole milliseconds**: the protocol's time is in whole milliseconds, and a trackpad's
  movements come 7 to 8 ms apart, so one interval can be off by up to one millisecond in eight.
  - The release speed is each interval's speed (its distance over its time, at least 2 ms)
    averaged with a weight of 0.2 on the newest, from the last 16 movements, restarted after a
    pause of 0.2 s. So it spans about the last five intervals, and one interval's error is
    diluted.
  - Modelled on 17 strokes recorded on a laptop's pad, with their times cut to whole milliseconds
    at random phases: the launch speed varied with a standard deviation of 1 to 3%, 9% at worst.
    Small next to the fault this patch removes (0.5 to 3 times).
  - If it ever matters, the follow-up is the Wayland protocol that gives finer input times
    (`zwp_input_timestamps_v1`), in our compositor and here, not a change to this patch.
- **Tests**: in the framework, behaviour `flick` (`packages/components/test/flick.py`, shard 2):
  three made-up strokes under our compositor, each sent as an idle app reads it, a frame late
  (25 ms) and all at once after the lift. Each must travel within 3% of its expected distance, and
  the late readings within 10% of the first. Without the patch it fails, with travels that change
  from run to run. With it, on the remote machine (run 20261222-043419-f1b9): 2098.9, 2099.0 and
  2098.9 for the shortest flick, 1650.0, 1650.1 and 1650.1 for the second, 679.3, 679.2 and 679.2
  for the medium stroke.
- **Upstream**: a fix; worth offering (a Wayland event's time is the protocol's way to give it).
  X11's events carry a time too and keep the moment read; so does Windows.
- **In the pin since** 2026-12-22: `d86d455f` (tag `pin-2026-12-22c`), on `1ae1efae`.

### Scrolling: two fingers resting on a Wayland touchpad stop a glide

- **What**: `wayland-hold-stops-glide.patch` (this folder; the fork's commit 28df50bc, tag
  pin-2026-12-22f), written on `de03c1af`, in `rune-window`'s
  Wayland seat only (`seat/gestures.rs`, `seat/mod.rs`, `seat/pointer.rs`, `state.rs`). With the
  pointer-gestures manager at version 3, the seat takes a hold object beside its pinch.
  - A hold that begins with exactly two fingers on one of our windows, while no scroll of the
    fingers is going, becomes a `MouseWheel` of no movement, phase `Started`, source `Touchpad`:
    the event a macOS may-begin becomes. Its end, lifted or cancelled, becomes the same with phase
    `Cancelled`. Both carry the event's own time, as the axis frames do.
  - When the fingers begin to scroll (the axis frames' own `Started`), the hold is forgotten, so
    its later end cancels nothing. A closed window and a pointer that goes away end it.
  - One finger, three or more, a foreign surface: nothing.
- **Why**: T449. The owner, on the laptop: "when stopping the scroll by bringing my fingers down on
  the trackpad after a flick, it should stop instantly". The input library reports resting fingers
  as a hold, which our compositor forwards (D200). Taking it as the start of a touchpad scroll
  reaches the trackpad's catch, the one place a macOS touch reaches, with nothing new in the host,
  the runtime or kit (`kit/docs/scrolling.md`, "Fingers that rest").
- **Tests**: in the framework, behaviour `hold` (`packages/components/test/hold.py`, shard 2,
  under our compositor). At the pin it fails: a glide ran on 336 points after the hold was sent,
  and a return past the top went home under resting fingers. With the patch (remote run
  20261222-080147-66c6): 0.0 points after the hold, the stretch held and home after the lift, and
  a one-finger hold leaving the flick at 1650.2 of its 1650 points.
- **Upstream**: a feature on the protocol's terms; worth offering.
- **In the pin** since 2026-12-22: `28df50bc` (tag `pin-2026-12-22f`), on `32f51fd9` (tag
  `pin-2026-12-22e`, T371).

### Scrolling: a gesture across the only scrollable axis moves nothing

- **What**: `ScrollPhysics::cross_axis_inert` (on in the AppKit preset, off in Rune's own). A
  trackpad gesture that moves mostly along an axis nothing under the pointer can scroll scrolls
  nothing, in place of scrolling the other axis by its smaller share.
- **Why**: AppKit locks a gesture to its dominant axis; measured against it in the macOS test VM,
  a diagonal drag over a vertical list moved ours 320 pt and AppKit's 200 pt (kit/docs/scrolling.md).
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.

### Scrolling: a two-way viewport can pan on both axes at once

- **What**: `El::free_pan` on an `El::scroll_xy` viewport (off by default). A phased trackpad
  gesture that starts over it moves both axes from its first movement instead of locking to its
  dominant one: a small module, `runtime/scroll/free_pan.rs`, entered from `wheel_scroll_for`
  before the axis is picked. Each axis follows the fingers and stretches past its own edges;
  at the lift each is released from its own speed (the same `VelocityTrack` and release as a
  one-axis pan) through the per-axis elastic coast `Tx::fling` uses, which now enters the
  shaped return (`shaped_entry`) when a glide crosses an edge, as a touch coast does.
- **Why**: the owner asked for a canvas that pans with the trackpad in both directions;
  AppKit's scroll view does this with `usesPredominantAxisScrolling` off, with one glide per axis
  (measured in the macOS test VM, kit/docs/scrolling.md, "Both ways").
- **Tests**: the framework's `pan-both` conformance check (fixtures recorded from AppKit) and
  `pan.live.*`. The renderer's own tests were not written or run (its test binary is not built
  on our machines).
- **Who uses it**: `kit-backend-rune` (`src/view.rs`), for `<scroll horizontal vertical panning="free">`.
- **Commit**: `5132c7ee3231642a92023101765a1bd8bf4a71d7` on `patched` (2026-12-17, T134).
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.

### Scrolling: the platform's glide with the renderer's own edges

- **What**: `ScrollPhysics::system_momentum` (off in both presets). With the renderer's own
  trackpad scrolling on, a lift inside the content starts no glide of the renderer's: the
  platform's momentum events (macOS's momentum phase, told apart in the window host) move the
  list point for point. Where that glide would cross an end it stops there and hands the
  physics its speed, so the stretch and the return are the renderer's own; the rest of that
  momentum is ignored, as is momentum after a lift past an end. A touch stops the glide. A small
  state machine, `runtime/scroll/system_glide.rs`.
- **Why**: the owner asked for scrolling that matches macOS ("We need to get that 100% right").
  The glide after a flick is the system's own curve, which we can follow exactly; the edges are
  where the platform mode stops dead and ours is fitted to AppKit. This mode joins the two.
- **Tests**: unit tests come with the patch. They were never run: compiling Rune's test binary
  runs out of memory on our build machines. The framework's replay fixtures that checked it were
  retired with the mode.
- **Who uses it**: nothing since 2026-12-17: the scrolling mode `system-glide` was retired when the
  owner chose a native list's physics for our own scrolling (T020, T080). A candidate to drop at
  the next rebase.
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.

### Scroll bar: opt-in settings for an overlay bar drawn as the macOS overlay scroller

- **What**: five opt-in setters on the component crate's scroll bar style (`rune-kit-core`,
  `scroll_bar/overlay.rs`): `overlay()` (shown while scrolling and faded at rest whatever the
  system's scroll bar preference), `scroll_only_strip()` (the pointer anywhere over the shown
  bar's strip holds it up and widens the thumb, not only over the thumb), `edge(points)` (the
  thumb's gap from the edge; 2 by default), `widen(secs)` (the widen and colour spring) and
  `track_groove()` (the hover track drawn as a pill under the thumb, not across the whole strip).
- **Why**: the framework draws an overlay scroll bar to the numbers measured on a real AppKit
  scroll view (`kit/docs/scrolling.md`): a 3 pt edge gap, and a track that appears only under
  the pointer as an 11 pt groove. The stock bar has a fixed 2 pt gap, paints the track across
  the strip, and follows the system preference.
- **Defaults**: unchanged; every preset keeps its values.
- **Who uses it**: `kit/crates/backend-rune/src/scroll_bar.rs`, for every scrolling element
  unless the element opts out. This is the first use of the component crate (`rune-kit-core`)
  by the backend; only the bar comes from it.
- **Tests**: the commit adds strip tests. The crate's scroll bar tests on Linux: 98 pass, 1
  fails (`pose_chrome_tests.rs`, `held_overlay_bar_admits_mid_fade_opacity…`), and that one
  fails without this patch too (seen at `78297903e`).
- **In the pin since** 2026-12-16 (`6534f0781`).
- **Follow-ups** (2026-12-16, `1c2be8602`, opt-in as well): separate holds after a glide ends
  and after the pointer leaves the bar (`hold_after_glide`, `hold_after_leave`); the hold after a
  trackpad drag counted from when the fingers lift (`hold_from_lift`), for which the runtime tells
  each mounted scroll chrome that a gesture ended (`on_gesture_end`, a no-op by default); a track
  click that pages by the viewport less a set amount on a spring and repeats while held
  (`track_page`); and a knob length floored to a whole point (`whole_points`). Six tests in
  `scroll_bar/overlay_tests.rs`. The runtime hook is covered only by the framework's picture
  checks: the renderer's runtime tests do not compile within the memory our build machines allow.
- **Past an end and insets** (2026-12-16, `fd7c19454` and `848439235`, opt-in as well):
  `shrink_past_ends()` (a list stretched past an end shrinks its thumb by the share of the
  viewport the stretch leaves empty, held against that end, as measured on AppKit) and
  `track_ends(start, end)` (more room at the track's start and at its end, each its own, as a
  scroll indicator inset gives; the thumb runs, is sized and shrinks on the track between them).
  Presets unchanged. The crate's scroll bar tests on Linux: 106 pass, 1 fails, the same one as
  above. Used by `kit/crates/backend-rune/src/scroll_bar.rs` for the framework's
  `scroll-bar-inset-*` utilities and the automatic clearance of rounded corners.

### Surfaces: premultiplied BGRA frames

- **What**: `NativeSurface::set_premultiplied(true)` declares that the surface's BGRA frames
  carry premultiplied alpha. The frame shader then divides the colour by alpha before
  converting it to linear light, and premultiplies again; other formats and the default
  (straight alpha) are unchanged. About 80 lines in `crates/rune-media/src/native_surface/`,
  with a unit test of the uniform and a changelog entry.
- **Why**: the web view (docs/web-view.md). Chromium hands its frames over as premultiplied
  BGRA, as compositors do; read as straight alpha, every translucent pixel is darkened twice.
  With the patch, a colour chart page matches the browser's own compositing to within one level
  in 255.
- **Who uses it**: `crates/backend-rune/src/surface.rs`, for every surface a producer presents
  premultiplied frames to.
- **Upstream**: small and opt-in; a candidate to offer upstream.

### Continuous corners: the superellipse corner

- **What**: `corner_continuous` (negative radii) draws a superellipse corner in place of Apple's
  continuous corner: at a nominal radius r, a quarter of |x|^n + |y|^n = 1 with n = 2^1.5,
  spanning 1.25 r along each edge (clamped to half the shorter side); a pill (r at least half
  the shorter side) spans that half with n = 2^1.1. The distance is the superellipse norm's
  level over its gradient's length, so borders and rings a pixel or two wide stay even. The
  change is `sd_continuous` in each of its copies (the WGSL of `rune-render`, `rune-paint`,
  `rune-fx`, `rune-light` and `rune-media`; the CPU painter; `rune-light`'s CPU path;
  `rune-ref`), the constants `rune-paint`'s build step reads from `clip.wgsl` (`CONTINUOUS_K`,
  now the curve's reach of 1.25, `CONTINUOUS_N`, `CONTINUOUS_PILL_N`), the ring's radius in
  `runtime/paint/build/primitives.rs` (a continuous corner's nominal radius grows by the ring's
  offset over 1.25; a pill's by the offset), and the two test oracles.
- **Why**: the owner asked for corners whose curvature is continuous and that match the look's
  curve (`kit/design/tokens.md`, "Corners"). Apple's curve, which Rune drew, sits further in
  and reaches 1.53 r along each edge; its pill is flattened at the ends, and a ring around it
  was uneven.
- **Precompiled shaders**: the macOS and iOS Metal libraries (`*.metallib`) and their tables are
  regenerated for the new shader source (2026-12-16, with Xcode's Metal compiler on a Mac), so
  the GPU path on macOS uses precompiled shaders again and Rune's own freshness test of the
  libraries passes. The shader source is printed by a small standalone program, not by Rune's
  `scripts/precompile-metal-shaders.sh`, which compiles Rune's whole test suite at full
  optimisation to do it and ran a 32 GB Mac out of memory. **Known gap**: the precompiled Windows
  shaders (DXBC) are not regenerated; to do when Windows becomes a target.
- **In the pin since** 2026-12-16 (`5c1ddd2d7`, three commits). Before that date this section
  described a patch that existed only in a working copy: the framework drew Rune's own
  continuous corner until then.
- **Who uses it**: every element with `corner-continuous` (`kit-backend-rune`).
- **Upstream**: changes what the continuous corner means; ours only.

### Text caret: a blink cycle with stepped fades, and the caret's share of the line

- **What**: `CaretStyle::cycle(CaretCycle)` gives the caret a blink made of four phases (solid,
  fade out, hidden, fade in), each fade drawn as a number of held opacity steps with one wake per
  step; `CaretStyle::extent(share)` sets how much of the line box the caret spans (default 0.8,
  unchanged). Any activity (a key, an arrow, a click) returns the caret to solid and restarts the
  cycle. Reduced motion, a system that asks for no blinking, and a long idle still keep the caret
  solid, as before.
- **Why**: the owner asked for the macOS caret ("rounded + fade in and out"). Measured on macOS
  (kit/docs/caret.md), its blink is solid, a stepped fade out, a hidden time and a stepped fade
  in; Rune's built-in pulse is a cosine that never goes below 15 % opacity and has no hidden time
  or hold, and its caret covers 0.8 of the line where the macOS caret covers all of it.
- **Tests**: unit tests come with the patch. They were type-checked only: compiling Rune's test
  binary runs out of memory on our build machines. The behaviour is checked from pictures in the
  framework (`kit/packages/components/test/behaviour.py`, the `caret.*` checks).
- **Who uses it**: `kit-backend-rune`, for every text input, from the theme's `--caret-*` tokens.
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.

### Motion: presence is opt-in

- **What**: `App::presence_opt_in(bool)`, off by default. When on, an element that sets no
  transition appears whole in the frame it is mounted and is gone in the frame it is removed, in
  every commit, where the renderer otherwise gives it a 0.3 s fade. It covers the elements the
  renderer builds for an app as well as the app's own (a scroll bar's wrapper and its viewport, a
  virtual list's rows), which a per-element setting from the backend cannot reach. An element
  that sets a transition keeps it.
- **Why**: the owner decided that motion is opt-in ("Can we disable the 'default fade' behavior
  across the board? It should be opt-in, not opt-out."). Measured before the patch: 25 of 75
  canvas entries faded in when shown, because every scrolling element's viewport was left on the
  default fade once its transition moved to the scroll bar's wrapper.
- **Defaults**: unchanged.
- **Tests**: a unit test comes with the patch and has never been compiled: building the
  renderer's test binary passes the memory limit of our build machines. The behaviour is checked
  on drawn frames in the framework (`first-frame.entries` in the conformance suite, `settled.*`
  in the behaviour suites).
- **Who uses it**: `kit-backend-rune` turns it on for every app.
- **In the pin since** 2026-12-16 (`a95c6675c`).
- **Rows**: a second commit (`5ebad690c`, in the pin since 2026-12-16) covers lists: under this
  setting a removed row whose exit has no effect and takes no time gives its space back in the
  same frame, where the renderer held it for 0.15 s and then closed it on a spring, which slid the
  rows after it. A row or list that asks for an exit keeps its closing motion.
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.

### Scrolling: a viewport whose content fits can still bounce

- **What**: `El::always_bounce_x(bool)` and `El::always_bounce_y(bool)`, off by default. A scroll
  viewport that opts in takes a precise trackpad pan or a touch drag on that axis although its
  content fits, stretches with the curve of an end, both ways, and springs back; it takes the
  drag ahead of a viewport around it. A wheel notch never bounces and no scroll bar shows.
- **Why**: the owner asked for it ("scrollers should have an option to bounce scroll even when
  not overflowing"). The renderer skipped any viewport with nothing to scroll and had no option
  for this.
- **Defaults**: unchanged.
- **Tests**: three unit tests come with the patch; they type-check and have never been run
  (building the renderer's test binary passes the memory limit of our build machines). The
  behaviour is checked on drawn frames in the framework (`bounce.always`, `bounce.always.lists`).
- **Who uses it**: `kit-backend-rune`, for `bounce-always-*` on `<scroll>` and the lists.
- **In the pin since** 2026-12-16 (`97a83b246`).
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.

### Scrolling: the glide through helpers, and a preset for a native macOS list

- **What:** two commits. The first (`c10f12dca`) changes no behavior: the glide after a fling, written out as an exponential at seven places, goes through four helpers (`glide_step`, `glide_distance`, `glide_time_to`, `glide_speed_after`) and a `ScrollPhysics::glide` field whose only variant is the exponential. The second (`6e3aa6d15`) adds what a native macOS list needs, all opt-in: a cubic glide (`Glide::Cubic`), the speed at lift taken from an average of the finger's movements (`Release::Average`, trackpad only), a settable top speed (`max_glide_speed`, 8000 as before by default), a stretch past an end that tends to the viewport's own length (`RubberLength::Viewport`), and the preset `ScrollPhysics::APPKIT_NATIVE`.
- **Why:** our glide was fitted to synthetic momentum; a native list was then measured and read (kit/docs/macos-scrolling-values.md, kit/docs/scrolling.md "As a native Mac list"). The existing presets do not change: 96 replay traces are byte-identical before and after both commits.
- **Used by:** the backend's mapping of the core's `MacList` physics, the framework's scrolling on every platform since 2026-12-17 (T080; the owner's choice, T020).
- **Not run:** the renderer's own tests (type-checked only).
- **In the pin since** 2026-12-16 (`6e3aa6d15`).

### Scrolling: a gain on the release speed

- **What:** one commit (`6b3104277`). `ScrollPhysics::release_gain`: a trackpad glide starts at the measured release speed times this, up to `max_glide_speed`. It is 1.0 in every preset, so nothing changes unless a physics sets it.
- **Why:** macOS starts its own glide at about 1.75 times what its finger events show (measured on 842 flicks of a real trackpad, kit/docs/scrolling.md "The glide after a flick"); without a gain our glide started at a third to a half of that speed.
- **Used by:** nothing since 2026-12-17: the classic scrolling that set it was removed when a native list's physics became the default (T080). A candidate to drop at the next rebase.
- **Not run:** the renderer's own tests (type-checked only, through the framework's build).
- **In the pin since** 2026-12-17 (`6b3104277`).

### Keyboard: Space held reports a press

- **What**: Space on a focused control that has an `on_pressing_change` handler reports `true`
  when the key goes down and `false` when it comes up, or when the window loses the keyboard, as a
  pointer press does from button down to button up. It is a second press observer beside the
  pointer's, so a key press and a pointer press each end on their own release. Return reports no
  press (it goes to the default button or presses a row at once). Activation is unchanged: Space
  still presses on key down. About forty lines in `runtime/input/` (`capture.rs`,
  `focus/keys.rs`, `physical.rs`, `pointer/press.rs`).
- **Why**: a control shows a press from the keyboard as it shows one from the pointer, as on
  macOS: the switch's thumb, the checkbox's box and the radio's circle follow their group's press
  through `on_pressing_change` (`crates/backend-rune/src/group_press.rs`).
- **Defaults**: an app with no `on_pressing_change` handler sees no change.
- **Tests**: none in the renderer (its test binary is not built on our machines). Checked on
  drawn frames in the framework: `*.space-held-shows-press` in the components' behaviour suite
  (`packages/components/test/spacepress.py`).
- **Not covered**: an element's own pressed look (`active:`, the renderer's press fill), which the
  renderer paints from the pointer's press only.
- **Upstream**: a candidate to offer upstream.
- **In the pin since** 2026-12-17 (`247f801a5`).

### Scrolling: a list keeps its end in view

- **What**: `El::keep_end_in_view`, an opt-in on a vertical scroll viewport, off by default. The
  rule: a viewport that is at its end when its own height or its content's height changes during
  layout is still at its end after that pass, in the frame drawn with the change, with no glide
  and no slack; one that is not at its end keeps its offset, as before. "At its end" means at rest
  and within a point of the end: a viewport that a hand is moving, that is gliding, coasting or
  bouncing, or that the app scrolls in the same frame, is left alone. A flag in `ScrollEdges` and
  a few lines in the frame's scroll step (`runtime/motion/tracks/scrolling.rs`, where the step
  takes the viewport's new extent from layout). It is not a `ScrollSpec` field because that
  struct is built by name in more than a thousand places across the renderer's crates.
- **Why**: a following list (`shouldFollowEnd`, the Messages thread) keeps its last row in view in the
  same frame (D70) when the compose field under it grows or shrinks by a line or the window
  changes height. The field grows inside the renderer on the keystroke's frame, before any app
  commit, so the app cannot do it itself. `ScrollSpec::stick_bottom` keeps the end too, but holds
  the room it gains and closes it on a spring, and follows growth by motion: with it, opening a
  conversation drifted over four frames.
- **Used by**: the backend's template lists with `follow_end` (`crates/backend-rune/src/template.rs`).
- **Defaults**: no viewport sets it unless asked, so nothing else changes.
- **Tests**: none in the renderer (type-checked only). Checked on drawn frames in the prototypes'
  behaviour suite: `messages.end-in-view-as-field-grows`, `messages.end-in-view-as-field-shrinks`,
  `messages.scrolled-up-rows-stay-as-field-changes`, `messages.end-in-view-as-window-resizes`.
- **In the pin since** 2026-12-17: on the fork it is `8816a847e` (applied from the patch file, so its hash differs from the one above). The backend's use of it and the four checks arrive with the Messages compose field (T016).

### Scrolling: a list keeps its end when its width and height change in one step (T307)

- **What**: `kept-end-before-layout-shift.patch` (the fork's commit `24870d5b`). The rule of
  `El::keep_end_in_view` reads where the viewport was before the layout moved its offset with a
  virtual list's rows (`ScrollState::shift_anchor`). An offset that something else moved since is read
  as it is, as before. When the rule moves a viewport to its end, the rows there are built in the same
  frame (`build_kept_end_cold`), and the rule is applied again to what measuring them changed.
- **Why**: rows that wrap anew at another width change height, and the layout moves the offset by what
  changed above the first row in view. The rule read the moved offset against the old end: a list at its
  end looked past it and was let go, and one short of its end by that same amount looked at it and was
  taken there. The rows had been built around the old place, so without the second half the first frame
  at the end does not draw them.
- **Used by**: template lists with `follow_end`. No viewport that does not keep its end changes.
- **Tests**: none in the renderer. Behaviour `list-ends`, `at-end.*` (each frame drawn) and `away.*`;
  without the patch `both-smaller`, `narrower-taller`, `height`, `many` and `away.near` fail, on both
  painters at scale 1 and 2.
- **Upstream**: goes with the rule it mends, which is ours.
- **Status**: proposed, not in the pin.
- **In the pin** since 2026-12-23: `24870d5b` (in `24870d5b`, tag `pin-2026-12-23g`), on `67f4b89f`.

### Focus: a window that loses focus keeps the pointer's place

- **What**: one commit (`4a46dd486`, on `8816a847e`). Losing focus still cancels presses, drags
  and a key-held press, and still ends hover. It no longer clears the pointer's position: the
  runtime keeps where the pointer rests (`PointerState::blurred_at`). The host's wheel, pinch and
  rotation paths take that point (`RuntimeCore::gesture_point`), and refocusing with the pointer
  still puts it back there. A real move or leave ends the rest. About thirty lines in
  `runtime/frame/wakes.rs`, `runtime/input/capture.rs`, `runtime/input/pointer/cursor.rs` and
  `input/host_events/wheel.rs`.
- **Why**: before, a window that lost focus (another window took the keys, or a switch to another
  app and back) dropped every scroll until the pointer moved, and a two-finger scroll moves no
  pointer. macOS scrolls an inactive window under the pointer. Found as T071: the test session's
  keyboard went after 500 s, and the lists check's flicks stopped moving its lists.
- **Kept**: hover stays off in an inactive window until focus returns or the pointer moves, as
  before (plain hover follows the position, so the rest is kept apart from it).
- **Tests**: none in the renderer (its test binary is not built on our machines). Checked on
  drawn frames in the framework: `blur.*` in the components' behaviour suite
  (`packages/components/test/blur.py`). The two scroll checks fail without this patch and pass
  with it; the held press is cancelled either way.
- **Upstream**: a candidate to offer upstream.
- **In the pin since** 2026-12-17: on the fork it is `e9b387047` (applied from the patch file, so its hash differs from the one above), the pinned commit.

### Text caret: hung from the drawn baseline

- **What**: `CaretStyle::baseline(above, below)`, an opt-in span for the caret given in points
  above and below the baseline of its line, in place of a share of the line box centred on it.
  The baseline is rounded to the device pixel the way the glyphs' baseline is
  (`(origin + baseline × scale).round()`, as in `glyph_emit`), then each end of the caret is
  rounded to a whole device pixel from it. `TextFlow::line_baseline` (and the same on the custom
  measured layout) gives the baseline of the line holding a caret position; on a blank line (an
  empty field, an empty line of a text area) it is the base font's baseline (`blank_box`, as
  `first_baseline` takes it), so the caret there stands where it does beside text. Both callers
  of `caret_pixel_rect` pass it: a field's caret and its secondary carets. About seventy lines
  in `el/selection_style.rs`, `runtime/paint/helpers.rs`, `runtime/paint/content/text/field.rs`
  and, in `rune-text`, `layout/cursor.rs`, `measurer/layout.rs` and `paragraphs/flow.rs`.
- **Why**: the owner asked for the caret to match macOS's height (T048). AppKit draws it from
  round(ascender) above the baseline to round(descender) below, whole points at every scale
  (kit/docs/caret.md, "Height"). Centred on the line box, ours had the right height but sat 0.1
  to 0.6 pt low, by a different amount at scale 1 and scale 2: the glyphs' baseline is snapped
  to the pixel and the centred caret was not.
- **Used by**: `kit-backend-rune` (`paint::caret_style`), for every text input, when the theme's
  `--caret-extent` is `font` (the default): the core's rule (`CaretExtent::around_baseline`) on
  the ascender and descender of the font the field's text is drawn in.
- **Defaults**: `baseline: None`, the centred caret, unchanged. A field the app lays out
  (`El::text_geometry`) and positioned text keep the centred caret; kit uses neither.
- **Tests**: none in the renderer (type-checked by building; its test binary is not built on our
  machines; its test literals use `..CaretStyle::DEFAULT`, so the new field breaks none).
  Checked on drawn pixels in the framework: `packages/components/test/caret_height.py` (the
  `caret` group of the behaviour suite) at scale 1 and 2, light and dark: 12.0/3.0, 13.0/3.0 and
  14.0/3.0 pt above and below the baseline at 12, 13 and 14 pt, in a text area on its first and
  second line, within 0.02 pt; an empty field and a caret on a blank line on the same rows as
  beside text.
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.
- **In the pin since** 2026-12-17: on the fork it is `fe37b7e24` (tag `pin-2026-12-17e`), the pinned commit.

### Accessibility: the library's filter finds hidden ancestors in one walk

- **Dropped at the port** (`patched-2026-12-21`, T042). Upstream replaced AccessKit with its own
  layer, `rune-a11y`, so `accesskit_consumer` is no longer built.
- At the port, an assistive client adds at most 2.2 ms to a first visit, below what the pair
  left at the old pin. The numbers are in the table above.

- **What**: two commits. The first vendors AccessKit's consumer crate, `accesskit_consumer`
  0.39.3 (the version the lock file pinned; its checksum matches), exactly as published, under
  `vendor/accesskit_consumer`, and patches it in by name from the root manifest
  (`[patch.crates-io]`), as wgpu and winit are, so all four AccessKit adapters use it; the lock
  file loses only that crate's registry source. The second
  changes `common_filter` in `src/filters.rs`: it walks to the root once, keeps the depth of the
  farthest node with the hidden flag, and reads each ancestor's inherited hidden state from that
  (a node at depth d on the path is hidden exactly when d is at most that depth), in its
  recursion and in the search for the filtered parent at each level. The focus exception, the
  graft and role exclusions and the clip check are unchanged. About sixty lines, plus the test,
  `vendor/accesskit_consumer.patch`, `scripts/vendor-accesskit-consumer.sh`, a line in the
  renderer's `AGENTS.md` and a changelog entry.
- **Why**: with an assistive client reading a window, a first visit to a heavy screen spent
  about 12 ms on the drawing thread in the accessibility update, 70% of it in this filter
  (T075's profile). `common_filter` asked `is_hidden` (a walk to the root) for the node, then
  recursed into its parent, which walked to the root again, and the filtered-parent search at
  each level walked again for each ancestor it visited: quadratic in depth, and the adapters call
  the filter several times for each node they add. Our trees are 13 to 17 deep (every keyed box
  is a group). The owner chose this fix (T088, option 1): same thread, same tree.
- **Why not the shorter change**: testing only the node's own hidden flag and leaving ancestors
  to the recursion is not the same filter. A text run or generic container under a hidden
  ancestor would be excluded alone instead of with its subtree, and a focused ancestor stops the
  recursion where `is_hidden` does not stop; the test fails on it. A cache per node would still
  leave the filter's own walk up its ancestors, so it could at best halve what remains, at the
  cost of state kept in the tree.
- **Tests**: `filters::same_as_reference` in the vendored crate keeps the published filter as the
  reference and compares the two on every node of 1,500 generated trees (about 160,000 nodes):
  chains, wide trees and random deep trees; hidden nowhere, at the root, in the middle, at a leaf
  or anywhere; focus with and without an active descendant; clipping parents with bounds and
  transforms; graft nodes and a grafted subtree. The crate's 218 tests pass (Linux arm64); an
  off-by-one in the new code fails the test. The renderer's own tests are not run (type-checked
  by building kit). In the framework: the a11y checks pass with an assistive client reading, and
  the tree it reads (dumped over the session's AT-SPI bus on Bar, BarInsets, Compare and
  BounceLists) is byte-identical before and after.
- **Measured**: the filter alone, on a tree shaped like the heavy screens (660 nodes, 10 to 15
  deep, three calls a node, release build): 2.5 ms published, 0.8 ms patched. What is left is the
  filter's own walk up the ancestors, linear in depth, so about two thirds of the filter's share
  of the update goes, not all of it. First visits with an assistive client reading, press to
  frame, on hosted runners, one run each side (before: run 50171532904, the pin at fe37b7e24;
  after: run 50174996905), read as what accessibility adds to the same run's first visit with it
  off. arm64: Bar 8.6 to 4.9 ms, BarInsets 12.2 to 9.0, Compare 10.6 to 4.3, BounceLists 6.7 to
  3.5. x86_64: Bar 10.5 to 3.9, BarInsets 15.1 to 7.1, Compare 8.7 to 1.8, BounceLists 6.6 to
  2.9. So about 3 to 8 ms less a first visit on these screens, about half of what accessibility
  cost them; single runs, so each number carries a few ms of noise. On the build machine (arm64, dev canvas, medians of
  four interleaved rounds) the medians moved by 0 to 7 ms with a spread of 2x within each side,
  which does not settle it.
- **Other walks of the same shape, not changed**: `transform()` (and so `bounding_box()`) walks
  to the root, and the clip check asks it at each level whose filtered parent clips; the
  sibling searches in the clip check and the AT-SPI adapter's `index_in_parent` and `cache_node`
  run the filter on each preceding sibling (quadratic in the number of siblings, when a list's
  rows are added); the inherited text attributes (`text.rs`) walk to the root per query. None
  showed in the profile.
- **Not measured**: macOS. The macOS adapter uses the same `common_filter`, so it should gain
  the same way; it was not measured (not on the owner's Mac; the macOS test VM was not used).
- **Licence**: MIT OR Apache-2.0 (the crate's manifest and source headers). The published crate
  ships no licence files, as the fork's other vendored accessibility crates do not; the next
  rebase can add the texts for all of them at once.
- **Upstream**: a fix with no change of behaviour; a candidate to offer upstream (to AccessKit).
- **In the pin since** 2026-12-17: on the fork it is `bb1be3717` (tag `pin-2026-12-17f`), two
  commits on `fe37b7e24`, the pinned commit.

### Rendering: the CPU painter draws a layer's own blur and a backdrop blur inside a layer

- **What**: the CPU painter draws a layer's own blur and a backdrop blur inside a layer: each
  paints through a buffer of its own (the quarter-turn path, upright), blurred with the backdrop
  blur's pyramid. A layer that blurs (`El::blur`), and a layer drawn as one (below full opacity,
  or blurred) that holds a backdrop blur, paint their contents into a buffer before the tiles
  paint, as a layer turned by a multiple of 90° already did (`raster/turn.rs`); the buffer is
  grown by the blur's reach (3 sigma and 2 pixels) and blurred in place with the same pyramid as
  a top-level backdrop blur (`backdrop::blur_buffer`), and a backdrop blur inside it runs at
  depth 0 there, so its backdrop is that layer's own drawing, as on the GPU. `needs_gpu` no
  longer reports these two cases. About 100 lines in four files of `render/cpu_boot`; no new
  dependency; the GPU path is untouched.
- **Why**: before it, every Linux picture and the CPU path drew `blur-*` without its blur
  (measured sigma 0.3 pt at every radius) and a backdrop blur inside a translucent parent
  unblurred (T061). The canvas stage's image background is drawn with `blur-2xl` and `blur-xl`.
- **Measured** (T061, `packages/components/test/blur.mjs`): element blur at radius 4/8/20/30 pt
  measures sigma 3.9/7.7/20.3/26.8 pt at scale 1 and 2, within 4% of a Gaussian's profile; the
  backdrop blur inside a parent at 95% opacity removes the 1 pt stripes under it (contrast 0.00,
  from 0.85).
- **Limits**: at radius 30 the CPU painter's element blur is about 10% narrow (26.8 pt against
  the GPU's 29.7; the pyramid, not a Gaussian). A backdrop blur whose enclosing layers all draw
  straight into their parent (opacity 1, no blur) is still drawn unblurred.
- **Upstream**: a candidate to offer upstream with the CPU painter's other work.
- **In the pin since** 2026-12-17: on the fork it is `e969bf634` (tag `pin-2026-12-17g`), one
  commit on `bb1be3717`, the pinned commit.

### Rendering: the CPU painter keeps a backdrop blur while nothing under it changed

- **What**: the CPU painter's `BlurScratch` keeps up to 8 backdrop-blur results (48 MiB at most,
  counting the sampled pixels and the results; trimmed and released with its other blur
  buffers). A record is looked up by its plan (levels, share, region, origin, pyramid size) and
  the viewport; when the window pixels it samples (its region plus the taps' one pixel) are byte
  for byte the ones it last blurred, the kept result is copied in instead of blurring again. The
  pyramid is a pure function of those pixels and that plan, so the frame is bit-identical. A
  record that moves pays one comparison of its plan (its pixels are kept only once the plan has
  held for a frame); one over pixels that change every frame pays a comparison and two copies.
  One new file, `render/cpu_boot/backdrop/keep.rs`, and a call in `raster.rs`; the GPU path is
  untouched.
- **Why**: a dragged window with translucent chrome spent most of its frame on blurs that were
  computed again every frame, the still window's chrome, the menu bar and the dock included
  (T135, step 3; `kit/docs/drags.md`). Measured on Linux, the Materials desktop's Files window
  dragged for 3 s, median per frame, keep off against on: encode 41.9 to 28.8 ms at scale 1 and
  102.6 to 82.2 ms at scale 2 with translucent chrome; the delay from a move to its frame 50.6 to
  39.0 ms and 112.5 to 92.5 ms.
- **Who uses it**: every window the CPU painter draws (Linux pictures and the software path); it
  is on by default. `RUNE_CPU_BLUR_KEEP=0` turns it off (every record blurred every frame, as
  before). The prototypes' `blur-keep` checks run the Materials desktop both ways: the same
  pixels in ten pictures, and encode at most 0.9 times as long with the keep on.
- **Upstream**: a candidate to offer upstream with the CPU painter's other work.
- **In the pin since** 2026-12-17: `4ea55727318b85b263cfedba8dbfc12b935b81f9` on `patched`, one
  commit on `5132c7ee3`.

### Scrolling: an edge fade whose length grows with the scroll

- **What**: `ScrollFade::reveal(width, rest, distance)`, a third scroll fade mode beside
  `strength` and `feather`, with `share(fraction)` and `inset(points)`. Each edge of the viewport
  fades on a linear ramp from nothing at the edge over a length that is `rest` points while nothing
  is hidden past that edge and grows to the full length (`width`, at most `share` of the
  viewport's length less its insets) on CSS `ease-in-out` over the first `distance` points hidden;
  `inset` moves the viewport's clip in at that edge, so what is drawn there is clear and the fade
  ends there. `with_end` gives the end its own. A reveal fade mirrors in a right-to-left viewport.
  About 155 lines in `el/scroll/fade.rs`, `runtime/scroll/edge.rs` and one line in
  `runtime/paint/build/layers/scroll_fade_blur.rs`.
- **Why**: the owner asked to try the reference app's sidebar fade (T149): small at rest at an
  end, growing over the first 96 pt scrolled away from it, 12% of the scroller up to 40 pt. The
  renderer's two modes fade by strength or as wide as what is hidden, from nothing; neither has a
  fade at rest or an eased growth.
- **Defaults**: unchanged; the existing modes are untouched (a reveal fade alone mirrors in
  right-to-left).
- **Who uses it**: `kit-backend-rune` (`src/scroll_fade.rs`), for `scroll-fade-*` on `<scroll>`
  and the lists, from the core's rule (`kit_core::scroll_fade`).
- **Tests**: none in the renderer (type-checked by building the framework). Proven on drawn
  frames of the software painter at scale 1 and 2 by the `fade.*` behaviour checks
  (`packages/components/test/fade.py`): lengths at six offsets, the minimums, a hard edge at rest
  0, a clear inset, nothing drawn at rest, the scroll bar unfaded, keyboard reveal. The GPU painter
  was not run.
- **In the pin since** 2026-12-17: on the fork it is `94b58ee9`, one commit on `4ea55727`.

### Gradients: a linear gradient toward a corner

- **What**: `El::linear_gradient_to_corner(x, y, stops)` (x 1 right or -1 left, y 1 bottom or -1
  top), a new geometry `GradientGeometry::LinearToCorner`. The angle is resolved in the paint
  build, where the box's size is known, as `atan2(x * h, -y * w)` (CSS's: the gradient line points
  into the corner's quadrant, perpendicular to the line through the two neighbouring corners;
  for a box twice as wide as tall, `to bottom right` is 153.4 degrees), then drawn as a linear
  gradient. A right-to-left container mirrors it as it mirrors a linear one; the CSS export writes
  `linear-gradient(to bottom right, ...)`. Five files under `crates/rune/src/` (`el/direction.rs`,
  `el/visuals/mod.rs` and `paint.rs`, `runtime/paint/build/primitives.rs` and
  `snapshot/node.rs`) and `runtime/web/export/css.rs`.
- **Why**: Tailwind's `bg-linear-to-br` and the other corners are CSS `to <corner>` gradients,
  whose angle depends on the box's proportions; `El::linear_gradient` takes a fixed angle, and the
  backend does not know the laid-out size when it builds the element (T151: on a 192 x 96 box each
  corner was off by up to 34 levels of 255 against Chromium).
- **Defaults**: unchanged; `linear_gradient` is untouched.
- **Who uses it**: `kit-backend-rune` (`src/paint.rs`), when the core's gradient names a corner
  (`kit_core::Gradient::corner`).
- **Tests**: none in the renderer. "Gradients: every direction" against Chromium's drawing
  (`packages/components/test/gradients.mjs`, in the picture suite): all 48 swatches, the four
  corners on the 2:1 box included, at scale 1 and 2.
- **In the pin since** 2026-12-18: on the fork it is `f3484354`, one commit on `94b58ee9`.

### Rendering: a crisp shadow follows the box's continuous corners

- **What**: an outer shadow with no blur (a ring from a spread, or an offset copy) on a box with
  continuous corners takes the box's own corners, grown by the spread (radius r + spread,
  continuous) instead of circular ones. Around the grown box such a corner lies within 3 percent
  of the spread from a true offset of the box's curve at every point, and a ring's inner edge
  within 0.03 pt of the box's edge for a 1 pt spread. About 15 lines in
  `crates/rune/src/runtime/paint/shadow.rs`. Blurred shadows keep circular corners: the shader's
  analytic Gaussian has no superellipse form, and under them the two curves differ by at most
  0.54 pt at r = 18 (0.03 r, in the corner's middle), against blurs of 2 pt or more in kit's
  tokens.
- **Why**: the window's dark outline (a 1 pt spread in the window shadow tokens) lay on circles
  while the window's fill, clip and hairline follow the continuous curve: it thinned to 0.46 pt in
  the middle of the corner and stood up to 0.13 pt off the window near its ends (T168, the owner:
  "The multiple borders collapse in the middle of the circle"). The same on both painters.
- **Defaults**: circular corners are unchanged.
- **Who uses it**: every shadow token with a spread and no blur on a continuous corner: in dark,
  the outlines of `shadow-xs` to `shadow-xl`, `shadow-menu`, `shadow-floating`,
  `shadow-dialog`, `shadow-window` and `shadow-window-inactive`; `shadow-2xs`'s crisp 1 pt drop.
- **Tests**: one unit test in the renderer (`crisp_shadows_take_continuous_corners_grown_by_the_spread`,
  `runtime/paint/shadow_tests.rs`; not compiled on our side, as the renderer's suite is not).
  `packages/components/test/window-edge.mjs` (in the picture suite) measures the width of the
  frame's hairline, a 1 pt spread outline and the content card's hairline at seven points of the
  corner against the straight edges, at scale 1, 2 and 3, light and dark: all within 0.2 device
  px; at the previous pin the outline fell to 0.59, 1.06 and 1.37 px against 1, 2 and 3.
- **In the pin since** 2026-12-18: on the fork it is `da7da3d4`, on `f3484354`.

### Rendering: the CPU painter on Wayland reports a frame's presentation

- **What**: when something waits for a frame's presentation (`Tx::after_presented`,
  `App::on_frame_presented`, a pending confirmation), the CPU painter's Linux frame asks the
  compositor for `wp_presentation_feedback` on the commit it is about to make (the GPU path's
  condition), and the frame's `after_presented` callbacks wait for that feedback instead of the
  next event-loop turn after the commit. A newer commit carries callbacks still waiting on an
  earlier one, and a frame waited on that changed nothing is sent whole, so that there is a commit
  to report on. Without a waiter nothing changes. X11 and other platforms are unchanged. About 50
  lines in `crates/rune/src/window/cpu_first/frame_host.rs` and `window/linux/cpu_frame.rs`.
- **Why**: a test that captures the screen after `Tx::after_presented` could see an older frame:
  on the CPU path the callback ran on the next loop turn after the commit, before the compositor
  had shown it (T173, a picture check that compared frames from before the state the tree
  reported, on a slow runner).
- **Defaults**: unchanged without a waiter.
- **Who uses it**: `kit-backend-rune`'s `present` request (the inspector), which the test
  library's screenshot goes through.
- **Tests**: none in the renderer. Measured on Linux (sway, the CPU painter): the callback for a
  forced frame reports `Presented(Some(at))` from the compositor, 13 to 22 ms after it was asked
  for; before, `Presented(None)` on the next turn, about 1.5 ms.
- **In the pin since** 2026-12-18: on the fork it is `950b7f0a`, on `da7da3d4`.

### Text selection: a field's highlight as tall as its caret

- **What**: `CaretStyle::selection_follows()`, an opt-in setting beside the caret's span. With it,
  a field's selection highlight spans, on each line, what the caret spans there (its `baseline`
  span, or its share of the line box with its inset), computed by the same function as the caret
  (`caret_line_span` in `runtime/paint/helpers.rs`) so each end lands on the caret's device
  pixel. Lines are told apart by their baseline (every box of a line carries the line's); from the
  second selected line on, a line's highlight reaches up to the bottom of the line above's, so a
  selection over several lines has no stripe between lines. About 75 lines in
  `el/selection_style.rs`, `runtime/paint/helpers.rs`, `runtime/paint/content/text/field.rs` and
  `runtime/selection/selectable/runs.rs`, and a changelog entry.
- **Why**: the owner asked for the selection to be the caret's size (T181: "They should be the
  same size"). The caret hangs from the baseline (above), shorter than the line box, so the
  highlight beside it was taller (18 pt against 16 for 13 pt text). AppKit draws both the same,
  and continuous over several lines (kit/docs/caret.md, "Selection").
- **Used by**: `kit-backend-rune` (`paint::caret_style`), for every text input.
- **Defaults**: `selection_follows: false`, the highlight on the line box, unchanged. Selectable
  text that is not a field (no caret) keeps the line box.
- **Tests**: none in the renderer (type-checked by building; its test literals use
  `..CaretStyle::DEFAULT`). Checked on drawn pixels in the framework:
  `packages/components/test/caret_height.py` at scale 1 and 2, light and dark: the highlight's
  top and bottom are the caret's in every field size and the text area, and over several lines
  (a wrapped paragraph, a blank line, a selection ending at a line's start, a line holding two
  boxes of mixed direction) no row is unpainted between the first line's caret top and the last
  line's caret bottom.
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.
- **In the pin since** 2026-12-18: on the fork it is `30d8d9a9`, on `950b7f0a`.

### Backdrop blur: read the window through layers that only fade or move (GPU)

Not in the pin since the move of 2026-12-21, which parked it. "Backdrop blur: what is behind a layer
that fades or moves", below, is its successor, written anew (T1123).

- **What**: a backdrop blur inside layers drawn into targets of their own only because they fade
  or move (opacity below 1, a fade, a rotation, a 3D turn, a scale along one axis) reads the
  window behind them, through their transforms, at every frame, instead of the empty layer. The
  entry point that owns the frame's pass decides it per call, from the split's own planning;
  where it can't, the layers are drawn as before and the blur reads its layer alone. New
  `rune-render/src/layers/see_through.rs` (about 800 lines) and wiring in `layers/encode.rs`,
  `layers/rest.rs`, `backdrop_blur/draw.rs`, `damaged/draw_armed.rs`, `draw/frame.rs`,
  `scaled.rs`, `pass/split.rs`, `residency/layer_pools.rs` and `warm.rs`; a doc change on
  `El::backdrop_blur` and a changelog entry. The commit's message holds the design, the limits
  and the measurements.
- **Why**: the owner saw the window's chrome lose its blur while a window opened or closed with
  a fade and a turn (T182).
- **Limits**: the software painter is unchanged (a blur in a fading layer reads that layer
  alone there, and it draws no turn); layers that filter or blend, isolate or hold a blur atlas
  stay Backdrop Roots; a frame with such a blur on screen is drawn whole; exact over an opaque
  window; a float window is clamped to 0..1 in what the blur reads; off on Apple's native Metal
  backend without the runtime WGSL compiler (our build has it).
- **Tests**: none in the renderer. In the framework: the `blurred-*` checks of
  `apps/prototypes/test/window-motion.mjs` (held part way through the opening and closing,
  light and dark), which pass on the GPU in the macOS VM and are gaps on the software painter.
- **Upstream**: changes what a blur inside such a layer reads; ours only.
- **In the pin since** 2026-12-18: on the fork it is `752c5e70`, on `30d8d9a9`.

### Scrolling: free panning at the edges

- **What**: two changes to a free-pan viewport (`El::free_pan` on `El::scroll_xy`,
  `runtime/scroll/free_pan.rs`), nothing else. While fingers pan it, `step_touch_scroll` asks
  `free_pan_hold` first, which keeps each axis's offset where the fingers put it (stretched past
  an edge included) instead of the at-rest clamp, follows a change of the content's or the view's
  size while held, and moves the pan's origin with it as `TouchEffect::Hold` does. And when the
  fingers lift while moving back towards the content from past an edge, the return starts at the
  speed that crosses the edge at the speed a glide from the fingers (the stretch undone) would
  have there (`through_entry`), so the per-axis coast glides on into the content. About 120 lines
  in `free_pan.rs` and `touch.rs`, and a changelog entry.
- **Why**: the owner found the canvas's stage "kind of buggy" at the edges (T220). Measured
  against AppKit's two-way scroll view with `usesPredominantAxisScrolling` off: a pull past an
  edge or a corner drew no stretch at all (AppKit 17 pt), fingers turning back from past an edge
  first made up the hidden travel and then jumped, and a flick back from a stretch stopped 71 pt
  in where AppKit glides on (kit/docs/scrolling.md, "Both ways: at the edges").
- **Used by**: `kit-backend-rune`, `panning="free"` (the canvas's stage).
- **Defaults**: only a free pan reaches either change; one-way views, two-way views locked to one
  axis, wheels, keys and touchscreens are unchanged.
- **Tests**: none in the renderer. In the framework: conformance `pan-both`, the checks
  `pan.edge.*` and `pan.corner.*` (`tests/lib/pan_edges.py`, AppKit fixtures in
  `tests/data/scroll-edges/`), and `scroll-replay` and the earlier `pan-both` checks unchanged.
- **Upstream**: ours; builds on our free pan.
- **In the pin since** 2026-12-18: on the fork it is `ecae9f02` (tag `pin-2026-12-18e`), on `752c5e70`.

### Overlays: a layer surface or nothing

- **What**: a new value of `WaylandSurface`, `LayerOnly`, chosen with `OverlaySpec::wayland`. It
  is a layer-shell surface as `Layer` is, except that it never falls back: where the compositor
  offers no layer-shell to this client, and off Wayland (macOS, Windows, X11), the overlay fails
  with `Availability::Unavailable` and a reason in `OverlayHandle::failure`, as a session-lock
  surface already does, instead of becoming an XWayland window, a toplevel or a macOS panel. Three
  places in `crates/rune/src/overlay/lifetime.rs` (the off-Wayland check and the fallback branch of
  `prepare`, and the Windows CPU path of `show` that must not take it), the variant and its
  documentation in `overlay/options.rs` and `overlay/configured.rs`, and a changelog fragment.
  `Layer`, the default, is unchanged; the enum is `#[non_exhaustive]` and every existing use
  compares with `SessionLock`, so nothing else changes.
- **Why**: the desktop's own pieces (`ShellSurface`, kit/docs/shell-surfaces.md) must never be shown
  as an ordinary window: a wallpaper in a window is a wrong picture, not a degraded one. The
  framework exits 69 with a reason when it gets this failure.
- **Tested**: applied to the fork's `patched` branch at `ecae9f022a149af592e8c3e94bc44e996630c4ce`
  (checked with `patch --dry-run -p1` against a clone at that commit; the paths are the fork's).
  Type-checked and proved through the framework's checks once it is on the fork: a shell surface
  under our compositor started as an ordinary client (no layer-shell offered) exits 69 with the
  reason; under sway (layer-shell offered) it is shown. The renderer's own tests are not run.
- **In the pin** since 2026-12-19: ec0203aa (tag pin-2026-12-19a). Who uses it: `kit-backend-rune`'s `shell.rs` (T242).

### Rendering: a view tree painted off screen on the CPU

- **What**: one public method, `Runtime::paint_on_cpu(painter, size, pixels)`, in
  `crates/rune/src/render/cpu_boot.rs` (37 lines; the file is `offscreen-cpu.patch` beside this
  one). It turns the frame a windowless runtime (`App::headless_runtime`) last built into the CPU
  painter's scene, fills the glyph masks it queued, and paints it into a premultiplied BGRA
  buffer. A frame with anything only the GPU draws is refused with the first such thing
  (`NeedsGpu`), never drawn without it.
- **Why**: the framework's off-screen pictures (kit/docs/pictures.md, T258), which the
  compositor's painter is built on, must render with no window, surface or GPU device. The CPU
  painter and the windowless runtime were both public already; the step between them was private
  to the renderer's headless tooling, so this is the smallest door.
- **Tested**: type-checked with `kit-backend-rune` against a clone of the fork at ec0203aa with
  the patch applied, then proved through the framework's `pictures` behaviour part. The
  renderer's own tests are not run.
- **In the pin** since 2026-12-19: e997ebc3 (tag pin-2026-12-19b); now 51400f37 (tag
  pin-2026-12-19c). Who uses it: `kit-backend-rune`'s `picture.rs` (T258).

### Headless state: a scope for a windowless runtime

- **What**: one public function, `rune::credentials::scoped_headless(f)`, in
  `crates/rune/src/credentials.rs` (10 lines; the file is `scoped-headless.patch` beside this one).
  It runs `f` under the guard the renderer's own scoped runs use (`HeadlessRuntimeGuard`), which
  marks only the calling thread headless while `f` runs.
- **Why**: `App::headless_runtime` marks the whole process headless for good (its system
  credentials become the in-memory store; dialogs, notifications, printing, `open_path` and sound
  go silent). Right for a scripted run, wrong for a window's app that renders an off-screen
  picture (kit/docs/pictures.md, T258): a canvas that rendered a frame piece would have lost its
  dialogs. The cost accepted: while a picture renders (1 to 10 ms), `open_path` and `reveal_path`
  are suppressed on every thread, as in any scoped headless run.
- **Tested**: type-checked with `kit-backend-rune` against a clone of the fork at e997ebc3 with the
  patch applied, then proved through the `pictures` behaviour part. The renderer's own tests are
  not run.
- **In the pin** since 2026-12-19: 51400f37 (tag pin-2026-12-19c). Who uses it:
  `kit-backend-rune`'s `picture.rs` (T258).

### Text selection: a field's selection over several lines as one shape

- **What**: `CaretStyle::selection_one_shape()`, an opt-in setting beside `selection_follows`.
  With it, a field's selection over several lines is drawn as AppKit draws it in a text view:
  every line the selection runs past the end of is highlighted to the text's edge on the side the
  line ends (the right for a left-to-right paragraph, the left for a right-to-left one), every
  line after the first from the edge it starts on, so a line in the middle, blank or not, spans
  the text's width, and the last line stops at its last selected character unless its line break
  is selected. Only the shape's outer corners are rounded: a box's top corners when no box on the
  line above meets it, its bottom ones when none on the line below does, so the joins are square
  and a selection within one line keeps its four rounded corners. The lines' boxes are the ones
  the renderer drew before, on whole device pixels, so they touch without a gap or a doubled row.
  About 140 lines in `runtime/selection/selectable/runs.rs` (`push_field_selection` and two
  helpers, `one_shape` and `paragraph_at`), `el/selection_style.rs`,
  `runtime/paint/content/text/field.rs` (the field's text edges passed in) and
  `runtime/paint/helpers.rs`, and a changelog entry.
- **Why**: the owner, on T207's question ("a selection over several lines has rounded corners on
  every line (macOS squares the joins), and a selected line's highlight stops at its last
  character (macOS runs it to the field's edge)"): "Round only at first and last line. Extend
  hightlights to end of line." Each line's highlight was its own rounded box, so two lines met in
  notches and the right side was ragged (kit/docs/caret.md, "Selection").
- **Used by**: `kit-backend-rune` (`paint::caret_style`), for every text field; only a field
  whose selection spans lines (text areas, multi-line fields) changes. Since T207's second answer
  kit's highlights are square (`SelectionStyle::set_corner_radius(0)`, "Text selection: one
  corner radius for every highlight"), so the outer corners this patch rounds are drawn square;
  its edge extension and its one box a line are what kit uses.
- **Defaults**: `selection_one_shape: false`, each line's boxes each rounded, unchanged.
  Selectable text that is not a field (`push_selection`, which joins words flowed as separate
  texts) does not read it.
- **Tests**: none in the renderer (type-checked by building; its test literals use
  `..CaretStyle::DEFAULT`, and the one full literal, `highlight_caret_style`, gains the field).
  Checked on drawn pixels in the framework: `packages/components/test/selection_shape.py` at
  scale 1 and 2, light and dark (three lines, a blank line, one line, right-to-left paragraphs, a
  paragraph that wraps, Select All over a trailing line break).
- **To drop it**: take `.selection_one_shape()` out of `paint::caret_style`; the renderer's
  default is the earlier drawing.
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.
- **In the pin** since 2026-12-21: 64c5dbfc (tag pin-2026-12-21b), on 51400f37. The tag
  pin-2026-12-21a points at the earlier tip, 51400f37, not at this commit (a tagging slip, left
  as pushed): do not use it.

### Text: one ring around a range that wraps

- **What**: `text-rings-one-shape.patch`. `El::ring_one_shape()`, an opt-in setting on a text. With it, the ring of a link (hover,
  press, keyboard focus) and of `El::span_ring` over a range that wraps is one outline around the
  line boxes, not one ring a line. Where the boxes of two neighboring lines meet, the stretch of
  edge they share is left out. Every corner, outer and inner, has the ring's radius, less only
  where a side is shorter than two radii, and the ring is as thick round a bend as along a side.
  A step's edge lies where the box that reaches further out has it, as
  that box's own ring would. Sides that differ by no more than a ring width, as where a
  wrapped line has no padding at its break, are drawn as one side. The outline is drawn as
  straight strips and one bend a corner on whole pixels, which never lie on each other, so that a
  half-transparent ring is never painted twice. Two boxes that share no more than two ring widths
  sideways, or have a gap between them, keep two rings. A box that joins no other is drawn as
  before, and each range has its own outline. One pass over a text's decorations
  (`one_shape_ring` in `runtime/paint/content/text/deco.rs`), drawn with the fills, per-side ring
  widths, per-corner radii and clip the painter has; no new primitive and no shader change. A bend
  is a new `PaintedDecoKind::RingBend`: its quad is twice the radius and clipped to the corner. A `span_ring` range on such a text is
  ringed by the links' own path, with no background span of the caller's, so that a ring drawn
  by a caller (a preview's forced focus) has the boxes a focused link has: before, it was a
  span's background box, a pixel or two lower and taller. About 200 lines there, and one flag
  beside `no_drag_selection` in the text's storage and its comparisons.
- **Why**: a link that wrapped had two rings that touched (T284; the owner: "would it be tricky to
  merge the area when there's overlap so that it's just one big area?").
- **Cost**: a text without the setting reads one flag. It is stored where the text's links already
  allocate, so it adds nothing for them.
- **Used by**: `kit-backend-rune` (`paragraph.rs`), for a paragraph with a ringed link.
- **Limit**: rows of a text grid (`runtime/paint/grid.rs`) are not joined; kit draws no link there.
- **Tests**: none in the renderer. In the framework: the canvas entry "Text: inline runs" and its
  checks in `packages/components/test/inline-text.mjs` (outlines a case, round outer corners).
- **Upstream**: opt-in, defaults unchanged; a candidate to offer.
- **In the pin** since 2026-12-26: `463df184` (tag `pin-2026-12-26s`), on `d6837cfe`.

### Scrolling: one path for every view, and when a lift glides

- **What**: a pan locked to one axis and a free pan let go, glide, stop and return through the same
  functions. (1) `scroll_touch::lift_speed`, used by `TouchEffect::Fling`, `free_pan_end` and
  `trackpad_release_catch`, is the speed an axis goes on with when fingers let it go; it holds
  `through_entry` (moved from `free_pan.rs`), so a flick back out of a stretch glides on into the
  content on every view, not only on a free pan. (2) `TouchEffect::Coast` calls
  `scroll_fling::step_elastic_coast` instead of its own copy; a new `CoastBrake::Trackpad` stops a
  glide that trackpad fingers let go at `DEFAULT_END_COAST_VEL` (1 pt/s) on both paths, where a
  free pan's stopped at the touchscreen's 10 (`ScrollState::coast_trackpad` says which).
  (3) A return caught by fingers and let go without moving starts with the shaped return's kick,
  as a free pan's and any still hold's do. (4) A free pan stretches horizontally only when the
  content is wider than the view (or with `El::always_bounce_x`), vertically always
  (`free_pan_stretches`). (5) `ScrollPhysics::min_lift_speed`: a trackpad lift whose last
  movement is slower starts no glide; 100 pt/s in `APPKIT_NATIVE`, 0 in the other presets
  (`VelocityTrack::release_for`, `last_speed`). About 160 lines changed in `touch.rs`,
  `free_pan.rs`, `fling.rs`, `trackpad.rs`, `scroll_physics.rs`, `types.rs`, `x/overflow.rs`,
  `motion/tracks/scrolling.rs`, and a changelog entry.
- **Why**: the owner, 2026-12-21: the same behavior and the same values for a view that scrolls
  one way and one that pans both ways, content that fits stretching "only vertically" as macOS,
  and a list that "still feels a little bit off" (T220; kit/docs/scrolling.md, "One behavior, one
  way or both", "When a lift glides").
- **Used by**: `kit-backend-rune`, every scrolling element.
- **Defaults**: (1) to (4) change every view under trackpad fingers as described; touchscreens
  and `Tx::fling` keep their 10 pt/s stop; (5) only under `APPKIT_NATIVE`.
- **Tests**: none in the renderer. In the framework: `scroll.same.*`, `pan.fits.*`
  (`tests/lib/pan_same.py`) and `scroll.lift.*` (`tests/lib/scroll_lift.py`) printed KNOWN with
  the earlier pin and pass with the patch; `scroll-replay`, `mac-list` (its headless part) and
  the earlier `pan-both` checks pass unchanged with it.
- **Upstream**: ours.
- **In the pin** since 2026-12-21: 65f15ce8 (tag pin-2026-12-21d), on 65c4b770 (tag
  pin-2026-12-21c, a Linux-only `wayland_toplevel` patch), which is on 64c5dbfc (tag
  pin-2026-12-21b, the selection shape above); written against 51400f37 and applied cleanly
  there.

### Linux: the window's Wayland toplevel

- **What**: `rune::wayland_toplevel()`, on Linux: the `wl_display` and the `xdg_toplevel` of the
  first window the calling thread made that is still open, as raw pointers, from winit's
  `WindowExtWayland` (`None` on X11, elsewhere, or with no window open). Seventeen lines in
  `crates/rune/src/window/displays.rs`, beside the window list `rune::displays()` reads, and its
  export in `lib.rs`.
- **In the pin** since 2026-12-21: 65c4b770, tag pin-2026-12-21c (on 64c5dbfc, tag
  pin-2026-12-21b).
- **Why**: our compositor's window shape protocol (`rouge_window_shape_v1`,
  `desktop/compositor/protocols/rouge-window-shape-v1.xml`) is asked for an `xdg_toplevel`, and
  the shape belongs to the window's own toplevel: a second connection cannot name it. The
  backend (`crates/backend-rune/src/shape.rs`) wraps the pointers on the window's own display,
  as Rune does itself for xdg-foreign (`platform/wayland/transient/wire.rs`). T258.
- **Upstream**: a candidate; winit exposes the same through `WindowExtWayland`, Rune keeps its
  windows private.

### Motion: a blur fade with any presence, by the node's size

- **What**: `presence-blur.patch` (this folder), written against 65f15ce8, in `rune-motion` only (about 100 lines changed in `transition.rs`, `lib.rs` and
  `scene/{phase,frame,travel,tree,intern,storage/slab}.rs`). (1) `Effect::kit_rules` keeps a
  presence blur on an effect that travels (it set it to 0: "sliding content stays sharp"), and
  caps it at 12 points instead of 4. (2) A new lane, `Effect::sized_blur` (0 to 1): at 1 a blur
  of an eighth of the node's smaller side within 2 to 12 points, resolved in each frame from the
  size the node is drawn at (`sized_blur_sigma`) and added to `blur`. (3) The blur lanes follow
  the opacity's fade window (`opacity_window`) as the opacity does, so a roll's leaving digit is
  sharp while it is still whole. Reduced motion already drops a presence blur (`sample_fx_split`)
  and so drops the new lane too.
- **Why**: the owner, 2026-12-21, on the animated number: "It should blur fade and not just
  fade. That will be the case for many animations, so let's make sure we support that." (T283).
  A counter's digits roll (they travel), which the renderer's rule kept sharp; a panel's blur
  fade wants more than 4 points; and a blur fixed in points cannot suit both a 13 pt digit and
  a 300 pt panel without the framework knowing the size, which only the renderer knows.
- **Used by**: `kit-backend-rune` (`paint::transition`), for `blur-fade*` and `enter-blur` /
  `exit-blur`; the framework does not build against an earlier pin.
- **Defaults**: an effect without `sized_blur` (every one the renderer builds) is unchanged, but
  for (1): a renderer transition that both travels and blurs (none in the framework before this)
  now blurs.
- **Tests**: none in the renderer (its test binary is not built). In the framework:
  `animated-number.blur.*` and `blur-fade.*` (`packages/components/test/animated_number.py`).
- **Upstream**: ours.
- **In the pin** since 2026-12-21: 3c837460 (tag pin-2026-12-21e), on 65f15ce8 (tag
  pin-2026-12-21d), where it applied cleanly.

### Motion: a blur that trails the fade

- **What**: commit fa381538 on the fork's `patched`, in `rune-motion` only (`transition.rs`,
  `scene/phase.rs`, `scene/intern.rs`). A new field, `Effect::blur_trail` (1 to 4, identity 1),
  carried as a thirteenth presence lane that is not blended: at the opacity's presence `s` (through
  its fade window when it has one), the blur lanes (`blur` and `sized_blur`) are drawn at
  `(1 - s)^blur_trail` of the way from present to absent. At 1 the path is the one before. The
  trail is part of the transition's intern key, and `kit_rules` keeps it within 1 to 4.
- **Why**: the owner, 2026-12-21, on the animated number's blur fade: "We need it to fade out
  before the blur is too wide. Otherwise it looks a little like a puff of smoke.", then "I still
  see a little too much of the blur." (T283). With the blur in a straight line with the opacity, a
  leaving digit at half opacity was blurred by half the radius.
- **Used by**: `kit-backend-rune` (`paint::transition`), from the core's `Presence::blur_trail`
  (`blur-trail-1` to `blur-trail-4`; 1 when the style does not say). The animated number and
  CrossFade use 3.
- **Defaults**: an effect without `blur_trail` (every one the renderer builds, and every blur fade
  of ours but those two) is drawn as before.
- **Tests**: none in the renderer (its test binary is not built). In the framework:
  `animated-number.trail.*` and `blur-fade.*` (`packages/components/test/animated_number.py`),
  which read the blur against the opacity through the frame recorder.
- **Upstream**: ours.
- **In the pin** since 2026-12-21: fa381538 (tag pin-2026-12-21i), on d4eb1a3f (the scroll lift,
  below), 7a0aeb0b and c1e61dbb (the edge fade, below).

### Clipping: an edge fade's inset and bands, and a fading clamp

- **What**: three additions to the soft clip (`El::clip_fade`), and a clamp that fades.
  (1) `El::clip_inset(l, t, r, b)`: the clip and its fade end that far in from the box's sides,
  clear between. (2) `El::clip_band([Option<ClipBand>; 4])`: a side's fade and inset apply only
  to the pieces whose centre lies in a band of the other axis, measured from its start or its
  end; the others clip hard at the box on that side. On a banded side the element gives its
  subtree the clip of its box (so nothing past the inset is culled as it is drawn), and when the
  frame's walk leaves the element it puts the inset clip and fade on the pieces in the band
  (`runtime/paint/clip_band.rs`); nothing is drawn offscreen. (3) A soft clip set on
  a text leaf clips its own glyphs (`content/clip.rs`). (4) `El::max_lines_fade(n)` and
  `max_lines_fade_width(n, em)`: a clamp whose last kept line fades over its own end (its start
  for a right-to-left line) when lines were cut, in place of the ellipsis: the clamp's elision
  is skipped (`elision/fitting.rs`, `custom_elision.rs`), the layout keeps every line, the height
  stays that of the lines kept, and the last line's end is where its drawn pieces stop. A clamp
  that fits is drawn as the plain clamp. The inset and the bands mirror in a right-to-left
  element (`el/direction.rs`).
- **Why**: T315, an edge fade on any element (`edge-fade-*`) and a fade for cut-off text
  (`truncate-fade` with `line-clamp-*`), with a notification's text fading under the controls on
  its last line as the first use.
- **Limit**: a band is judged per drawn piece, by its centre. A single piece that straddles the
  band's edge (a filled box, a picture) fades whole or not at all; a paragraph's lines are pieces
  each. Shown on purpose by `ef.*.straddle`.
- **Used by**: `crates/backend-rune/src/edge_fade.rs` and `paint.rs` (`apply_text`).
- **Tests**: none in the renderer (its test binary is not built). In the framework: `ef.*`
  (`packages/components/test/edge_fade.py`) and `tf.*.clamp` (`truncate_fade.py`).
- **Upstream**: ours.
- **In the pin** since 2026-12-21: c1e61dbb (tag pin-2026-12-21f), on 3c837460 (tag
  pin-2026-12-21e); kit uses it from fa381538 (tag pin-2026-12-21i).
- **Later**: `clamp_fade_line` keeps an unused `r_exact` parameter (drop it or use it), and
  `close_clip_bands` walks the ancestors once per open band at each close (fine while bands do
  not nest deeply).
- **A debug build**: this patch added `clip_inset` and `clip_bands` to `VisualRareExtra` but not
  to the destructuring in `memo/verify/diff/visuals.rs`, which is compiled only with debug
  assertions; so from 91a388c5 on, a debug build of the renderer does not compile (E0027), and
  release builds (CI, the image, the canvas) do not see it. The fix names both and compares them
  as `clip_corners` is: `verify-clip-inset-bands.patch` (T480), the fork's f3f5be97 (tag
  pin-2026-12-22k) on af8e03d0, in the pin since 0642cfaf (tag pin-2026-12-22l).

### Scrolling: a lift past an end carries its own share into the return

- **What**: `ScrollPhysics::lift_carry`, beside `rebound_carry`: the fraction of the fingers'
  speed carried into the return when they lift past an end while still pulling outwards
  (`scroll_touch::lift_speed` through a new `lift_entry`; a lift moving back towards the content
  keeps `rebound_carry`; `rebound_entry`, which a glide that
  reaches an end uses in `fling.rs`, keeps `rebound_carry`). 0.273 in `APPKIT_NATIVE`; every other
  preset sets it to its `rebound_carry`, so nothing else changes. `shaped_entry` counts it. Two
  files, `scroll_physics.rs` and `touch.rs`, about 30 lines.
- **Why**: the owner, 2026-12-21: "I think out bounce scrolling, when at an edge, still allows us
  to go way farther than macOS." After a flick lifted past an end, ours went a median 9% deeper
  than a native list under real fingers, on 36 of its 37 recorded lifts; one factor on the speed
  term fits its whole returns (T331; kit/docs/scrolling.md, "A lift past an end").
- **Used by**: `kit-backend-rune`, through the `APPKIT_NATIVE` preset's 0.273 (the canvas's switch
  for 0.31 is gone since the owner's choice, 2026-12-22).
- **Defaults**: only `APPKIT_NATIVE` changes, and only after a lift past an end.
- **Tests**: none in the renderer. In the framework: `scroll.edge.lifts` (`tests/lib/
  scroll_edge.py`) fails with the earlier pin and passes with the patch.
- **Upstream**: ours.
- **In the pin** since 2026-12-21: d4eb1a3f (tag pin-2026-12-21h), the outward-only revision, on
  7a0aeb0b (tag pin-2026-12-21g, the first version, which carried `lift_carry` for a lift in either
  direction), on c1e61dbb (tag pin-2026-12-21f, T315's edge fade, unused by kit until its stage
  2 lands), on 3c837460. Written against 3c837460 and applied cleanly there. kit's pin is
  fa381538 (tag pin-2026-12-21i) since T315's stage 2.

### Appearance: a shell surface follows the system's on Linux

- **What**: an overlay on Linux takes the system's light or dark when it is answered or changed
  while the overlay is shown, as a window does. Three places, about 30 lines.
  (1) `platform/portal_appearance.rs`: `follow_wake(wake)`, beside `follow(window)`. The portal
  worker keeps the overlay's event-loop wake, held weakly, and calls it where it redraws the
  windows it follows: at the first answer, at the fallback's answer, and at each
  `SettingChanged`. (2) `overlay/pacing.rs`: an overlay registers its wake when it connects
  (Linux with `dbus`). (3) `overlay/any_host.rs`: each turn of a shown overlay on Linux rereads
  `preferences::dark()` and, when it differs, calls `theme_changed`, which macOS and Windows
  already do on a redraw.
- **Why**: T330. On the image, the development strip drew dark beside light apps. An overlay on
  a layer surface has no winit window: it starts dark, reads the appearance once when shown, and
  on Linux nothing told it of a later answer. On the image, the portal has no Settings backend,
  so the answer (the renderer's fallback, light) comes after the strip is shown. Windows got it
  through their redraw; the strip never did, and would not have followed a switch either.
- **Used by**: every `ShellSurface` (`kit-backend-rune`'s `shell.rs`); nothing in kit changes.
- **Limit**: the wake is the `dbus` feature's. Without it, an overlay takes a late answer only at
  its next turn for another reason (kit builds with `dbus`).
- **Tests**: none in the renderer. In the framework: `shell-appearance.change` and
  `shell-appearance.late` (`packages/components/test/shell_appearance.py`, under a stand-in
  Settings portal, `tests/lib/fake_portal.py`) fail with the earlier pin and pass with the patch;
  `.light`, `.dark` and `.none` hold the cases that already passed.
- **Upstream**: ours.
- **In the pin** since 2026-12-21: b928a1ff (tag pin-2026-12-21j), on fa381538 (tag
  pin-2026-12-21i). Written against fa381538; it applied to d4eb1a3f as well.

### Spelling: whether loaded dictionaries accept a list of words

- **What**: `rune::spell::accepted_in(language, words) -> Option<Vec<bool>>`, beside `suggest`
  (`lib.rs`), and its Linux part (`linux.rs`). On Linux with the `hunspell` feature it reads the
  dictionaries the checker has already loaded for that language (a tag, `en-US`, or a bare
  language, `en`, which matches every regional one), learned words included. It never loads or
  parses a dictionary and takes no lock it would wait for (`try_lock`, `try_read`): `None` when
  none is loaded, when one is busy, and on every other platform. About 40 lines, additive. The
  file is `spell-accepted-in.patch`.
- **Why**: T343. Kit's autocorrect rule (`crates/autocorrect`, D216) is ours and names no
  dictionary; it asks which of its candidates the user's dictionary accepts. Only the renderer
  holds the loaded dictionaries.
- **Used by**: `kit-backend-rune`, for the field's corrections (T343, stage 3).
- **Ports**: it names neither dictionary crate (`spellbook` here, `rune-hunspell` on
  `patched-2026-12-21`), and its context is common to both: `git apply --check` passed on
  b928a1ff and on 43560130.
- **Tests**: none in the renderer. Its body was type-checked against `spellbook` 0.4.2 in a
  stand-in with the same types before it was pushed; kit's build compiles it on every platform.
- **Upstream**: ours, with the corrector it serves.
- **In the pin** since 2026-12-21: 87c72d6d (tag pin-2026-12-21k), on b928a1ff (tag
  pin-2026-12-21j). At the port to upstream's head it is `abdd0afa`, applied clean, in every pin
  since.

### Text editing: a spelling corrector for typed words

- **What**: `rune::edit::set_spelling_corrector(Option<SpellingCorrector>)`, a process-wide hook
  (`substitutions.rs`). When a word ends (a space, Return or closing punctuation typed right after
  it; not an apostrophe, and not a quote while smart quotes are on) the edit model asks the
  corrector with the field's `model_id()` and the word, and puts the answer in as its own undo
  step, after the text replacements and before the smart dashes. Never in a secure field, with
  several carets, in code, or while a composition is open; a composition's own text is never
  asked about, a space committed after it is. Only a run of letters that starts the text or
  follows a space or opening punctuation is asked. Backspace right after a correction gives the
  typed word back, keeping what ended it (`input.rs`), and the word is then not corrected again in
  that place. With no corrector installed nothing changes. About 130 lines. The file is
  `edit-spelling-corrector.patch`.
- **Why**: T343. Kit's correcting rule (`crates/autocorrect`, D216) lives outside the renderer;
  only the edit model sees a word end as it is typed.
- **Used by**: `kit-backend-rune` (`src/autocorrect.rs`), for fields set to `correct`.
- **Ports**: its context is common to both tips: `git apply --check` passed on 87c72d6d and on
  43560130.
- **Tests**: none in the renderer. Driven before it was pushed by a stand-in program through the
  edit model's public interface (typing, Undo, Backspace, Return, a secure field, an apostrophe,
  an input method's commits, smart quotes); in kit, the behaviour part `autocorrect`.
- **The follow-up** (`edit-spelling-corrector-2.patch`, 4aa22e07): Undo right after a correction
  counts as giving the word back, as Backspace does; what is remembered about a field (the last
  correction, the words given back) is forgotten when the model's last copy is dropped, by a
  `Drop` on its identity; and the lock on what is remembered is never held across a call into a
  model, since that drop takes it.
- **Known limits**: the words given back (the last 64) are process-wide and kept by byte offset,
  so an edit earlier in the text leaves an entry stale (at worst the word is corrected again
  there; `autocorrect.input-stale` shows it). A quote typed while smart quotes are on ends no
  word (kit does not turn them on).
- **Upstream**: maybe; see the table.
- **In the pin** since 2026-12-21: 6e15acfd (tag pin-2026-12-21l), on 87c72d6d; with the
  follow-up, 4aa22e07 (tag pin-2026-12-21m). At the port to upstream's head they are `9f58fe70`
  and `525c3242`, applied clean, in every pin since.

### Text: fallback fonts loaded before drawing

- **What**: `fallback-fonts-before-drawing.patch` (this folder; the fork's commit 922c13dc) and
  `proposed/fallback-fonts-before-drawing-port.patch` (against the port's `patched-2026-12-21`,
  9f58fe70, where the same code lives in `rune-text-fonts` and `rune-host`). `App::fallback_fonts_before_drawing(bool)`,
  off by default, sets a process-wide switch at run start
  (`rune_text::set_fallback_fonts_before_drawing`). With it on, the text system never takes the
  background path for a system fallback font that is not cached: the background load's gate
  (`begin_async`, or `ensure_async_enabled` at the port) and its "enabled" test both answer no, so
  every path that would queue a background lookup loads on the thread that lays out the text, as
  headless runs and snapshots already do. About 40 lines.
- **Why**: T356; D70, the first frame is the settled one. A live window that meets a script none of
  its loaded fonts covers draws it at once with the fonts it has (missing-glyph boxes), loads the
  fallback on a background thread and lays out again when it arrives. On a loaded CI runner the
  first-frame check caught the frame of boxes on the canvas's Fade truncation entry (Hebrew).
- **Used by**: `kit-backend-rune` sets it on every app (`lib.rs`, where the `App` is made).
- **Cost**, measured on the remote build machine, 30 fresh starts per case (T356's log has the
  table): the frame that first needs a fallback takes 1 to 3 ms more when the font file is cold
  (up to 9 ms unloaded), about 4 ms more at the median on two busy cores, and nothing when it is
  warm; each such switch draws two frames instead of three.
- **Tests**: none in the renderer. In the framework: `fallback-fonts.first-frame`
  (`packages/components/test/fallback_fonts.py`, behaviour shard 2) showed the boxes in 51 of 60
  starts without the option and in none of 60 with it.
- **Upstream**: ours. Upstream chose the background load on purpose (a frame never waits on
  fontconfig); this patch gives it up for the first frame.
- **In the pin** since 2026-12-21: 922c13dc (tag pin-2026-12-21n), on 4aa22e07. The file
  `proposed/fallback-fonts-before-drawing-port.patch` is the same change for the port's tip.

### macOS: a window drawn on the CPU says when a frame was shown

- **What**: `macos-cpu-after-presented.patch` (the fork's commit `34f1f335`). The macOS software
  painter takes the callbacks of `Tx::after_presented` and answers them on the event loop's next turn,
  as the Linux and Windows ones do. A hidden window draws there too, so its callbacks wait for a frame
  drawn while it is shown. One constant removed, one method added.
- **Why**: T843. They were never taken, so never called, and a pending one keeps the window drawing
  with nothing changed (62 to 123 frames in 3 s on the workflow's runner). kit asks for the first
  frame that way (`first-frame`), and for each picture (`present`).
- **History**: macOS's CPU drawing never had it. The refactor that made one driver for the three
  systems (upstream's #5361) kept that as the constant `RECORD_AFTER_PRESENTED = false` and gives no
  reason.
- **Tests**: none in the renderer. In the framework: `os.mac.present.cpu.*`
  (`packages/components/test/present_mac.py`, the workflow's macOS job).
- **Upstream**: a candidate.
- **What it missed, and its follow-up** (`macos-cpu-after-presented-unchanged.patch`, `f17fb003`): a frame
  in which nothing changed hands nothing to the layer, so its callbacks waited for the next change, and
  the window never came to rest meanwhile. `present` asks for such a frame each time. A shown frame that
  callbacks wait on is now sent whole when nothing in it changed, as the Wayland CPU path does; a
  handover that failed is sent again by the same rule. Without it `os.mac.present.cpu.after-idle` and
  `.confirmed` fail.
- **In the pin** since 2026-12-23: `34f1f335` and, last of its commits, `f17fb003` (tag `pin-2026-12-23e`).

### A window at rest draws nothing once `after_presented` has answered

- **What**: `after-presented-quiet.patch`. When the word comes that a frame is on the screen, the
  window's next frame is a quiet one: what the callbacks changed is built first, and nothing is drawn or
  presented when that is what the screen shows already. One line, and a `must_use` on the method that was
  called in its place.
- **Why**: T1377. The place was meant to do this ("arming a quiet redraw check") and called
  `TimerFrame::quiet`, which only asks. So a window drawn on the card presented each frame that kit asks
  about twice: its first, those of `present`, and every one an app waits for (`notifyOnNextCommit`). The
  second took the window's frame callback, and the next change waited for another refresh.
- **Not changed**: a shell surface, which drew each such frame twice for a reason of its own (the next
  note). A
  window drawn on the CPU, whose own path presents nothing for a frame that changed
  nothing. A window that moves draws at each refresh with the patch and without it.
- **Tests**: none in the renderer. In the framework: behaviour `presented` (`presented.gpu.window.asked`
  and `.chain` fail without the patch; `.meanwhile` holds that a change made meanwhile
  is drawn). Thirty changes, each made as the word comes that the one before is on the screen, on a hosted
  runner with a software driver: 60 frames and 33.4 ms between two without it, 30 and 16.7 ms with it.
- **Upstream**: a candidate, a plain slip.
- **In the pin** since 2026-12-24: `378b346e` (tag `pin-2026-12-24m`), on `451f0b41`.

### A layer surface rests although its compositor draws nothing of its own

- **What**: `overlay-rests-with-compositor.patch`. An overlay rests, and so can take the quiet
  check, unless its compositor drew more than the UI pass in the last frame or the frame has compositor
  markers: the rule a window has. The trait that an overlay's app implements gains
  `compositor_draws_own`.
- **Why**: T1492. An overlay never rested with any compositor attached, and kit attaches its scenes to
  every shell surface, where they mostly draw nothing. So the menu bar, the launcher and the dock drew
  each frame that an app waits on twice, and the next change waited for another refresh.
- **Not changed**: a surface that shows a scene, or another compositor's own drawing, never rests, as
  before. A window has its own path.
- **What it changes besides**: a shell surface now rests as a window does, so a frame that only a timer
  asks for, and that changes nothing, presents nothing.
- **Tests**: none in the renderer. In the framework: behaviour `presented` (`presented.strip.asked` and
  `.chain` fail without the patch). Thirty changes in a shell surface on a hosted runner with a software
  driver: 60 frames and 33.3 ms between two without it, 30 and 16.7 ms with it.
- **Upstream**: a candidate: an overlay with an effect compositor attached never rests.
- **In the pin** since 2026-12-24: `707e8c59` (tag `pin-2026-12-24n`), on `378b346e`.

### A popup's runtime takes the app's presence, wheel and text settings

- **What**: `popup-runtime-settings.patch`. `PopupHost::set_settings` takes a `PopupSettings` (presence opt-in,
  trackpad momentum, font smoothing) and gives it to every popup runtime the host makes from then on, before
  its first content. Without the call nothing changes.
- **Why**: T1529. A popup in a surface of its own has a runtime of its own, made with the renderer's defaults
  whatever the app chose for its windows. So a menu that leaves its window faded in over a blur that was there
  at once, a flick in a popup's list stopped at the lift, and on macOS its letters were smoothed by the
  system's rules and not by its window's. On Linux the renderer's default for text is already ours.
- **Tests**: none in the renderer. In the framework: behaviour `popup-blur` (`blur.*.first` fails without
  presence opt-in, `flick.glides` without the momentum). The letters were compared once on a macOS runner: a
  row in a popup is the window's with the setting, and about 210 of its 1,600 pixels differ without it.
- **Upstream**: a candidate: an option of `App` that its popups lose.
- **In the pin** since 2026-12-25: `47666740` (tag `pin-2026-12-25o`), on `707e8c59`.

### An element can ask for the context-menu and vertical-text pointer shapes

- **What**: `element-cursor-context-menu-vertical-text.patch`. The element's `Cursor` has `ContextMenu` and
  `VerticalText`, by CSS's names, through winit's icon and through cursor-shape in a layer surface.
- **Why**: T100. The window layer has both, on macOS by a public interface and on Wayland by the protocol,
  and an element could not name them: both showed the plain arrow.
- **Tests**: none in the renderer. In the framework: behaviour `cursor-shapes`, those two kinds.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-25: `a49ff3f1` (tag `pin-2026-12-25o`), on `47666740`.

### An app can keep a held press through the blur its own popup causes

- **What**: `press-through-popup-blur.patch`. `Tx::keep_press_through_blur` keeps the press held now through the
  window's next blur. Every other blur cancels it as before, and the next press starts without it.
- **Why**: T1550. A menu in a surface of its own takes the keyboard with its grab while the button is still down,
  so the renderer canceled the trigger's press, and the menu closed again on any click longer than the grab's
  round trip.
- **Used by**: a tracked element that opens a popup (`range.rs`).
- **Tests**: none in the renderer. Shown in a trial with a press held for as long as a person does; the
  framework's checks come with the last part of T1550.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-25: `9d246b59` (tag `pin-2026-12-25p`), on `a49ff3f1`.

### A popup's host can run a closure with that popup's own Tx

- **What**: `popup-tx.patch`. `PopupHost::update_popup_tx` runs a closure with a `Tx` of the popup's runtime, for
  any content. The next commit applies what it asks together with a content set just before.
- **Why**: T1543. A scroll asked of the window's `Tx` does not reach a list in a popup, so it could only be asked
  from inside the popup, by a layout callback, after the frame that already had the new highlight: frames with
  no highlighted row as the arrow keys scrolled a long menu.
- **Used by**: `popups.rs` (`run_asked`).
- **Tests**: none in the renderer. In the framework: behaviour `long-menus`, the arrows in a surface.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-25: `d851b8a4` (tag `pin-2026-12-25p`), on `9d246b59`.

### A window drawn whole tells the compositor only what changed

- **What**: `window-present-damage.patch`. On Wayland, every presented frame of a window is compared with the last
  one, as layer-shell surfaces' already are (`PresentDamage`), and a frame drawn whole passes the rectangles that
  differ with `VK_KHR_incremental_present`. Frames are still drawn whole. Under a spatial node (a scrolled list),
  copies are compared where the node puts them.
- **Told whole**: a frame with effects under moved content, native surfaces, changed images, a new clear color or
  corner radius, the first frame after one that was lost, and one where more than 60 % differs.
- **Why**: T1568. Where no kept picture is used, the compositor redrew the whole window, and any blur over it, for
  a caret (`kit/docs/proposals/app-frame-cost.md`).
- **Costs**: the comparison, about 0.2 ms for 1,000 shapes on a hosted runner.
- **Used by**: every window; nothing in the framework asks for it.
- **Tests**: none in the renderer. In the framework: behaviour `told`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-26: `320e3eb8` (tag `pin-2026-12-26q`), on `d851b8a4`.

### A Wayland app whose connection fails ends its event loop

- **What**: `wayland-failed-connection-ends-the-loop.patch`. A connection that fails can leave events queued, so no read is prepared again and the loop
  only dispatches. That branch dropped the error and went round for ever; it returns a backend error now, as the
  branch that reads does.
- **Why**: T1583. An app that starts as the desktop goes away hung with a processor full, about one start in thirty
  of those where the desktop was taken away on purpose.
- **Used by**: every app on Wayland; nothing in the framework asks for it.
- **Tests**: none in the renderer. In the framework: behaviour `compositor-gone`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-26: `d6837cfe` (tag `pin-2026-12-26r`), on `320e3eb8`.

### Scrolling: a finger scroll in surface points, one for one

- **What**: `finger-scroll-points.patch` (this folder; the fork's commit 8a60ba7f, tag
  pin-2026-12-22a). The factor a finger or continuous Wayland scroll is multiplied by,
  `FINGER_POINTS_PER_AXIS_UNIT`, becomes 1, in both places it lives: the vendored winit's pointer
  (`vendor/winit/.../axis_value120.rs`, and `vendor/winit.patch` with it) and the layer-shell
  machine's pointer. A wheel is untouched (its clicks, 120 points a line, eased). Two constants.
- **Why**: T369, D200. `wl_pointer.axis` is in surface points, the unit of a pointer motion, and
  the compositor decides how far a finger's travel scrolls for every app. Upstream took a
  finger's axis value as a browser's wheel units and multiplied it by 12 (120 / 10): on a laptop's
  trackpad, about 126 points per millimeter of finger travel, where the input library gives about
  10.5. The owner's first scroll on the hardware: "the scrolling feels way too sensitive".
- **Tests**: in the framework, behaviour `scroll-points` (`packages/components/test/scroll_points.py`,
  shard 2): a finger scroll of 48 points sent by our compositor (its test-only `test_scroll`)
  moves a list 48 points, at scale 1 and 2; a wheel's click moves it 120. Without the patch the
  finger moved it 12 times as far (576 for 48, seen on the remote machine under sway before the
  check was in the shard). The renderer's own tests that read 12 are adjusted, not run.
- **Upstream**: ours, worth offering (a Wayland axis value is in surface points).
- **In the pin** since 2026-12-22: 8a60ba7f (tag pin-2026-12-22a), on 922c13dc. At the port, the
  same change is 1ae1efae on `patched-2026-12-21`.

### Linux: a floating configure of a size the window has since left

- **What**: `wayland-stale-floating-configure.patch` (this folder; the fork's commit de03c1af,
  tag pin-2026-12-22d). The Wayland window remembers the sizes it asked to leave
  (`request_inner_size`) since the compositor last confirmed its size. A floating configure (not
  tiled, maximized, fullscreen or resizing) of one of those sizes is resolved as if it gave none,
  so the window keeps the newer size it asked. A configure of the current size clears the list;
  one of any other size is the compositor's choice, obeyed as before. A size left more than a
  second ago is no longer set aside (`STALE_ECHO_WINDOW`): an answer comes within milliseconds,
  and a compositor that never answers a client's size would otherwise leave an entry that
  swallows a later configure of the compositor's own (a window placed again, a person's resize
  landing on that size).
- **Why**: T410. Two sizes asked back to back ended at the first. Sway answers each committed
  size with a configure of it; the answer to the first arrived 0.2 ms after the client had
  committed the second (the client's Wayland log: a shrink to 700x500, then a grow to 900x640
  1.6 ms later), and the window obeyed it. Sway then had nothing left to correct. The agent
  canvas fits its window twice in a row for a stage that fits its content. Why it appeared with
  the update: old winit obeyed a configure's size the same way, but the fork's old resize then
  forced the runtime's viewport to the asked size, which hid it. Our compositor never hit it.
- **Tests**: in the framework, behaviour `window-size` (`packages/components/test/window_size.py`,
  shard 2). `grow-after-shrink` is what proves the patch: five rounds of a shrink and a grow on
  the renderer's own socket. Under sway at 1ae1efae, 4 and 5 rounds of 5 ended at the shrink
  (remote machine, three runs); with the patch, 5 of 5 grow, on sway and on ours. The bound is
  argued, not proven: `later-size` (two sizes asked back to back, then sway gives the window the
  first size it left two seconds later, and the window takes it) passes with and without it.
  Sway answers every size, which clears the list, and our compositor sends no configure after a
  client's own size, so no check of ours can make a compositor send a late configure of a size
  left long ago. The renderer's own tests are not run.
- **Upstream**: ours, worth offering (xdg-shell lets a client choose its floating size).
- **In the pin** since 2026-12-22: de03c1af (tag pin-2026-12-22d), on d86d455f.

### macOS: a scroll physics keeps its own glide

- **What**: `own-glide.patch` (this folder; the fork's commit 17e0db91, tag pin-2026-12-22h, on
  9944ebd3; written against 28df50bc). `ScrollPhysics::own_glide`
  (off in every preset; `with_own_glide`): the glide after a trackpad lift is the runtime's own,
  from the physics, on every platform. The runtime's one reader of the host's choice of the
  platform's momentum (`ScrollTables::host_trackpad_momentum`) answers no while it is set, so
  every path that branched on that choice takes the one Linux takes. The host's two writes of the
  choice (at a window's start, and at each wheel event) are left as upstream has them. Kit sets
  it for both of its physics (`crates/backend-rune/src/platform.rs`, `scroll_physics`).
- **Why**: T457. Upstream's f7b14de30 (2026-12-15) brought in host trackpad momentum: on macOS
  the host turns it on for every window at its start and again at each wheel event. It came to us
  with the port to upstream's head (1ae1efae, on main with 083ccff0): the runtime then makes no glide after a
  lift and moves the view 1:1 by AppKit's momentum events. Kit drops those events and glides on
  its own physics (docs/scrolling.md, "The system's momentum on macOS"), so on the owner's Mac a
  flick stopped where the fingers left it: after each of 13 lifts the list moved exactly the
  finger movement not yet drawn, then nothing. With the host's momentum, the stretch at an end
  was the host's own too (a 10-point dead zone, then a twentieth of the pull), not our physics'.
- **How it got through**: our earlier patch for the platform's momentum (`78297903`,
  `system_momentum`, off in our presets) was dropped at the port as unused, and rightly: kit never
  turned it on. What held our own glide on macOS was kit's code, which drops the momentum, and
  "the live comparison of step 5", by hand; nothing automatic ran a real macOS window, and the
  port's gate (pictures, size, memory, the suites on both architectures, all on Linux) never
  lifted fingers on macOS. At the next port, read the host's macOS scroll path for any new
  choice it makes over the app's, and run `scroll.mac-flick.glides` before the pin moves.
- **Tests**: `scroll.mac-flick.glides` (above). The renderer's own tests are not run.
- **Upstream**: ours, worth offering as an option (upstream's default is unchanged). Upstream's
  direction is the other way: macOS scrolling as the system's to drive (kit/docs/renderer-upstream/
  2026-12-21.md, "The system drives macOS scrolling").
- **In the pin** since 2026-12-22: 17e0db91 (tag pin-2026-12-22h), on 9944ebd3 (pin-2026-12-22g).
### Text: the script fallback asks for sans-serif

- **What**: `fallback-query-sans-serif.patch` (this folder; the fork's commit 32f51fd9, tag
  pin-2026-12-22e). The fontconfig query that finds a font for a script none of
  the loaded fonts covers (`rune-text-fonts`, `system_fonts/fontconfig_ffi.rs`,
  `fallback_family_files`) adds the family `sans-serif` to its pattern, beside the script's sample
  characters and the language when one is known. One line, a comment and a changelog entry.
- **Why**: T371. With no family in the pattern, fontconfig's preferences for sans-serif and its
  rules keyed on a language never apply, and the first installed face that covers the sample wins.
  On the image, which carries DejaVu Sans and GNU FreeFont beside Noto, Hebrew and Arabic fell back
  to DejaVu Sans, Thai to FreeSerif and Devanagari to FreeSans, at every weight, where `fc-match
  sans-serif` names the Noto face of each. With the patch, each is drawn in its Noto face, at the
  weight asked.
- **Cost, accepted**: the fallback is shared by every text in the script, so monospace and serif
  text in such a script gets the sans-serif face too. Asking for the text's own generic family
  would mean keying the fallback by it (the cache, the collection's fallback lists), more than
  this patch should carry.
- **Tests**: none in the renderer (the query needs the system's fonts). In the framework:
  behaviour `image-fonts` (`packages/components/test/image_fonts.py`), the font probe on the
  image's own fonts pulled by digest (`tests/ci/image_fonts.py`). Without the patch its
  Arabic, Hebrew, Thai and Devanagari lines fail (DejaVu Sans, FreeSerif, FreeSans; remote
  machine, T371's log); with it, every line of the page passes, same pixels.
- **Upstream**: ours, worth offering: `fc-match` and browsers ask with a generic family, and
  without one a system's font preferences are ignored.
- **In the pin** since 2026-12-22: 32f51fd9 (tag pin-2026-12-22e), on de03c1af.

### Input: a discrete input held in order while the app has an answer outstanding

- **What**: `input-hold.patch` (this folder; the fork's commit af8e03d0, tag pin-2026-12-22j),
  made on `pin-2026-12-22i` (cb0f6aa1). 324 lines added in 8 files: 294 in one new module, `rune-host/src/input/hold.rs`, and 29 in
  files upstream has (most of them two calls in `window/handler.rs`):
  - `set_input_hold(fn(HoldInput) -> InputHold)`, unset by default: a process-wide hook the
    window host asks, for each discrete input (a pointer button, a key, input-method text, a
    touch's start or end), whether it goes now, waits or is dropped. Linux only for now:
    elsewhere it does nothing, because on macOS and Windows a handler reads what the platform
    keeps beside the event being dispatched (AppKit's key commands, direct commits and current
    event), which a held event would find gone (the framework's `docs/threads.md`, "macOS, not
    held yet").
  - A held input waits with every input of its window after it, in order. Motion behind it keeps
    its last position, and a key's repeats coalesce to one until that key's next press or
    release. Lifecycle, focus, geometry, redraws and close requests never wait; motion,
    scrolling and gestures never start a hold, wait only behind a held pointer input, and pass
    held keys. A release is never dropped. Past 256 held inputs, new input is dropped, but a
    release.
  - A discrete input also waits while its window has handlers of earlier input queued and not
    run (`Runtime::has_input_waiting`).
  - The host's window event handler (`window/handler.rs`) has two calls: `hold::take` at the top
    of `window_event`, and, in `about_to_wait` before the turn ends, a loop that feeds what the
    hold lets go through `window_event`, once the window's tree is rebuilt (no commit pending, no
    queued input; at most 100 ms after the hook says go, the loop woken then by a deadline in
    `window/handler/lifecycle.rs`), with coalesced hover flushed first.
  - An input fed from the hold keeps the time it arrived (`input/time.rs`, `arrived`), and a
    press counts its clicks by that time (`press.rs`: `input_clock` where it was `now_clock`).
  - `input_held()` and `input_replayed()` tell the hook's owner whether input waits (to wake the
    loop when its answer comes) and whether the event being handled came out of the hold.
  - A changelog entry, `changelog/unreleased/2026-12-22-input-hold.md`.
- **Why**: T440 found, and T444 fixes, that a click or a key that comes before the app's answer
  to the input before it is judged against the tree from before that answer: two clicks in one
  burst, the first enabling the second's control, lost the second 20 times of 20; Space then Tab
  skipped the group Space enabled 16 of 20. The design, its bound and its costs are in
  `docs/proposals/held-input.md`.
- **Used by**: `kit-backend-rune` sets the hook at start (`platform.rs`), answered by
  `busy::hold_verdict` (`busy.rs`): go when nothing is outstanding; once the window is drawn
  busy, a press is dropped and a key waits up to 10 s more; otherwise wait, and the app is
  pinged at once. `KIT_INPUT_HOLD=0` leaves the hook unset.
- **Cost**, measured on the remote machine, the patched renderer against itself with the hook
  unset (T444's log has the runs): typing into the Tasks app holds no key, idle or with every
  core busy; a drag whose handler takes 12 ms a change shows no larger step, the same frame
  intervals (17.7 ms median), and a release 11 ms later at the median (it waits for the one
  answer outstanding); list scrolling's frame work is the same (wheel, fling, slow).
- **Tests**: none in the renderer; its own suite is not run. In the framework, each fails
  without the patch:
  - behaviour `back-to-back` (shard 3): `pointer-burst`, `pointer-slow-app`, `keys-slow-app`
    lost 15 of 15 before it (they were KNOWN under T444 until this pin) and pass with it.
    `pointer-first-click-slow` and `keys-focus` pass with and without it.
  - behaviour `held-typing` (shard 2): `held-wait-sleeps` (the app's threads but the stalled
    handler's run at most 60 ms of CPU over 500 ms of a held wait; with the wake deadline made
    to spin, 507 ms), `tasks-idle` (no key held), `double` (two clicks held
    through a 900 ms stall, 600 ms apart, are two single clicks: the `press.rs` change),
    `stall` (keys typed through a stall land in order; a click on the busy window is not
    delivered), `repeat` (a key held against a slow handler stops typing within 450 ms of its
    release).
  - behaviour `held-drag` (shard 2): `no-jump`, and the release's delay as numbers;
    `release-in-stall` is a guard: it passes without the rule that a release is never dropped,
    because the busy layer ends a drag itself. That rule is argued (a key's release dropped
    after the 10 s of type-ahead would leave the key down), not proven.
  - The pointer's movement passing held keys has no check of its own: argued (a key does not
    depend on where the pointer is); `back-to-back` and `held-drag` pass with it.
  - behaviour `held-scroll` (shard 2): a click held behind a 150 ms answer, then a flick: the
    click lands on the row that was under the pointer (with scrolling passing held clicks, no
    row is pressed in 6 of 6), and the flick travels as far as one alone (1586.6 pt both ways,
    within 0.2, the flicks stamped on the compositor's clock).
  - behaviour `held-typing.ime` and `ime-composition`: an input method's commit between held
    keys lands between them ("abéc"; with input-method events outside the hold, "aébc"), and a
    composition, a key while it shows and its commit end the same sent at once as spaced out.
  - behaviour `held-typing.key-past-limit`: a key held through a 13 s stall comes up, and its
    next press types once.
  - behaviour `held-bar` (shard 2, our compositor): a drag of a shaped window's bar right after
    a slow click moves the window by exactly the drag, as the same drag alone.
- **Upstream**: ours, worth offering: any host whose app answers input on another thread meets
  the same fault.
- **Rebase**: touches `window/handler.rs` (`window_event`'s top and `about_to_wait`: 17 lines),
  `window/handler/lifecycle.rs` (one deadline in the turn's end), `input/time.rs` (5), `input.rs`'s module list (2), `press.rs` (two lines changed) and
  `rune/src/lib.rs`'s exports (2); not the pointer's gestures file or the scroll physics, where
  T457's patch is.
- **In the pin** since 2026-12-22: af8e03d0 (tag pin-2026-12-22j), on cb0f6aa1 (i).

### Scrolling: a gesture's own motion under Reduce Motion

- **What**: `glide-under-reduced-motion.patch` (this folder; the fork's commit 0642cfaf, tag
  pin-2026-12-22l, on f3f5be97, pin-2026-12-22k). `ScrollPhysics::glide_under_reduced_motion` (off
  in every preset; `with_glide_under_reduced_motion`): one helper,
  `RuntimeCore::gesture_reduced_motion`, reads the system's setting as off on a gesture's own path:
  the trackpad pan's routing (`x.rs`), its lift, the catch of a return and the paint at a caught
  glide (`trackpad.rs`), a held stretch and the touch and trackpad coast (`touch.rs`), the free
  pan (`free_pan.rs`). A settle onto a snap point where a gesture ends goes through
  `snap_at_rest_after_gesture`, and a fling onto a snap point keeps its motion. Kit sets it beside
  `own_glide` (`crates/backend-rune/src/platform.rs`, `scroll_physics`).
- **Why**: T469. Under Reduce Motion the runtime stopped a trackpad and a touch flick dead at the
  lift and took a trackpad pan as plain wheel deltas, with no stretch at an end: its own design,
  which we had kept without deciding it. The owner, 2026-12-22: "Glide as usual: the glide is the
  person's own gesture, not an animation we start".
- **What still reads the setting**: a scroll asked by code (and key paging), a scroll into view, a
  wheel click's smooth step, a fling asked by code (with its own `keep_under_reduced_motion`),
  stick to bottom, the re-snap after a touch halts a snap's glide, a glide toward an end that
  shrank, and the host-momentum path (which kit does not take, `own_glide`). Touch screens share
  the gesture's path and are covered alike (the coordinator's call).
- **Tests**: behaviour `flick` (`flick.*.reduced-motion`, `flick.code-scroll.jumps`,
  `flick.code-scroll.glides`), conformance `mac-list` (`scroll.reduced.snap-flick-glides`,
  `scroll.reduced.code-snap-jumps`, `tests/lib/scroll_reduced.py`), macOS
  `scroll.mac-flick.glides-reduced-motion`. The proof before the push, on the remote machine:
  the flick checks failing at pin-2026-12-22k and passing with the patch, with every other line
  of behaviour `flick`, `hold`, `scroll-points`, `canvas-pan` and conformance `mac-list`,
  `pan-both`, `scroll-replay`, `scroll-bar` the same. The renderer's own tests are not run.
- **Upstream**: ours, worth offering as an option (upstream's default is unchanged).
- **In the pin** since 2026-12-22: 0642cfaf (tag pin-2026-12-22l), on f3f5be97 (pin-2026-12-22k).

### Shapes: a pill's longer, smoother end

- **What**: `pill-ends.patch` (this folder; the fork's commit cb0f6aa1, tag pin-2026-12-22i,
  written against pin-2026-12-22f). `El::pill_end(run, exponent)`: on an element with
  `continuous_corners` whose radius reaches half its shorter side m, each end of the pill is
  |x / (run m)|^n + |y / m|^2 = 1 (run 1 to 4, n the exponent, 2 to 8) instead of the superellipse
  of the half height. The end leaves the long edges with zero curvature and its tip stays round.
  It is carried as a continuous radius tagged with exponent 2^30 (`rune_paint::pill_end_radius`;
  11 bits of run and 12 of exponent in the mantissa), so the instance format, its size and every
  path that does not know it are unchanged: such a radius clamped to half the shorter side reads
  as today's continuous pill. Every copy of the corner's distance takes it: `clip.wgsl` (the three
  copies, render core, paint and fx), the light shaders (`common.wgsl`, `glass.wgsl`), the video
  shader, and the CPU painters (`rune-cpu-boot`, `rune-ref`, `rune-light`'s reference). The
  element's fill, border, crisp shadow, own rounded clip and an ancestor's clip of its children
  take the tagged radius (`helpers::continuous_radius`); the occluder cull skips such an element
  (its end lies inside the circular corners the cull is made of), and the residual-clip shortcut
  treats it as covering only the same end on the same box. About 200 lines with the unit tests of
  the tag and the distance (`rune-paint/src/pill_end_tests.rs`, not compiled on our side).
- **Why**: T347. The owner, in the system overlays round (T344): "I'm not fully satisfied with
  the shape of the pill though, the rounded corners are still too sharp (nor enough curvature
  continuity), and they could be a little more elongated." Settled in the round, 2026-12-22:
  "Let's go with 0.25 for the bigger black pills. Let's keep what we had before for the rest."
- **Defaults**: an element without `pill_end` draws exactly as before (the tag is never made, and
  every changed path takes the old branch); a smaller radius than a pill's, a blurred shadow, a
  focus ring, an outline, a backdrop blur, an effect slot and a system material on such an
  element keep the plain continuous pill. The flat-layers fallback of the render core reads a
  tagged clip as the plain continuous pill too.
- **Used by**: `kit-backend-rune` (`paint.rs`) for the style value `cornerSmoothing`
  (`corner-smoothing-bar-pill`), with run 1 + s and exponent 2 + 2s.
- **Shaders left stale**: the patch changes the WGSL of the render core's uber and core modules,
  the effects, the light passes and the video shader, and regenerates nothing. The generated
  copies are stale: `rune-render-core/src/uber_wgsl_gen.rs.inc`, `rune-fx/src/wgsl_gen.rs.inc`,
  `rune-light/src/wgsl_gen.rs.inc` and `rune-media-surface/src/native_surface/wgsl_gen.rs.inc`
  (the minified copies for the web, and the BLAKE3 sentinels a compiler-free native build
  checks), and the Metal libraries. The fork's own freshness tests would fail on them; they are not
  run (the renderer's suite is never compiled). The same modules were already stale on the pin,
  since the continuous corners (`4c2d607a` at the port) changed them after upstream's last
  regeneration, so this patch adds no new miss: on macOS those shaders are compiled from their
  WGSL at run time, as before. A move to a newer upstream regenerates them or drops them.
- **Tests**: in the framework, `packages/components/test/pill-ends.mjs` (in the picture suite):
  on "Pill ends (compare)", each pill's column heights along its ends against the exact outline,
  today's against the superellipse of the half height and the bar's against its end, at 1x and
  2x, light and dark, within 0.3 pt, where the two outlines differ by 1 to 2 pt; on the liquid
  overlay's stills, the scene's pill at rest against the element's alone, within a device pixel
  along the ends. Without the patch kit does not build (`El::pill_end`).
- **What a port carries**: 26 files, +342 lines. Nine copies of the corner's distance take the
  tag before the continuous corner: `clip.wgsl` three times (rune-render-core, rune-paint,
  rune-fx), rune-light's `common.wgsl` and `glass.wgsl`, the native surface's `video.wgsl`,
  `rune-cpu-boot`'s `shade.rs`, `rune-ref`'s `sdf.rs` and rune-light's `cpu.rs` (the last two
  WGSL-free copies keep their own decoding). Beside them: the tag and its distance
  (`rune-paint/src/pill_end.rs`), `pack_clip_radii`, the field on `VisualRare` with its two
  equality checks and the clip-only test, `El::pill_end`, the four places the paint build negates
  a continuous radius, the residual-clip shortcut and the occluder cull. A move that adds a copy
  of the corner's distance must add the tag there too, and a move that regenerates the shaders
  regenerates these.
- **Upstream**: ours.
- **In the pin** since 2026-12-22: cb0f6aa1 (tag pin-2026-12-22i), on 17e0db91. Main's pin moves
  from e to i with it; i holds e (32f51fd9, the script fallback, above), f (28df50bc, two fingers
  resting on a touchpad start a touchpad scroll), g (9944ebd3, one corner radius for every
  selection highlight), h (17e0db91, a scroll physics that keeps its own glide on macOS) and this
  patch. g and h change nothing until kit sets them; kit sets g from T207 ("Text selection: one
  corner radius for every highlight").

### Text selection: one corner radius for every highlight

- **What**: `selection-corner-radius.patch` (this folder; the fork's commit 9944ebd3, tag
  pin-2026-12-22g, written against pin-2026-12-22f, 28df50bc). `SelectionStyle::set_corner_radius(pt)` and `SelectionStyle::corner_radius()`: the
  corner radius, in points, of every selection highlight the process draws, held in one atomic
  and read at paint with a relaxed load, no lock. It replaces the 2 pt the renderer wrote in four
  places: a field's selection (`push_field_selection`, whose one-shape outer corners take it too),
  selectable text's (`push_selection`, and the positioned text's in `selection/positioned.rs`),
  and the selection boxes of `Runtime::frame_snapshot` (`paint/build/snapshot/text/field.rs`), so
  the inspect recording and the pixels agree. Negative or non-finite becomes 0, capped at
  `CaretStyle::MAX_RADIUS`. A highlight already painted keeps its corners until it repaints, so it
  is set before the first frame. Search marks (`text_marks::push_mark`) were square already and are
  untouched. About 30 lines in `el/selection_style.rs`, one line in each of the three others, and a
  changelog fragment.
- **Why**: T207. The owner, 2026-12-22, on the selection over several lines drawn as one shape
  (rounded at its outer ends): "Let's not round text selection." So a highlight has square corners
  everywhere: within one line and over several, in fields and in selectable text. The radius was a
  constant; a process-wide setting is the framework's one look, not an element's choice, so it
  is not a prop and not a field of `CaretStyle` (which our backend sets only on fields).
- **Used by**: `kit-backend-rune`, `paint::text_look`, called where a window's `App` is made
  (`lib.rs`) and where the picture runtime is made (`picture.rs`), with the core's constant
  `theme::SELECTION_RADIUS` (0, square).
- **Defaults**: `SelectionStyle::DEFAULT_CORNER_RADIUS`, 2 pt, the drawing before the patch: an
  app that does not set it sees no difference.
- **Tests**: none in the renderer (type-checked by building). In the framework: behaviour `caret`,
  `selection-shape.*` (`packages/components/test/selection_shape.py`), at scale 1 and 2, light and
  dark: every corner pixel of a selection within one line, of one over several lines (its outer
  ends and its joins), and of each of two shapes that do not meet is over 90% the highlight's
  colour. At the pin before it (main's, de03c1af), all 16 cases failed at scale 1 and all 16
  at scale 2, each on its corners alone (remote run 20261222-091241-ab86).
- **To drop it**: take `paint::text_look` out of the backend; the renderer's default is the
  earlier drawing.
- **Upstream**: opt-in, default unchanged; a small general setting, worth offering.
- **In the pin** since 2026-12-22: 9944ebd3 (tag pin-2026-12-22g), on 28df50bc.

### D-Bus: a method call answered later

- **What**: `dbus-deferred-reply.patch` (this folder; the fork's commit `c1ac1d45`, tag
  `pin-2026-12-23b`; T584), written on `b6b84cf9` (`pin-2026-12-23a`). In `rune-dbus` only: 95
  lines in `src/server.rs`, one export in `src/lib.rs`, and a changelog fragment:
  - `CallContext::defer()` takes a call's reply out of the dispatcher's hands and returns a
    `Reply`, which is `Send`. The handler returns at once, so the thread that pumps the
    connection is free for other calls, and the answer is sent later, from any thread, with
    `Reply::send(result)`. What the handler returns after deferring is not sent. A second
    `defer()` of the same call gives `None`.
  - A `Reply` dropped unsent answers `org.freedesktop.DBus.Error.Failed`: on every way out of
    the code that holds it, a panic included, the caller gets an answer, never its own timeout.
    Nothing is sent when the caller asked for no reply.
  - The dispatcher skips its own reply for a deferred call, and a call deferred by one
    interface is not tried on the next when it answered `UnknownMethod` (a call sent with no
    interface name).
  - A call's context holds the flag as an atomic, so it stays `Sync` as before.
- **Why**: T584. Our launches' serving thread judged an open inline, holding the thread up to
  `JUDGE_WITHIN` (10 s) when a path sits on a disk or a network folder that is slow to answer:
  meanwhile every other launch, and the name's release at `closing`, waited behind it. With the
  reply deferred, an open is judged inline for at most 20 ms and then off the thread. One
  deferred open at a time; another open meanwhile is answered `com.rougeos.Launch.Busy`, which our
  launcher sends again (`docs/proposals/opens.md`, "A running app").
- **Used by**: `kit-backend-rune`'s `bus.rs`, `Application::call` for `Open`, and `release`,
  which answers a pending deferred open `Ending` before the name goes.
- **Tests**: none in the renderer: its own suite is never compiled or run, so a case there
  would be no proof. In the framework, behaviour `launches`, part `serving` (they do not build
  without the patch): `launches.serving.slow-open-activate` (a slow open deferred, an activate
  answered meanwhile), `.second-slow-open-busy`, `.busy-sent-again`, `.deferred-at-closing`
  (`Ending` from `release`), and `.deferred-panic`, `.deferred-early`: a deferred reply dropped
  unsent, by a panic and by an early return, answered `Failed` at once.
- **To drop it**: `Application::call` judges an open inline again, holding the thread for up to
  `JUDGE_WITHIN`, and `Busy` is never answered.
- **Upstream**: general (any service whose answer waits on slow work), opt-in, no change for a
  handler that does not defer: worth offering.
- **Rebase**: touches `rune-dbus`'s `server.rs` only (`CallContext`, `dispatch_method_call`,
  `invoke_method`), and one export in `lib.rs`.
- **In the pin** since 2026-12-23: `c1ac1d45` (tag `pin-2026-12-23b`), on `b6b84cf9` (a).

### Window: a window's first present held until the app releases it (T590)

`first-present-hold.patch` (this folder; the fork's commits `f5cda955` and, for the motion after the
release, `0a1cf38f`, tag `pin-2026-12-23c`), written on `c1ac1d45` (`pin-2026-12-23b`).
`App::hold_first_present(bound)`
makes each native window present nothing until `AppHandle::release_first_present`, or until the
bound when one is given. Each held frame is skipped at the two frame gates (GPU
`window/host/draw/frame.rs`, CPU `window/cpu_first/frame_host.rs`) with a new reason,
`FrameSkip::Held`, and runs as a covered window's does. That marks the window not live, which
stops its motion, so the release marks it live again: no uncovering follows it to do so. On
Wayland the surface has no buffer, so the compositor maps nothing until the release. On macOS the window is made ordered out and is
ordered front at the release with its first frame in the same Core Animation transaction, as a
window's launch frame is (a launcher and a nonactivating panel are never held). A release with no
window there is for the next one made.

- Why: the owner's rule that a window never opens blank (docs/proposals/first-content.md). Our
  backend holds every window but a shell piece's, and releases it at its first content
  (`crates/backend-rune/src/first_content.rs`).
- Limits: on X11 a window is mapped when made, so a held one shows the display's background
  there. On Windows the option does nothing yet. Tried under our compositor and the checks'
  compositor (sway) only; on macOS through the hosted runner's check only.
- Its proof: the behaviour part `first-content` (`first-content.*`) on Linux, and
  `os.mac.first-content.first-shown-holds-content` in the workflow's macOS job. No unit case of
  the renderer's is written, as its suite is never run here. Those two do not see motion: a hold
  that left it stopped passed them, and failed the parts `main`, `fade`, `table-columns`, `lists`
  and `prototypes` and the conformance suite on the CPU painter. Run some of those too after any
  change here.
- In the pin since 2026-12-23: `0a1cf38f` (tag `pin-2026-12-23c`), on `c1ac1d45` (b).

### Window: a held window released at a size chosen from its content (T668)

`first-present-fitted.patch` (this folder; the fork's commit `5da84072`), written on `0a1cf38f`
(`pin-2026-12-23c`) and needing the hold above. `AppHandle::release_first_present_fitted(fit)`
releases a held window whose first size depends on what is in it. While nothing is drawn the host
runs the view and the layout at the size the window has, then calls `fit` on the window's thread
with that size and the room its screen gives it, and applies the size it returns before the first
frame. After a change it lays out and asks once more, for content whose surroundings depend on the
size.

- Why: `<Window initialContentSize>` (docs/proposals/window-content-size.md). An app knows its
  document's size, not what the frame draws around it, nor the room on the screen. Our backend
  measures the first and is told the second (`crates/backend-rune/src/content_size.rs`). A size
  asked after the first frame would be seen as a resize.
- What `on_layout` reported is up to date when `fit` is called. A report waits in the queue for the
  frame after the one that laid out, so the undrawn layout runs that frame too, and one more while
  handlers change the layout, four at most. Without it the size was chosen from the measure of the
  layout before: a window with nothing added for its frame (the part `content-size`, red on the
  first run). Not settled after the fourth, the window opens with what is known; `fit` is told, and
  kit says it in the log in development.
- On Wayland the choice is made at the gate of the next frame, after the window's first configure,
  which carries the room (`xdg_toplevel.configure_bounds`; `WindowExtWayland::
  wayland_suggested_bounds`, new). A size asked by an app was never held to it before.
  A hold with a bound stops looking at it once a size waits. A bound left in the past woke the loop
  at once, turn after turn, until the compositor answered: with the call taken out, 680,000 turns
  and a whole processor a second; with it, one turn (measured 2026-12-23 with the renderer alone, a
  hold of 50 ms and a first configure 2 s late). Kit's hold has no bound, so no part shows this.
- On macOS the room is the screen's visible area less the window's own frame, and the size is
  applied and centred before the window is ordered front.
- Not tried: a release that comes while there is no window at all, kept for the next one made. That
  window is held for no time, so its bound is in the past from the start; by reading, it goes the
  way measured above.
- Limits: on X11 the window is on screen already, so the change is seen. On Windows, where nothing
  is held, a release with a choice leaves the size alone. A maximized or tiled window keeps the size
  for when it floats.
- Its proof: the behaviour part `content-size`, whose `big-*` cases fail where the room is not
  given. No unit case of the renderer's is written, as its suite is never run here.
- In the pin since 2026-12-23: `5da84072` (in `432b3e09`, tag `pin-2026-12-23d`), on `0a1cf38f` (c).

### Window: a Wayland window's first commit left to the app (T426)

- **What**: `first-commit-hold.patch`.
  `App::hold_first_commit(true)` makes each native window without its first commit. It is made at
  `AppHandle::release_first_commit`, in the turn of the loop that follows, after what the app asked of
  the window until then (its parent) and before what it asks of its size. `WindowExtWayland::release_first_commit`
  does it for one window. `release_first_present` makes it too, so a window that is shown always has one.
- **Why**: `xdg-session-management`, by which the desktop puts a window that is opened again where it was, takes
  a window's name only before its first commit (docs/proposals/restoring-apps.md). The renderer made that commit
  as it made the window, before the app could say which it is. Our backend gives the name at the app's first
  batch that says something of the window (`crates/backend-rune/src/window_names.rs`).
- **Defaults**: off. Without the option every window is made as before, and on no other platform is anything
  held.
- **Cost**: the first configure is asked for later by the time that the app's first render takes, while the
  window would wait for that render all the same. By turns on one build, Files and the Tasks app at scale 1 and
  2, 40 starts a side: 0 to +1 ms to the first frame (a hosted arm64 runner, the CPU painter, 2026-12-24).
- **Its proof**: the behaviour part `window-names`: `names.first-commit` reads the order from the display's
  protocol, and every place it checks depends on it. No unit case of the renderer's is written.
- **Upstream**: yes: any app that names its windows needs it.
- **In the pin** since 2026-12-24: `32f6fcd0` (in `32f6fcd0`, tag `pin-2026-12-24k`), on `be2f9afa`.

### Window: a Wayland window hears its own activated state (T593)

- **What**: `window-activated.patch` (this folder; the fork's commit `48527b0d`). `xdg_toplevel`'s
  `activated` state was read from each configure and dropped. It now reaches the app as
  `WindowEvent::Activated(bool)`, `App::on_activated` and `WindowSpec::on_activated`, when it
  changes. It moves neither the focus nor what follows it: held keys, the caret, hover.
  - A window maps before it is activated. So nothing is sent until its first frame has been shown
    and the compositor has answered a `wl_display.sync` sent at that frame's callback: sway sends
    the callback before the activated state, in 80 openings of 80. A window that opens in front
    hears `true` and never `false` before it; one that opens behind hears `false` once.
  - Other platforms and layer surfaces never send it.
- **Why**: the keyboard says something else while a menu's popup holds it. The window stays active
  then; and when another app takes the keyboard from the popup, the window becomes inactive though
  it had no keyboard to lose.
- **Used by**: `kit-backend-rune`'s `activation.rs` (docs/backend.md, "The active look").
- **Tests**: one case in the renderer's `unix/tests.rs`, never run here (its suite is never
  compiled). In the framework, behaviour `active-look`, under sway and under our compositor.
- **To drop it**: kit does not build; the active look would follow the keyboard again.
- **Upstream**: general; worth offering.
- **Rebase**: the Wayland window's configure and state (`rune-window`, `unix/wayland`), one event in
  `event.rs`, and its way to the app through `rune-host` and `rune-runtime`.
- **In the pin** since 2026-12-23: `48527b0d` (in `432b3e09`, tag `pin-2026-12-23d`), on `5da84072`.

### macOS: a native menu's icons, red, least width and gap (T624)

- **What**: `popup-menu-items.patch` (this folder; the fork's commit `bc1a9012`).
  - `PopupItem::icon(OwnedIcon, points)`, and `PopupMenu::icon` for the item that opens a submenu:
    the app's own drawing as a template image, which AppKit colors as it does the title.
  - `PopupItem::destructive` is red on macOS too, with its icon. On the highlighted row the menu's
    delegate gives it the system's highlighted text color. A disabled one stays as the system's.
  - `PopupMenu::min_width`, for a menu and a submenu, and `PopupMenu::gap` between an element and the
    menu below it, edge to edge. AppKit places the first item and not the edge, so the space above
    that item is read from AppKit, as half the height of an empty menu.
  - Windows, the web and the in-window fallback ignore the icon, the width and the gap. A menu that
    uses none of these opens as before.
- **Why**: an app's menus on macOS are the system's own (docs/proposals/system-menus.md).
- **Used by**: `kit-backend-rune`'s `system_menus.rs`.
- **Tests**: cases in the renderer's `popup_menu` tests, never run here (its suite is never
  compiled). In the framework, the macOS job's `os.system.*`: `place` judges the gap and the least
  width; the icons and the red are only in its pictures.
- **To drop it**: kit does not build.
- **Upstream**: general; worth offering.
- **Rebase**: `popup_menu/macos.rs` in `rune-shell`, `menu.rs` and `mod.rs` in `rune-el`'s `popup_menu`.
- **In the pin** since 2026-12-23: `bc1a9012` (in `432b3e09`, tag `pin-2026-12-23d`), on `48527b0d`.

### Gradients: each part over its own stretch (T684)

- **What**: `gradient-segment-quads.patch` (this folder; the fork's commit `0e794089`), written on
  `c1ac1d45` (`pin-2026-12-23b`). The GPU painter draws a linear gradient as one part for each pair
  of stops, and each part was a quad over the whole box: a gradient of four stops shaded and blended
  every pixel three times, two of them for nothing. In the vertex shader (`base_vs`, and a new
  `stretch_corner`), a part's quad now covers the stretch between its two stops, with a pixel more
  at each stop inside the box; for a slanted gradient the quad's two edges slant with it. The
  fragment shader is untouched: it alone decides which part a pixel at a stop belongs to, so the
  pixels are the same. No change in Rust, no new data for the GPU. Radial and conic gradients are as
  before.
- **Why**: T684, found in T310: a veil of three stops over the whole lock screen.
- **Used by**: every linear gradient of three stops or more. One of two stops is drawn as before.
- **Shaders left stale**: the uber shader's generated copies, as for the pill ends above; they
  were stale on the pin already, so there is no new miss.
- **Tests**: none in the renderer (its suite is never compiled). In the framework, behaviour
  `gpu-pictures.gradients` (test/app/gradients.tsx): the GPU painter against the CPU painter over
  ramps of three, four and eight stops in four directions, two stops at the same place, rounded,
  clipped, scrolled, half-turned, shrunk and half-opaque boxes, and boxes thinner than a stretch.
- **To drop it**: nothing else changes; gradients of several stops cost more again.
- **Upstream**: general, no change in pixels or interfaces: worth offering.
- **Rebase**: `base_vs` in `shader.wgsl`, in its two copies (`rune-render-core` and
  `rune-paint`), which must stay the same.
- **In the pin** since 2026-12-23: `0e794089` (in `432b3e09`, tag `pin-2026-12-23d`), on `bc1a9012`.

### Linux: a see-through window opens on the CPU painter too (T766)

- **What**: `wayland-transparent-cpu-first.patch` (this folder; the fork's commit `432b3e09`),
  written on `0a1cf38f` (`pin-2026-12-23c`). On Wayland, with the adapter chosen by the renderer
  (`WGPU_ADAPTER_NAME` unset), a transparent window opens by the rules of an opaque one: its first
  frame comes from the CPU painter, in `wl_shm` buffers with alpha, and it moves to the GPU once
  that is ready, or stays on the painter when the GPU is a software one. `RUNE_CPU_FIRST=only` now
  keeps such a window on the painter too; `off` still opens it on the GPU. X11, a pinned adapter and
  the other systems are as before. One rule, `CpuFirst::linux_transparent_opens_as_opaque`, asked in
  `opens_on_cpu`; the handover and the buffers were there already.
- **Why**: every app window is transparent on our compositor since the material (T530), and so
  waited for the GPU's driver, device and programs before its first frame.
- **Used by**: every app window with its title bar hidden, on our compositor.
- **Measured** on the remote build machine, which draws in software (medians of 12, 2026-12-23):
  the first frame of Files after 68 ms where it took 125, of a small app after 35 where it took 97
  (an opaque window: 32). With the software GPU counted as a real one for the test, the painter's
  last frame and the GPU's first were the same to the pixel, nine times of nine.
- **Needs**: the backend's fix of T668 (on `main` since 2026-12-23), which releases a window's shape
  and material objects before the window is destroyed. Without a fix, 14 of 24 processes of an app
  that runs without a window died as their see-through window was closed on the painter: the
  backend sent a request to the closed window's freed surface. With it, 0 of 72.
- **Tests**: none in the renderer (its suite is never compiled). In the framework, behaviour
  `see-through-start.on-cpu` and `see-through-start.no-later`, which fail without the patch.
- **To drop it**: `see-through-start` fails, and app windows open later by what the GPU takes.
- **Upstream**: general; worth offering.
- **Rebase**: `opens_on_cpu` in `rune-host`'s `window/cpu_first.rs`, and the comments that say
  which windows open on the painter.
- **In the pin** since 2026-12-23: `432b3e09` (tag `pin-2026-12-23d`), on `0e794089`.

### Text editing: the caret's line stays in view as its field gets shorter

- **What**: `runtime/selection/caret/reflow.rs` already keeps a caret that was in view in view when
  a layout changes the width of its field or of a scroll area around it. It now does the same for a
  scroll area that a layout made shorter. A caret already scrolled out of view is left there, as
  before, and an area that got taller moves nothing. About 20 lines in that file. The file is
  `caret-in-view-when-shorter.patch`.
- **Why**: T900, found in T791. In a long note, a warning that appears under the text takes its
  height from the text's room, and the line being written was hidden until the next key.
- **Used by**: every focused field in a scroll area, a one-line field in a form that scrolls
  included. There is no setting, as there is none for the width.
- **Where it runs**: in the frame of the layout itself, before that frame is painted (read in the
  code; the frames themselves were not measured). Our backend learns a room's new height only after
  that frame, which is why this is not done there.
- **Tests**: none in the renderer. Behaviour `shorter-field`
  (`packages/components/test/shorter_field.py`): without the patch its five checks of the
  caret's line fail on each painter, a window made smaller among them; with it all pass (Linux
  arm64, 2026-12-23, on `pin-2026-12-23c`; the file it changes is the same on `pin-2026-12-23d`).
- **Upstream**: a case its own rule leaves out, with no interface of ours: a candidate to offer.
- **In the pin** since 2026-12-23: `da108480` (in `f17fb003`, tag `pin-2026-12-23e`), on `978875d4`.

### Text: a clamp with a kept tail fills the lines before its last (T861)

- **What**: `middle-tail-clamp-last-line.patch` (the fork's commit `e5120854`).
  `max_lines(n)` with `elide_middle_with(MiddleTruncate::tail(k))` looks for the longest beginning
  that fits by halving, which takes for granted that a shorter one fits where a longer one does. It
  does not: no line breaks before an ellipsis, so "North coast… rev 1.pdf" can need three lines
  where "North coast s… rev 1.pdf" takes two. It now also starts one letter into the last line of
  the whole text, when that fits and is more than was found.
- **Why**: a file's name under a large icon was cut in its first line although there was room.
- **Cost**: at most one more layout for a text cut this way. One line, an even split and a cut at the
  end do not pass here.
- **Used by**: `line-clamp-2 truncate-middle` (packages/style/README.md, "Middle truncation").
- **Tests**: none in the renderer. Behaviour `truncate-middle`, its cases of two lines.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `e5120854` (in `f17fb003`, tag `pin-2026-12-23e`), on `34f1f335`.

### Input: a due input timer draws its frame in a window at rest (T872)

- **What**: `input-timers-at-rest.patch` (the fork's commit `978875d4`). A window at rest answers a
  due timer with a poll alone, and draws only for what the poll changed. But only a frame fires a
  press held still, a finger's hold and its delayed pressed look, a gesture arena's deadline, a key
  sequence's timeout and a paste's. `resting_wake` and `app_wake` now ask for the frame when one of
  them is due.
- **Why**: a press held on a row (`onLongPress`) was told only when something else drew a frame.
- **Tests**: none in the renderer. Behaviour `long-press`, on both painters.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `978875d4` (in `f17fb003`, tag `pin-2026-12-23e`), on `e5120854`.

### Text editing: a press under the last line goes to the end of the text (T901)

- **What**: `press-under-the-text.patch` (the fork's commit `443d4036`), one function
  (`selection/click.rs`, `hit`). A press in the empty foot of a text area was taken to the last line
  and placed along it, so it landed in the middle of that line. It now goes after the text, and a
  drag from there selects from the end. A one-line field and a press above the first line are as
  before.
- **Tests**: none in the renderer. Behaviour `text-foot.*`. More in `docs/caret.md`.
- **Upstream**: a candidate, as a rule to agree on.
- **In the pin** since 2026-12-23: `443d4036` (in `f17fb003`, tag `pin-2026-12-23e`), on `da108480`.

### Text caret: a centered caret at a line's start (T821)

- **What**: `caret-into-padding.patch` (the fork's commit `6ae5ec77`). A caret wider or narrower than
  the renderer's own 1.5 points is centered on its insertion point, but at a line's start it was held
  inside the text: half its width to the right, over the first letter. It may now hang past the
  text's edge as far as the field's padding goes.
- **Not changed**: the default caret, a field with no padding, a field the app lays out, and the caret
  of text that can only be selected.
- **Tests**: none in the renderer. Behaviour `caret-place.*`. More in `docs/caret.md`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `6ae5ec77` (in `f17fb003`, tag `pin-2026-12-23e`), on `443d4036`.

### Popups: from a layer surface (T879)

- **What**: `popup-of-layer.patch` (the fork's commit `f809ec8b`). `PopupHost::bind_overlay` takes an
  overlay's handle, where a host could be bound to a window only. On Wayland a root popup of such a
  host is created with no `xdg_surface` parent and given to the layer surface with its `get_popup`,
  before the grab and before the first commit. A layer surface about to be destroyed ends its popups
  first, topmost first. Everywhere else `open` falls back, as an unbound host does.
- **Why**: a menu of the menu bar was drawn inside the bar's own surface, so the bar had to grow for
  it.
- **Not covered**: a compositor that leaves the keyboard on the popup's parent during a grab, for an
  overlay that takes keys itself. Ours gives it to the popup.
- **Tests**: none in the renderer. Behaviour `shell-menus`, once the bar opens its menus that way.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `f809ec8b` (in `f17fb003`, tag `pin-2026-12-23e`), on `6ae5ec77`.

### Popups: the shadow's margin takes no input (T879)

- **What**: `popup-shadow-takes-no-input.patch` (the fork's commit `dd3a534f`). A popup's surface
  reaches past the popup by the margin its shadow is drawn in, and had no input region, so the margin
  took the pointer. The region is now the popup's own rectangle, set with its window geometry.
- **Why**: a menu 2 points under the menu bar covered the titles beside its own, and the next menu did
  not open.
- **Not covered**: the popup's rounded corners, X11, macOS and Windows.
- **Tests**: none in the renderer. Behaviour `shell-menus`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `dd3a534f` (in `f17fb003`, tag `pin-2026-12-23e`), on `f809ec8b`.

### Text: highlights of neighboring lines touch between whole scales (T909)

- **What**: `selection-lines-touch.patch` (the fork's commit `7f0b72c3`). Two lines' boxes may lie half
  a pixel apart, and each is put on the device grid by itself, so a bare row could show between them.
  A line whose lower neighbor starts within a pixel of its bottom now reaches down to it.
- **Tests**: none in the renderer. `caret_height.py --between`. More in `docs/caret.md`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `7f0b72c3` (in `f17fb003`, tag `pin-2026-12-23e`), on `dd3a534f`.

### Text: the nine single-character emoji of Unicode 18.0 (T652)

- **What**: `emoji-18-presentation.patch` (the fork's commit `8d541a85`): the change of the script that
  makes the renderer's tables. The tables themselves, Unicode's data, are in the fork's commit only.
- **Why**: the renderer did not know the nine as emoji, asked no emoji font for them and drew a box.
- **Ends** when the renderer's tables move to 18.0 as a whole.
- **Tests**: the renderer's own table test names the nine; it is not run here. Behaviour `new-emoji`.
- **In the pin** since 2026-12-23: `8d541a85` (in `f17fb003`, tag `pin-2026-12-23e`), on `7f0b72c3`.

### Text: vector color glyphs keep their color at soft edges (T945)

- **What**: `colr-straight-alpha.patch` (the fork's commit `f847c17c`). A COLR glyph's layers are
  painted in premultiplied color and were stored as straight alpha, so the alpha was applied twice: a
  dark rim round every shape, and a see-through layer far too dark.
- **Tests**: none in the renderer. Behaviour `emoji-layers`, a font of two layers made as it runs.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `f847c17c` (in `ebdc7cf0`, tag `pin-2026-12-23f`), on `f17fb003`.

### Popups: a fitted popup is measured at its overlay's current scale (T879)

- **What**: `popup-fitted-scale.patch` (the fork's commit `5121fdc7`). `PopupHost::open_fitted` laid
  the content out before the overlay's scale was read, so the first popup after a change of scale was
  measured at the old one.
- **Tests**: none in the renderer. Behaviour `shell-menus`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `5121fdc7` (in `ebdc7cf0`, tag `pin-2026-12-23f`), on `f847c17c`.

### Window: a held window laid out and sized before its release (T865)

- **What**: `held-present-fitted.patch` (the fork's commit `28064a12`).
  `AppHandle::fit_held_present(fit)` does what `release_first_present_fitted` does with the same `fit`,
  and leaves the window held. Both now lay out the last size they take, so that `El::on_layout` has
  reported it on return.
- **Why**: a held window ran neither its view nor its layout before its release, so a picture decoded
  for its shown size could not be in the first frame.
- **Tests**: none in the renderer. Behaviour `first-size`.
- **Upstream**: a candidate, with the hold it follows.
- **In the pin** since 2026-12-23: `28064a12` (in `ebdc7cf0`, tag `pin-2026-12-23f`), on `5121fdc7`.

### Window: whether the person is resizing it (T565)

- **What**: `window-being-resized.patch` (the fork's commit `d5a9ccbb`). `Cx::is_being_resized()` is
  true while the person drags an edge or a corner: the `RESIZING` state on Wayland, the live resize on
  macOS. The view runs again when the drag starts and when it ends. False on X11 and Windows.
- **Why**: an app that keeps the size a person left has to tell it from a size it asked for itself.
- **Tests**: none in the renderer.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `d5a9ccbb` (in `ebdc7cf0`, tag `pin-2026-12-23f`), on `28064a12`.

### Input: a multi-line field can take Tab as text (T791)

- **What**: `tab-types-in-a-text.patch` (the fork's commit `10292ab3`). With `El::tab_inserts` Tab
  types a tab, over the selection, at every caret, undone with the typing round it. Ctrl+Tab and
  Ctrl+Shift+Tab then move the focus. A list item or a code block that gives Tab a meaning comes first,
  and a field that cannot be typed in keeps Tab's usual one. Off by default.
- **Tests**: none in the renderer.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `10292ab3` (in `ebdc7cf0`, tag `pin-2026-12-23f`), on `d5a9ccbb`.

### Linux: a room is held to once (T980)

- **What**: `wayland-bounds-held-to-once.patch` (the fork's commit `743055d7`). The Wayland window
  holds its floating size to the compositor's suggested bounds (`xdg_toplevel.configure_bounds`)
  at the configure that tells them, and at no later one that tells the same. Bounds that change
  are held to again, and so are those told while the window was maximized, once it is not.
- **Why**: a configure that gives no size leaves it to the client, and it comes for other reasons
  than a size: the window is no longer active, a decoration, a capability. Each one held the
  window to its bounds again, so a window its app had made 1195 points wide on a screen of 1200
  was 1184 wide after a press on the desktop. On sway it is not seen: sway gives a size with
  every configure.
- **Tests**: in the framework, `window-size.ours.room-held-once`
  (`packages/components/test/window_size.py`), which fails without it. That a window still opens
  within its room is `content-size`'s `big-*`. The renderer's own tests are not run.
- **Limits**: a size the app asks for is not held to the bounds, as before.
- **In the pin** since 2026-12-23: `743055d7` (in `24870d5b`, tag `pin-2026-12-23g`), on `ebdc7cf0`.

### Popups: assistive clients read them on Linux (T535)

- **What**: `popup-accessibility.patch` (the fork's commit `ebdc7cf0`). Each popup has an adapter of its
  own from when it is on screen until it starts to close, and is off the bus before it closes.
  `PopupHost::set_accessibility_waker` gives a host its own wake; `accessibility_json`,
  `press_element` and `focus_element` are for tools and checks, with or without a client.
- **Why**: a menu that opened in a surface of its own was in no tree a screen reader could reach.
- **Not covered**: macOS and Windows, and a popup's place on the screen.
- **Tests**: none in the renderer. Behaviour `shell-menus` and `assistive`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `ebdc7cf0` (tag `pin-2026-12-23f`), on `10292ab3`.

### Linux: an app answers the compositor's ping itself (T662)

- **What**: `wayland-ping-hook.patch`. `rune_window::platform::wayland::set_ping_hook`
  gives an app each of the compositor's pings (`xdg_wm_base.ping`) as a value, whose `answer` sends the
  pong from any thread and at once. With no hook, the event loop answers as before.
- **Why**: the event loop runs on the thread that draws. An app whose own code runs on another thread was
  seen as answering for as long as its window could be drawn, however long that code had hung.
- **With it, in kit**: `backend-rune`'s `ping.rs` keeps a ping until the app's code has turned.
- **Not covered**: a native popup's own connection to the display server's objects still answers at once.
  Our compositor asks through the window's.
- **Tests**: none in the renderer. Behaviour `answering`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `06c272d1` (in `44833b14`, tag `pin-2026-12-24i`), on `5e470ddd`.

### A launch from an ordinary window carries a token (T1191)

- **What**: `window-launch-token.patch`. `AppHandle::launch_press()` takes the person's last
  press or key, on any thread, and `AppHandle::activation_token(press, app_id, reply)` asks for a token with it,
  once the app that is launched is known. `reply` is called once, with none where no token can be had.
- **Why**: without one, an app that runs only asks for attention when an ordinary window launches it, and nothing
  shows as opening.
- **The press is kept apart** (`rune-window`, `latest_launch_serial`): the serial the renderer had is forgotten as
  the pointer or the keyboard leaves, which a press near an edge or on a menu's item does before a busy app has acted.
- **The request is the app's, not a window's**: the window of the press may close meanwhile.
- **With it, in kit**: `backend-rune`'s `launches.rs` (`ask_token`, `press_token`). It compiles only with the patch.
- **For a piece of the shell too** (T2200): `latest_launch_serial` keeps the last press or key of the whole
  connection. An overlay's own call (`activation_token_for`) names the last one on its layer surface, and a press in
  a menu out of it goes to the menu's surface: an app started from the bar's menu stayed behind.
- **Tests**: none in the renderer. Behaviour `launch-token`, `system-menu-key`, `packages/apps/test/openFile.test.mjs`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `bb6af1ef` (in `be2f9afa`, tag `pin-2026-12-24j`), on `44833b14`.

### Linux: an application's name for assistive clients (T981)

- **What**: `linux-app-name.patch` (the fork's commit `df9f0069`). `rune_a11y::linux::set_app_name(name)`
  gives the name AT-SPI has for the application, in place of its program file's. Called before the
  first window; the first call wins.
- **Why**: every app of ours is started by the same program, so a screen reader had each of them as
  an application named "node".
- **Not covered**: macOS, where the system takes the name from the program or its bundle.
- **With it, in kit**: `backend-rune`'s `run_loop` gives it the name of the app's window.
- **Tests**: none in the renderer. Behaviour `description` (`description.window-name`) and
  `assistive`, and the conformance check `a11y.tree-unchanged`, whose stored trees start with it.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `df9f0069` (in `24870d5b`, tag `pin-2026-12-23g`), on `1ce1ecc7`.

### A password field tells its dots to assistive clients (T996)

- **What**: `password-dots.patch` (the fork's commit `48320a4a`). A password field has a text for assistive
  clients: one dot for each character it holds, where the dots are drawn, with the caret or the
  selection among them. A hidden field of several lines tells its mask, which has one length.
- **Why**: a screen reader was told nothing while a password was typed, neither that a key was taken
  nor how many characters the field holds. Other systems tell a dot a character.
- **The letters**: the dots are made from the number of characters alone (`a11y/text/secure.rs`), and
  the field's text is handed to nothing there, so that no letter can reach the tree, also while the
  field shows its letters. What the platform side hides on its own is not relied on.
- **macOS**: the same dots, so another process that may read the screen learns the length there. The
  Mac's own password field gives it an empty text; Safari gives a mask as long as the input. The dots
  stay, because the window shows as many to whoever can read it. Heard with VoiceOver: no letter is said.
- **Tests**: none in the renderer. Behaviour `description` (`description.password`, and
  `description.password-typed` with real keys) and `lock-screen` (`lock-told`).
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `48320a4a` (in `24870d5b`, tag `pin-2026-12-23g`), on `df9f0069`.

### Linux: a window's parent, given while the app runs (T1070)

- **What**: `transient-parent-at-run-time.patch`, on `24870d5b`.
  `AppHandle::set_transient_for(parent, modal)` puts the app's window over another one, another
  program's by its `wayland:` handle included, and marks it modal to it or takes the mark away. It is
  done before a show, an open or a `release_first_present` that is asked with it, so the window comes
  on screen with its parent. With the parent it has, only the mark changes. It is kept for the next
  window made. `WindowHandle::transient_outcome` says how it went.
- **Why**: the renderer had `App::transient_for` and `App::modal`, said before the app runs. The window
  of an app of ours is made, held, before the app's code runs, and only that code knows whose
  dialog it is.
- **Not covered**: on X11 it is done the next time the window is made. macOS and Windows: ignored.
- **With it, in kit**: `backend-rune`'s `window.rs` (`belong_as_it_says`), for `<Window parent
  isModal>`.
- **Tests**: none in the renderer. Behaviour `window-parent`, under our compositor.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `5a8a5e42` (tag `pin-2026-12-23h`), on `24870d5b`.

### Linux: a dialog leaves the screen while it has its parent (T1070)

- **What**: `dialog-unmapped-with-its-parent.patch`. As a window with a transient
  parent closes, its surface is unmapped (a null buffer, committed) before the parent is let go. Ten lines
  in `Win`'s drop, on Wayland, for such a window only.
- **Why**: the parent went first, and the window is destroyed on the loop's next pass: 0.1 ms later with the
  CPU painter, 1.1 to 2.7 ms with the GPU one (measured on a hosted runner). So the window that closed was an
  ordinary one to the compositor, which could not let it leave as a dialog (T1116).
- **Not covered**: a window whose app ends or is killed. Its connection goes, and the compositor sees all of
  it go at once.
- **Tests**: none in the renderer. Behaviour `window-parent`, `leaves-as-a-dialog` on both painters, which
  fails without it.
- **Upstream**: a candidate, with the patch above.
- **In the pin** since 2026-12-24: `666801ef` (in `44833b14`, tag `pin-2026-12-24i`), on `54211f34`.

### Overlays: the Wayland surface of one shown in a layer surface (T1068)

- **What**: `overlay-wayland-surface.patch`.
  `OverlayHandle::wayland_surface` gives the `wl_display` and the `wl_surface`, as
  `rune::wayland_surface` does for a window and `PopupHost::wayland_surface` for a popup, and the
  number of that layer surface in the process. No behavior changes.
- **Why**: the material (`rouge_material_v1`) is asked for a surface, and a shell surface had no such
  call. The number tells a surface from a later one at the same address: a request about one that is
  gone is a protocol error, which would end the desktop's program.
- **Tests**: behaviour `surface-material`, for which the framework does not compile without it. Its
  `another-surface` has one overlay shown by three surfaces in turn. The renderer's own tests are not
  run.
- **In the pin** since 2026-12-24: `5e470ddd` (in `44833b14`, tag `pin-2026-12-24i`), on `9afc7e95`.

### Text: a line that ends at a soft hyphen draws a hyphen (T958)

- **What**: `soft-hyphen-drawn.patch` (the fork's commit `121f0ad1`). A soft hyphen (U+00AD) was a place
  where a line could end, and nothing was drawn there. The line now shows the hyphen of its text's font
  (U+2010, else "-"), which has its room in the line's width. Where it has no room, that place is not
  taken. The text and its offsets stay as they are.
- **Also**: no fallback font is looked up for U+00AD, and names and spoken text are without it. A
  field's text keeps it, because its offsets are counted in it.
- **Why**: a long word of a translation is broken where the translator says, and reads as one word
  (`docs/proposals/hyphens.md`).
- **Cost**: a text with a mark is broken anew as a whole when it changes, where another is broken from
  the change on; a text with a line that ends at a mark is kept twice in its shaped form.
- **Not covered**: a justified paragraph breaks at its spaces only, as before; a text on one line,
  and a line cut with an ellipsis, draw no hyphen.
- **Tests**: none in the renderer. Behaviour `soft-hyphens`. Two changed places have no check, because
  the framework does not offer them: balanced text (`pretty.rs`) and the least width of a text
  (`min_content.rs`).
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `121f0ad1` (in `24870d5b`, tag `pin-2026-12-23g`), on `d81113d7`.

### Popups: a client follows the focus into a submenu on Linux (T535)

- **What**: `popup-submenu-focus.patch` (the fork's commit `1ce1ecc7`).

  A submenu is opened with no grab, so its surface never has the keyboard: the menu it opened from
  keeps it and hands the keys on. Assistive clients were told that the focus is in the popup with the
  keyboard, so with the arrows in a submenu a screen reader went on hearing the menu's own item.

  The app can already say which element has a client's focus without moving the keyboard's
  (`El::a11y_focused`), but in a popup that is not told as focused the mark is not heard. `PopupHost`
  now tells clients that the focus is in the topmost popup, among those opened from the one with the
  keyboard, that has a marked element. Without a mark it is the popup with the keyboard, as before.

  It is told after the poll's frames and their updates, not before them, so that a client hears of the
  focus once it has the element. The popup that loses the focus says so first.

  Not covered: macOS and Windows, where popups have no adapter yet.

- **Tests**: none in the renderer. In the framework: behaviour `assistive` and `shell-menus`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `1ce1ecc7` (in `24870d5b`, tag `pin-2026-12-23g`), on `743055d7`.

### macOS: Control-Tab reaches the content view (T991)

- **What**: `control-tab-reaches-the-view-macos.patch` (the fork's commit `d81113d7`).

  `-[NSWindow sendEvent:]` keeps Control-Tab and Shift-Control-Tab to move among the window's key
  views, unless the view answers a private method, which is behind `apple-private-apis`. `RuneWindow`
  now hands the two to its content view while that has the keyboard, by the way every other key goes.
  A menu's key equivalent comes before, as before.

  Not covered: overlay panels, which have a `sendEvent:` of their own.

- **Tests**: none in the renderer. In the framework: `os.mac.control-tab`, in the macOS job.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `d81113d7` (in `24870d5b`, tag `pin-2026-12-23g`), on `48320a4a`.

### Linux: no graphics driver without a graphics card (T420)

- **What**: `no-driver-without-a-graphics-card.patch` (the fork's commit `923ba6f9`).

  Asking Vulkan loads every installed driver, Mesa's software one and LLVM with it, and keeps them for
  the life of the process, about 30 MB. On a machine with no card all there is to find is that
  software driver, which a window that may start on the CPU painter leaves alone.

  The device files tell it before anything is loaded: a render node in /dev/dri, or a device file of a
  driver that has none. A virtio-gpu node whose host offers no 3D says nothing. Only a plain no counts;
  whatever can't be read is a card, and Vulkan is asked as before. Both places that look for a GPU on
  their own read it: the warm-up at the app's start and a CPU window's start of its GPU. It is read
  again at each window, so one opened after a card came uses it. A frame only a GPU can draw still
  gets the software one, loaded then.

- **Tests**: none in the renderer. In the framework: behaviour `drawn-on` (`drawn-on.no-card`).
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `923ba6f9` (in `24870d5b`, tag `pin-2026-12-23g`), on `121f0ad1`.

### Popups: assistive clients read them on macOS (T535)

- **What**: `popup-accessibility-macos.patch` (the fork's commit `67f4b89f`).

  On Linux a popup has an accessibility adapter of its own. On macOS it had none: an adapter could only
  be made for a window, and a popup's panel has a plain view. VoiceOver found an empty panel, called it
  a system dialog, and went on saying the element with the focus in the window below.

  The adapter can be made for a popup's view as well. The view's class answers for its children, its
  focus and what is at a point through the adapter, as a window's view does, and leaves the rest to
  AppKit.

  The panel is never the key window, so AppKit asks the window's view for the focus. While clients
  follow a popup opened from that window, itself or through other popups, that view answers with the
  popup's element. The outermost popup gives the focus back to its window as it closes.

  The panel's role is unknown and it has no subrole, so nothing is said of it. It stays an element:
  without, VoiceOver does not follow the focus into it. That a menu opened is not told (AXMenuOpened):
  with it, VoiceOver says the number of items and then sends its press to no item.

  With no client nothing is built. Windows still has no adapter for popups.

- **Tests**: none in the renderer. In the framework: `os.mac.reader.menu`, in the macOS job; heard with VoiceOver.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-23: `67f4b89f` (in `24870d5b`, tag `pin-2026-12-23g`), on `923ba6f9`.

### Backdrop blur: what is behind a layer that fades or moves (T1123)

- **What**: `backdrop-blur-behind-layers.patch`. An element that fades, tilts or is stretched along
  one axis is first drawn on its own, into a layer, and laid down after. A backdrop blur inside it
  saw only what the layer itself had drawn, so what is behind a window showed through sharp for as
  long as the window moved. Now, just before the layer is laid down, what is behind it is blurred
  there first, in the blur's own shape and through the layer's own transform.
- **How strong**: with `o` the layer's opacity, `t` the layer's coverage at a pixel, `i` the
  opacities inside it and `a` the blur's own coverage, by `o a (i - t) / (1 - o t)`. A layer at half
  opacity is then, at every pixel, halfway between without it and what it is at rest.
  - So at 94% opacity, 6% of what is behind still shows as it is, sharp. That is the fade itself, not
    a part the blur misses.
- **Several**: of two such layers over each other, the upper one blurs the lower one as it stands in
  that frame. A blur in a layer in a layer is drawn behind each of them, but not where the outer one
  has drawn nothing behind the inner one.
- **Where**: a new file, `rune-render-fx/src/backdrop_blur/through.rs`, and small changes around it.
  No layer is held back and no texture is added, which is what the earlier form (`752c5e70`) did and
  where the faults its reviews found came from.
- **Cost**: a window of 1,200 by 800 points at scale 2, with one frosted sheet over all of it.
  - With no such layer, a frame has the same draws, passes and bytes as before, with a blur at rest in
    it or none.
  - On a paravirtual Apple GPU, the time on the GPU: 5.6 ms a frame before and 6.0 after at half
    opacity, 5.4 and 5.7 tilted. 1 KB more memory.
  - On a desktop graphics card (Vulkan), read on 2026-12-24: 3% more time on the GPU for a frame, at half
    opacity and tilted alike. With no such layer, the same draws, passes and bytes.
  - On Mesa's software driver: 245 and 258 ms at half opacity, 260 and 275 tilted.
  - The first frame of the first motion also compiles the one or two pipelines it draws with, about 30 ms
    of processor time each on a hosted Linux runner. The renderer's own first blur takes 40 there.
  - On the graphics card that frame took a fifth longer than the one with the renderer's own first blur,
    long enough to miss several frames at 60 Hz (it was read off screen). It happens once for each cache
    the driver keeps. With the pipeline kept, it takes about a millisecond.
  - Nothing compiles it ahead: our apps do not turn on the renderer's warming of effects, and this
    pipeline is not among them. T1046 is the task for what a first opening waits for.
  - On the Mac the shader is compiled from source once, about a quarter of a second in the first run
    after an install. The system keeps it: 3 to 5 ms in later runs. Only a place in the renderer's
    precompiled libraries would take that first one away. T465 has them built again at the next move, and
    this shader can be put among them then.
- **Needs**: the renderer's runtime shader compiler, as its shader is not among the precompiled ones.
  An app's start registers it, and our build includes it.
- **Not covered**: the software painter, as before. A layer that also filters, blends, masks or
  isolates keeps its blur to itself, and so does one between two clips with different round corners.
- **What of ours needs it**, read in the source on 2026-12-24. Anything with `backdrop-material` (or
  another `backdrop-*` class) that gets a fade, a tilt or a stretch inside a window needs this patch.
  - Two of the prototypes' pages have both today: the window animations (`apps/prototypes/windows`), and
    the lock screen when it leaves on a spring or is held part way (`apps/prototypes/lock-screen`).
  - The lock screen's settled move, on a curve, takes the frosted panels out while it runs. That stays
    right: with one in it, the whole screen is drawn again at every size.
  - **The launcher's panel and the app grid's** have the material and no fade yet. One added inside a
    window needs the patch.
  - Menus, context menus, a select's list and the menu bar's menus have the material. They come and go
    at once inside a window, by design ([overlays.md](../../docs/overlays.md), "No motion").
  - Popovers, dialogs and Quick Look are opaque.
  - The notification column fades in, on black, without the material. Its other designs have the
    material and no fade.
  - The web demo's popover (`apps/web-demo`) is frosted itself and has an entrance and an exit. This patch
    is for what is inside something that moves; that popover was not looked at.
  - What the compositor blurs, behind a surface, does not depend on it: a menu in a popup of its own
    leaves as a picture that holds its blur ([the compositor's README](../../../desktop/compositor/README.md),
    "How a popup leaves").
- **Partial redraws**: a change elsewhere in the window still draws only its own part again. One
  within the blur's reach, on the screen, draws the blur again with it.
- **Tests**: none in the renderer. Behaviour `blur-layers`, on Linux and on the macOS job, and the
  `blurred-*` checks of `apps/prototypes/test/window-motion.mjs` on a GPU painter. `blur-layers` came
  with the pin that carries this patch, since it fails without.
- **Upstream**: changes what a blur inside such a layer reads, which upstream has by design (CSS's
  Backdrop Root); ours only, unless they want it as a choice.
- **In the pin** since 2026-12-24: `4b12fe45` (in `be2f9afa`, tag `pin-2026-12-24j`), on `bb6af1ef`.

### Text caret: no wake for a step that draws the same frame (T520)

- **What**: `caret-blink-unchanged-wakes.patch`. The first step of each fade in the blink cycle
  holds the opacity already on screen, and the runtime woke and drew a frame for it. The solid and
  hidden times now sleep through that step: eight frames a cycle of our theme's, not ten. The
  opacities drawn and their times are unchanged.
- **Tests**: the renderer's one test that lists the wake times is updated (not compiled, as none of
  them are). Behaviour `main`, `caret.frames-a-cycle`, which fails without it.
- **Upstream**: fewer wakes, nothing to see; a candidate to offer with the blink cycle.
- **In the pin** since 2026-12-24: `b034f397` (in `be2f9afa`, tag `pin-2026-12-24j`), on `be3eb972`.

### Motion: what leaves is let go as unseen only if it has no ink by now (T442)

- **What**: `unseen-exit-has-ink-by-now.patch`. An element that leaves is
  let go at once when the last frame drew nothing of it. It now plays its exit when only its own fade
  hid it there and it has ink at the pose it is at now (`shows_by_now`, `Scene::shows_now`).

  Two places ask this. The commit that removes an element asks first (`collect_unseen_gone_cold`, for
  `retire_removed_nodes`), and the step after it asks again of all that is leaving
  (`end_unseen_exits`). With only the second repaired, nothing changes: the commit has let it go.
- **Why**: a frame that comes late carries an entrance on by the whole wait, and a removal applied in
  that frame leaves from the pose it has reached. A rolling digit has no ink for its first 30%. After
  a stall of over about 100 ms the next digit replaced it while it was nearly whole by the clock, and
  it was let go by the frame before the stall: its place was blank for 5 or 6 frames, 82 ms.
- **What still goes at once**: what is out of view, what has no opacity of its own or stands in
  something that has none, and what is removed before its entrance has any ink.
- **What changes beside the fault**: an element removed in the frame right after its first, blank one
  now fades out from the little ink it has reached by then. It went at once before.
- **Cost**: in a commit that removes something, one look at each element that drew nothing; for those
  that only their own fade hid, one reading of their motion.
- **Tests**: none in the renderer. Behaviour `unseen-exit`, and `animated-number.burst.never-blank` and
  `.every-frame.never-blank`, which judge their stalled repetitions too.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `79ce3dba` (in `44833b14`, tag `pin-2026-12-24i`), on `01210810`.

### Icons: a drawing of its own at scale 1 (T041)

- **What**: `icons-fitted-at-scale-1.patch`.
  `OwnedIcon::from_parts_fitted(name, view, body, fit)` makes a runtime icon that also answers how it is
  drawn at a size on a display at scale 1: `fit` is given the size in device pixels and returns the markup
  for it, or nothing to draw the icon as at any other scale.

  The painter asks for it only where the device scale is 1 and the icon is drawn at its element's own
  size. It keeps that drawing while the icon glides, turns or settles, so that its shape does not change as
  it starts to move. An icon in a rotation loop, or one that a transform sizes, is drawn as before.

  The atlas asks on a miss, and keeps the mask under a key of its own (one bit of the packed size).
- **Why**: at scale 1 most edges of a 14 or 16 point icon fall between two pixels. The owner chose to fit
  them (`docs/icons-at-1x.md`).
- **Off by default**: an icon made any other way has no fit, and is drawn as before at every scale. Text,
  images and catalog icons never have one. The rule that fits is ours, in the core
  (`crates/core/src/icon_fit.rs`); the renderer knows nothing of it.
- **Used by**: `kit-backend-rune` (`icons.rs`), for every `icon` element.
- **Not covered**: `icon_coverage_owned`, which macOS's own menus take their icons from, and frame snapshots.
- **Cost**: once for an icon and a size, about 0.09 ms with our rule; nothing on a frame after it.
- **Tests**: none in the renderer. In the framework: `icon-fit.mjs`, in the pictures' part.
- **Upstream**: a candidate, as an option.
- **In the pin** since 2026-12-24: `54211f34` (in `44833b14`, tag `pin-2026-12-24i`), on `06c272d1`.

### macOS: VoiceOver says and presses the rows of a list, a table and an outline (T1084)

- **What**: `voiceover-list-rows-macos.patch`.

  With the focus in a list, a table or an outline, VoiceOver said nothing as the arrow keys moved the
  selection, and a press on a table's cell did nothing. Four causes, each found by changing one thing at
  a time in a window of plain accessibility elements, with a system table view beside it.

  - What is told. VoiceOver follows a list by a change of its selected children, and a table or an
    outline by a change of its selected rows. A list box told a change of rows. A grid told nothing: its
    rows were not counted among the items that can be selected.
  - Columns. VoiceOver says the row of a table or an outline only when it answers `AXColumns`, and reads
    as many cells as there are columns. A table names the cells of its first row, which is its header
    when it has one. An outline has one column, itself.
  - What is between. A keyed box is a group, so a scroll area, its wrapper and each row's slot were read
    as levels of their own: VoiceOver stopped at each on the way in. They are left out when they have no
    name, description or press of their own. The tree keeps them, so what is clipped does not change.
    An unnamed image in a row is left out too: VoiceOver reads a row by its first element, and said
    "image" for the row's name.
  - The press. VoiceOver's cursor is on a table's cells and never on its rows. A cell that takes no press
    hands it to its row.

  With the rows directly in their container, VoiceOver sets `AXSelected` on each row its cursor comes to,
  as it does in the system's own table, and the answer to that is a click. A row whose click does more
  than select would do it on arrival, so an option and an outline's row no longer offer it. They are
  pressed or picked. A grid's row never offered it.

  With the rows directly in a list, VoiceOver says each one's place, "2 of 4", by counting the rows it
  finds. A list that scrolls holds only the rows near its view, so it said "4 of 12" in a list of 40. An
  option now states its position when it has one. In a list that scrolls and does not know it, it states 0
  of 0, which VoiceOver leaves unsaid. (-1, unknown on the web, it reads as an enormous number.)

  Only the macOS bridge changes.

  Not covered: a scroll area that is left out no longer offers its scroll-by-page actions there; its rows
  still scroll to visible. The rows of a scrolling list that are out of view are not in the tree, as
  before: VoiceOver's own cursor stops at the last one that is, and "row 11 of 13" is said on the way into
  a long table. `Role::Table` is still no container of a selection.

- **Tests**: none in the renderer. In the framework: `os.mac.reader-rows`, in the macOS job; heard with VoiceOver.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `9afc7e95` (in `44833b14`, tag `pin-2026-12-24i`), on `5a8a5e42`.

### Lists: a virtual row in a slot of its own keeps its place for a reader (T1121)

- **What**: `virtual-row-places-in-slots.patch`.

  A virtual list numbers its rows for a reader, but only its direct children. An app that wraps each row
  in boxes of its own got no numbers, and a reader counted the rows that exist: "row 11 of 13" in a table
  of 30. The place is now looked for through boxes that say nothing, up to the virtual list's own row.
  Two such items in one row have no place.

  On macOS, VoiceOver walks a table or an outline by the index each row states. Each row stated its place
  among the rows that exist, which moves as rows leave at the top, so VoiceOver skipped a row and then
  stopped. A row that states its place in the set now answers AXIndex from it, and the holder answers
  AXRowCount in the same count. The header of such a table is its AXHeader and no longer one of AXRows.

  Not covered: a change of the number of rows is not told. A list box has no index on macOS.

- **Tests**: none in the renderer. In the framework: `os.mac.reader-rows`, in lists and tables of 12,000 rows.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `83eae7fa` (in `44833b14`, tag `pin-2026-12-24i`), on `666801ef`.

### macOS: VoiceOver says a row with nothing inside by its name alone (T1121)

- **What**: `voiceover-bare-rows.patch`.

  VoiceOver reads a row of an outline or a table by the first text inside it. An app whose row should say
  its own name keeps the contents from readers. VoiceOver then said the name and the words for the row's
  role after it, at every row. Those words are now empty for a row that holds nothing a reader reads. A
  row with contents keeps the system's, and so does one the app describes itself.

- **Tests**: none in the renderer. In the framework: `os.mac.reader-rows`; heard with VoiceOver.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `01210810` (in `44833b14`, tag `pin-2026-12-24i`), on `83eae7fa`.

### Linux: a table tells its reader when another row is selected (T1122)

- **What**: `linux-table-row-selection.patch`.

  A screen reader on Linux follows the selection by `SelectionChanged`, sent by the container, and then
  asks the container's `Selection` interface what is selected. The bridge sent it for items only
  (`ListBoxOption`, `TreeItem`, ...), and a table's `Row` is not one: moving through a `grid` with the
  arrow keys said nothing, and `NSelectedChildren` was 0 with a row selected.

  A row that says whether it is selected now counts as an item there: the table sends
  `SelectionChanged`, and `Selection` lists its rows. A row that does not say (a header, a table that
  only shows) stays out. macOS and Windows already tell a row's selection as an item's.

  Not covered: a grid whose cells are selected one by one. Its cells are told through `Table`, as before.

  Applies after "VoiceOver says a row with nothing inside by its name alone", but needs nothing of it.

- **Tests**: none in the renderer. In the framework: behaviour `assistive` (`assistive.table`), which fails without it; heard with Orca.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `f0b62a69` (in `44833b14`, tag `pin-2026-12-24i`), on `54b0b517`.

### Linux: a table whose rows state their place is counted without its header (T1122)

- **What**: `linux-table-header-apart.patch`.

  A row of a virtual table states its place (`position_in_set`, `size_of_set`), and the header is not one
  of the set. `org.a11y.atspi.Table` numbered the rows it found, the header first: a table of four rows
  under a header had `NRows` 5, and one of 12,000 rows had as many as were near the view. Orca said "table
  with 5 rows".

  The interface now goes by what the rows state: `NRows` is the size of the set and a row's index its
  place, for `GetAccessibleAt`, the selected rows and the rest. The header's cells keep their columns, so
  `GetColumnHeader` finds them, and have no row.

  A table that states a count or an index of its own (`row_count`, `row_index`) keeps them: ARIA's
  `aria-rowcount` and `aria-rowindex` take the header in. So does a table with a row that states no place.

  Applies after "Linux: a table tells its reader when another row is selected", but needs nothing of it.

- **Tests**: none in the renderer. In the framework: behaviour `assistive` (`assistive.table`) and `table-open`; heard with Orca.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `44833b14` (in `44833b14`, tag `pin-2026-12-24i`), on `f0b62a69`.

### Linux: a list box says the size of its set (T1213)

- **What**: `linux-list-box-size.patch`.

  A list that builds only the rows near its view was read as "List with 1 item". A list box now states
  its own size of set, or the one its items state, through any boxes between them.

- **Tests**: none in the renderer. In the framework: behaviour `assistive` (`assistive.rows.list`), which fails without it; heard with Orca.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `be3eb972` (in `be2f9afa`, tag `pin-2026-12-24j`), on `4b12fe45`.

### macOS: VoiceOver says a column header that can be pressed as a sort button (T1213)

- **What**: `voiceover-sort-button-macos.patch`.

  The system's own tables tell theirs as a button with the sort subrole. Ours was a cell, so VoiceOver
  said "cell" and nothing of what a press does.

- **Tests**: none in the renderer. In the framework: `os.mac.reader-rows` (`.table.rows`), which fails without it.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `39db39f1` (in `be2f9afa`, tag `pin-2026-12-24j`), on `b034f397`.

### Linux: a table says when its row count changes (T1226)

- **What**: `linux-table-row-count.patch`.

  A screen reader keeps the count it read until the table's attributes change. A table whose rows came or
  went was read with the old count. It now says so once an update, when the count is another.

  Left as it is: when the focus enters a table in the same moment as its rows change, Orca 50.3 says the
  count it had. It takes the focus before the change of the table, in whatever order the two are sent, and
  it reads the count from its own memory. Only a new identity for the table would cure that, at the risk of
  the focus and of the scroll position.

- **Tests**: none in the renderer. In the framework: behaviour `assistive` (`assistive.table.count`), which fails without it; heard with Orca.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `657d2fc3` (in `be2f9afa`, tag `pin-2026-12-24j`), on `39db39f1`.

### What is inside a list's row follows the list (T1226)

- **What**: `a11y-row-insides-follow-the-list.patch`.

  Only a row's own box was read again when its list changed. An item inside that box kept its old place
  and size of set until it was drawn anew. All of a row is read again now.

- **Tests**: none in the renderer. In the framework: behaviour `assistive` (`assistive.table.count`, `assistive.table.places`), which fail without it.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `be2f9afa` (in `be2f9afa`, tag `pin-2026-12-24j`), on `657d2fc3`.

### Text: a right-to-left line begins beside what is before it (T1363)

- **What**: `one-line-starts-by-the-interface.patch`. A line that no element gave a
  direction took its edges from its own letters, so a Hebrew or Arabic name stood at the far end
  of its row. One line that reads right to left and fits its box now stands as the interface does,
  left to right: `Start` at the left, `End` at the right, as CSS's `text-align: start` follows
  `direction` and not the text. Its letters run as before.
- **Unchanged**: a line that does not fit (it is cut at its own end), wrapped text, text with line
  breaks, text under `El::dir`, `dir_by_paragraph`, byte order and fields. A one-line field with
  right-to-left text is given that direction when it is prepared, which lays it out as before and
  tells it from a label.
- **Defaults**: changed for every window that sets no `El::dir`; no new method.
- **Cost**: for a right-to-left line only, a look for a line break in it each time its place is
  asked; for a one-line field, a look for its text's direction each time it is prepared.
- **Tests**: none added in the renderer, and none of its expectations changes by reading (its
  right-to-left cases set a direction, wrap or are fields). In the framework: behaviour
  `text-edge` and the backend's `text_edge_tests`, which fail without it.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-24: `451f0b41` (in `451f0b41`, tag `pin-2026-12-24l`), on `32f6fcd0`.

### A screen reader's own command opens a context menu (T2195)

- **What**: an element with a secondary press already carries `ShowContextMenu` in the accessibility tree, and the runtime performs it. Neither adapter offered it. On Linux it is now the AT-SPI action `show menu`, last in the element's list, so that no number of another action changes; on an element with no other action it is the only one. On macOS the element answers `accessibilityPerformShowMenu`, which VoiceOver's command for a menu calls; a table's cell answers it for its row, as VoiceOver's cursor stands on cells and never on rows. `El::a11y_actions` also takes `Action::ShowContextMenu`: the backend names it for a chosen row, which offers no press and lost its menu with it.
- **Proof**: behaviour `row-menu` and `row-menu-sidebar`. The renderer's unit tests for it are written and not run here.
- **macOS**: changes it. Heard with VoiceOver on the test machine, in a table and a sidebar.
- **In the pin** since 2026-12-28: four commits, `20fcc443` to `00f47828` (in `04443baa`, tag `pin-2026-12-28i`), on `59caf08a`.
### Text: a title line, and the sizes of headings from the field (T791)

- **What**: `title-line.patch`. A field's first line may be its document's title
  (`TextEdit::set_title_line`): drawn as a heading of level 1, a paragraph in the model, never an
  item of a list, and nothing about it to undo. `RichStyle` takes the headings' sizes, as multiples
  of the text's, and their weight.

  An empty heading above other lines is as tall as one with words. It was as tall as the text, so the
  page moved when a title's last letter went.
- **Defaults**: the sizes and the weight that were built in. A field without a title line changes
  only where a heading is empty.
- **Tests**: none in the renderer but the literal of one. In the framework: behaviour
  `document-lists` (`an-empty-title-is-as-tall`, `not-in-the-title`).
- **Upstream**: the headings' sizes and the empty heading, a candidate; the title line, ours.
- **In the pin**: `2e88e34b` (in `7070a906`, tag `pin-2026-12-30b`), on `2d3ca9f3`.

### Text: a task as a third kind of list item (T791)

- **What**: `task-items.patch`. `Block::Task` beside bullets and numbers, with the same
  nesting, Return and Backspace. Its box is drawn where a bullet is; a press on it reaches the field's
  `on_input_press` with its line (`InputPress::task`) and leaves the caret.

  Return in an empty nested item, of any kind, goes up one level. It ended the whole list.
- **Defaults**: nothing draws a task unless the app sets one; Return in an empty nested item changes
  for every rich field.
- **Tests**: none in the renderer. In the framework: behaviour `document-lists`.
- **Upstream**: a candidate.
- **In the pin**: `61a4d0fc` (in `7070a906`), on `2e88e34b`.

### A task in a text field is a checkbox for assistive clients (T791)

- **What**: `task-items-accessible.patch`. Each task is a node round its line's text, as a
  heading is: a checkbox with the line as its name, whose press is the press on the box.
- **Unchanged**: bullets and numbers; a field past 64 KB, whose lines are no nodes.
- **Tests**: none in the renderer. In the framework: behaviour `document-lists`
  (`a-task-is-a-checkbox`, `a-reader-presses-it`), read over AT-SPI.
- **Upstream**: a candidate, with the one before it.
- **In the pin**: `d44cdcf4` (in `7070a906`), on `61a4d0fc`.

### Text: a numbered list starts at any number (T791)

- **What**: `list-numbers.patch`. `Block::NumberedFrom { level, number }` is a numbered item with
  a number of its own; the `Numbered` items under it go on from it. The editor keeps the numbers
  right as the text changes:
  - the first item deleted or made text gives its number to the next one;
  - two lists that meet, by the line between them going or becoming an item, go on from the upper;
  - a number of its own that the list comes to by counting is an ordinary one.
- **Defaults**: nothing makes such an item unless the app sets one, and nothing else changes.
- **Not covered**: a copy as HTML does not carry the number (our documents copy plain text), and a
  line made by Shift+Return keeps a list's numbers from being settled as the last rule says.
- **Tests**: none in the renderer. In the framework: behaviour `document-lists`, and the core's
  `document` tests for what is typed, pasted and copied.
- **Upstream**: a candidate, with the start number in its HTML.
- **In the pin**: `7070a906`, on `d44cdcf4`.

## Open

- A window on the CPU painter whose frame first needs the GPU (an effect slot, a shader) paints that frame once on the CPU without it, then moves to the GPU (seen in T226 on a software adapter). Our scenes avoid it by staying plain without a real GPU (docs/scenes.md, "Without a GPU"); a later use on a machine that has a GPU but opens a window on the CPU painter may meet it: the fix would keep the previous picture until the GPU draws.
- A candidate to ride with the next pin that moves for another reason, not a proposed patch (T543): the renderer's inspect socket reaches an overlay by its name for `tree` and `input`, but not for `action`, `snap` or `wait` (they answer window-not-found for anything but a window). So on a shell surface our backend sends a press as pointer input, reads idle from the `windows` answer, and takes no picture of the app's own render: a surface's picture is what the display shows there (docs/backend.md, "The inspect interface"). If a check comes to need a piece's own off-screen render, or an accessibility action other than a press, those three methods would fall back to an overlay as `tree` and `input` already do.

### Input: a window's waits for what a popup was sent before it (T1617)

- **What**: `popup-input-before-window-input.patch`. Before a button or a key of a window's
  is judged by the input hold (T444), what is already read into the popups' queue is sorted to its
  hosts (the socket is not read), and the hosts are woken. While a popup has a button or a key it has
  not handled, the window's input is held, and let go once the popups have handled theirs and the
  app has answered, or at the latest as long after as the hold waits for a rebuilt tree (100 ms).
- **Why**: a popup's input and a window's come over one connection, in one order, but in two queues,
  and the window's is handled first. When the window's thread was busy as a key sent to a popup and a
  press sent to the window both arrived, the press was judged before the key had had its effect, and
  was lost with what the key closed.
- **Where no order holds**: on two connections, or between two seats, nothing changes from before.
- **Cost**: without a popup the probe is never set. With a popup opened before and none open now, it
  looks at which displays have one and stops. It asks for no wake of its own beyond the one the
  popups' events ask for anyway.
- **Used by**: popups of kit's (`popups.rs`), where the input hold is set (Linux).
- **Tests**: none in the renderer. Behaviour `slow-press.surface-escape`, `.surface-chosen` and
  `.surface-clicked`, which lose presses on a busy machine without it.
- **Measured** (T1617, hosted runners, five busy programs beside the check, 100 tries a case; lost
  after Escape, after choosing by key, after pressing the item): on the pin 20, 10, 10 (x86_64) and
  19, 20, 10 (arm64); with the patch 0, 0, 0 on both, and 0, 0, 0 with nothing beside it. Applied
  after `anchored-fit-snap-areas.patch` and `scroll-fade-whole.patch` (T1543). On x86_64 the menu,
  overlay and surface parts passed with all three (385 checks, one known from T577).
- **Upstream**: goes with the input hold, which is ours.
- **In the pin** since 2026-12-26: `f1882176`, on `463df184` (tag `pin-2026-12-26t`, whose commit is the next patch's).

### The software painter's small layer blurs (T1714)

- **What**: `cpu-small-layer-blurs.patch`. The software painter blurs a
  layer with the backdrop's pyramid, whose first blur is 1.58 device pixels (`SIGMAS[0]`). A smaller
  blur is now the sharp layer mixed with that first blur by the share of the variance, the rule the
  pyramid follows between its own steps. One too small to change a pixel is left out. One function,
  `blur_buffer` in `rune-cpu-boot/src/backdrop.rs`.
- **Why**: every blur under 1.58 pixels was drawn that wide. An entrance with a blur stayed blurred to
  its end and then snapped sharp, and an exit snapped blurred at its start.
- **Unchanged**: blurs of 1.58 pixels and more, blurred backdrops, and everything a graphics card draws
  (it has a kernel of its own for small blurs, and no jump).
- **Limits**: around one pixel the text is sharper than the card's, with a slight halo.
- **Measured** (a hosted arm64 runner, a panel of 640 by 300 points on a spring of 6 s, scale 1): the
  text's sharpness at the end of the entrance goes from 95 to 98 % of the settled picture's between two
  pictures, where it went from 3 to 98 %. Drawing a frame takes 51 ms with a blur under 1.58 pixels (48
  before), 5 ms with one next to nothing (48 before), and the same 58 ms with a wider one. At scale 2:
  200 ms (188 before), 20 ms (188 before) and 229 ms (227 before).
- **Tests**: none in the renderer, and its own are not run. In the framework, the canvas entry "Small
  blurs, at rest" shows a panel of text at 0 to 2 points, and `apps/canvas/test/small-blurs.mjs` (in
  the picture suite) reads it at scale 1 and 2; its lines for 0.1, 0.25 and 0.5 points fail on
  `463df184`, the pin before the patch.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-26: `ed9fbb93` (tag `pin-2026-12-26t`), on `f1882176`.

### Keys: the logo key, and a desktop that has Command (T1796)

- **What**: two patches. `logo-never-types.patch`: off macOS a character pressed with the logo key is a
  chord, as one with Control is, and is never typed. `command-is-logo.patch`: a program that calls
  `keys::set_command_is_logo` has the logo key as Command (both ways, at any time, since `command-switches`). `Mods::cmd` follows
  it, Control is a key of its own, `KeyPlatform::current` is `Mac`, and shortcuts are read and written
  as a Mac's. `keys::mac_keys` answers every place that asks about keys; what asks about the system
  goes on asking for the target.
- **Why**: our desktop follows the Mac's keys (D63). Before, an app took Control there, and Command-C
  over selected text put a "c" in its place.
- **Option and AltGr**: a Mac's layouts give Option characters of its own, and ours do not. So off macOS
  Alt with a key types nothing once the logo key is Command. AltGr is another modifier and types.
- **Unchanged**: macOS, and every program that does not make the call, but for the first patch.
- **Left as it is**: Control-click makes no secondary click off macOS. The renderer's own menu bar has
  no Alt mnemonics where the logo key is Command, as on a Mac; ours does not use it.
- **Tests**: none in the renderer. Behaviour `command-key.*`, on both kinds of desktop and with a
  German layout; the Option lines are red without the second patch's rule for Alt.
- **Upstream**: the first is a candidate; the second has no other user today.
- **In the pin** since 2026-12-26: `9b4d3aa8` on `ed9fbb93`, and `918b033e` (tag `pin-2026-12-26u`) on it.

### A short click is seen (T1592)

- **What**: `press-hold.patch`. `El::press_hold(seconds)`: an element that asks is drawn pressed until
  that long after its press began, however soon the pointer, Space or Return is over; one frame is then
  woken to draw it at rest. `on_pressing_change(false)` waits with the look.
- **Why**: a click whose press and release land in one turn showed nothing, and a key press on a button
  showed nothing at all. It is in the renderer because the thread that paints knows when the press
  began; the app's thread answers a frame or more later.
- **Unchanged**: `on_press` runs where it did; an element that does not ask; a press cancelled or let go
  outside; a press longer than the time.
- **In the framework**: a prop, `pressHold`, which the library's buttons and `Pressable` set (80 ms).
- **Tests**: none in the renderer. Behaviour `press-hold.*`.
- **Upstream**: not offered yet.
- **In the pin** since 2026-12-26: `e3ccc6ce` on `918b033e` (tag `pin-2026-12-26v`, its head `4edb758c`).

### What is pasted into a secure field is wiped (T1825)

- **What**: three patches. `wipe-pipe-reads.patch`: a clipboard, primary selection or drop read is wiped
  on every way out, and its buffer grows by hand so that the allocation it leaves is wiped too.
  `wipe-unread-clipboard.patch`: a Wayland clipboard answer is wiped wherever it is dropped.
  `secure-paste-text-alone.patch`: a secure field's paste asks for the text alone.
- **Why**: a secure field wipes its own text, so a password pasted into it could outlive the field in
  these copies.
- **Measured**: on Wayland only; X11 and macOS are not measured.
- **Tests**: none in the renderer, and no check in the framework: what they change was measured once,
  by hand. The password check pastes into the field and passes with and without them.
- **In the pin** since 2026-12-26: `533db788`, `cf11e801` and `4edb758c` (tag `pin-2026-12-26v`), on
  `e3ccc6ce`.

### Text: emoji larger than small text, as the Mac draws them (T131)

- **What**: `emoji-by-text-size.patch`. `rune::text::set_emoji_by_text_size`, off by default, makes an emoji 1.25 em up to 16 pt, half a point larger for each point of text above
  that, and one em again from 24 pt. The shaper scales the glyphs of an emoji's run and moves them down,
  so that their middle stays 0.375 em above the baseline.
- **Why**: the owner chose the Mac's size at every text size. A font alone matches it at one end only
  (`docs/proposals/emoji-size.md`).
- **Unchanged**: the line, the caret, selections, underlines and highlights. They read the run's own
  measures, which stay the text's. Monospace text keeps one em.
- **With the font**: the rule starts from our emoji font at 84%. One line turns it on
  (`paint::text_look`, beside the selection's corners): an image has both or neither.
- **Tests**: the size alone, in the renderer. Behaviour `emoji-size`, with a font made as it runs.
- **Upstream**: perhaps, as it is opt-in.
- **In the pin** since 2026-12-27: `35f3c26c` on `4edb758c` (tag `pin-2026-12-27w`, its head `fe146d9d`).

### Text: emoji pictures are scaled down with a sharper filter (T131)

- **What**: `emoji-sharper-downscale.patch`. A bitmap emoji drawn below its
  picture's size is resampled with a three-lobe Lanczos filter in linear light, where it was averaged.
- **Why**: averaging turned eyes and mouths gray at text sizes. Edges now keep 100% of the contrast
  of a picture made at that size, where they kept 88 to 90%.
- **Cost**: the first drawing of each emoji, about 170 us instead of 110. Later ones do not change.
- **Tests**: the renderer's own (`raster/lanczos_tests.rs`), not run here.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-27: `3c1284a5` (tag `pin-2026-12-27w`).

### Limits on what one file may make a program hold (T1950)

- **What**: two patches. `svg-stroke-splits.patch`: a stroke splits its curves 4,096 times at most, and 64
  more for each verb of its path; past that it is not drawn. `font-limits.patch`: a collection holds 1,024
  faces at most, a font declares 64 variation axes at most, the kerning lookups its features name are
  65,536 at most before they are made unique, and a color glyph holds 16 layers above its own at once and
  asks for 256 in all, else it is not drawn.
- **Unchanged**: ordinary strokes, which need a few splits a curve. Every real font we know of is far under
  each limit; that is not measured over a large collection.
- **Tests**: `crates/backend-rune/src/renderer_limits.rs`, five.
- **Since T3027**: for the kerning lookups and the color glyph, upstream's own rules have taken ours'
  place (below). At the next move only the faces and the axes of `font-limits.patch` are carried over.
- **Upstream**: candidates.
- **In the pin** since 2026-12-27: `a2769a0f` and `f41c5a6b` (tag `pin-2026-12-27w`).

### A rule that names its sender takes that sender's signals (T1950)

- **What**: `signal-senders.patch`. On a bus, a subscription whose sender is a well-known name asks who owns
  it, follows `NameOwnerChanged`, and passes that owner's signals. Before the answer, and while nobody owns
  the name, it passes nothing. A rule that names the bus takes the bus's. The sender a rule names is checked
  here too.
- **Unchanged**: rules with a unique name or none, and connections without a bus.
- **Cost**: a subscribe with a well-known name makes two more calls. A signal that arrives while the owner is
  not known yet is dropped.
- **Tests**: `crates/backend-rune/src/renderer_signals.rs`, three, and `sender_tests` in `bus/dialogs.rs`; each
  starts a `dbus-daemon` of its own.
- **In the pin** since 2026-12-27: `065b1f0b` (tag `pin-2026-12-27w`).

### A frame pushed as a window finishes drawing is drawn (T1950)

- **What**: `surface-late-frame.patch`. After a window records what it has shown, it looks once more whether a
  native surface has a newer frame; if so the record is dropped. The repair proposed in upstream's report
  #12056.
- **Why**: a frame pushed between that look and the record was taken for shown, and stayed off the screen
  until the next push. A video that pauses there shows the older picture.
- **Tests**: `surface-late-frame.check.rs`, a program that pushes 3,000 pairs of frames and counts the second
  ones never drawn. It runs by hand on a headless `sway`, not in the framework's suite: the fault is a race in
  the window host, which no test of ours reaches. On a hosted arm64 runner (`gh-52059141691`), three runs
  each: 30, 27 and 13 lost without the patch, none with it. macOS is not tried.
- **Upstream**: reported there, with this repair.
- **In the pin** since 2026-12-27: `1100cb8e` (tag `pin-2026-12-27w`).

### A font that arrives asks for one frame (T1950)

- **What**: `font-arrival-asks-once.patch`. A runtime whose text is behind asks for a frame once for each
  change of the fonts, not at every turn of the loop. The repair proposed in upstream's report #12008.
- **Why**: a covered window commits nothing, so it asked again at every turn: one processor at full load on
  macOS until the window was uncovered.
- **Tests**: `crates/backend-rune/src/renderer_faults.rs`, which fails without it. A covered window on macOS
  itself is not tried; the test calls the runtime.
- **Upstream**: reported there, with this repair.
- **In the pin** since 2026-12-27: `fe146d9d` (tag `pin-2026-12-27w`).

### A popup can give up its grab and stay shown (T1592)

- **What**: `popup-release-grab.patch`. `PopupHost::release_grab` takes a popup, and those it is nested in, out
  of the grab stack and routes the keyboard again; their surfaces stay. Wayland only.
- **Why**: our compositor ends a finished menu's grab and goes on showing it (the chosen row's blink). The
  renderer still gave the window's keys to it for that time, and refused the grab to a popup opened next.
- **Tests**: `packages/components/test/menu_blink.py` and `shell_menus.py`.
- **Upstream**: not reported.
- **In the pin** since 2026-12-27: `f20061c2` (tag `pin-2026-12-27x`).

### Control with a letter reaches a popup and a layer surface in Command mode too (T1796)

- **What**: `control-letter-on-surfaces.patch`. Where the logo key is Command, a key with Control held is the
  letter of its keysym on a popup and a layer surface too, as a window's host has it.
- **Why**: xkb gives a control byte as such a key's text; it was dropped, and no key was delivered. The text
  field's own Control chords, and an app's, did nothing in the shell's pieces.
- **Tests**: `packages/components/test/command_key.py`, the two lines of the shell's piece.
- **Upstream**: not reported.
- **In the pin** since 2026-12-27: `f20061c2` (tag `pin-2026-12-27x`).

### The Command key's switch goes both ways (T1796)

- **What**: `command-switches.patch`. `set_command_is_logo(bool)`, at any time. A runtime that was given no
  set of keys of its own reads the platform's each time it asks, so every window, popup and layer surface
  follows. A `Mods` made before the call keeps its `cmd` until the next key event or change of the modifiers.
- **Why**: the person chooses Command or Control for the whole desktop (D257), also while apps run.
- **Unchanged**: macOS, and every program that does not make the call.
- **Tests**: none in the renderer. A trial on both processor types (windows, popups, layer surfaces, held keys).
- **Upstream**: with `command-is-logo`, which has no other user today.
- **In the pin** since 2026-12-27: `904cb592` (tag `pin-2026-12-27y`).

### A press is judged against the view as it is (T1592)

- **What**: `press-on-the-view-as-it-is.patch`. Before a button or a finger goes down, the window or layer
  surface pressed takes what is queued for it and, where its view has changed since it was built, builds and
  lays it out, drawing nothing. A window's presses come through the event loop, a layer surface's from its own
  connection (`OverlayCore::surface_input`). Keys, moves, the wheel and releases are as before.
- **Why**: a press was read against what was drawn last. In the shell, the cover a bar lays over itself while
  another surface's menu is open stayed until the bar's next frame and took the press after a choice.
- **Unchanged**: a change the program has not yet made known to the surface: that press is for what was seen.
- **Tests**: none in the renderer. `packages/components/test/shell_menus.py`, `shell-menus.at-once`.
- **Upstream**: not reported.
- **In the pin** since 2026-12-27: `9171de1b` (tag `pin-2026-12-27z`).

### A popup's fields are focused as its runtime says (T2043)

- **What**: `popup-field-focus.patch`. In a runtime that borrows its state (a popup's), the focus sync writes
  the runtime's own focus over the `focused` flag of each field, those of rows not drawn too, before it reads
  any of them.
- **Why**: a popup's element is built for its parent window and applied again as it was, so a field's flag says
  where focus was then. A stale true took focus back from where Tab or a press had moved it; a stale false left
  the focused field unable to keep it at every redraw.
- **Unchanged**: a window. In a popup, focus asked for, Tab, a press, autofocus and a modal's first focus. An
  app can no longer move a popup's focus by setting a field's flag, which the kit never does.
- **Tests**: none in the renderer. `packages/components/test/overlay_surfaces.py`, `os.surface.field`.
- **Upstream**: not reported.
- **In the pin** since 2026-12-28: `af924499` (tag `pin-2026-12-28a`).

### A press that activates its window can wait (T2210)

- **What**: `activating-press-waits.patch`, `activating-press-counts.patch`, `activating-press-order.patch` and
  `activating-press-every-button.patch`. `El::waits_on_activating_press(true)`: a mouse press that the
  renderer classifies as activating does nothing on that element or inside it. It moves no focus and no
  caret, drops no selection, arms no press or drag and draws no pressed look. It counts as the first of a run
  of quick presses, a link under it acts, and a control that holds such a text keeps its own press. On Wayland
  a press is activating when the keyboard came to the surface after it, in the order the compositor sent
  them, whatever order the program hears them in. The last patch says so of every button (T2327): it was
  kept for the left one alone, so a busy app took a right press sent with its release for an ordinary one,
  and a page got it. The order is kept for each button apart.
- **Why**: the click that brings a window forward acts in a window as on a Mac (D213), but should not move a
  caret, drop a selection or destroy something.
- **Unchanged**: every element that does not ask; touches, keys, secondary presses, hover and the wheel.
- **Tests**: none in the renderer. `packages/components/test/first_click.py`, `first-click.*`.
- **Upstream**: not reported.
- **In the pin** since 2026-12-28: `0c146d16`, under `72a15706` (tag `pin-2026-12-28b`).
  The last one since 2026-12-29: `135e97c8` (in `41ee00b6`, tag `pin-2026-12-29a`), on `04443baa`.

### A line of Korean breaks at its spaces (T2236)

- **What**: `hangul-breaks-at-spaces.patch`, in `rune-unicode`'s line breaking. A Hangul letter (a
  syllable, a jamo, a compatibility jamo) takes UAX #14's class AL, a Latin letter's, and counts as not
  East Asian where the rules ask.
- **Why**: Korean writes spaces between words. A line was broken between any two syllables, as in Chinese.
- **So**: a word stays whole with the Latin letters, digits and ASCII punctuation that touch it. A word
  wider than its line is cut as before, where the text may be cut anywhere.
- **Unchanged**: text with no Hangul, so Chinese and Japanese. A boundary between a Chinese character and a
  Hangul letter may still be a break, a particle after hanja included.
- **Tests**: none in the renderer. `packages/components/test/korean_lines.py`.
- **Upstream**: not reported.
- **In the pin** since 2026-12-28: `72a15706` (tag `pin-2026-12-28b`).

### A copy keeps the serial of a press the pointer has left (T2293)

- **What**: `copy-after-leave.patch`, in `rune-host`'s Wayland clipboard. Both writes ask with
  `latest_copy_input`: the live serial, or else the last press's or key's, which the serial tracker keeps
  past a leave for launches.
- **Why**: the tracker forgets its one "last input" when the pointer or the keyboard leaves that surface,
  or the surface goes. A copy written after that was dropped with no word. A menu carries out its Copy row
  after it has gone, so moving the pointer off the menu at once lost the copy.
- **So**: a compositor that checks the serial may refuse an old one, which is the loss there was. Ours
  does not look at it: who may copy is decided by who has the keyboard.
- **Unchanged**: popups, activation and launches; a copy with a live serial.
- **Tests**: none in the renderer. `packages/components/test/edit_menu.py`, `pointer-leaves`.
- **Upstream**: not reported.
- **In the pin** since 2026-12-28: `d4f2f2dd` (tag `pin-2026-12-28c`).

### Fingers that pan both ways go on from where an app scrolled (T1118)

- **What**: `free-pan-goes-on-after-a-jump.patch`, in `rune-runtime`'s `free_pan.rs`, with its call in
  `offset.rs`. An instant scroll that lands on the viewport a free pan holds moves the pan's start with it,
  on the axis it scrolled.
- **Why**: a free pan puts the view at where the fingers took it plus how far they have moved. An app's jump
  was drawn for one frame, and the next movement took it back. The zoom view jumps so after each pinch and
  command, to where the picture is drawn, so two fingers that went on scrolling sent the picture to a corner.
- **So**: the zoom view lines its scroller up under fingers that rest on it too (`scrolls_there` in
  `crates/backend-rune/src/zoom_view.rs`), and they meet the picture's own edges at once.
- **Unchanged**: the speed they lift with; a pan along one axis, a wheel, a smooth scroll, other viewports.
- **To take it out**: the pin goes back, and `scrolls_there` leaves a view alone while fingers hold it.
- **Tests**: none in the renderer. `crates/backend-rune/src/renderer_faults.rs` and
  `packages/components/test/zoom_jump.py`.
- **Upstream**: not reported; it has no free pan.
- **In the pin** since 2026-12-28: `f110fd92` (tag `pin-2026-12-28d`).

### A virtual grid holds the item that is named when its columns change (T2395)

- **What**: `virtual-grid-kept-item.patch`. `El::virtual_grid_kept_item(key)`: when a grid comes to have
  another number of columns, the item with this key keeps its place on screen, if it was in the viewport.
- **Why**: a grid held the first visible item, always. The keyboard's item is further down, and a narrower
  window has more lines above it, so it could leave the view in the frame of the change. The app cannot put
  that right: it hears of the new columns after they are laid out.
- **Unchanged**: a grid that names no item, or whose item is out of view; every list that is no grid.
- **To take it out**: the icon grid no longer names its item (`template.rs`), and the pin goes back.
- **Tests**: none in the renderer. In the framework: `kit-backend-rune`,
  `what_the_person_was_at_keeps_its_height_in_the_view`, and behaviour `icon-grid`.
- **Upstream**: a candidate.
- **In the pin** since 2026-12-28: `749c9af0` (in `6dc0e9b9`, tag `pin-2026-12-28e`), on `7eab98c5`.

### A cell of a virtual grid has a row and a column for a reader (T2395)

- **What**: `virtual-grid-cell-places.patch`. A `gridcell` that is an item of a virtual grid states its row
  and its column, as the grid laid it out. Boxes of the app's own between the two are looked through, as for
  a row (`virtual-row-places-in-slots.patch`).
- **Why**: no element stands for a row there, so nothing said where a cell is.
- **Unchanged**: a cell whose app says its place; a cell in a row; macOS, whose tables are read by their rows.
- **To take it out**: the pin goes back. Nothing in the framework calls it.
- **Tests**: none in the renderer. In the framework: behaviour `icon-grid` (`icon-grid.reader`).
- **Upstream**: a candidate.
- **In the pin** since 2026-12-28: `d0c59187` (in `6dc0e9b9`, tag `pin-2026-12-28e`), on `749c9af0`.

### On Linux a control says that it opens something, and whether it is open (T2427)

- **What**: `linux-says-what-opens.patch`, in `rune-a11y`'s Linux bridge. A node with a popup has
  AT-SPI's `HAS_POPUP`. One that says whether it is expanded has `EXPANDABLE`, and `EXPANDED` while it is.
- **Why**: the bridge passed on neither, so a menu's button was a button and nothing more to a screen reader,
  and a tree's row did not say that there is something inside.
- **So**: each change is told as it happens, once, as the other states are.
- **Unchanged**: a node that says neither, a leaf in a tree for example, has none of the three. macOS and
  Windows have their own ways, which the patch does not touch.
- **Tests**: none in the renderer. In the framework: behaviour `assistive` (`assistive.opens.*`), and the
  stored trees in `tests/data/a11y`, which fail without it.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-28: `7dcd3452` (in `6dc0e9b9`, tag `pin-2026-12-28e`), on `d0c59187`.

### A popup asks for its grab with the latest press, not with an older one (T1790)

- **What**: `popup-grab-older-press.patch`, in `rune-window`'s record of input serials. A press that
  a key came after on the same surface no longer counts as that surface's latest once the key is forgotten.
- **Why**: a surface's key is forgotten as the keyboard leaves it, and its last pointer press is not. So the
  bar's menu that a key opens takes the keyboard, and the next menu of the bar asked for its grab with the
  last press ever made on the bar. The compositor refused it: after one press on the bar, whenever that was,
  the arrows opened nothing.
- **So**: with nothing newer, the popup host goes on with the serial it had, the key's.
- **Unchanged**: a drag, which starts from the pointer's press all the same; launches, activation and copies;
  a press that comes after the key.
- **Tests**: one in the renderer (`an_older_press_is_not_the_latest_again_once_the_keyboard_left`). In the
  framework: behaviour `bar-walk.after-a-press`, which fails without it.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-28: `6fa58996` (in `6dc0e9b9`, tag `pin-2026-12-28e`), on `7dcd3452`.

### A layer surface says that it has the keyboard (T2430)

- **What**: `shell-surface-says-its-focus.patch`, in `rune-host`'s `overlay/draw/mod.rs`. As a layer
  surface gets or loses the keyboard, its accessibility adapter is told, as a window's is.
- **Why**: the bridge gives nothing the focus in a surface that has not said so. With a screen reader on, the
  launcher and the desktop's questions were silent as they opened and as the focus moved in them.
- **Unchanged**: windows, and a menu in a surface of its own, which said it already. Other systems have no
  layer surfaces.
- **Tests**: none in the renderer. In the framework: behaviour `launcher` (`launcher.heard.*`), which fails
  without it.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-28: `11461fd3` (in `6dc0e9b9`, tag `pin-2026-12-28e`), on `6fa58996`.

### A layer surface pastes (T2429)

- **What**: `clipboard-on-surfaces.patch`. Where the compositor has no data-control, each shown overlay holds
  the display's `wl_data_device` for the clipboard, as a window does, and lets go of it as it ends.
- **Why**: a read reaches the data device only through the channel such a hold links, and only a window took
  one. A program of layer surfaces only, as the desktop's own, was offered what was copied and never asked
  for it: nothing could be pasted into the launcher.
- **Bounds**: as a window's read: on a thread of the clipboard's own, and ended after 1.5 s where the source
  sends nothing.
- **Not covered**: a field in a popover of such a surface: `clipboard-in-popups.patch`, below.
- **Tests**: none in the renderer. In the framework: behaviour `paste-surfaces` and `launcher`
  (`launcher.paste.*`), red without it.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-28: `6dc0e9b9` (in `6dc0e9b9`, tag `pin-2026-12-28e`), on `11461fd3`.

### A layer surface that is on no screen says so (T2450)

- **What**: `layer-surface-off-screen.patch`, in `rune-host` (`platform/layer_shell`, `overlay/any_host.rs`,
  `a11y_host`) and `rune-a11y`. As the compositor says that a layer surface left its last output
  (`wl_surface.leave`), nothing in its accessibility tree is `Showing` any more, and all that was hears so
  (`StateChanged`); as it enters one, it is again. The tree stays, answers, and can be pressed.
- **Why**: the desktop's dock hides below the screen's edge by the compositor's hand, with its program drawing
  nothing for it. A screen reader was told that its items were showing all the time.
- **Unchanged**: windows, popups, other systems, and a surface that no output was named for yet. The surface keeps
  its size, its scale and its buffers, and no frame is asked for.
- **Tests**: none in the renderer. In the framework: behaviour `dock`
  (`dock.a-screen-reader-is-told-that-it-is-away`), red without it.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-28: `852aa258` (in `f69051a1`, tag `pin-2026-12-28f`), on `6dc0e9b9`.

### A field in a popup copies and pastes (T2429)

- **What**: `clipboard-in-popups.patch`. Each popup of a `PopupHost` has a clipboard of its own, served with the
  host's poll: what its runtime asks is flushed after the frames, and what was read is given to it before them.
- **Why**: a popup's runtime is its own, and nothing took its clipboard requests. In a popover of the desktop, the
  question for a network's password, Control-V put nothing in, and nothing could be copied there.
- **Tests**: none in the renderer. In the framework: behaviour `wifi-question` (`*.paste.what-an-app-copied`) and
  `paste-surfaces` (`paste.*.popover.*`), red without it.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-28: `572bdc92` (in `f69051a1`, tag `pin-2026-12-28f`), on `852aa258`.

### A surface that comes says what is live in it (T2431)

- **What**: `surface-says-what-is-live-as-it-comes.patch`, in `rune-a11y`'s Linux adapter and `rune-host`'s
  overlays. The live regions that a layer surface comes with are announced, each once, by its outermost
  element (`TreeAdapter::say_live_regions`), when it has stood for a second (`STANDS`). Until then nothing
  live in it is announced, and then all as it is by then.
- **Why**: only what was added to a tree later was announced. A surface that is shown for what it says, as
  the first notification is, came with it and was never heard. The second is for one that goes at once: its
  words would be heard after it.
- **Not again**: an overlay keeps when its content came (`OverlayCore::came`), until the app hides it. A
  surface that takes its place meanwhile, as on another display, waits only for what is left of the
  second, and says nothing after it.
- **Off the screen** by then (`layer-surface-off-screen.patch`): it does not say what it came with, then or later,
  and says what is new as always (`several.off-the-screen.only-what-is-new`).
- **Unchanged**: a window, which a client reads as it opens; a popup; and a client that starts while the
  surface stands, which is told nothing by itself.
- **macOS**: unchanged, as the code is Linux's alone. By reading, the adapter there announces no live
  region of a first tree either.
- **Tests**: `adapter_tests::what_a_surface_comes_with_is_announced_once_it_has_stood` in the renderer, never
  compiled here. `notices.heard.the-first`, `questions.heard.one-that-comes-by-itself`, `.once`,
  `.nothing-of-one-that-goes-at-once` and `.nothing-as-a-reader-comes-later`,
  `several.display.its-words-once`, `description.window-opens`.
- **Upstream**: not reported.
- **In the pin** since 2026-12-28: `f69051a1` (in `f69051a1`, tag `pin-2026-12-28f`), on `572bdc92`.

### With Control or the logo key, a layout without Latin letters is read as the American one (T1797)

- **What**: `commands-without-latin-letters.patch`, in `rune-window`'s keymap state, which windows,
  layer surfaces and popups all ask. While Control or the logo key is held and AltGr is not, a key of the
  letters, digits and marks is the American layout's in its place, if the layout in force types no more than
  one Latin letter with no modifier.
- **Why**: only a key that types a character outside ASCII was read so, and only with the primary key held. The
  Q key types ";" in Greek, "/" in Hebrew and "," in Bulgarian, so it was not Ctrl+Q; and where the logo key is
  Command, Control with a letter came as the Cyrillic or Greek one. macOS does it for Command, and GNOME's
  compositor for its own shortcuts.
- **Why at most one letter**: of the 594 layouts and variants of the system's list (2026-12-28), 227 type none, the
  Bengali, Gujarati and Punjabi ones a stray "z", and every other at least 18.
- **Unchanged**: a layout with Latin letters; what is typed without the two keys, or with AltGr; the text of a
  window's physical key event and the key's unmodified character, which nothing of ours reads. The renderer's own
  shortcut tables do: there Greek Q is Ctrl+Q and still Ctrl+; as well.
- **To take it out**: nothing in the framework names it.
- **Tests**: none in the renderer. In the framework: behaviour `place-keys`, red without it.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-28: `91a69c6a` (tag `pin-2026-12-28g`), on `f69051a1`.

### Text: a clamp with a kept tail breaks its earlier lines at words (T1603)

- **What**: `middle-tail-clamp-breaks-at-words.patch`, `clamp_middle_tail` and the string it lays
  out. A head that ends in the last line of the whole text is laid out first with no break after
  that line's start (the text's own `no_wrap_ranges`), and taken where that start stays; so the
  lines before the last are those of the whole text and the cut is on the last. It replaces the
  second start of the search that `middle-tail-clamp-last-line.patch` added. What is drawn has the
  same letters as before.
- **Why**: the longest beginning that fits can leave part of the last line on the line before,
  since a line may break after an ellipsis and at a space in the kept tail: "Rental agree…" /
  "d copy.pdf" for "Rental agreement, signed copy.pdf".
- **Where the longest beginning stays**: not even one letter of the last line fits with the kept
  tail, or the tail starts before that line (with ten wide letters, a narrow box).
- **Cost**: at most one more layout for a text cut this way, and the search from there.
- **Custom text layouts** (`clamp_middle_tail_custom`) are not changed; our backend has none.
- **Tests**: none in the renderer. Behaviour `truncate-middle`, `tm.*.words.*`.
- **Upstream**: a candidate, with the clamp patch before it.
- **In the pin** since 2026-12-28: `59caf08a` (tag `pin-2026-12-28h`), on `91a69c6a`.

### Motion: a text color moves on its element's own spring (T2346)

- **What**: `text-color-on-its-own-spring.patch`, a few lines of `commit/apply.rs`. A text color
  takes its element's spring; it runs on half that duration only where the commit asks for a color
  crossfade (`Tx::color_motion`), which nothing in kit does.
- **Why**: on one motion class the letters were 77 percent done in lightness when a box was at 42
  percent of its way (the segmented control's letters ran ahead of its pill).
- **Contrast on the way**: the segmented control is the one place in kit where a text color and what
  is behind it move together. Its ink lies between the two it rests in and its ground is the track
  or the pill, so it is never under the resting worst, 3.4 to 1 (dark, a quiet label on the pill).
- **Tests**: none in the renderer. Behaviour `color-motion`, red without it.
- **Upstream**: a candidate, as a rule to agree on.
- **In the pin** since 2026-12-28: `04443baa` (tag `pin-2026-12-28i`), on `00f47828`.

### A followed desktop setting may be a color (T1530)

- **What**: `desktop-setting-color.patch`, in `rune-host`'s `desktop_settings.rs`.
  `DesktopSetting` has one more kind, `Color`, and the value of `accent-color` (a structure of three
  doubles from 0 to 1) is handed over as it. It is read by the parser that `system_accent` has, so
  what that one refuses is not delivered.
- **Why**: `system_accent()` has the desktop's accent and its windows are drawn again when it
  changes, but a layer surface is not, and a program with no window (the painter) hears nothing.
  `desktop_setting` is the call for that, and left out every structure.
- **Unchanged**: who follows no key, or another one. `DesktopSetting` is `#[non_exhaustive]`, so no
  match on it stops compiling. The renderer matches on it nowhere but in its own accessors, which
  answer None for a color as for any other kind. Its own reading of the accent is as before.
- **What could notice**: a follower of a key whose value is a structure of three doubles in that
  range, which was told nothing and is now told a color. The one such key of the portal is this one.
- **To take it out**: `accent.rs` of the backend then hears of no change while an app runs.
- **Tests**: none in the renderer. In the framework: behaviour `accent`, red without it.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-29: `41ee00b6` (tag `pin-2026-12-29a`), on `135e97c8`.

### Text: one text asks for a pretty wrap, in either direction (T1602)

- **What**: `pretty-wrap-of-one-text.patch`. `El::wrap_pretty()`, beside `set_pretty_wrap`, which is one
  switch for all of an app's text. A text with a run from right to left kept its greedy lines; its breaks
  are now looked up in the order the text is read in.
- **Unchanged**: a text that does not ask, in an app that did not turn the switch on.
- **Memory**: the setting is in the part of a text's record that only a text with something rare has.
- **Tests**: a few in the renderer, not run by us. Behaviour `wrap-style`.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-29: `687f45ee` (in `5de192a3`, tag `pin-2026-12-29b`), on `41ee00b6`.

### Text: lines of about equal length (T1602)

- **What**: `balanced-lines.patch`. `El::wrap_balanced()` gives a wrapped text the greedy lines of the
  narrowest width that takes no more of them, each paragraph by itself. A box that takes its text's width
  is as narrow as the longest of them, also where the text has a `max_w` of its own: such a text is
  measured at that width (`balanced_room`), and not on one line that is cut to it afterwards.
- **They stand still**: that width is found exactly, not to a pixel or so as in a web engine, so it hangs
  on the text and its number of lines alone. While a box is resized the lines move only where there is one
  more or one less.
- **Left as they are**: a text of more than six lines (Chromium's limit; Firefox's is ten), one with a word
  that had to be cut to fit, one that is cut to a number of lines or to one, a monospaced or justified one.
  A text field never asks.
- **Cost**: each width tried breaks the shaped text again, nothing is shaped twice. On a hosted arm64 runner a
  text of two lines takes 13.0 us and 2.7 without, at a new width 11.3 and 1.3; one of 66 lines 91 and
  83 (x86_64: 165 and 105). The result is kept as any layout is.
- **Tests**: some in the renderer, not run by us. Ours: behaviour `wrap-style`, and
  `crates/backend-rune/src/wrap_style.rs`, 100 texts at 70 widths each.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-29: `5de192a3` (tag `pin-2026-12-29b`), on `687f45ee`.
- **After it**: `balanced-lines-debug-check.patch`, `09ea2f38` (in `692dc33d`, tag `pin-2026-12-29c`): one number
  in a check that only debug builds have. Without it they do not compile.

### Popup: the modifiers it opens with (T2541)

- **What**: `popup-modifiers-before-mapped.patch`. The popup host hands a popup's content the modifiers also while
  the popup is not yet mapped.
- **Why**: a popup is given the keyboard, and told the modifiers, before the host has it as mapped. The host
  dropped them, and the wire, which holds them as sent, sends them again only at a change. A menu that opened with
  Option held so showed no alternate.
- **What could notice**: an element's `on_physical_input` in a popup can be told the modifiers before the
  popup's first frame.
- **To take it out**: a menu opened with Option held shows its alternate at the next change of a modifier.
- **Tests**: none in the renderer. In the framework: behaviour `dock.option-held-as-the-menu-opens`.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-29: `692dc33d` (tag `pin-2026-12-29c`), on `09ea2f38`.

### Layout: an element may grow from its own size (T1677)

`El::grow` is CSS `flex: g 1 0`, so a box that wraps counts, in a row that wraps, as only as wide as its widest
child. `El::flex_basis_auto` after it gives `flex: g 1 auto`, which is what `flex-auto` asks for. No patch file;
checked by `basis_auto_tests` in `crates/backend-rune/src/paint.rs`.

- **In the pin** since 2026-12-29: `fd8ee54f` (tag `pin-2026-12-29d`), on `692dc33d`.

### Accessibility: a box that only arranges is a generic container (T2612)

- **What**: `generic-boxes.patch`. A plain box (no role given, no name, description or help, not reached by the
  keyboard, no custom actions, no native view, no clip or scroll of its own) is a `GenericContainer`, not a
  `Group`. Rows in such a box keep their places as they did in a group. It also changes what `virtual-row-places-in-slots.patch` and the web mirror take for a plain box.
- **Why**: every element of the framework has a key, and the renderer keeps a keyed box in the tree so that
  drivers find it. Readers met each as a panel.
- **What could notice**: a reader, which now passes over such a box. The tree's dump still holds it.
- **To take it out**: a screen reader says "panel" on the way into a menu or a control.
- **Tests**: none run in the renderer. In the framework: behaviour `assistive`, conformance `a11y.tree-unchanged`.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-29: `ecfb01a3` (tag `pin-2026-12-29e`), on `fd8ee54f`.

### Pictures stay after a rest (T2749)

- **What**: `shown-through-a-reused-frame.patch`. A pure scroll's frame draws the last frame's instances
  again and places no image; it now says so (`ImageAtlas::hold_shown`), and the frame's end keeps what
  was shown. The idle rest also drops the pure scroll's stamp, since it may free an image painted out
  of view (read from the source; no check shows that case).
- **Why**: the frame's end took every image's slot for unused, the rest (2 s without a frame) freed
  them, and the next such frame drew without them. In a window with something that scrolls, a pointer
  moved over bare room was enough on macOS. `RUNE_SPATIAL_NODES=0` also removed it there, at a cost to
  scrolling. A backdrop blur on screen keeps a window off the path.
- **On Linux**: seen only with the window as it ships (the CPU first), after a scroll and a move. Not
  with the GPU painter, and not from moves over bare room alone; why is not known.
- **What it costs**: the rest no longer frees images that are on the screen, which it was not meant to;
  the first scroll or move after a rest paints the window anew.
- **To take it out**: pictures vanish on macOS after a move, a rest and a move.
- **Tests**: none run in the renderer. In the framework: `rest-pictures`. On macOS it was shown by
  hand in the test VM; a check on the hosted runner passed without the repair too, and is not kept.
- **Upstream**: a candidate, not reported.
- **In the pin** since 2026-12-30: `2d3ca9f3` (tag `pin-2026-12-30a`), on `ecfb01a3`.

### Something scaled in a box that is off by a part of a pixel keeps its width (T1118)

- **What**: `proposed/scaled-in-an-offset.patch`, in `rune-runtime-paint`'s `scroll_pose.rs`. In a scroller, the
  whole-pixel delta of an offset from above moves a scaled element's drawn left and right edges. Before, those
  edges were taken anew from its box without the scale; the top and the bottom had it.
- **Why**: after a pinch the zoom view's picture was painted up to 200 points beside where the renderer said
  that it was, and in a pinch out from there it left the view. Seen on macOS, in a window, and not under Linux.
  That this place in the renderer is the cause is read from its source; the patch has never been seen to
  repair it.
- **It takes three things at once**: a scroller, something unscaled in it whose offset is no whole number of
  pixels, and something scaled below that.
- **Without it**: the zoom view puts the whole offset on the scaled element itself (`zoom_view.rs`), which is
  right with and without the patch.
- **Tests**: none shows the fault. The patch carries one for the renderer, never run. A headless one of ours
  (a scroll area, a moved box, a scaled one in it, painted by the CPU) was right without the patch on macOS
  and on Linux, so it was not kept. Before the patch goes to the pin, a test has to be red without it.
- **Upstream**: not reported.
- **Status**: proposed, against `f110fd92`; not in the pin.

### Field: a line longer than a one-line field starts at its start (T2791)

- **What**: `field-starts-when-too-long.patch`. A one-line field whose text, entered or placeholder,
  is wider than its room is aligned at its start, whatever its alignment. One aligned at its end or
  centered also fades at its end while it rests; with the keyboard it scrolls to the caret.
- **Why**: a field aligned at its end drew such a line with its start cut off, and the scroll to the
  caret, counted from the start edge, put the caret out of sight.
- **What could notice**: a field aligned at its end or centered, holding more than it has room for. A
  field that fits, one aligned at its start and plain text are unchanged.
- **To take it out**: a password typed past a settings row's field is drawn with its caret out of sight.
- **Tests**: none in the renderer.
- **Upstream**: a candidate, not reported.
- **In the pin**: `831390ff` (tag `pin-2026-12-30d`), on `7070a906`.

### A presentational scroll area: its content is told where it is drawn (T2801)

- **What**: `scroll-left-out.patch`, in `rune-runtime-a11y`. A scrolling element with role
  `none` is no node of the accessibility tree, but `enter_with_exiting` (`a11y/tree/scroll.rs`) still
  added its offset to what is in it. Only its own node takes that offset back, so the tree kept the
  content at its starting position. The offset is now added only for a scroller that is a node
  (there and in `tree/cache/incremental.rs`), and a tree with a presentational scroller does not
  take the scroll-only update, which rewrites scroller nodes alone (`tree/update/fast.rs`).
- **Why**: a tool that acts by the tree's positions acts on the wrong row.
- **What could notice**: only what is inside a scrolling element with role `none` or
  `presentation`. An app with one takes the longer update while it scrolls.
- **Tests**: none in the renderer. Ours in `crates/backend-rune/src/view.rs`
  (`scroll_with_role_none`, `nested_scrolls_tell_each_offset_once`) fail without it and pass with it.
- **Upstream**: a candidate, not reported.
- **In the pin**: `df36ae95` (tag `pin-2026-12-31a`), on `831390ff`.

### A flick lands on a snap point on its own glide (T1543)

- **What**: `snap-on-glide.patch`. `ScrollPhysics::snap_on_glide`: a flick on a scroll-snapping view keeps
  the physics' curve and speed and runs it a little longer or shorter, so that it comes to rest on the snap
  point, where the renderer otherwise pulls it there on a spring. A slow lift with more than twice its own
  distance to go still settles on the spring. `ScrollFling::without_snap`: a fling an app asks for that does
  not snap; a steady scroll with almost no deceleration is otherwise sent straight to the far end.
- **Why**: a long menu scrolls as any list does and ends on a whole row, also after the scroll of a pointer
  resting on an arrow.
- **What could notice**: nothing that asks for neither.
- **Used by**: `kit-backend-rune` (a long menu's list, `host.rs`).
- **Tests**: none in the renderer. Behaviour `long-menus`.
- **Upstream**: a candidate, not reported.
- **In the pin**: `fc660a83` (tag `pin-2026-12-31a`), on `831390ff`.

### A fling that waits for the fingers to lift (T1543)

- **What**: `fling-after-lift.patch`, two options of `Tx::fling_with`, both off unless asked for.
  `ScrollFling::after_lift`: asked while a trackpad gesture is open (began, not ended, however long the
  fingers rest), the fling waits and starts at the lift; a lift that throws the view drops it, as the glide
  is the hand's; with no gesture open, as with a mouse wheel, it starts at once. `ScrollFling::unless_held`:
  asked while a gesture is open, the fling is dropped, with a waiting one for the same key.
- **Why**: the scroll of a pointer resting on a long menu's arrow started under two fingers that held a
  scroll still.
- **What could notice**: nothing that asks for neither.
- **Used by**: `kit-backend-rune` (`host.rs`, `fling`).
- **Tests**: none in the renderer. Behaviour `long-menus`, `long.*.held-*`.
- **Upstream**: a candidate, not reported.
- **In the pin**: `c9818e7a` (tag `pin-2026-12-31a`), on `831390ff`.

### Popup: an anchored_fit box can end on a snap area (T1543)

- **What**: `anchored-fit-snap-areas.patch`. `El::anchored_fit_to_snap_areas(after)`: where `anchored_fit`
  shortens an overlay in height, it ends `after` points below a snap area inside it, the lowest the room
  takes. An overlay that is not shortened is not touched.
- **Why**: a menu under or over its trigger, and a submenu, whose list is longer than the room then opens
  ending on a whole row, whatever else is between them, in the first frame it is drawn.
- **What could notice**: nothing that does not call it.
- **Limits**: a list held by a `max_h` instead of a placement (context menu, select) or in a surface of its
  own is not covered; the framework rounds those to a whole number of rows from the top, so a separator or a
  heading can leave their end area taller as they open.
- **Used by**: `kit-backend-rune` (`overlay.rs`).
- **Tests**: none in the renderer. Behaviour `long-menus`.
- **Upstream**: a candidate, not reported.
- **In the pin**: `eace46eb` (tag `pin-2026-12-31a`), on `831390ff`.

### What a popup's own frame queued is handled at once (T2975)

- **What**: `popup-hears-what-its-frame-queued.patch`. When a popup's frame leaves something queued,
  `PopupHost` runs one more frame at once (`hear_queued`, `popup/host/content.rs`).
- **Why**: the pass that draws a frame is what tells a row under a still pointer that it is hovered,
  once a scroll has come to rest (`refresh_hover_for_build`); the telling is queued for the next
  frame. A window asks for that frame and a popup did not: a frame that changed nothing on screen got
  its frame callback only when something else was drawn, here 1.1 s later, and until then the popup
  ran nothing. In a long menu the row under the pointer stayed unlit for 1 to 2 s after the pointer
  had left an arrow, in about one try in seven on x86_64.
- **What could notice**: a popup runs one frame more when a frame of its own left input waiting; never
  more than one for each.
- **To take it out**: `long.surface.left-lit` (packages/components/test/long_menus.py) fails on x86_64.
- **Tests**: none in the renderer.
- **Upstream**: a candidate, not reported.
- **In the pin**: `9a0fbdb4` (tag `pin-2026-12-31b`), on `eace46eb`.


### Scrolling: a sideways reveal glides (T2842)

- **Status**: proposed, not in the pin.
- **What**: `proposed/sideways-reveal-glides.patch`, against `eace46eb`. A reveal asked to glide
  (`ScrollReveal::animated`) glides sideways too, cut to two views from its target as up and down
  is, and both ways take a spring of 0.3 s with no bounce in place of the 0.32 s scroll spring.
- **Why**: kit brings what a program asks for into view with movement (kit/docs/scrolling.md,
  "Bringing into view"); a strip of columns or of cells jumped, since `reveal_row` placed x at once.
- **What could notice**: `Tx::scroll_center` and its kin on a sideways viewport now glide on x.
- **Used by**: `kit-backend-rune` (`moves.rs`), which needs no change for it.
- **Tests**: none in the renderer. Behaviour `reveal-moves.strip.program`, KNOWN without it.

## drag-out-ends-with-its-element-gone.patch

- **What**: `on_drag_start` and `on_drag_end` of an OS drag are kept when the drag starts, as they
  already are when an in-app drag hands off to the system.
- **Why**: a row of a virtual list that leaves the view while it is dragged is no longer built, so
  `on_drag_end` has nowhere to go and is dropped. A program that offers files then never hears how
  the drag ended (docs/drags.md, "Which drag it was"; T2903).
- **Status**: proposed, not in the pin. Against `eace46eb`.
- **Check**: `drag-own.row-out-of-view` (packages/components/test/drag_own.py) accepts no end
  today. With the patch carried it hears `dropped`, and the check should ask for that.
  Tried built with it on Linux arm64 (2026-12-31): `dropped` was heard, and the other checks passed.

## Upstream's small repairs, picked alone (T3027)

Four of upstream's commits, each one commit on the fork with upstream's author and subject. They
have no patch file here: upstream has each of them, so a move to a newer upstream leaves them out of
the commits it replays, and this section goes then.

| On the fork | Upstream's | What it repairs | By hand |
| --- | --- | --- | --- |
| `7bcab9cd4c` | `8f1237900c` | a small repair of how fonts are read | `kern.rs`: upstream's rule replaces the same one of `font-limits.patch` |
| `9a0e988c77` | `f52f0f5369` | a small repair of how installed fonts are listed | where `font-limits.patch` had the rule, ours stays |
| `c9f4524d51` | `c38dfadb8c` | a small repair of how letters and color glyphs are drawn | ported to our older code; upstream's rule replaces the same one of `font-limits.patch`; two new test files left out |
| `a9c91521b5` | `bdd34de3cf` | a small repair of how shapes are filled | upstream's test file: only its new test |

In the pin since 2027-01-01: `a9c91521` (tag `pin-2027-01-01a`, the fork's branch `patched-2027-01-01a`).

Checked on the pin they were picked onto with our own checks of pictures, icons, text and fonts. None
of them has a check of its own here. The renderer's tests that came with them are not compiled.

## undrawn-window-tree.patch

- **What**: `Runtime::accessibility_tree` (and `accessibility_json`) gives no nodes while fewer
  boxes have been drawn than there are nodes; a client's text selection on a node past the drawn
  boxes is refused.
- **Why**: a window that has committed elements and has not drawn them yet (a new one, or a covered
  one rebuilt) has no box to read for them, and the read ended the whole app (T3066).
- **What could notice**: the tooling socket's `tree` gives `"accessibility": null` for such a window
  (upstream `dev` at `1f4754c2` still reads past the end). A screen reader's tree is unchanged: it is
  built only after a frame. Nothing on a frame's path changes.
- **Used by**: `kit-backend-rune` (`inspect.rs`), which asks again until the window is drawn.
- **Check**: `view.rs`, `undrawn_tests`, in `kit-backend-rune`: both fail without the patch, so the
  branch lands with the pin that carries it.
- **Status**: on the fork and in the pin since 2027-01-01: `d92bb6bf` (tag `pin-2027-01-01b`, the fork's branch
  `patched-2027-01-01b`). Only the accessibility tree's code differs from the pin before it, `a9c91521`.

## children-new-order-is-told.patch

- **What**: the Linux accessibility bridge (`rune-a11y/src/linux/wrapper.rs`,
  `notify_children_changes`) tells of the same children in another order. Each child that changes
  its place is removed and added at once, with the index that holds at that word. The longest run
  already in order stays, so a rotation tells of one row. The run holds the child with the focus,
  or else a chosen one. A chosen child that has to move is only added, so that no reader is told
  that it went. Above 64 moves, one addition with the index -1 has the reader ask for the list anew.
- **Why**: only children added and removed were told. A reader that keeps a list's rows kept the
  old order and the old index of each row (T3087). A fresh question was answered right.
- **Who keeps them**: Orca 50.3 runs libatspi's main loop, so libatspi keeps each object's
  children. libatspi moves a child on an addition and drops its list on an index out of range
  (`cache_process_children_changed`, at-spi2-core 2.60.8). Orca's default script answers both
  words by clearing its cache of the parent, and says nothing. Read in their sources; Orca itself
  was not run.
- **Cost**: none when the session says that no reader is there: nothing is compared (counted with
  a trial build: 0 comparisons against 200 with a reader, over eight changes). With a reader, the
  work is done only for an object whose children changed their order.
- **Not covered**: children put in another order inside a box that the tree leaves out, where the
  object that a reader sees did not change itself. A table's and a list's rows are not such a case.
  The Windows bridge tells of it; this one still does not.
- **macOS**, by reading: the bridge answers with the children as they are each time it is asked,
  and posts nothing for a new order. Whether VoiceOver keeps the old one was not tried.
- **Status**: on the fork and in the pin since 2027-01-01: `2318bb0f` (tag `pin-2027-01-01c`, the fork's branch
  `patched-2027-01-01c`). Only the accessibility tree's code differs from the pin before it, `d92bb6bf`.
- **Check**: part `row-order` (packages/components/test/row_order.py), with libatspi's cache on.
  Without the patch 32 of its checks fail; with it all 52 pass (hosted arm64 and x86_64,
  2027-01-01).

## The move to upstream's `9f9132181e` (T3121)

The patches as they stood at `pin-2027-01-01d` were carried to upstream's `dev` at `9f9132181e`
(2027-01-01), on the fork's branch `patched-2027-01-02`. The notes above name the commits of the old
base; the new commits keep their subjects.

**Changed in form:**

- The scroll patches are two commits. Upstream has a trait `ScrollPhysics` of its own, for a law an
  app or one viewport brings, so ours, the tuning of the built-in paths, is now `ScrollFeel`
  (`set_scroll_feel`, `scroll_feel`).
- A text's balanced or pretty lines are upstream's `El::text_wrap`; only the fix for pretty lines of
  right-to-left text is still ours.
- An application's name for assistive clients is upstream's `set_application_name`, which renames a
  live name; ours kept the first, so kit now calls it once.
- A soft hyphen is found into the shaper's builder; appended text that holds one is shaped whole.
- A backdrop blur behind a fading layer goes with upstream's new preparation, and a frame that has
  one does not reuse the last blurred picture.
- Upstream holds a first present in its own way too. Both holds stand side by side; joining them is
  left for later.

**Dropped, upstream having it now**, and what of ours goes red if it did not:

| Patch | What of ours notices |
| --- | --- |
| popup painted on the CPU without a GPU | behaviour `overlay-surfaces` (`os.surface.*`) |
| gradient segment quads | behaviour `gpu-pictures.gradients` holds the pixels; nothing holds the cost |
| see-through window opens on the CPU painter (all but `CpuFirst::Only`, still ours) | behaviour `see-through-start` |
| press under a text area's last line | behaviour `text-foot` |
| popups from a layer surface | nothing until the bar opens its menus so: open |
| emoji of Unicode 18.0 | behaviour `new-emoji` |
| application name on Linux | behaviour `description.window-name`, `assistive` |
| Control-Tab on macOS | `os.mac.control-tab` |
| native popups read on macOS | `os.mac.reader.menu` |
| failed Wayland connection ends the loop | behaviour `compositor-gone`, case `starting` |
| font limits (upstream's allow 256 axes, ours 64) | unit tests `renderer_limits` |
| signals from a rule's sender only | unit tests `renderer_signals` |
| a surface's late frame | by hand, `surface-late-frame.check.rs` |
| a new font asks for one frame | unit test `renderer_faults` |
| clipboard in popups | behaviour `wifi-question`, `paste-surfaces` |
| balanced lines, and their debug check | behaviour `wrap-style`, unit test `wrap_style` |
| a frame that paints nothing keeps what is shown | behaviour `rest-pictures` |
| four picks of upstream's small repairs (T3027) | they are in the base; unit tests `renderer_limits` |

**New with this move:**

- What a live value moves lands, also in the middle of a glide: upstream sends it on along its spring
  (its 1c1ee6badf, for a markdown table resized under the pointer), which left a slider's fill some
  60 ms behind its knob after a press during a glide. Kept for what is held centred
  (`self_center_clamped`). Behaviour `follow-slider.press-mid-glide`.
- The labels of a keyboard layout's keys are kept only when asked for (`keep_key_labels`): upstream
  keeps them for the labels of a physical key's shortcut, which kit does not show.
- No dithering (upstream turns it on): translucent fills, soft shadows and gradients are painted
  without noise, as before. Pictures: `checks.slider`, `shadows.elevation.dark-window.xs.outline`.
- A navigation key shows the keyboard's ring at once again, although a handler keeps focus where it
  is. Upstream now waits until focus moves or a control steps or opens, so a list or a sidebar that
  moves its own selection from an `on_key` never showed one. A popover opened by such a key still
  learns that a key brought it. Behaviour `row-menu-sidebar` (`keys`, `ring`, `accent`),
  `menu-ring.surface`.
- The inspect socket answers an action whose frame was dropped as unchanged (upstream drops such a
  frame on macOS): the reply says `unchanged`, not `presented`. Its off-screen fallback no longer
  voids a presented frame that still shows the scene. Behaviour `view-size` on macOS.
- A scroll chrome driver is asked in each frame (`ScrollChromeDriver::poll_frame`): upstream removed
  the call kit's zoomed views kept their bars with. Behaviour `zoom-pages`, `zoom-pixels`,
  `zoom-jump`. Without it kit does not build (`zoom_view.rs`).
- A popup's scale is read from its layer surface again at each open, as our dropped patch had it;
  upstream reads it when the host is bound. It is part of "a fitted popup is measured at the
  overlay's current scale".
- A surface's frame pushed as the window settles: upstream looks once more only where its first look
  found nothing; ours looks in both cases. Measured with `surface-late-frame.check.rs` on a hosted
  arm64 runner, second frames lost of 3,000 a run: level with the old pin (this base with ours: 9, 2,
  2, 2, 2, 2; the old pin: 10, 3, 3 and 8, 1, 2, 2, 2, 2); upstream alone is weakly worse, 3 runs
  (16, 4, 4). Neither pin reaches none, as both did when the patch was made.
- The stroke's limit on its splits (`svg-stroke-splits.patch`) is taken back: upstream bounds a
  stroke's steps itself (131,072). It would come back if a drawing were found that stays within
  upstream's steps and still holds the window or grows memory without end.
- A collection of fonts with more than 1,024 faces is cut to that number, not refused (upstream's
  limit); a stroke of an enormous curve is bounded by upstream's own limit on its steps too.
- Balanced lines are upstream's (`El::text_wrap(TextWrap::Balance)`), with one patch of ours: a text
  with a `max_w` of its own is as wide as its longest line (behaviour `wrap-style.balanced.box-around`
  and `.tooltip`). Accepted as upstream has them: a text with a word cut inside is balanced too, and a
  text may break at another word than before, and its lines may move as its box is resized (the
  renderer's search ends within half a pixel of the narrowest width).

## nvidia-second-swapchain-waits.patch

- **What**: on Linux with NVIDIA's own Vulkan driver, a layer surface that would make a device's
  second swapchain waits until the device is 600 ms old (`rune-host/src/render/swapchain_settle.rs`,
  `overlay/layer_configure.rs`). It is committed at once with its size and exclusive zone; only its
  swapchain and first picture wait, for a deadline of the event loop. Windows and popups do not
  wait. `RUNE_SWAPCHAIN_SETTLE=1` sets the rule on any driver, for checks.
- **Why**: a second swapchain made within about 500 ms of the device's making, while the first
  lives, left the driver's `[vkps] Update` thread waking every 7 ms for as long as the device
  lived: about 139 wake-ups a second of the desktop's program at rest (T3081). Seen with driver
  620 on an RTX 5080: quiet from 500 ms, not at 450 ms.
- **Cost**: on NVIDIA only, the desktop's second surface and those after it show about 600 ms after
  the device is made, not about 150 ms. On other drivers, nothing waits.
- **Not covered**: a window or a popup made while the device is younger than 600 ms.
- **Status**: on the fork's branch `kit/t3081-nvidia-wait`.

## drag-list-over-the-bound.patch

- **What**: on Wayland, a drag whose `text/uri-list` is over the bound (1 MiB, `MAX_URI_LIST_BYTES`)
  is refused as it comes over, as one with nothing to take, and a drop of it ends with nothing read
  (`rune-host/src/platform/wayland/drop/machine.rs`). An empty or unreadable list is as before.
- **Why**: the list counted as empty and the text offered beside the files was taken in its place, so
  a window that takes text lit up and was given every path as text (T3172).
- **Cost**: none.
- **Not covered**: X11, which reads no text from a drag. The test beside the code is not run: the
  renderer's suite is never compiled.
- **Status**: on the fork and in the pin since 2027-01-01: `d28a03dd` (tag `pin-2027-01-01e`, the
  fork's branch `kit-t3172-too-many`).
- **Check**: part `drag-out` (packages/components/test/drag_out.py, `too_many`).

## wheel-declined-but-heard.patch

- **What**: `Tx::scroll_wheel_and_listen(event)`, for an `on_wheel` handler that has not yet judged
  whether a stroke is its own: the delta scrolls as if the handler had declined it, the renderer
  picks the target by its own rules, and the handler hears the next delta too
  (`rune-runtime/src/runtime/input/gesture/wheel.rs`). On this base a modal still keeps a delta
  from what is outside it.
- **Why**: kit's back swipe judges a stroke after 4 points (T973), and the list under it must scroll
  meanwhile as a list under nothing does.
- **Cost**: nothing for a handler that makes no such call. Where the scrolling already locked an
  axis for a listening handler, a decline gives it the rest of the stroke on that axis, and no other
  handler is asked.
- **Not covered**: a touch screen's two-finger pan, which drops the call. The tests beside the code
  are not run: the renderer's suite is never compiled.
- **Status**: on the fork and in the pin since 2027-01-02: `65b29115` (tag `pin-2027-01-02g`).
- **Check**: kit's `swipe_replay` tests, which come with the back swipe (T973).

