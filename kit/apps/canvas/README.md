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
kit/apps/canvas/dev/open                    # shows every entry under kit/
kit/apps/canvas/dev/open ~/code/my-app/src  # or the entries under these folders (kit/ is still copied)
kit/apps/canvas/dev/stop                    # stops the canvas, and the VM if `open` started it
```

`open` uses the UTM VM of `desktop/dev/gpu-vm/` (create it once with the scripts there). It:

1. starts the VM if it is not running;
2. copies `kit/` and the folders you name onto the guest's own disk (the shared folder is about 100 times slower);
3. builds what is stale there (`npm ci` when the lock file changed, the fonts, the native module);
4. starts sway on the VM's display with the canvas full screen;
5. keeps copying every file you save on the Mac into the guest (`dev/sync-watch.mjs`, one SSH connection), so the canvas reloads it.

The first run builds the native module, which takes about 6 minutes. After that `open` takes 3 to 90 s, depending on what changed. Use the canvas in the UTM window: the pointer and keyboard go to it.

Options:

- `--painter cpu|gpu|gl|auto` (default `cpu`): see "Rendering in the VM".
- `--scale N`: the display scale; by default 2 on an output 2400 pixels wide or more, otherwise 1.

Logs:

- On the Mac: `build/canvas/sync.log`, which lists each file copied and how long after the save.
- In the guest: `~/.kit-canvas/canvas.log`.

### Rendering in the VM

The renderer's GPU paths do not work in this VM today:

- Vulkan through Venus loses the device at the first frame ("the GPU device was lost: Out of memory"), and the window stays empty.
- OpenGL through virgl (`--painter gl`) panics in the graphics library ("Could not lock adapter context").

So the canvas uses the renderer's CPU painter, and sway composites and presents on the GPU (virgl, GLES).

Measured at 1280×800, scale 1:

- An entry animated by the renderer (Design/Motion/Loops, a spinner) runs at 60 frames per second.
- From a save on the Mac to the change in the canvas, for an edit to an entry file: 60 to 150 ms. This was read from the canvas's tree in the guest; the two clocks agree within about 20 ms.
- The copy to the guest takes 20 to 80 ms of that.

### Using the canvas

- **Sidebar:** the entries by group, with a filter field. ↑ and ↓ move through the entries shown.
- **Toolbar:** the selected entry's title, group, file and stage size.
- **D:** switches between light and dark.

Stage controls:

- appearance (light or dark);
- stage size: the entry's own, free (fills the stage), popup 320×240, phone 390×780, 800×600, 1280×800 or 1920×1080;
- background: the entry's own, the window surface, the sunken surface, a checker for translucent things, or an image stand-in for frosted surfaces;
- scale: 100, 150 or 200%.

The selection and the controls are kept across restarts and reloads. They are stored in `~/.local/state/kit-canvas/<hash of the folders>.json`, or in the file `KIT_CANVAS_STATE` names.

An entry that throws shows its error and stack in the stage. The other entries and the canvas keep working. A file that fails to load is listed in the sidebar with its error. Fixing either recovers through hot reload.

Hot reload is the framework's own:

- An edit to a component, an entry file or a shared file is shown in place, and the stage's state is kept (for example, rows added to an entry's fake database stay).
- New and deleted entry files appear and disappear without a restart.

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
| `group` | Where the entry sits in the sidebar, for example `Components/Button` | the file's name |
| `size` | The preferred stage size: `[w, h]`, or `"free"`, `"popup"`, `"phone"`, `"800x600"`, `"1280x800"`, `"1920x1080"` | `"free"` |
| `background` | `"window"`, `"sunken"`, `"checker"` or `"image"` | `"window"` |
| `padding` | Space around the entry inside the frame | 24, or 0 from 800 wide |
| `center` | Centre the entry in the frame | on for free and popup |
| `db` | A fixture: a SQL string or a function `(db) => void`; gives the entry a throwaway in-memory SQLite database | none |
| `now` | The fixed "now" the entry reads through `useNow()` | `2026-01-15T09:30:00Z` |

Entries keep the order in which they are declared. Groups are sorted by where they first appear.

The variants grid has two forms:

- `variants(rows, columns?, render, { columnWidth, labelWidth, gap }?)`;
- the same as a component, `<Variants rows columns render />`.

Rows and columns are objects whose keys become the labels.

Style entries with `className`, as in an app. The classes are compiled at build time (`packages/style`).

### Fake data

| Helper | What it gives |
| --- | --- |
| `settings.db` + `useLiveQuery` | A new SQLite database per entry, filled from the fixture, which `@rouge-kit/live-query` uses as in a real app |
| `useFakeDb()` | That database, to change it from the entry (`db.run(sql, params, tables)`); live queries follow |
| `useNow()`, `later(now, { days, hours, minutes, seconds })`, `toDate(x)` | Fake time: a fixed now, and times relative to it |
| `useFakeRequest(value, { delay, fail })` | `{ status: "loading" \| "done" \| "error", data, error, retry }`. A `delay` of `Infinity` never settles; `fail: "message"` fails |
| `fakeRequest(value, opts)` | The same as a promise |
| `useTicker(ms)` | A counter that goes up every `ms`, to drive live updates (frozen at 0 in snapshots) |
| `isSnapshot()` | Whether the entry is being rendered by `kit-canvas snapshot` |

In snapshots, fake requests with a finite delay settle at once, so they show their "done" or "error" state.

## Snapshots (headless, for agents)

On Linux (the build machine), with sway installed and the native module built:

```sh
node packages/canvas/node/cli.mjs snapshot apps/canvas --out tests/results/canvas
node packages/canvas/node/cli.mjs snapshot ~/code/my-app/src --out /tmp/shots --only "Components/Button*,dialog"
node packages/canvas/node/cli.mjs list apps/canvas     # the entry files found
```

`snapshot` works like this:

- It bundles the canvas with the entry files, starts a headless sway of its own (nothing is shown on any screen), and drives the canvas through the inspect interface.
- It writes `<group>--<title>.light.png` and `.dark.png` for each entry, at the entry's preferred size (800×600 for free entries), plus `index.json` (entries, errors, times) and `index.html` (a contact sheet).
- It exits 1 when an entry throws or a file fails to load.

`--only` takes a comma-separated list of case-insensitive patterns, with `*` as a wildcard. They are matched against `group/title` or the entry's id (`file#Export`).

