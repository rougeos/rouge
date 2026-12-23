# Files on the image

Files (`com.rougeos.Files`) ships directly in the OS image with Kit
([D203](../../decisions/D203-how-our-apps-are-built-and-delivered.md)).
The [development play set](../../os/elements/kit/play.bst) uses the
[Files element](../../os/elements/apps/files.bst) on the development
and test images. Select **Files** on the development strip to browse
Home (`~/user`). This read-only version opens folders and filters the
current listing by name. It cannot open documents or modify files.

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
module and Wayland session. The manifest sets the initial size to 980 × 600
points, the minimum to 680 × 360 and the system title bar to hidden.
The desktop entry, user unit and manual start all read those defaults.

```sh
/usr/bin/kit-react start --app /usr/lib/rouge/apps/files
```

- Read and watch directory listings under `$HOME/user`, including hidden
  entries. Linux uses inotify and `/proc/self/fd` to enumerate opened
  directories without following links. Files does not read file contents.
- Create `$HOME/apps/com.rougeos.Files/data` privately (0700). Read and
  write `windows.sqlite` and its WAL and shared-memory sidecars there
  via Node’s SQLite support.
- Kit owns `com.rougeos.Files` on the session bus for this process. The app
  needs no extra base service, network connection or privileged helper.
  Activating an open window leaves its selection intact. Activation
  without a window opens Home.
- Files declares `inode/directory`. For example, ask it to show a folder
  with `/usr/bin/kit-react start --app /usr/lib/rouge/apps/files --open "$HOME/user/Work"`.
  It opens one readable folder in Home, reusing the window if visible.
  A request for the current folder preserves the selection.
  With `opensWithin` set to `home`, Kit refuses a folder outside Home or
  a link that leads outside before raising or opening a window. The caller
  gets `com.rougeos.Launch.NotInHome` without a path. Kit also refuses
  regular files before delivery. Files still checks the location and
  readability itself and declines multiple paths, links and `..` steps.
- Closing the window retires only its key. The process keeps the watched
  listing cache alive. Session end preserves any open window’s state.

## Session activation

From the prepared `apps/files` directory, generate the three files for
T519 with `OUT` set to an empty staging directory.

```sh
node ../../kit/packages/cli/node/cli.mjs service-files --installed /usr/lib/rouge/apps/files --out "$OUT"
```

Install `applications/com.rougeos.Files.desktop` and
`dbus-1/services/com.rougeos.Files.service` under `/usr/share`, and
`systemd/user/app-com.rougeos.Files.service` under `/usr/lib`. The
desktop entry passes paths with `--files %F`. The user unit starts Files
in `app.slice` with `--windowless --from-bus`. Include the
ID in the system app list. Install the generated files unchanged.
