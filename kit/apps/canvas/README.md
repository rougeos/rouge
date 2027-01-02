# The canvas

The app in which components and prototypes are shown with fake data and hot reload, and reviewed
(specs/13-app-framework.md, section 8.1). Agents use the same entries headless: `kit-canvas
snapshot` renders each one to images in light and dark.

- `src/`: the canvas window (sidebar, stage, controls, snapshot mode).
- `entries/`: the canvas's own entries: the design tokens, type, motion, the demo's pieces and the fake data helpers.
- `dev/`: the commands that show the canvas in the Linux VM from the Mac.
- `../../packages/canvas`: what entry files import, and the `kit-canvas` command.

## Open it (on the Mac)

```sh
kit/apps/canvas/dev/open                    # shows every entry under kit/ and apps/
kit/apps/canvas/dev/open ~/code/my-app/src  # or the entries under these folders (kit/ is still copied)
kit/apps/canvas/dev/stop                    # stops the canvas, and the VM if `open` started it
```

`open` uses the UTM VM of `desktop/dev/gpu-vm/` (create it once with the scripts there). It:

1. starts the VM if it is not running, and puts the UTM window back to its last size (or fills the main display);
2. copies the workspace (the repository's `package.json` and lock, `kit/` and `apps/`) and the folders you name onto the guest's own disk, under `~/rouge` (the shared folder is about 100 times slower);
3. builds what is stale there (`yarn install` when the lock file changed, the fonts, the native module);
4. starts sway on the VM's display with the canvas full screen, natural scrolling, and the display following the UTM window (below);
5. keeps copying every file you save on the Mac into the guest (`dev/sync-watch.mjs`, one SSH connection), so the canvas reloads it.

Not run since the workspace moved to the repository's root (T244, 2026-12-22): the guest's copy
moved from `~/kit/src` to `~/rouge/kit`, which `open` does once by itself, keeping the build
(`dev/lib.sh`, `guest_move_old_copy`; it refuses, touching nothing, when both folders exist).

The first run builds the native module, which takes about 6 minutes. After that `open` takes 3 to 90 s, depending on what changed. Use the canvas in the UTM window: the pointer and keyboard go to it.

Options:

- `--painter cpu|gpu|gl|auto` (default `gl` since 2026-12-18): see "Rendering in the VM" and [docs/linux-vm.md](../../docs/linux-vm.md).
- `--scale N`: the display scale; by default 2 when the VM is in UTM's Retina mode (as `create` makes it), otherwise 2 on an output 2400 pixels wide or more, otherwise 1.
- `--no-natural-scroll`: scroll the traditional way (natural scrolling is on by default).

### The display: Retina, and following the window

The VM is in UTM's Retina mode (`desktop/dev/gpu-vm/retina`): one guest pixel per Mac pixel, so with the scale at 2 the canvas is drawn at the Mac's density. The guest's display follows the UTM window: resize it or make it full screen, and the mode changes to the window's size in pixels (on the 5K display, full screen is 5120×2880).

How: UTM sends the window's size through the SPICE agent channel, QEMU hands it to the virtio-gpu device, and the kernel makes it the connector's preferred mode. Two things in the guest are needed, and `guest-canvas.sh` sets both up:

- The agent channel opens only while a session agent is connected to `spice-vdagentd`. There is no login session (sway runs under seatd), so the daemon runs without session checks (`-X`, in `/etc/sysconfig/spice-vdagentd`), and `guest-display.py` is the session agent. While it is connected, the pointer reaches the guest through the agent's virtual tablet (`spice vdagent tablet`) instead of QEMU's USB tablet; the script reports the display's real pixel size so that tablet maps the pointer correctly.
- sway does not change the mode by itself (wlroots keeps the mode list it read at start), so `guest-display.py` sets the requested size as a custom mode. Its log is `~/.kit-canvas/display.log`.

UTM shrinks its window to the guest's first mode (1280×800, so 640×400 points) when the VM boots; `stop` keeps the window's bounds and `open` puts them back.

### Scrolling and the trackpad in the VM

What reaches the guest from the Mac's trackpad, from UTM's source (5.0.9) and measured in the guest:

- **Vertical scrolling only, as wheel clicks.** UTM turns each scroll event's coarse `deltaY` into whole wheel clicks (a fraction is carried to the next event); libinput reports each as one 15-point wheel step (`v120` 120). There are no pixel-precise deltas, so a slow two-finger scroll moves in steps.
- **No horizontal scrolling.** UTM sends only `deltaY`; none of the guest's pointer devices has a horizontal wheel.
- **Momentum arrives as more clicks.** UTM does not filter macOS's momentum-phase events, so the coasting after the fingers lift reaches the guest as further clicks; the guest cannot tell them from the fingers.
- **The direction.** macOS hands UTM deltas already in the natural direction, and UTM maps a negative delta to wheel-up, so with the Mac's natural scrolling on, a swipe up arrives as wheel-up and the guest, scrolling the traditional way, moves the content the opposite way to the Mac. Natural scrolling in sway (on by default here) makes it match the Mac. UTM's own "Invert scrolling" setting would do the same, but for every VM.
- **No pinch, rotate or swipe.** UTM's display view handles no magnify gesture and the guest has no touchpad device, so a pinch sends nothing. Zoom with Control and the wheel (Control and two fingers on the trackpad) instead.

### Colours in the VM

The canvas's colours are right in the guest: `grim` there reads the token values exactly (accent `#f0b100`, surface-2 `#fafafa`, dark surface-1 `#121212`). UTM's `capture screen` (the gpu-vm `screenshot` script) applies the sRGB transfer a second time: `#121212` comes out `#4b4b4b`, `#999999` comes out `#cbcbcb`, the accent `#f8d900`. So dark screens look washed out and the yellow lemon in those captures. Use `grim` in the guest for any colour check. Whether UTM's window shows the same shift on screen was not checked (nothing but the VM's display may be captured on the Mac); if the owner sees the lemon yellow in the window too, it is in UTM's display path, not ours.

