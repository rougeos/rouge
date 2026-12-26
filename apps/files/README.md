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
  node -p 'require("./package.json").kit.id' > "$app/app-id"
)
```

The launcher reads `app-id` to provision this app’s own folders. These
three files are the complete app directory. Files adds no external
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
- The launcher must provide a private data folder (0700) for this app ID.
  Files reads and writes `windows.sqlite` and its WAL and shared-memory
  sidecars in Kit’s `appFolders().data`. The installed database stays in
  `$HOME/apps/com.rougeos.Files/data`. Trial and development IDs each
  need their own folder. Files stops at startup if it has none.
  From a checkout, use `kit-react dev` for automatic provisioning under
  the development ID. A direct `kit-react start` needs `XDG_DATA_HOME`
  set to an existing data folder for the declared ID.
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
- Closing a browser retires its key and leaves the folder cache running.
  Quitting or ending the session keeps the saved rows for open browsers.

## Restoring a window

The window store keeps a row per window key in `windows.sqlite`. The
browser saves the folder, sort direction, exact selected keys and the
size at the end of a resize. Only a launch with a saved key restores that
window. Ordinary activation with no window starts fresh. Files can identify
the window on its first frame, but the desktop still has to return the
key on a later launch (T423, T426).

A saved name can only become a highlight after checking the identity of
its parent and the entry in that folder. An unavailable folder retains its
saved state. An unavailable entry or a replacement stays unselected.
Linux startup uses Kit’s `identifyEntries` to capture and compare opaque
identities in one batch per selection. If the volume cannot supply them,
or the app quits before capture finishes, the folder and sort order can
still return without a highlight.

The [window store](src/windowState.ts) upgrades older databases to
version 4 in one transaction.

| Version | What happens to an existing window |
| --- | --- |
| 2 | Its keys survive. Until Files has evidence of the original selection, no saved name is highlighted. |
| 3 | The sidebar starts visible with a saved width of 200 points. |
| 4 | The window uses the manifest size until a resize is saved for its key. |

An already open v1 connection can still update a row. A trigger clears
an old selection proof or pending capture if the folder or ordered keys
change, even if the old values later return. Sorting alone preserves it.
A positional v1 insert fails after upgrade. New inserts name their columns.
The store refuses a newer schema on open and checks for version 4 inside
each write transaction.

## Session activation

From the prepared `apps/files` directory, generate the session files
and the icon for T519 with `OUT` set to an empty staging directory.

```sh
node ../../kit/packages/cli/node/cli.mjs service-files --installed /usr/lib/rouge/apps/files --out "$OUT"
```

Install `applications/com.rougeos.Files.desktop`,
`dbus-1/services/com.rougeos.Files.service` and
`icons/hicolor/scalable/apps/com.rougeos.Files.svg` under `/usr/share`, and
`systemd/user/app-com.rougeos.Files.service` under `/usr/lib`. The
desktop entry passes paths with `--files %F`. Keep the generated fields
unchanged. Files accepts folders in Home, so the entry keeps
`DBusActivatable=true`. Kit versions with T1315 also set
`X-Rouge-OnBus=true` for the desktop launcher.

Include the ID in the system app list. The [Files element](../../os/elements/apps/files.bst)
links the user unit into `graphical-session.target.wants` to start Files at
sign-in. It runs in `app.slice` with `--windowless --from-bus` and stops
with the graphical session.

## Open and Save requests inside Files

`dialogRequest` shares the process's folder cache. Each request owns its
navigation, selection, sort order and optional Save name. It creates no
saved browser window. Keep each dialog's search and Back/Forward history
in its own Files view. Wait for a snapshot before showing the first
listing. Pass the state that was shown to `update` and `confirm`, including
the state used for a replacement prompt. Only an explicit Replace passes
`"replace"`. An old choice cannot confirm a later visit.

The caller's abort signal and the dialog's Cancel both cancel the request.
Dispose of outstanding requests before closing the shared cache on shutdown.
Confirmation returns one or more Home-relative Files keys. They can
contain internal byte names. Never use a display label as a key. The cache
rechecks the directory identity and timestamps. Changes that leave these
unchanged can go undetected. The listing check alone cannot pin a file
or reserve a destination.

The [request adapter](src/fileRequests.ts) passes the exact folder and
entry bytes and their identities to Kit’s `pinChoice`. Connect each
dialog’s `presented` callback to its own visible window and call the
adapter’s `confirm` directly from the user action. Kit checks whether
that action can confirm the choice. Only the winning pinned choice goes
back to Kit. The shipped browser does not yet present these dialogs or
serve desktop requests.
