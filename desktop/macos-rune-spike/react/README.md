# React and Tailwind on Rune, on macOS

The React layer's proof (`desktop/react-rune-spike` on branch `spike/react-rune`, commit
`f3b0694`) run natively on this Mac (Apple M5, macOS 27, Rune's Metal backend), with the same
pinned Rune revision and toolchain as the rest of this folder.

## Try it

```sh
dev/run.sh react          # production bundle on Node 26 (first run: builds the addon, ~3 min, and npm install)
dev/run.sh react bun      # the same on Bun
dev/run.sh react-dev      # Vite dev mode with React Fast Refresh: edit the scratch copy's app/src/*.tsx
react/check.sh node|bun   # in-app checks through Rune's inspect socket, results/react/check-*.json
```

`react/setup.sh` does the preparation, all under `build/macos-rune/`: it exports the folder at the
pinned commit with `git archive` (fetching the branch if the commit is missing), links our Rune
checkout where its `host/Cargo.toml` expects it (`../../rune-spike/rune`), copies our lock file,
builds the addon with toolchain 1.99.1 into our shared target folder, copies
`librune_react_host.dylib` to `rune_react_host.node`, runs `npm install` with the cache in
`build/macos-rune/npm-cache` (update notifier, fund and audit off), and builds `dist/app.mjs`.

## What macOS needed

Nothing in the React folder. No patch was required (`patches/` is empty; `setup.sh` applies any
`*.patch` placed there). The pieces the brief expected trouble from:

| Concern | What happened |
|---|---|
| Addon file name and loading | Cargo names the cdylib `librune_react_host.dylib`; copied to `rune_react_host.node` (as the Linux build copies the `.so`). `napi-build` already links it with `-undefined dynamic_lookup`, so `require` loads it in Node and in Bun unchanged. |
| Main thread | `dev/launch.mjs` calls `addon.run()` on the main thread and runs the app in a `worker_threads` worker: exactly what AppKit needs; no change. |
| `node:sqlite` / `bun:sqlite` | Both present in Node 26.15 and Bun 1.4.5; no change. |
| File watcher | `fs.watch` on a folder uses FSEvents on macOS; a write to the database from another process reached the live query in about 75 ms (`check-*.json`, `external_write_ms`). |
| Install scripts | npm ran two. esbuild's postinstall succeeded; the binary comes from the `@esbuild/darwin-arm64` package anyway. `fsevents` (an optional dependency) ran `node-gyp rebuild`, which **downloaded Node's headers from nodejs.org into `~/Library/Caches/node-gyp` (64 MB)** and then failed. The failure is harmless: the package is optional and nothing here uses it. I deleted that folder, and `dev/env.sh` now sets `npm_config_devdir` so a reinstall keeps it under `build/macos-rune/node-gyp`. |
| Window activation from a plain `node` process | Not changed and not tested by me (I may not take focus on this machine). winit makes the process a regular app and activates it at launch, so the window should come to the front; the Dock and the menu bar show the process as `node` (or `bun`) with a generic icon, since there is no app bundle. |

## Checks run (no system input; window opened inactive)

`react/check.py` drives the app only through Rune's inspect socket. Results in
`results/react/check-node.json` and `check-bun.json`; both runtimes pass every check:

- the task list renders from SQLite; a row inserted by another process appears (about 75 ms);
- a checkbox `click` action changes the tree; all six tabs mount through `click` actions;
- one own-window snapshot through Rune's `snap` (`results/react/react-node.png`, `react-bun.png`,
  1800x1400 at scale 2);
- footprint of the whole process after visiting every tab: 251 MB on Node, 239 MB on Bun
  (`footprint`'s phys_footprint, one run each, load average 2 to 7; not a measurement run).

`react/hmr.py` (dev mode): the Basics screen was on screen 431 ms after launch; an edit to
`app/src/Basics.tsx` reached Rune's tree in 189 ms, and the worker reported 95 ms from the file's
save to the presented frame (`results/react/hmr-node.json`).

One thing to know for automated checks on macOS: when the window is fully covered, macOS stops
its display link and Rune draws no frames, so updates that arrive from the worker after an
action are not committed and the inspect `tree` keeps an older revision (`wait` times out).
Rune's `snap` renders a frame offscreen in that state, so the checks call it to let a frame
happen. A visible window does not need this.