Logs:

- On the Mac: `build/canvas/sync.log`, which lists each file copied and how long after the save.
- In the guest: `~/.kit-canvas/canvas.log`.

### Rendering in the VM

Since 2026-12-18 the canvas uses the renderer's OpenGL painter by default, the only one fast enough there on every page; it draws blurred materials without their blur. The numbers for each painter are in [docs/linux-vm.md](../../docs/linux-vm.md). sway composites and presents on the GPU (virgl, GLES). The GPU paths, as of 2026-12-15:

- **OpenGL through virgl (`--painter gl`) works.** It drew correctly and held 60 fps on the spinner and 59 to 60 fps scrolling at 5120×2740, across output mode changes and with its window hidden, in every run. The panic seen earlier ("Could not lock adapter context", wgpu-hal giving up after 6 s waiting for the EGL context) did not happen again; its cause is not known. A likely one is the VM stalling while the Mac's display sleeps (gpu-vm README), which holds the context past the timeout.
- **Vulkan through Venus (`--painter gpu`) works with a renderer patch** not yet on our fork (`kit/patches/rune/proposed/`). Without it, the device is lost at the first frame: MoltenVK's bounds checks, which wgpu turns on through robustBufferAccess, produce Metal that does not compile for a struct read, the pipeline is missing on the host, and binding it kills the host context. With the patch and `WGPU_VK_NO_ROBUST_BUFFER_ACCESS` (which `--painter gpu` sets), it draws correctly with exact colours: spinner 60 fps, scrolling 59.5 fps on an 800×600 stage and 46 fps on the free stage at 5120×2740, at about 5 % of a core (the CPU painter needs about 31 % for 58 fps). The Vulkan validation layers still report invalid SPIR-V from naga (`VUID-StandaloneSpirv-None-10684`, layout decorations on function variables), harmless here.

Neither GPU path is faster than the CPU painter in this VM for the canvas's content: each frame costs a round trip to the host, and presentation is capped near 60 fps. They use far less CPU.

Measured at 1280×800, scale 1 (before the Retina mode):

