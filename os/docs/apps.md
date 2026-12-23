# An app of ours in the image

How an app built on our framework gets into the image as a plain program, not a Flatpak (D203): its element, the three files the session starts it through, the list of system apps, the start at sign-in, and the checks. Files (`com.rougeos.Files`, `apps/files`) is the first, task T519. Settings comes next and follows this page.

Today the framework, and so every app on it, is in the TEST/dev image only (`os/files/product-absent`). An app's element goes into `os/elements/oci/test/stack.bst`; it moves to the product's stack with the framework.

## The pieces

| Where | What | Who |
| --- | --- | --- |
| `apps/<name>/README.md`, "on the image" | The app's offline build command, the files it installs, what it needs at run time | The apps coordinator |
| `os/elements/apps/<name>.bst` | The element: builds the app, installs it and its three session files | The OS coordinator |
| `os/files/apps/system-apps.list` | The ids of our own system apps, which may run with no window and no status icon | The OS coordinator, on the owner's word |
| `os/files/apps/at-sign-in.conf` | The drop-in for an app that the session starts at sign-in | The OS coordinator |
| `os/elements/oci/test/stack.bst`, `os/tools/own-elements`, `os/files/product-absent` | One line each | The OS coordinator |

## The element

Copy `os/elements/apps/files.bst`. What it does, in order:

1. **The same commit as the framework.** Its `git_repo` source is pinned to the commit `kit/node-host.bst` is pinned to, and its first build step refuses another (the native module's `source-commit`): an app's bundle talks to the module through its protocol. So the desktop's pin is now seven elements (`kit/node-host.bst`, `launcher`, `play`, `painter`, `system`, `rouge/compositor.bst` and each app's), moved together in one commit.
2. **The workspace.** `os/files/kit-launcher/node-modules.mjs` links the workspace's own packages (the root `package.json`'s `workspaces`, `apps/*` among them) and the build tools' npm packages (`kit/tools/*.bst`). There is no network in the sandbox and nothing comes from npm at build time. Every folder under `apps/` needs a `package.json`; kit's unit job runs the same resolver on every commit (`kit/tests/ci/image-resolver.sh`), so a tree it refuses is red there first.
3. **The declaration.** The app's `package.json` `kit` section is read and checked for what the element relies on: the id, a window, and `runsWithoutWindow` for an app that stays with no window.
4. **The build**, as the app's README says it: `kit-react build` from the app's folder, with `ESBUILD_BINARY_PATH` pointing at `kit/tools/esbuild.bst`'s binary.
5. **The three session files**, written by the framework's command from the declaration, into an empty folder:

   ```sh
   cd apps/<name>
   node ../../kit/packages/cli/node/cli.mjs service-files --installed /usr/lib/rouge/apps/<name> --out "$OUT"
   ```

   The element checks the few lines the session depends on and installs the files as written. It never writes or edits them: a fault in them is the framework's to fix (kit's `packages/cli/node/service-files.mjs`), reported to the desktop's coordinator.
6. **Installed**, root's and 0644:

   | Path | From |
   | --- | --- |
   | `/usr/lib/rouge/apps/<name>/package.json`, `dist/app.mjs` | the app; the launcher takes only a folder directly under `/usr/lib/rouge/apps` |
   | `/usr/share/applications/<id>.desktop` | the command: `DBusActivatable=true`, so a launcher that knows the interface calls the app on the bus |
   | `/usr/share/dbus-1/services/<id>.service` | the command: the bus starts the app through the user manager (`SystemdService=`), never by itself (`Exec=/bin/false`) |
   | `/usr/lib/systemd/user/app-<id>.service` | the command: the unit, in `app.slice`, named as spec 32 names an app's unit; for an app that runs without a window, started `--windowless` and restarted after a crash |

The bundle holds React, the reconciler, the scheduler and kit's icons; their licences are `kit/launcher.bst`'s, under `/usr/share/licenses/rouge-kit`. An app that bundles anything else installs its licence too.

