# Files on the image

Files (`com.rougeos.Files`) ships directly in the OS image with Kit
([D203](../../decisions/D203-how-our-apps-are-built-and-delivered.md)).
The [development play set](../../os/elements/kit/play.bst) currently puts
the **prototype** in the same slot. Replace that input when adding this app.

## Offline build

Use the same source commit as Kit’s native module. Prepare the repository
root with [the image workspace resolver](../../os/files/kit-launcher/node-modules.mjs)
and the locked Kit build tools, including `ESBUILD_BINARY_PATH`. Every
folder matched by `apps/*` needs a package manifest, even a test workspace.

From that root, with `DESTDIR` set to the staging root, run this offline.

```sh
(
  set -eu
  cd apps/files
  node ../../kit/packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css
  app=${DESTDIR:?}/usr/lib/rouge/apps/files
  install -Dm644 package.json "$app/package.json"
  install -Dm644 dist/app.mjs "$app/dist/app.mjs"
)
```

Those two files are the complete app directory. Files adds no external
npm or Cargo packages. The bundle uses the workspace’s React, React
Reconciler and Scheduler. Kit supplies their licenses, the shared fonts
and the runtime. Keep [the Lucide and Feather notices](../../kit/packages/icons/LICENSE-lucide)
for bundled Kit icons at `/usr/share/licenses/rouge-kit/lucide/LICENSE`
even when the play set is absent. Files is MIT-licensed and carries no
other data files.

## Runtime

Run as the signed-in user with the standard Kit Node launcher, native
module and Wayland session.

```sh
/usr/bin/kit-react start --app /usr/lib/rouge/apps/files --size 980x600 --title-bar hidden
```

- Read and watch directory listings under `$HOME/user`, including hidden
  entries. Linux uses inotify and `/proc/self/fd` to enumerate opened
  directories without following links. Files does not read file contents.
- Create `$HOME/apps/com.rougeos.Files/data` privately (0700). Read and
  write `windows.sqlite` and its WAL and shared-memory sidecars there
  via Node’s SQLite support.
- No app-specific bus name, bus calls, network access, privileged helper
  or additional base service. A normal start opens a fresh window. Closing
  it retires its key and exits. Session end preserves the saved view.

## Planned activation

T552 will keep Files and its cache alive without a window. With Kit’s
T486 launch support, the process will own `com.rougeos.Files` on the
session bus. T519 covers the generated desktop entry, D-Bus service and
user unit in `app.slice`, plus the system app list. The current entry
does not support a windowless start.