- An entry animated by the renderer (Foundations/Motion/Loops, a spinner) runs at 60 frames per second.
- The other Foundations/Motion entries (durations and curves, springs, a popup in and out, a panel's size under Layout) play by themselves: a timer in the entry changes its state, and the classes decide what moves, as in an app (`docs/protocol.md`, "Motion"). Replay (or Space) starts again from rest; Pause holds still. A reload of an entry file lands at once and does not replay entrances.
- Lists are not animated for now: rows added, removed or moved land in one frame (the owner, 2026-12-16). The rows that Layout showed entering, leaving and moving return with the design of list motion (T045).
- From a save on the Mac to the change in the canvas, for an edit to an entry file: 60 to 150 ms. This was read from the canvas's tree in the guest; the two clocks agree within about 20 ms.
- The copy to the guest takes 20 to 80 ms of that.

Measured in Retina mode, scale 2 (frames counted through the inspect interface; scrolling driven by a virtual wheel in the guest, 40 points every 8 ms):

| | 2560×1440 pixels | 5120×2740 pixels (the 5K display's visible area) |
| --- | --- | --- |
| Spinner (Foundations/Motion/Loops) | 60 fps | 60 fps |
| Scrolling the 10,000 rows, 800×600 stage | 60 fps | 84 frames per second counted (not capped at the display's 60) |
| Scrolling the 10,000 rows, free stage | | 58 to 60 fps, the renderer at about 31 % of one core |

The CPU painter repaints only what changed, so these are not full-screen repaints; a change that repaints the whole window (switching light and dark) was not timed.

### Using the canvas

- **Sidebar:** the entries by group, with a filter field (it matches a group, a title or an entry's keywords). ↑ and ↓ move through the entries shown. Hidden entries (fixtures for checks) are listed only while **Show hidden**, at the sidebar's foot, is on; it shows when there are any.
- **Toolbar:** the selected entry's title, group, file, stage size and zoom.
- **D:** switches between light and dark.

Stage controls:

- appearance (light or dark);
- stage size: the entry's own, free (fills the stage), content (the entry's own size, centred across the stage; one larger than the stage is panned like a sized one), popup 320×240, phone 390×780, 800×600, 1280×800 or 1920×1080;
- background: the entry's own, the window surface, the sunken surface, a checker for translucent things, or an image stand-in for frosted surfaces;
- scale: 50, 100, 150, 200 or 400%, and the current zoom in the control's label.

Zoom: Control with the wheel (on a trackpad, Control and two fingers) or a pinch zooms the stage about the pointer, smoothly for wheel steps; `+` (or `=`) and `-` zoom in and out by 25 % about the stage's centre, `0` returns to 100 %, with or without Control. The zoom runs from 25 % to 800 %. A free entry, zoomed, gets the stage's size and is magnified like a sized one, and the stage scrolls over it. Pinches come through the framework's `zoom` event (`onZoom`), which also carries Control with the wheel; there is no pinch in the VM (above). A pinch is drawn at most a step a frame (what comes meanwhile is added up), and no zoom draws the entry anew: its page is laid out and magnified as it is, so a zoom stops when the fingers do however long the entry takes to draw (T3229).

The selection and the controls are kept across restarts and reloads. They are stored in `~/.local/state/kit-canvas/<hash of the folders>.json`, or in the file `KIT_CANVAS_STATE` names.

An entry that throws shows its error and stack in the stage. The other entries and the canvas keep working. A file that fails to load is listed in the sidebar with its error. Fixing either recovers through hot reload.

An error of the canvas itself, which no part of it catches, would take the whole window down. In dev mode the renderer mounts the app again once, and if it throws again shows the error in the window until the next save ([docs/threads.md](../../docs/threads.md), "An error that nothing catches, in dev mode"; T823). The same holds for every app run in dev mode.

Hot reload is the framework's own:

- An edit to a component, an entry file or a shared file is shown in place, and the stage's state is kept (for example, rows added to an entry's fake database stay).
- New and deleted entry files appear and disappear without a restart.
- An edit that no module accepts (one of the canvas's own `.ts` modules, the renderer, or a landing that changes many files at once) reloads the program: the canvas is mounted again from nothing, with its selection and settings, and the log says `{"event":"program-reload"}` then `{"event":"remount"}` ([docs/threads.md](../../docs/threads.md), "A program reload in dev mode"). `test/reload.py` (part `canvas-reload` of the components' behaviour suite) puts the canvas through each kind of reload (T278).

## Write an entry

Put a `*.canvas.tsx` file next to the code it shows. Each named export made with `entry` is one entry:

```tsx
// src/Button.canvas.tsx
import { entry, variants } from "@rouge-kit/canvas";
import { Button } from "./Button";

export const States = entry("Button", () =>
  variants(
    { Plain: { variant: "plain" }, Primary: { variant: "primary" } },   // rows
    { Rest: {}, Disabled: { disabled: true } },                         // columns (optional)
    (row, col) => <Button label="Save" {...row} {...col} />,
  ),
  { group: "Components/Button", size: [480, 240] },
);
```

`entry(title, render, settings?)`. The settings are all optional:

| Setting | Meaning | Default |
| --- | --- | --- |
| `group` | Where the entry sits in the sidebar, for example `Components/Button` (see "Where an entry goes") | the file's name |
| `size` | The preferred stage size: `[w, h]`, or `"free"`, `"content"`, `"popup"`, `"phone"`, `"800x600"`, `"1280x800"`, `"1920x1080"` | `"free"` |
| `background` | `"window"`, `"sunken"`, `"checker"` or `"image"` | `"window"` |
| `padding` | Space around the entry inside the frame | 24, or 0 from 800 wide |
| `center` | Centre the entry in the frame | on for free and popup |
| `db` | A fixture: a SQL string or a function `(db) => void`; gives the entry a throwaway in-memory SQLite database | none |
| `now` | The fixed "now" the entry reads through `useNow()` | `2026-01-15T09:30:00Z` |
| `moving` | What moves on purpose while the entry is otherwise still (ids, or `true`): the first-frame check leaves it out | nothing |
| `hidden` | A fixture that a check opens, not a page: left out of the sidebar and its filter unless **Show hidden** (at the sidebar's foot) is on. The control API lists and opens it, and `snapshot` draws it | off |
| `keywords` | Other words the sidebar's filter finds the entry by, besides its group and title: `["dropdown"]` on the menus and selects (T337) | none |

Entries keep the order in which they are declared. Groups are sorted by where they first appear.
The top-level groups are the exception: they always come in the order below (`TOP_GROUPS` in
`src/entries.ts`), and a group outside them comes last. Foundations' groups come in the order
the table gives them, from type to motion (`SUBGROUPS`), so that a first start opens on a page
that holds still.

#### Where an entry goes

An entry goes in the first top-level group that fits, as `Group/Subgroup`:

| Group | What goes there | For example |
| --- | --- | --- |
| `Foundations` | Tokens and primitives that more than one component uses: type, color, layout and the control sizes, corners, shadows, focus, icons, motion | `Foundations/Icons` |
| `Components` | One subgroup per component, named after it | `Components/Text input` |
| `Code examples` | The pages that show a component's code beside what it draws | |
| `Patterns` | Components put together the way apps put them: a toolbar, windows on a desktop | `Patterns/Toolbar` |
| `Prototypes` | Whole apps and screens | `Prototypes/Files` |
| `Apps` | Our apps made with `kit-react create` (`kit/docs/making-an-app.md`), one subgroup per app, named after it; the template app's is `Apps/Template` | `Apps/Template` |
| `Lab` | Measurements, trials, and the fixtures that checks open (those are `hidden`) | `Lab/Fixtures` |

Titles are in sentence case. An entry that sets choices side by side for the owner to pick from
ends in "(compare)", and only while that question is open: once it is answered, the entry
becomes the answer or goes. An entry's pictures are named after its group and title, so a check
that reads them changes with them.

The variants grid has two forms:

- `variants(rows, columns?, render, { columnWidth, labelWidth, gap }?)`;
- the same as a component, `<Variants rows columns render />`.

Rows and columns are objects whose keys become the labels.

Style entries as in an app, with Tiwi components (`kit/docs/component-style.md`); the classes are compiled at build time (`packages/style`).

An entry is a preview, so its fields do not take the focus at start. A field that asks for it
(`shouldAutoFocus`) does not take it in the canvas, because the stage ignores focus at start
(`ignoresAutoFocus`, T353). The canvas keeps its keys: D, and the arrows through the entries. A
check that needs a field's focused state presses the field, or focuses it through the inspect.

### Fake data

| Helper | What it gives |
| --- | --- |
| `settings.db` + `useLiveQuery` | A new SQLite database per entry, filled from the fixture, which `@rouge-kit/live-query` uses as in a real app. It is made in the same pass as the switch to the entry, so the entry's first frame is its content (D70; `--only fixture-switch` in the conformance suite checks it frame by frame): a slow fixture slows the switch instead of showing a placeholder |
| `useFakeDb()` | That database, to change it from the entry (`db.run(sql, params, tables)`); live queries follow |
| `useNow()`, `later(now, { days, hours, minutes, seconds })`, `toDate(x)` | Fake time: a fixed now, and times relative to it |
| `useFakeRequest(value, { delay, fail })` | `{ status: "loading" \| "done" \| "error", data, error, retry }`. A `delay` of `Infinity` never settles; `fail: "message"` fails |
| `fakeRequest(value, opts)` | The same as a promise |
| `useTicker(ms)` | A counter that goes up every `ms`, to drive live updates (frozen at 0 in snapshots) |
| `isSnapshot()` | Whether the entry is being rendered by `kit-canvas snapshot` |
| `<Fakes fakes={[fake(useX, …)]}>`, `realOf(useX)` (from `@rouge-kit/react`) | An app's controller hooks replaced by fakes for what it wraps, every component kept as it is: a whole screen in a state its data cannot reach (an operation in flight, a failure, an extreme). How controllers are written and faked: [docs/app-structure.md](../../docs/app-structure.md) |

In snapshots, fake requests with a finite delay settle at once, so they show their "done" or "error" state.

## The control API (for agents)

To look at one part of an entry, measure it and try changes, agents use a headless canvas that
stays up with hot reload (`kit-canvas start`) and the commands `shot`, `measure`, `try`, `source`
and others: [AGENTS.md](AGENTS.md) is the guide, [the protocol](../../docs/canvas-control.md) the
detail. `tests/conformance/run.sh --only canvas-control` checks it.

## Snapshots (headless, for agents)

On Linux (the build machine), with sway installed and the native module built:

```sh
node packages/canvas/node/cli.mjs snapshot apps/canvas --out tests/results/canvas
node packages/canvas/node/cli.mjs snapshot ~/code/my-app/src --out /tmp/shots --only "Components/Button*,dialog"
node packages/canvas/node/cli.mjs snapshot ../desktop/apps/lock --out /tmp/shots --locale de,ko   # in other languages
node packages/canvas/node/cli.mjs list apps/canvas     # the entry files found
```

A package with `"isListedInCanvas": false` in its `kit` block stays out of a search from a folder above it (the default list, `list`, a snapshot of `apps/`). Name its own folder to see its entries; a task's focused preview finds them by title.

`snapshot` works like this:

- It bundles the canvas with the entry files, starts a headless sway of its own (nothing is shown on any screen), and drives the canvas through the inspect interface.
- It writes `<group>--<title>.light.png` and `.dark.png` for each entry, at the entry's preferred size (800×600 for free entries), plus `index.json` (entries, errors, times) and `index.html` (a contact sheet).
- An entry that draws pictures of its own (`renderPicture`) is pictured once it has them (T2523).
- It exits 1 when an entry throws, when a picture it draws itself fails or is not there after 10 s, or when a file fails to load.

`--only` takes a comma-separated list of case-insensitive patterns, with `*` as a wildcard. They are matched against `group/title` or the entry's id (`file#Export`).

Options:

- `--scale 2`: draws at twice the pixel density.
- `--keep`: keeps the bundle and the log.
- `--locale de,en-GB,zh-CN`: draws every entry once in each language, as a session in that language would show it: our own texts in it, and dates, numbers and the clock in its formats (`KIT_LANG` and `LC_ALL`; a time zone is still `TZ`). Each picture is named with its language (`<group>--<title>.de.light.png`), and `index.json` has the language of each result and, under `locales`, the packages shown that have no translations in it and so are drawn in English. A language with no catalog at all ends the run with an error that names it. `pseudo-long` works too. Text an entry writes itself stays as it is. Without the option the environment decides, as before.

- `--now 2027-01-02T10:12Z`: the time of the whole run (also in `index.json`). `useNow()` gives it in place of each entry's `now` setting. An entry that fixes a time of its own takes it only where it asks, with `runNow(own)`: the lock screen's and the menu bar's clocks do. Other fixed times in an entry's data stay. The time is shown in the machine's time zone (`TZ`).

Timing (measured 2026-12-15, when the canvas had 18 entries of its own): 8 s in all. An entry takes 25 to 160 ms for both images. An entry that never stops moving costs 6 s, because it waits for idle and then gives up.

Tests:

- `tools/yarn run test:canvas` runs the unit tests: entry discovery and the fake data helpers.
- `tests/conformance/run.sh --only canvas` runs the snapshot over these entries (none may fail), and over a fixture that throws (it must fail).
- `apps/canvas/test/worker.sh` (Linux, the build machine): the canvas keeps answering through a hot update of the stage and switches between entries with fixture databases, and a built app whose worker ends or is stuck says so in its log and is drawn busy (docs/threads.md, "Busy state"). `restart.sh` and `switches.sh` beside it check the kept state and the switch recorder.
- `apps/canvas/test/display-scale.mjs` (in the picture suite, `packages/components/test/snapshots.sh`): in a snapshot at scale 2 of the "Lab/Display scale" entries, every picture is drawn on whole device pixels at half its pixel size in points, and its region equals the picture byte for byte, light and dark (T289). The pictures are made by `tests/tools/display-scale-pictures.mjs` from the entries' hidden fixtures.
- `apps/canvas/test/small-blurs.mjs` (in the picture suite too): in a snapshot of "Small blurs, at rest", text blurred by 0.1, 0.25 and 0.5 points is sharper than text blurred by 1 point and no sharper than text without a blur, at scale 1 and 2, light and dark (T1791).
- `apps/canvas/test/pan.py` (part `canvas-pan` of the components' behaviour suite): on a code example page in a window of 1567 by 935 points, two fingers move the page from over a margin, the live result and a code view, both ways; a long line scrolls inside its code view, and a swipe toward a code view's start while it is at its start moves the page; the whole page can be reached (T159).
- `apps/canvas/test/zoom.py` (part `canvas-zoom` of the same suite): a page of each kind (a fixed size, sized to its content, filling the stage), zoomed to 200% and 400% with the toolbar's buttons, scrolls until each of its four edges is in the stage; Control with the wheel keeps the point under the pointer; a swipe during or right after a zoom is not undone (T674).
- `apps/canvas/test/pinch_zoom.py` (part `canvas-pinch`, under our compositor): a pinch of more steps than can be drawn ends at its own scale, with at most three commits after the last step and the entry not drawn anew; `--measure` prints figures for a page with pictures and a plain one (T3229).

## On the Mac, natively (pure renderer mode)

The second way to open the canvas. It renders on the Mac's GPU at Retina scale and gets the trackpad's own scrolling and pinch events, which the VM cannot pass through.

```sh
kit/apps/canvas/dev/open-mac                   # every entry under kit/, in an ordinary macOS window
kit/apps/canvas/dev/open-mac path/to/src       # or the entries under these folders
kit/apps/canvas/dev/stop-mac
kit/apps/canvas/dev/snapshot-mac [options]     # kit-canvas snapshot, headless, scale 2 by default
```

`snapshot-mac` never compiles the native module unasked (T2014). It takes one that is kept and was made from the same inputs; where there is none, it names the files that differ and ends, and `snapshot-mac --build` compiles one (minutes, and gigabytes). Of `kit/design/theme.css` only the values the core reads are inputs (`dev/addon-inputs`, `THEME_READS`), so a change of any other value is drawn with a kept module.

`open-mac` builds what is stale (`dev/build-mac`), then starts the canvas in dev mode on this checkout, with no copying. Saves reload directly.

- **Options:**
  - `--painter gpu|cpu|auto`: Metal by default.
  - `--scale auto`: the display's own scale. The renderer has no scale override for a live window on macOS, so other values are refused; snapshots take `--scale N`.
  - `--background`: opens without taking focus.
- **Where things go:** everything it downloads or builds goes under the main checkout's `build/` (`dev/mac-env.sh`). That covers the Rust toolchain, Cargo's home, the target directory, Yarn's cache, temporary files and the renderer's pipeline cache. Builds use 4 jobs.
- **Timing:** the first build takes about 8 minutes, and a later `open-mac` about 2 s.
- **Log:** `build/kit-mac/canvas.log`.
- **Inspect socket:** `build/kit-mac/run/inspect.sock`.
- **From a git worktree** other than the main checkout, the scripts share the toolchain and cargo's target folder but use a native module, run folder, state folder and log of their own, named after the worktree (the main checkout's module is in `addon-main/`; a worktree's in `addon-<name>/`, `run-<name>/`, `state-<name>/`, `canvas-<name>.log`), so a build or a canvas started from a worktree never replaces or stops the one the main checkout has open. The native module is always moved into place, never written over, so a rebuild does not kill a canvas that has the old one loaded.

**What "pure renderer mode" means.** Everything inside the window is drawn by our renderer, as on Linux. The platform supplies only the window, the Metal surface, raw input, the clipboard and the input-method bridge. There are no native views, controls, scroll views or system menus in the window. Each part that macOS would otherwise substitute is set to ours (`PlatformBehaviour` in `crates/core/src/backend.rs`, mapped in `crates/backend-rune/src/platform.rs`):

- **Scrolling:** ours, as on Linux: the glide and the elastic edges are computed from the raw finger deltas with a native Mac list's physics (`kit/docs/backend.md`, "Scrolling physics"). macOS's momentum events are ignored. A mouse-wheel line is AppKit's, 10 points at once.
- **Text:** Inter and Commit Mono from `kit/fonts/`. They are rasterised by the renderer's own rasteriser with the weights it uses on Linux, never CoreText. `KIT_PLATFORM_TEXT=platform` gives the renderer's reproduction of CoreText's smoothing.
- **Menus:** a menu the renderer would open by itself, such as a text field's context menu, is dismissed, as on Linux.
- **Light and dark:** the canvas's own control (D). The system setting is only the initial value.

**What the preview does not tell you about our OS:**

- **Window management:** the title bar and window behaviour are macOS's, and the Dock shows "node". The canvas keeps macOS's title bar; the Tasks app opens without it, its own bar under macOS's three buttons (docs/protocol.md, "The window's title bar").
- **Keyboard:** key repeat rate, the Command-key shortcuts and the input-method bridge are macOS's. The renderer's AppKit input bridge is known to drop some Japanese input (specs/02-desktop-environment.md, 10.28).
- **Pointer and trackpad:**
  - Pointer acceleration and the trackpad's raw deltas come from macOS, so the same physics is fed a different input than on Linux.
  - A mouse wheel line is 10 pt on macOS (AppKit's, at once) and 120 pt on Linux (eased).
- **Font fallback:** glyphs that Inter and Commit Mono lack come from the system's fonts (CoreText's list), not fontconfig's, so they differ.
- **Colour:** the window is colour-managed as sRGB on a wide-gamut display.
- **Rasterisation:** light text on dark backgrounds comes out slightly brighter at its edges than in the Linux snapshots. Light entries match within one level on average.
- **Accessibility:** the adapter is macOS's (AccessKit for macOS), not AT-SPI.
- **Pinch:** the windowing layer delivers macOS's pinch, rotation and smart-zoom double tap, but the canvas does not use them yet.

Snapshots on the Mac use the renderer's own offscreen host (no window appears). They are written to `build/kit-mac/snapshots` (from a worktree, `snapshots-<name>`) unless `--out` is given.

### The focused canvas (a design round)

A window that shows only the entries a task names, from the worktree of the branch they are made
on, with hot reload and the task's thread at its right: the window of a design round
([docs/design-rounds.md](../../docs/design-rounds.md)). The Tasks app's Open Preview opens it; by hand:

```sh
kit/apps/canvas/dev/preview-mac --task T232            # opens it
kit/apps/canvas/dev/preview-mac --task T232 --close
```

- `preview-mac` reads the task's `preview` field (`tools/task preview T232 --branch kit/<name>
  --entry "<title>"`), finds the worktree that has the branch checked out, and runs that
  worktree's `dev/focus-mac`. Its state, for the Tasks app, is in `build/preview/<ID>/status.json`
  of the main checkout, the native module's build log beside it. `dev/preview-record` waits for the
  window's process and writes `closed` there when it ends, however it ended; a record whose process
  number has since gone to another program is closed too (`test/preview-record.test.mjs`). The window's log is
  `build/kit-mac/preview-<ID>-<worktree>.log`.
- The window is the canvas in focus mode (`KIT_CANVAS_MODE=focus`, `src/focusCanvas.tsx`): no
  sidebar, no size or background (the entries' own), light or dark, the zoom, a tab for each
  entry when there are several, on as many lines as they need. Its state, inspect socket and control session are its own
  (`preview-<ID>` in the worktree's run and state folders), so it runs beside that worktree's
  canvas and the main checkout's.
- **The native module.** The build stamps beside each module the files it was built from
  (`dev/addon-inputs`, from Cargo's dep-info, with the crates' features). A preview (`KIT_ADDON_REUSE=1`) uses the worktree's
  own module when those files are unchanged, or clones another checkout's (the main checkout's
  first) when the worktree has the same files, or takes the one main's workflow made
  (`dev/addon-prebuilt`; kit/docs/ci.md, "The module main keeps"). It builds only when the branch
  changed Rust, and then says how long that takes and what it waits for (`dev/addon-queue`),
  in a target folder of the worktree's own (`build/kit-mac/target-<worktree>`, cloned from the
  main checkout's on the first build; see docs/design-rounds.md).

### Glide and stretch

The entry "Scrolling / Glide and stretch" shows our scrolling, the one every scrolling element has on every platform, beside what it is: a long list (60 rows, to flick, glide and reach its ends) and a short one (12 rows in a view 7 rows tall, which a flick takes to its end at once and which stretches less than the long one, as a native list does). It was chosen in this canvas against a native list (T020; kit/docs/scrolling.md, "As a native Mac list", which also says what the earlier four-list comparison held).

The entry's "Launch" switch sets how fast a flick's glide starts, for the whole window: "as a native list" (the default, the owner's choice in T080: fitted on recordings of a native list under a real trackpad) or "as first chosen (longer)" (what was felt when list D was chosen), with which the same flick carries about 2.5 times as far. `kit-canvas knobs launch=chosen` sets it from a tool; opening another entry puts the default back.

A flick lifted past an end springs back as a native list does (T331: fitted on a native list's returns under a real trackpad). Its earlier, deeper return had a switch here, "Lift past an edge", until the owner chose the native one (2026-12-22: "The native setting feels right: remove the switch").

`kit/apps/canvas/dev/open-appkit-ref` opens a native AppKit list in a small window of its own, the size of the long list, to scroll beside it; it records its events and frames to `build/scroll/appkit-ref-*.jsonl`.

To record what your hands do in ours, open the canvas with a recording file, scroll each list, then stop it and analyse the file:

```sh
KIT_SCROLL_RECORD=$PWD/build/scroll.jsonl kit/apps/canvas/dev/open-mac
python3 kit/tests/bench/scroll_analyze.py build/scroll.jsonl
```

The recording holds every scroll event as the window received it, with macOS's own timestamp, phase and momentum phase, and the offset of both lists in every drawn frame. Other scrolling elements are recorded by their testIDs in `KIT_SCROLL_RECORD_KEYS` (comma-separated testIDs; the default, `scroll-long,scroll-short,canvas-list`, is the two lists and the sidebar's list; adding `canvas-stage` records the stage as well).

The script reports each gesture:

- the delay from the event to the window and to the drawn frame;
- the finger's travel and its speed at lift;
- the glide after lift, as drawn and as the system's momentum would have made it;
- the stretch past an end.

With `--replay PATH` (the `scroll_trace` example, `cargo build --release -p kit-backend-rune --example scroll_trace`), it also replays each gesture's finger events through our physics headless. `kit/tests/bench/scroll_native_flicks.py` reads the native list's recordings; `kit/tests/bench/scroll_lift_fixture.py` makes a fixture of the lifts in such recordings, with whether macOS sent momentum after each (kit/docs/scrolling.md, "When a lift glides").

## Fonts

Inter (the interface), its companions for Thai and Korean (D232) and Commit Mono (code) are committed in `kit/fonts/files/`, with their licence texts. All are under the SIL Open Font License; versions, sources and hashes are in `kit/fonts/README.md`.

The launcher (`packages/cli/node/launch.mjs`) passes them to every app through `KIT_FONT_INTERFACE`, `KIT_FONT_CODE` and `KIT_FONT_SCRIPTS`. These are core-level settings (`WindowSpec.fonts`), each a `:`-separated list of font files (the last with each file's script before it, `Hang=…`). Monospace text is shaped with ligatures off by the renderer, so Commit Mono needs nothing more.

## Not done

- The "image" background is a stand-in made of gradients and blurred shapes; there is no image element yet.
- The Radii entry's note says continuous corners are not exposed by the style compiler; they are now (`corner-continuous`), and the note is to be corrected with the entry.
- The canvas's own entries draw separators as views 1 px wide or high, from before per-side borders (`border-t`, `border-b`) were supported.
- `min-w-full` is not supported by the compiler; the canvas avoids it.
- The demo's task row is not exported, so it is shown inside the Tasks screen and not alone.
- In the VM, the Vulkan path needs the proposed renderer patch, and the earlier OpenGL panic is not explained (see "Rendering in the VM").
- Snapshots run on Linux and macOS (see "On the Mac, natively").