Options:

- `--scale 2`: draws at twice the pixel density.
- `--keep`: keeps the bundle and the log.

Timing: the canvas's own 18 entries take 8 s in all. An entry takes 25 to 160 ms for both images. An entry that never stops moving costs 6 s, because it waits for idle and then gives up.

Tests:

- `npm run test:canvas` runs the unit tests: entry discovery and the fake data helpers.
- `tests/conformance/run.sh --only canvas` runs the snapshot over these entries (none may fail), and over a fixture that throws (it must fail).

## Fonts

`kit/fonts/fetch.sh` downloads Inter (the interface) and Fira Code (code) into the gitignored `kit/fonts/files/`. Both are under the SIL Open Font License, and the downloads are pinned by hash.

The launcher (`packages/react/node/launch.mjs`) passes them to every app through `KIT_FONT_INTERFACE` and `KIT_FONT_CODE`. These are core-level settings (`WindowSpec.fonts`), each a `:`-separated list of font files. Monospace text is shaped with ligatures off by the renderer, so Fira Code needs nothing more.

## Not done

- **Motion from the app's code does not animate.** A change that the app's JavaScript makes (a toggle, a timer) lands at once, even with `transition` or `spring-*` classes. The renderer animates a change only when input in the window caused it, and the backend applies JavaScript's batches as changes from outside. Motion that the renderer runs itself (`animate-spin`, `animate-pulse`, drags) does play.
  - A way for the core to mark a batch as caused by input, or as animated, is needed. The Design/Motion entries show durations and springs on a Play button (or Space) for when it lands.
- The "image" background is a stand-in made of gradients and blurred shapes; there is no image element yet.
- Continuous corners are not exposed by the style compiler; the Radii entry notes it.
- Classes the compiler does not support, which the canvas avoids:
  - per-side borders (`border-t`, `border-b`, `border-r`): separators are views 1 px wide or high instead;
  - `min-w-full`.
- The demo's task row is not exported, so it is shown inside the Tasks screen and not alone.
- In the VM, the renderer's GPU paths do not work (see "Rendering in the VM").
- The dev worker's `hmr` log line (`saveToFrameMs`) is wrong for entry files: it is written at the next presented frame, which can be seconds later. Read the tree to time a reload, as the figures above were.
- Snapshots run on Linux only, like the headless session.