The framework's own launcher checks, at each start, that the process holding the app's name runs in exactly `.../app.slice/app-<id>.service` when the image ships that unit (`kit/crates/backend-rune/src/bus.rs`, `IMAGE_UNITS`); a start from outside it (a terminal, the strip's opener) has the user manager start the unit and hands its launch over. So the unit must be at that path.

## Started at sign-in

An app that the owner has said starts at sign-in with no window (Files: D225, point 1) gets two more files from its element, and no change to the unit:

- `/usr/lib/systemd/user/graphical-session.target.wants/app-<id>.service`, a link to `../app-<id>.service`: the session's target starts it, at each sign-in and again after the compositor restarts;
- `/usr/lib/systemd/user/app-<id>.service.d/50-at-sign-in.conf` (`os/files/apps/at-sign-in.conf`): `After=` and `PartOf=graphical-session.target`, as spec 34 (section 3) asks of the desktop's own units. It starts once the compositor is ready, with `WAYLAND_DISPLAY` in the user manager's environment, and stops with the target: at the session's end, and while the compositor restarts.

The same unit serves a launch through the bus and a restart after a crash. Nothing is written per person.

## Its temporary folder

An app's element does nothing for this. The base's drop-in for every `app-*.service` of a user's manager (`os/files/presets/50-rouge-app-tmp.conf`, T657) gives it a folder of its own at each start, `$XDG_RUNTIME_DIR/app-tmp/<unit>`, mode 0700, names it in `TMPDIR` and removes it when the app stops. It is in memory: large work goes in the app's cache folder. Its path means the same to every program of the person, so an app can hand a file in it to another app.

The same drop-in sets `PrivateTmp=yes`: a path under `/tmp` or `/var/tmp` written in an app's code is the app's own too, and gone when it stops. No other program finds a file by such a path, so it is never handed over; `TMPDIR` is what an app uses.

What this changes for what the app starts: a user's manager gives an app a private `/tmp` through a user namespace that maps the person alone.

- A Flatpak app starts from it as before, and our own services still know the app for the person's program.
- `sudo` and `pkexec` do not work, and Podman has one id and not the person's range. A command that needs these, or the system's `/tmp`, is started through the person's service manager (`systemd-run --user`), which is outside.
- So an app of the image that is a terminal or an editor for containers needs its commands started that way, or a drop-in of its own that turns this off.

## The list of system apps

`/usr/lib/rouge/system-apps.list` (`os/elements/apps/system-apps.bst`): one app id a line, `#` comments. These are our own system apps (D85's refinement, spec 32 section 3.1): apps of the image that may run with no window and no status icon, and are left out of the list of what runs in the background. It holds Files alone (D225, point 2); another app goes on it only by name, on the owner's word.

Its element checks each id against the apps it is built with: an app under `/usr/lib/rouge/apps` that declares `kit.runsWithoutWindow`, with its unit in `/usr/lib/systemd/user`. So an app is added to the list and to the element's `build-depends` in one change.

What reads it: the session's background service (spec 32, section 3.1, and the caller check of section 1.2), which is not built yet. Until it is, nothing reads the file; it is shipped in the form `kit/docs/proposals/app-lifetime.md` (section 8, "The base system") gives.

## The checks

- **At build time**, in the element: the commit, the declaration, the three files' names and the lines the session depends on; in `system-apps.bst`, each id against the image's apps. `os/tools/own-elements check` (in lint) fails on an element in no cache list; `os/tools/product-absent` on an app element in a product image.
- **The desktop entries' MIME cache** (lint, both architectures, `os/tools/desktop-entries-check`; [desktop-entries.md](desktop-entries.md)): the app's entry is in it with no step of its own. An entry that declares `MimeType=` is checked to be found by GIO for each kind, and refused if a kind is an executable, a shared library or a desktop entry (T576); Files declares `inode/directory` (apps T557), and its element checks that the generated entry says `MimeType=inode/directory;` and that its Exec ends with `--files %F`.
- **In a running session**, integrity G8 (recorded by `t_play`, with G7, in the `graphics` group, x86_64), for Files:
  - before the session, as root: the image's own copy of the framework's command writes the three files byte for byte as installed; modes and owners; the link and the drop-in; the list; `desktop-file-validate` on the entry;
  - after sign-in: the unit active in `app.slice`, ordered after and part of `graphical-session.target` and wanted by it, its main process started `--windowless`, owning the app's name on the session bus, with no window;
  - before any launch, as the user: `gio mime inode/directory` names `com.rougeos.Files.desktop` as the default and among the registered applications; `gio open /usr`, outside Files' Home (`$HOME/user`), exits 0 and opens no window for 10 s, the same process still running (Files declines it and shows nothing);
  - an `Activate` on `org.freedesktop.Application` (busctl, as the user) opens one window in that same process; a second `Activate`, and the strip's opener (a start from outside the unit), reach the same process and leave the one window;
  - the app's data folder under `~/apps/<id>/` is the person's, mode 700;
  - every running app has its own temporary folder, named in `TMPDIR`, the person's, mode 700, and it is gone when the app stops; and a `/tmp` that no other program shares;
  - after `rouge-session stop`, the app is no longer running and its unit is neither active nor failed;
  - in the next session, with Files started again with no window: `gio open` of a folder made for the check under `$HOME/user` opens one window in the same process, and Files' database (`windows.sqlite`, table `open_windows`, read-only as the user) gains one row whose path is that folder. The window's title is recorded, not judged.
  - at the end of that session (after G10), a cold start: with `KIT_TRACE_LAUNCH=1` set in the user's manager for that start only, Files' unit is stopped and the session's `Activate` makes the bus start it; one window opens in a new process that owns the name. G8 prints that start's two trace lines from the unit's journal, `first-commit` (the first batch with content applied to the open window) and `first-frame` (the frame that put it on screen), each with its `ms` from the launcher's start (`KIT_LAUNCHED_AT`), or "not seen" for a line that did not come within 30 s. The figures are recorded, not judged: under software rendering in a VM they say little (T633, kit T590). Reading them:
    - only the process is cold: Files ran before in the same boot, so its files are in the page cache;
    - `KIT_LAUNCHED_AT` is set once the launcher's JavaScript runs, so the unit's fork, the `kit-react` script and Node's own start are not in the figure;
    - at 96c35739 one window can write each line twice, under a millisecond apart; G8 prints the first of each, and all the lines after them. The first reading was 103.2 ms and 134.7 ms (base run 51263598847, x86_64).

  For the next app, add its id to the same checks, or a G-numbered record of its own in the same session if it needs more.

  On aarch64 no integrity job runs in CI (no KVM on the hosted runners). G7 to G10 are run by hand on the Mac's VM (`os/tools/mac-vm test G7`, [mac-vm.md](mac-vm.md)): all four passed on 2026-12-23 with the aarch64 TEST image of main's run 51227671453 (the desktop at 0b640296).

- **A sandboxed caller**, integrity G10 (task T591, kit T584; recorded by `t_play` in G8's second session): the tests' Flatpak app, given a talk to `com.rougeos.Files` for that run only (a grant file in the machine's `/var/lib/rouge/flatpak/grants/` and `flatpak run --talk-name`; the image's ceiling has no such line), calls `Activate` with `gdbus` from inside its sandbox. With Files running, the answer is the error `com.rougeos.Launch.Sandboxed`, no window opens and the process is the same. With Files stopped, the bus starts its unit for that call, the start refuses it the same way, and no window opens. The session's own `Activate` after them is taken, with one window. What the bus's start does after its refusal is recorded only.
- **A private `/tmp`**, integrity G11 (T657; same session): Files' own `/tmp`, and a file system mounted after its start; from a unit with an app's name, a Flatpak app started, a file of its `TMPDIR` handed to it, and the example service's word on who calls; and a call to Files through a filtered bus by a program in no sandbox's scope, refused.

Not checked yet (app-lifetime.md, section 8, "The base system", items 3 and 4): a Flatpak app's own `Activate` the same way, and a sandboxed caller on each other way Flatpak starts a process (`flatpak-spawn`, the portal's sub-sandboxes). They need a Flatpak test app that is D-Bus activatable.

## The helper for system values

An app that reads a system value (the battery, the sound output: `@rouge-kit/system`, D228) starts the framework's helper `kit-system` as its child, on a pipe. `kit/system.bst` builds it from `kit/system`, a Cargo workspace of its own, at the same commit as the module (its first build step refuses another), and installs it as `/usr/lib/rouge/kit/kit-system`, root's and 0755: beside the native module, in the folder the launcher's `KIT_ADDON` names, where the package looks for it. It holds no privilege, opens no socket and takes no bus name; it reads UPower on the system bus and runs `/usr/bin/pw-dump` and `/usr/bin/wpctl` as the app's user, and links glibc and libgcc_s only. The image's launcher clears `KIT_SYSTEM_HELPER` and `KIT_SYSTEM_TOOLS`, which in a checkout name another helper and other sound tools. An app's element needs nothing for it: the helper is in every image that has the framework.

- Its crates: all of the lock's are vendored (Cargo resolves a lock for every platform, so a folder with only the compiled ones fails an offline build); the build fails if the crates compiled are not exactly the list of record in `kit/system/README.md`, which the framework's coordinator keeps with the lock. Their licence files go to `/usr/share/licenses/rouge-kit-system`.
- Its check: integrity G9, recorded by `t_play` with G7 and G8: where it is, its mode, owner and capabilities, what it links, the two sound tools; then, as the signed-in user, `kit-system power` and `kit-system sound` each print their protocol line and a line of the exact shape within a second, and end when their input closes.

## Moving the pin

The seven elements move together (point 1 above), and `delivery/test-app.bst` with them ([app-delivery.md](app-delivery.md)): eight refs. `os/tools/bst source fetch kit/node-host.bst` after moving the refs prints the new digest of the native module's vendored crates if the workspace's lock changed ([cargo-source.md](cargo-source.md)). A fetch that finds the vendored crates already in the cache does not compute the digest again, so a stale one can pass: `os/tools/bst source track` of the three elements with Cargo sources (`kit/node-host.bst`, `kit/system.bst`, `rouge/compositor.bst`) vendors again and writes the digest, and moves their `git_repo` refs to the remote's head, which are then set back to the pin. A change of `kit/system/Cargo.lock` comes with a change of its README's list, which the helper's build holds it to. Then read `kit/docs/changes.md` since the old pin for what the image's tests read (app ids, window flags now in package files, colours), and the app's README for a changed build command.
