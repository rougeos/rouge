# Environment variables

Every environment variable the framework's code, tools and checks read, by what it is for. The
names carry the framework's working name (`KIT_`); they change once, with the name (Q79). Where a
variable has a default, it is given; a variable a script sets for a child process is listed under
the part that reads it.

Read this page before adding a variable: prefer a flag or a request where one exists, put a new
variable in the right group here in the same change, and never name the renderer in it (the
`RUNE_*` group at the end is the renderer's own, set by some of our scripts; a framework name for
them is proposed under T123, not decided).

A variable that an app's bundle reads (the code under `packages/*/src`) is part of the interface toward
installed apps, or says why it is not: it also goes in one of the two tables of
`packages/cli/interface/shared.mjs` ([interface-number.md](interface-number.md)).

## An app at run time

Read by the launcher (`packages/cli`), the native module (`crates/node-host`), the core or
the backend, whatever the app.

| Variable | Read by | What it does |
| --- | --- | --- |
| `KIT_ADDON` | `packages/react/node/addon.mjs` | The native module's path. Default: `target/addon/kit_node_host.node` of the workspace (`crates/node-host/build-addon.sh` writes it). The launcher sets it for the app's worker. |
| `KIT_SYSTEM_HELPER` | `packages/system/src/family.ts` | The system values' helper, `kit-system` (`desktop/system/README.md`). Default: `kit-system` beside the native module (`KIT_ADDON`), else, in a checkout, `desktop/system/target/release/kit-system`. The reader of the apps' menus, `rouge-menus`, is looked for beside each of them (`packages/system/src/menusReader.ts`). |
| `KIT_SYSTEM_TOOLS` | `desktop/system/helper/src/sound.rs` | The folder the helper's sound family takes the sound server's tools from (`pw-dump`, `wpctl`). Default `/usr/bin`. Its checks point it at stand-ins. |
| `KIT_SYSTEM_MENUS` | `crates/backend-rune/src/system_menus.rs` | `0`: on macOS an app draws its menus, context menus and selects itself, as on Linux, instead of showing the system's own (docs/proposals/system-menus.md). The canvas sets it. Elsewhere it does nothing. |
| `KIT_OVERLAY_SURFACES` | `crates/backend-rune/src/popups.rs` | `1`: menus, selects and context menus open in a surface of their own and may leave their window (docs/overlays.md). Default: drawn in the window. |
| `KIT_OVERLAY_TRACE` | `crates/backend-rune/src/popups.rs` | `1`: print when each overlay's first frame is out, and where each one in a surface of its own was placed. |
| `KIT_THREAD` | `packages/cli/node/launch.mjs` | Where a production bundle's JavaScript runs: `worker` (the default, D76) or `interface` (`docs/threads.md`). `kit-react start --interface`, `--worker` and `--single` choose the same way. Dev mode always uses a worker. |
| `MALLOC_ARENA_MAX` | The C library, as the process starts | At most this many pools of memory, where it would keep one for each thread. The two scripts that start an installed app set 2 (`os/files/kit-launcher/kit-react`, `os/files/delivery/kit-run`) unless it is set; `launch.mjs` then takes it from the app's environment, so no program the app starts has it. "The memory pools", below, says why. A start in a checkout does not set it; the checks do (`tests/lib/kitapp.py`). |
| `VK_LOADER_DISABLE_DYNAMIC_LIBRARY_UNLOADING` | The Vulkan loader, as it is loaded | The loader's own switch, not ours: `1` and it closes no driver. A library being closed still has its fork handlers, and an app that started a program then crashed (T1887). `keep_graphics_drivers` (`crates/backend-rune/src/graphics_drivers.rs`, called by the launcher before the app's thread and by the backend as it starts to draw) sets it while it loads the loader and takes it out again, so no program the app starts has it. A value someone has set stays. A loader without the switch closes as before. The drivers it then keeps cost an app that draws on the GPU through the loader about 22 MB more resident memory with the test container's drivers (the image has others): 21 MB of it is the drivers' own files, which apps share, and 4.6 MB is the app's own. |
| `KIT_WINDOW_FOR_OWNER`, `KIT_WINDOW_ON_TEST_MACHINE` | `packages/cli/node/window-guard.mjs` | macOS only: `kit-react start` and `dev` (and the canvas) open no window for an agent, known by the variables its harness sets (`CLAUDECODE`, `AI_AGENT`, Codex's and agy's; T2924). `1` in one of these two lets the start through: the first is the person's own press, set by the Tasks app's Open Preview; the second is for the test machine or a runner that is nobody's desk. An agent sets neither on the person's Mac. Both are taken from the app's environment. |
| `KIT_TITLE` | `launch.mjs` | The window's title. Default `kit`. |
| `KIT_TITLE_BAR` | `crates/core/src/backend.rs` (`TitleBar::from_env`) | `hidden`: open the window without its title bar, the app drawing its own bar (docs/protocol.md, "The window's title bar"). Default `shown`. `kit-react start` and `dev` set it from `--title-bar`, or else from `kit.titleBar` in the app's package.json (T561); `launch` from its `titleBar` option. Set by hand, it counts only where neither says. |
| `KIT_SIZE_ASKED` | `packages/react/src/reconciler.ts` | `1`: this start was given a size (`--size`, or `launch({ size })`), which wins over the one the app gives its window's content (`<Window initialContentSize>`, T668). The launcher's own channel to the app's thread: it sets it, and clears it for a start with no size of its own. |
| `KIT_MIN_SIZE` | `crates/core/src/backend.rs` (`min_size_from_env`) | The smallest the window may be made, `WIDTHxHEIGHT` in points. The launcher's own channel to the native module: `kit-react start` and `dev` set it from `kit.minSize` in the app's package.json and clear it when there is none, and a window that gives its own (`<Window minSize>`) goes over it (docs/shell-surfaces.md, "The app's id"). Unset: kit's default, 420 by 400, lowered to the window's size on each axis (`window_min_size`). |
| `KIT_APP_ID` | `crates/node-host/src/lib.rs` | The app's id, the window's Wayland app id and the first part of its shell surfaces' names. `kit-react start` and `dev` set it from `kit.id` in the app's package.json, with `.Devel` in dev mode (docs/shell-surfaces.md). |
| `KIT_APP_HELPER` | `packages/system/src/appHelper.ts` | The path of the app's own compiled program ([app-helper.md](app-helper.md)). `kit-react start` and `dev` find it from `kit.helper` in the app's package.json, and clear the variable where there is none. |
| `KIT_OPENS`, `KIT_OPENS_WITHIN`, `KIT_LINKS`, `KIT_ACTIONS` | `crates/core/src/opens.rs`, `launch.rs` | What the app declares in its `package.json`, as the launcher passes it: the kinds of file it opens, the place it opens them in, the schemes of links it takes, the actions it exports (`docs/app-structure.md`, "Launches"). Not for a person to set. |
| `KIT_ENDS_WHEN_HUNG` | `crates/node-host/src/lib.rs` | `1`, in a process handed its connection by the compositor: the piece ends itself when it hangs. Set by the launcher from the declaration (`docs/proposals/desktop-program.md`). |
| `KIT_RUNS_WITHOUT_WINDOW`, `KIT_WINDOWLESS` | `crates/node-host/src/lib.rs` | `1`: the process stays when its window closes; it starts with none. Set by the launcher from the declaration (`docs/app-structure.md`, "An app that runs without a window"). |
| `KIT_NEW_INSTANCE` | `packages/cli/node/launch.mjs` | `1`: start a second process of an app that is open, as `--new-instance` does. The checks' session sets `test`. |
| `KIT_LANG` | `packages/intl` | The language of the app's text: any it has a file for, declared or not; `pseudo-long` for the made-up one that shows text that is not localized or does not fit. Without it the session's `LANGUAGE` and `LANG`, among `kit.languages`. |
| `KIT_AUTOCORRECT_DIR` | `crates/autocorrect/src/load.rs` | The folders of the word lists, separated by `:`, before `/usr/share/rouge-kit/autocorrect`. The launcher sets it in the repository. |
| `XDG_DATA_HOME`, `XDG_CACHE_HOME` | `packages/system/src/appFolders.ts`; the first also `crates/core/src/app_data.rs`, by the same rule | The app's own data and cache folders, set by the system, and by `kit-react dev` for the `.Devel` id (`packages/cli/node/dev-folders.mjs`), which puts the session's own values beside them as `HOST_XDG_DATA_HOME` and `HOST_XDG_CACHE_HOME`, empty where it has none. Counted only when the folder is `<KIT_APP_ID>/data` or `<KIT_APP_ID>/cache`; anything else is the person's shared one, and the app has none (`packages/system/README.md`). |
| `XDG_CURRENT_DESKTOP` | `crates/node-host/src/lib.rs` | The desktop's, not ours to set. With `Rouge` in its list, the logo key is Command (docs/commands.md, "The platforms"). Read once. |
| `KIT_SHELL` | `crates/node-host/src/lib.rs` | `1`: the app has no window and draws shell surfaces (docs/shell-surfaces.md); where none can be had it exits with status 69. Set from `"hasWindow": false` in the app's package.json. |
| `KIT_INSPECT` | `crates/node-host` | Serve the inspect interface on this Unix socket path (`crates/core/src/inspect.rs`). At most 94 bytes on macOS and 98 on Linux: the renderer's own socket is this path with a suffix of 9. Unset: no socket. |
| `KIT_FONT_INTERFACE`, `KIT_FONT_CODE` | `crates/core/src/backend.rs` (`Fonts::from_env`) | The interface and code fonts, each a list of font files separated by `:`. The launcher fills them from `fonts/files/` (committed; `fonts/README.md`) when unset. |
| `KIT_FONT_SCRIPTS` | `crates/core/src/backend.rs` (`Fonts::from_env`), `crates/backend-rune/src/script_fonts.rs` | The interface font's files for one script each (D232), a list of `TAG=PATH` separated by `:`, the tag `Thai` or `Hang`. What the interface font lacks of that script is drawn in its file, before the system's fonts. A file is opened only when a text to draw holds the script. The launcher fills it as the two above; empty: the system's fonts. |
| `KIT_PLATFORM_TEXT`, `KIT_PLATFORM_MENUS` | `crates/core/src/backend.rs` (`PlatformBehavior::from_env`) | `own` (the default: as on our OS) or `platform` (the host platform's glyph rasterization; its native menus). |
| `KIT_SCROLL_PHYSICS` | `crates/core/src/backend.rs` | `mac-list` (the default, D62 as refined) or `renderer` (the renderer's own feel, for comparison). |
| `KIT_BUSY_MS` | `crates/backend-rune/src/busy.rs` | How long the app may not answer before the window is drawn busy. Default 1000 ms (`docs/threads.md`). |
| `KIT_ROWS_WAIT_MS` | `crates/backend-rune/src/rows.rs` | How long a frame waits for a virtual list's rows before it gives up and logs a line. Default 1000 ms (`docs/lists.md`). |
| `KIT_VLIST_MAX` | `packages/react/src/virtualList.tsx` | The most rows a virtual list keeps mounted. Default 200; `0` means no limit. |
| `KIT_LAUNCHED_AT` | `packages/react/src/reconciler.ts` | Set by the launcher (wall-clock milliseconds) so the app can report its start-up time. Not set by hand. |
| `KIT_WEB_DATA` | `crates/node-host/src/web.rs` | Where the web engine keeps its files. Default: `web` in the app's own cache, or a new folder for the run (`docs/web-view.md`, "Where the engine keeps its files"). |
| `KIT_WEB_ENGINE` | `crates/node-host/src/web.rs` | The web engine's program, until it has a package (T1662). Without it a page has stopped. |
| `KIT_WEB_FLAGS` | `crates/web-cef` | Extra switches for the web engine, for a trial (`docs/web-view.md`). |

### The memory pools

Measured with `tests/bench/pools.py` (T522) on hosted runners with 4 processors, the window open, four
rounds in turn (runs 51429120979, 51429226781, 51429216012). Private memory in MB, for Messages, Tasks
and Files:

| | Nothing set | Two pools | The C library's huge pages off |
| --- | --- | --- | --- |
| arm64, huge pages for those that ask | 91 / 142 / 102 | 52 / 109 / 65 | 52 / 110 / 64 |
| arm64, huge pages for everyone | 95 / 149 / 106 | 53 / 113 / 70 | 55 / 113 / 69 |
| x86_64, huge pages for everyone | 57 / 113 / 68 | 54 / 111 / 67 | 56 / 113 / 69 |

- **Why arm64 gains so much more:** there the C library asks for huge pages itself, so each of an
  app's 22 pools holds 2 MB, whatever is in it.
- **Why not the library's huge pages off,** which gives as much back: it made a start on arm64 4 to 21 ms
  longer. Two pools cost no start time that shows.
- **Why not the kernel's setting:** the first row is with huge pages only for those that ask, and the
  library asks.
- **Frames** were alike in every column to the 95th percentile, while a list glides. Over 25 ms: 2 of about
  110,000, one with two pools and one with huge pages off.
- Not measured: the painter on a graphics card.

The desktop's own programs start by the same script. The system helper (`kit-system`) is given the limit
by `@rouge-kit/system`, as it starts it. Private memory in MB, the middle of four starts, with
`tests/bench/shell_memory.py` of T323 (runs 51436745040 and 51436753831; the processor's painter):

| | arm64, nothing set | arm64, two pools | x86_64, nothing set | x86_64, two pools |
| --- | --- | --- | --- | --- |
| The desktop's program | 141 | 97 | 77 | 76 |
| The windows' painter | 37 | 23 | 22 | 21 |
| The system helper, the larger of the two that run | 14.3 | 2.3 | 0.4 | 0.4 |

- That is 70 MB for the desktop on arm64, and 2 on x86_64.
- What the helper starts in turn (the sound's own tools) inherits its limit. An app's programs do not.

## Diagnostics and measurements

None of these changes what an app does; each makes it log or record something, or keeps an old
behavior for comparison.

| Variable | Read by | What it does |
| --- | --- | --- |
| `KIT_DEBUG` | `reconciler.ts` | Logs each commit (its number of operations and bytes). |
| `KIT_SHELL_TRACE` | `crates/backend-rune/src/shell.rs` | Any value: a shell app prints its surface's painter and capabilities when it is first shown, each key the surface receives, and timed lines of its life, with its name (the show asked for, its first frame presented, shown). |
| `KIT_IMAGE_TRACE` | `crates/backend-rune/src/image.rs` | Any value: on standard error, one line per image element's picture as it settles (its key, its state, the renderer's picture it draws from, the size held), per picture asked for (`request`: its key, how many times, the size), per decoded picture that is waited for on its way to the GPU (`upload`: its key, its size), and per timer started while boxes resize or such a picture is waited for (`timer`). |
| `KIT_PICTURE_TRACE` | `crates/backend-rune/src/picture.rs` | Any value: on standard error, the process's resident size at each step of every off-screen picture (`kit: picture STEP rss KB`: start, runtime made and painter made for the first, frames built, painted, runtime dropped after a panic), to see where a picture's memory goes (docs/pictures.md). Linux only (it reads `/proc`). |
| `KIT_PICTURE_PANIC_AT` | `crates/backend-rune/src/picture.rs` | For the pictures check only: `N` makes the process's Nth off-screen picture (from 1) panic once its frames are built, to prove that the next one starts from a fresh runtime (`packages/components/test/pictures.py`). |
| `KIT_COMPOSITOR` | `packages/components/test/painter.py` | The path of our compositor's binary for the painter's check; by default `target/compositor/rouge-compositor`, where the workflow puts it. Without one the part prints UNJUDGED (on `main`, FAIL). |
| `KIT_SHELL_TEST_SHOW_DELAY_MS` | `crates/backend-rune/src/shell.rs` | Tests only: holds a shell surface's show request back this many milliseconds, standing in for a slow first frame (`test/shell.py`). |
| `KIT_DEBUG_DB` | `packages/live-query` | Logs each check of a watched database for writes by other processes. |
| `KIT_TRACE` | `reconciler.ts` | Each batch carries a `trace` of what led to it, for the list measurements (`docs/lists.md`). |
| `KIT_TRACE_NATIVE` | `reconciler.ts` | With `KIT_TRACE`, each traced switch's line also says what the backend spent once its frame was presented: `nativeApplyMs` (the batch applied to the tree), `viewMs` (the last view build) and `built` (the elements it built). Set by the conformance suite's switch check (T190). |
| `KIT_TRACE_WINDOW` | `reconciler.ts`, `backend-rune` (`lib.rs`, `closing.rs`, `launches.rs`, `activation.rs`) | A `trace-window` line on the app's log at each step of its window's state, from both sides, and for each press and key since when it counts and whether it came too early (`input`, signals.rs): the person's close as the backend sees it (with whether the app's thread had connected), each event held for the thread's connection and the order they are sent in as it connects, a `<Window>` claimed, a `windowclosed` taken, the launches it drops, the window asked open or closed, the display server's word on whether the window is the active one (`activated`), each change of its look (`look`), and the window gaining or losing the keyboard (`keyboard`). The process's end too: `closing` sent, taken by the app, answered, its bound passed, or the process still there 300 ms after that and ended by the closing's own thread. Set by the lifetime check's early close (T569), the canvas's control check (T712) and the active look's check (T593). |
| `KIT_TRACE_LAUNCH` | `backend-rune` (`bus.rs`, `launches.rs`) | `trace-launch` lines on the app's log: what launch serving did with each call (the launches checks read them), and once for each window, in the shipped build, `first-commit` (the first batch applied with the window open and content in it, or the window opened on content already applied) and `first-frame` (the frame that put it on screen), each with `ms` from the launcher's start (`KIT_LAUNCHED_AT`); with the first present held (T590), `release` between them, when the window is let show; `size-told` at each size told to the app (`useViewSize`); and on each line `hold`, the window's hold then (`held`, `loading`, `released`, `none`). The image's test reads the last two for a cold start's figure on real graphics (T590). Nothing is written when it is unset. |
| `KIT_FIRST_ROWS` | `backend-rune` (`first_rows.rs`) | For each opening of a window, its first 60 drawn frames to the named file, a JSON line each: the rows of its virtual lists as that frame drew them, and when the display system presented that frame ([backend.md](backend.md), "Which frame first showed the rows"). For checks over generated folders: the lines hold the rows' keys. Nothing is done when it is unset. |
| `KIT_HERE_TRACE` | `crates/node-host/src/here.rs`, `launch.mjs` | Logs the interface-thread model's turns of Node's event loop. |
| `KIT_HOLD_TRACE`, `KIT_INPUT_HOLD` | `crates/backend-rune/src/busy.rs` | The input held while the app answers (`docs/threads.md`): a line for each event sent to the app; `0` turns the hold off, to measure without it. |
| `KIT_SCENE_TIMES` | `crates/backend-rune/src/scene/times.rs` | `1`: the GPU's time for each pass of a scene; `each`: for every frame. |
| `KIT_DEV_HMR_LOG` | `packages/cli/node/dev-worker.mjs` | `1`: all that dev mode's module reloading says. |
| `KIT_LIST_TRACE` | `tests/bench/threads.py` (passed to the app) | Logs list waits for the threads benchmark. |
| `KIT_ICON_FIT` | `crates/backend-rune/src/icons.rs` | The largest icon, in pixels, that is fitted to whole pixels on a display at scale 1 ([icons-at-1x.md](icons-at-1x.md)), for the comparison on a real display. Default 16; `0` fits none. Read once, at the first icon. |
| `KIT_ROWS_SYNC` | `crates/backend-rune/src/rows.rs` | `0`: a frame does not wait for missing rows (the behavior before D70), for comparison in `tests/bench/lists.py`. Default on. |
| `KIT_WATCH_NODES` | `crates/backend-rune/src/rows.rs` | Keys (comma-separated) whose props each recorded frame lists. |
| `KIT_WATCH_DRAWN` | `crates/backend-rune/src/rows.rs`, set by the behaviour checks | Test ids (a trailing `*` matches a prefix) whose paint each drawn frame records while recording, for the checks on drawn frames. |
| `KIT_SCROLL_RECORD`, `KIT_SCROLL_RECORD_KEYS` | `crates/backend-rune/src/scroll_record.rs` | Record every scroll event and drawn offset to a file, for the listed test ids (`docs/scrolling.md`). |
| `KIT_PROBE_RECORD` | `crates/backend-rune/src/probe_log.rs` | Record what the framework gets from the pointer and the touchpad (moves, buttons, scrolls and their glides, pinches) to a file, in the probe log (`desktop/touchpad/docs/probe-log.md`). No key, no text, nothing of the machine. |
| `KIT_SURFACE_COPY` | `crates/backend-rune/src/surface.rs` | `1`: copy each surface frame (a web page's) into a buffer of our own, for measurement. |

## The canvas

Set by `kit-canvas` (`packages/canvas/node`) or the canvas's dev scripts for the canvas app
(`apps/canvas`); a person sets only `KIT_CANVAS_SESSION`, now and then.

| Variable | What it does |
| --- | --- |
| `KIT_CANVAS_MODE` | `snapshot` or `agent`; unset, the interactive canvas. |
| `KIT_CANVAS_FOLDERS` | The folders whose `*.canvas.tsx` files are shown (JSON). |
| `KIT_CANVAS_ONLY` | In a snapshot run, the entries to render (patterns against "group/title" or id). |
| `KIT_CANVAS_FOCUS` | What a focused canvas shows, a task's id, its folder and its entries (JSON). Set by `dev/focus-mac`. |
| `KIT_CANVAS_ONE_PER_FILE` | In a snapshot run, `1`: only the first entry of each file is rendered (`kit-canvas snapshot --one-per-file`); every entry file is still loaded and its errors reported. Set by the snapshot command. |
| `KIT_CANVAS_STATE` | The file that keeps the canvas's settings between starts. |
| `KIT_CANVAS_DARK` | `1`: the system is dark (the first value only, before any setting is kept). |
| `KIT_CANVAS_CONTROL` | `off`: no agent control server (the canvas's own checks). |
| `KIT_CANVAS_RUN` | The folder of session records and sockets. Default `$XDG_RUNTIME_DIR/kit-canvas`, else a folder in `/tmp`. |
| `KIT_CANVAS_SESSION` | Which running canvas a client talks to: a record's name or a socket path. |
| `KIT_CANVAS_SESSION_NAME`, `KIT_CANVAS_SESSION_DIR`, `KIT_CANVAS_SWAY_PID` | Set for a headless session by `packages/canvas/node/control/session.mjs`. |
| `KIT_CANVAS_OUT`, `KIT_CANVAS_BASELINES` | Where the control server writes pictures and keeps baselines. Default under `tests/results/canvas-control`. |
| `KIT_CANVAS_SWITCH_LOG`, `KIT_CANVAS_SWITCH_LOG_CAP` | Record each entry switch's timings to a file (capped, default 1 MB); development mode only. |

## Checks, benchmarks and their tools

| Variable | Read by | What it does |
| --- | --- | --- |
| `KIT_NODE` | `tests/lib/kitapp.py`, `apps/canvas/test/*.py` | The `node` to run apps with. Default: `node` on `PATH`. |
| `KIT_VINPUT` | `tests/lib/session.sh` | The virtual pointer. Default `target/release/vinput`. |
| `KIT_HOME` | `tests/lib/sync.sh` | The build machine's own copy of `kit/` (default `~/rouge/kit`); the workspace's root files and `apps/` go in the folder above it. |
| `KIT_RUN_NOTED` | `tests/lib/kitapp.py` | Set once a run's fonts and machine have been printed, so they are printed once. |
| `KIT_ONLY` | `packages/components/test/behaviour.py` | The behaviour parts to run (`behaviour.sh --only` sets it). |
| `ZOOM_SEQUENCES`, `ZOOM_SEED`, `ZOOM_ONLY` | `packages/components/test/zoom_jump.py` | How many random sequences the zoom view's check runs (40), from which seed, or the numbers of those to run alone ([zoom.md](zoom.md)). |
| `KIT_TEST_SHOW_BEFORE_CONTENT` | `crates/node-host` (the window's settings), `backend-rune` (`first_content.rs`) | `1`: no window's first present is held until its content (T590), so that the checks of a window shown before it (T569's early close, `lifetime`'s `.unheld` cases) still run, as on a platform that cannot hold one. For our checks only, never an app's choice: the launcher takes it from the app's environment once the native module has read it, so neither the app's code nor a program it starts has it. |
| `KIT_KEEP_INSETS` | `tests/lib/scroll_bar.py` | Keep the picture strips the scroll bar inset check measures. |
| `KIT_TEST_*`, `KIT_QUIET_FOR_MS`, `KIT_HOLD_BEFORE_RELEASE_MS` | `crates/core`, `crates/backend-rune` | The behaviour checks' hooks, in a module built with the `test-hooks` feature only, never in the image's: a fault or a delay put in on purpose. Each is described where it is read; `packages/cli/test/test-hooks.test.mjs` lists them and keeps them out of the image. |
| `KIT_PICTURES_OUT` | `packages/components/test/focusring.py`, `menu_ring.py` | Where they keep their pictures. |
| `KIT_A11Y_RECORD` | `tests/conformance/demo_checks.py`, `packages/components/test/assistive.py` | `1`: write the stored accessibility trees instead of comparing with them. |
| `KIT_EMOJI_GLYPHS` | `apps/prototypes/emoji-picker` | `font`: draw real emoji in a picture, where a stand-in is drawn otherwise. |
| `KIT_SLOW_RATIO`, `KIT_SPEED_REFERENCE` | `tests/conformance/speed.py` | When a runner counts as slow, and the file it is compared with (`docs/ci.md`). |
| `KIT_FS_VOLUMES`, `KIT_FS_SMALL`, `KIT_FS_DISK`, `KIT_FS_STICKS`, `KIT_FS_FULL` | `crates/core/src/fs` (tests), set by `tests/ci/fs-volumes.sh` | The file systems the file operations' tests run on; a test without its volume says it was skipped. |
| `KIT_AUTOCORRECT_DICTIONARIES` | `crates/autocorrect/tests/floors.rs` | The folder `fetch-dictionaries.sh` filled. |
| `KIT_SYSTEM_AGAIN`, `KIT_FAKE_UNITS`, `KIT_FAKE_GROUPS`, `KIT_FAKE_DECODER` | `system/` (the helper and its stand-ins) | The system helper's checks (`desktop/system/README.md`): how soon it asks again, and what stands for the units, the control groups and the picture decoder. |
| `KIT_JOB_FILES` | `tests/tools/remote` | In a hosted job: the folder whose files come back (`docs/remote.md`). |
| `KIT_MAC_LIST_FLICK` | `tests/conformance/mac_list.py` | The first flick tried, in points a move. Default 36. |
| `KIT_SCROLL_TRACE` | `tests/conformance/scroll_checks.py` | The headless scrolling tool. Default `target/release/examples/scroll_trace`. |
| `KIT_SWITCH_MIN_FREE_CORES`, `KIT_SWITCH_MAX_WAIT_MS` | `tests/conformance/switch_checks.py` | When a runner counts as too loaded to judge the switch timings (UNJUDGED). Defaults 2 cores, 15 ms. |
| `KIT_TS_COMPONENTS` | `crates/kit-macros/tests/ts_equality.rs` | The TypeScript side's component styles; without it the test compares nothing. `tests/style-conformance/run.sh` sets it. |
| `KIT_RESULTS` | `tests/style-conformance/run.sh` | Its output folder. |
| `KIT_LISTS_TMP` | `tests/bench/lists_mac.py` | Its scratch folder. |
| `KIT_HEAP`, `KIT_HEAP_V8` | `tests/bench/memory/heap.c`, `v8.mjs` | Where the memory bench's sampler and V8's own counts are written. `tests/bench/memory.py --heap` sets both. |
| `KIT_PROBE_OUT`, `KIT_PROBE_SECONDS`, `KIT_PROBE_SKIP_MEMORY` | `tests/tools/web-probe` | The web view measurements' output folder, how long `show` stays open, and skipping the memory pass. |
| `KIT_CI_LOGS` | `tests/ci/stage.sh`, `suite.sh` | The CI job's log folder. |
| `KIT_BOX_IMAGE` | `tests/ci/box.sh` | A base image to install everything in, instead of the prepared image or the pinned Fedora 44 of `tests/ci/box-base` (`docs/ci.md`). |
| `KIT_IN_BOX` | `tests/ci/box.sh` | `1`: already inside the container (the remote machine), run here. |
| `KIT_REMOTE_HOST`, `KIT_REMOTE_ROOT`, `KIT_REMOTE_SESSION` | `tests/tools/remote` | The remote machine, its checkout and its session. Kept in the gitignored `build/remote.env` of the main checkout, never in tracked files (`docs/remote.md`). |

## Building

| Variable | Read by | What it does |
| --- | --- | --- |
| `KIT_ADDON_LOCKED` | `crates/node-host/build-addon.sh`, `apps/canvas/dev/build-mac` | Set while a build holds the native module's lock, so a nested call does not wait on itself. |
| `KIT_ADDON_REUSE` | `apps/canvas/dev/build-mac` | `1`: take a native module already made from the same Rust inputs, here or by main's workflow, instead of building one. The previews and a worktree's pictures set it. |
| `KIT_ADDON_FEATURES` | `crates/node-host/build-addon.sh`, `apps/canvas/dev/addon-inputs` | Cargo features to add to the native module; the checks' build adds `test-hooks` and `kit-node-host/web`. |
| `KIT_MAC_PREPARED` | `apps/canvas/dev/build-mac` | Set while it holds its worktree's own lock (the packages, a module to reuse), so that its second start does not wait on itself. |
| `KIT_MAC_BUILD` | `apps/canvas/dev/mac-env.sh` | The root of the Mac's build state. Default under the repository's `build/`. |
| `KIT_RUNE_PATCH` | `apps/canvas/dev/build-mac` | Build the Mac canvas against a local checkout of the renderer's fork instead of the pinned revision. |

## The renderer's own variables, set by our scripts

These belong to the renderer, not to the framework, and appear outside `crates/backend-rune`
today: in the canvas package, the test library, the conformance suite and the dev scripts.

| Variable | Set by | What it does |
| --- | --- | --- |
| `RUNE_CPU_FIRST` | `packages/canvas/node/snapshot.mjs`, `control/session.mjs`, `tests/lib/kitapp.py`, the canvas's tests and dev scripts, `packages/components/test/perf.sh` | `only`: paint on the CPU (headless runs and checks); `off`: the GPU; unset: the renderer's choice. |
| `RUNE_GPU_BACKEND` | `apps/canvas/dev/guest-canvas.sh` | `gl`: OpenGL in the VM. |
| `RUNE_OPEN_INACTIVE` | `apps/canvas/dev/open-mac`, `tools/tasks/dev/open-mac`, `tests/conformance/canvas_checks.py` | Open the window without taking focus. |
| `RUNE_KEYBOARD_DISPATCH`, `RUNE_POINTER_DISPATCH` | `packages/components/test/input_at_once.py` | `batched`: keys, or presses and releases, go to the app with the window's next frame, for comparison (docs/threads.md, "Input at once"). Unset: when they arrive, on Linux. |
| `RUNE_FRAME_LOG` | `tests/bench/switch.py`, `tests/conformance/canvas_checks.py` | Per-frame timings by stage, with a native module built with the `frame-profile` feature. |
