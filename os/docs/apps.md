# An app of ours in the image

How an app built on our framework gets into the image as a plain program, not a Flatpak (D203): its element, the three files the session starts it through, the list of system apps, the start at sign-in, and the checks. Files (`com.rougeos.Files`, `apps/files`) is the first, task T519; Settings (T2387) is the second.

Today the framework, and so every app on it, is in the TEST/dev image only (`os/files/product-absent`). An app's element goes into `os/elements/oci/test/stack.bst`; it moves to the product's stack with the framework.

## The pieces

| Where | What | Who |
| --- | --- | --- |
| `apps/<name>/README.md`, "on the image" | The app's offline build command, the files it installs, what it needs at run time | The apps coordinator |
| `os/elements/apps/<name>.bst` | The element: builds the app, installs it and its three session files | The OS coordinator |
| `os/files/apps/system-apps.list` | The ids of our own system apps, which may run with no window and no status icon | The OS coordinator, on the owner's word |
| `os/elements/oci/test/stack.bst`, `os/tools/own-elements`, `os/files/product-absent` | One line each | The OS coordinator |

## The element

Copy `os/elements/apps/files.bst`. What it does, in order:

1. **The same commit as the framework.** Its `git_repo` source is pinned to the commit `kit/node-host.bst` is pinned to, and its first build step refuses another (the native module's `source-commit`): an app's bundle talks to the module through its protocol. So the desktop's pin is now twelve elements (`kit/node-host.bst`, `launcher`, `play`, `painter`, `lock`, `system`, `rouge/compositor.bst`, `delivery/test-app.bst`, `delivery/app-store.bst`, `delivery/cosmos.bst`, `apps/onboarding.bst` and each app's), moved together in one commit.
2. **The workspace.** `os/files/kit-launcher/node-modules.mjs` links the workspace's own packages (the root `package.json`'s `workspaces`, `apps/*` among them) and the build tools' npm packages (`kit/tools/*.bst`). There is no network in the sandbox and nothing comes from npm at build time. Every folder under `apps/` needs a `package.json`; kit's unit job runs the same resolver on every commit (`kit/tests/ci/image-resolver.sh`), so a tree it refuses is red there first.
3. **The declaration.** The app's `package.json` `kit` section is read and checked for what the element relies on: the id, a window, and `runsWithoutWindow` for an app that stays with no window.
4. **The build**, as the app's README says it: `kit-react build` from the app's folder, with `ESBUILD_BINARY_PATH` pointing at `kit/tools/esbuild.bst`'s binary.
5. **The three session files and the icon** (`kit.icon`), written by the framework's command from the declaration, into an empty folder:

   ```sh
   cd apps/<name>
   node ../../kit/packages/cli/node/cli.mjs service-files --installed /usr/lib/rouge/apps/<name> --out "$OUT"
   ```

   The element checks the few lines the session depends on and installs the files as written. It never writes or edits them: a fault in them is the framework's to fix (kit's `packages/cli/node/service-files.mjs`), reported to the desktop's coordinator.
6. **Installed**, root's and 0644:

   | Path | From |
   | --- | --- |
   | `/usr/lib/rouge/apps/<name>/package.json`, `dist/app.mjs` | the app; the launcher takes only a folder directly under `/usr/lib/rouge/apps` |
   | `/usr/lib/rouge/apps/<name>/app-id` | the declaration's id, one line, written by the element: with it the launcher gives the app [its own folders](#the-folders-of-an-app). A piece of the desktop's shell has none |
   | `/usr/share/applications/<id>.desktop` | the command: `X-Rouge-OnBus=true`, by which our launcher calls the app on the bus. Every other launcher runs `Exec`, since one that ends at once cannot be identified by the app (T1315). An app with `kit.opensWithin` says `DBusActivatable=true` too, so that its caller hears a refusal (D504) |
   | `/usr/share/dbus-1/services/<id>.service` | the command: the bus starts the app through the user manager (`SystemdService=`), never by itself (`Exec=/bin/false`) |
   | `/usr/lib/systemd/user/app-<id>.service` | the command: the unit, in `app.slice`, named as spec 32 names an app's unit; for an app that runs without a window, started `--windowless`, restarted after a crash, ordered after `graphical-session.target` and stopped with it |
   | `/usr/share/icons/hicolor/scalable/apps/<id>.svg` | the command: the app's icon, which its entry names (`Icon=<id>`; T869) |

The bundle holds React, the reconciler, the scheduler and kit's icons; their licences are `kit/launcher.bst`'s, under `/usr/share/licenses/rouge-kit`. An app that bundles anything else installs its licence too.

The framework's own launcher checks, at each start, that the process holding the app's name runs in exactly `.../app.slice/app-<id>.service` when the image ships that unit (`kit/crates/backend-rune/src/bus.rs`, `IMAGE_UNITS`); a start from outside it (a terminal, the strip's opener) has the user manager start the unit and hands its launch over. So the unit must be at that path.

## Started at sign-in

An app that the owner has said starts at sign-in with no window (Files: D225, point 1) gets one more file from its element, and no change to the unit:

- `/usr/lib/systemd/user/graphical-session.target.wants/app-<id>.service`, a link to `../app-<id>.service`: the session's target starts it, at each sign-in and again after the compositor restarts.

The unit itself says `After=` and `PartOf=graphical-session.target`, as spec 34 (section 3) asks of the desktop's own units: the framework's command writes both lines for an app that runs without a window (T574), and the element checks them. So the app starts once the compositor is ready, with `WAYLAND_DISPLAY` in the user manager's environment, and stops with the target: at the session's end, and while the compositor restarts. G8 kills the compositor four times and sees it (`os/tests/follows-session-guest.py`, T1032).

The same unit serves a launch through the bus and a restart after a crash. Nothing is written per person.

## An app with no background life

Settings (`com.rougeos.Settings`, `apps/settings`, T2387) ends with its last window, and so does Task Manager (`com.rougeos.TaskManager`, `apps/task-manager`, T853). Their elements are Files' with less in them:

- `kit.runsWithoutWindow` is refused, and the unit's `ExecStart` must not have `--windowless`. The framework's command then writes no `After=`, `PartOf=` or `Restart=`;
- no link in `graphical-session.target.wants`, and no line in the list of system apps;
- it opens no kind of file (no `kit.opens`), so its entry is not `DBusActivatable`. `kit.links`, its own `rouge-settings:` links, needs nothing from the element.

In the check (integrity G7) it is opened by its name in the launcher and on the session bus, and Control with W must leave neither window nor process.

## Its temporary folder

An app with an `app-id` has `~/apps/<id>/tmp` in `TMPDIR`, on disk ([The folders of an app](#the-folders-of-an-app)). What follows is for every other program that runs in an `app-*.service`, and for an app whose `tmp` could not be made.

An app's element does nothing for this. The base's drop-in for every `app-*.service` of a user's manager (`os/files/presets/50-rouge-app-tmp.conf`, T657) gives it a folder of its own at each start, `$XDG_RUNTIME_DIR/app-tmp/<unit>`, mode 0700, names it in `TMPDIR` and removes it when the app stops. It is in memory: large work goes in the app's cache folder. Its path means the same to every program of the person, so an app can hand a file in it to another app.

A unit does not set `PrivateTmp=`. In a user's manager that puts the app, and all it starts, in a user namespace where root's files look like nobody's. The framework takes launches there (T661), but what the app starts breaks (tried on the image, T657):

- a Flatpak app started from it is granted nothing: the permission ceiling is read only from files that are root's;
- `sudo`, `pkexec` and Podman fail.

The refusal is right: the ceiling cannot tell root's files from anyone's there. So no app has it, Files included, though Files starts nothing yet: it is the app that will open files in others. It can come back once the desktop's opener starts apps through the person's service manager, outside the app's namespace.

## Work that should finish before the session ends

An app that copies, exports or uploads tells the login service so, for as long as the work runs (T859). Then the desktop can ask the person before a sign-out, a restart or a shutdown: finish first, or end now.

- When the work begins: `Inhibit("shutdown", name, text, "block-weak")` on `org.freedesktop.login1`. The text says what is running, in the person's language: "Copying 214 photos". Any program of any account can read it, so it never holds the name of a file, a folder, a disk or a person.
- When it ends: close the file descriptor that the call returned. If the app crashes, the line goes with it.
- One line for all the work of an app, not one for each file. No line while nothing runs.

It is a question and not a guarantee. When the person chooses to end, the app gets SIGTERM and is ended by force 5 s later (30 s at the very most, for a unit that states a longer limit of its own), and a power cut asks nobody: the work must be safe to stop at any moment. An app on our framework does this through the framework once it offers it (T858) and does not call the login service itself. The rules of the desktop's side are in [specs/34-session.md](../../specs/34-session.md), section 5.

## Ending an app from outside

A program of the system that ends an app (a task manager, the dialog for a full memory) stops the app's units in the person's service manager: `app-<id>….service` for an app of ours, every `app-flatpak-<id>-*.scope` for a Flatpak. An app can have more than one scope.

Not `flatpak kill`: with Chromium it left a helper process and its scope behind each of the three times it was tried on the test PC on 2026-12-25 (about 25 MB, no window, and `flatpak ps` does not list it), so the app still looks as if it ran. Stopping the units left nothing.

A stop of a scope sends SIGTERM to all its processes at once. The one that carries a Flatpak app's bus messages (`xdg-dbus-proxy`, with the `bwrap` around it) ignores it (patch `os/patches/flatpak/0015`, T2292): the app can still use the bus while it ends, and the proxy goes by itself once the app has gone.

## What an app may have on the message bus

A Flatpak app's programs reach the session bus and the system bus through one `xdg-dbus-proxy` for each start of the app. The bus's own limits are for one connection ([session-bus.md](session-bus.md)); the proxy has a limit for each app, over all its connections to both buses and to the accessibility bus (patch `os/patches/xdg-dbus-proxy/0001`, T2619):

| What an app may have at the same time | Limit | At the limit |
| --- | --- | --- |
| Connections | 64 | The new connection is closed |
| Match rules | 2048 | `org.freedesktop.DBus.Error.LimitsExceeded` |
| Bus names owned or waited for, without the connections' own | 64 | the same |
| Calls waiting for a reply | 1024 | the same |

A call that wants no reply is dropped instead of answered. One line in the journal at the first refusal of a start names the app: `xdg-dbus-proxy: <app id> reached its limit of 64 connections; refused`.

- A rule is given back by a `RemoveMatch` with the very text it was added with. The bus also takes the same rule written another way; the proxy then goes on counting it.
- A rule or a name that the bus refuses to a call that wants no reply stays counted.
- A name asked for without `DO_NOT_QUEUE`, or by a call that wants no reply, stays counted until it is released, also when another program takes it.
- An app that is given the whole of a bus (`--socket=session-bus`, `--socket=system-bus`), which the image's ceiling does not give, has no proxy for it and no such limit, and a program outside a sandbox has none.
- A call to a program that hangs counts until that program answers or ends. A time limit of the app's own gives nothing back: it sends nothing to the bus, and neither bus ends a waiting call by itself. So an app that asks a hung service again and again without end reaches the 1024, and then every call of it that wants a reply is refused; an app that gives up after a few tries stays far below.
- Each start of an app has its own limits.

Test F34 checks it on an image.

## Where its windows were

Our compositor offers every app, sandboxed or not, `xdg_session_manager_v1` version 1 (`xdg-session-management`; T426, step 1). An app that names its windows through it gets each one back at the size, place and mode it had. It learns nothing of another app's. What is kept is ids, names and numbers, never a title or a path, in the compositor's own folder in the person's state folder (`~/config/xdg/state/rouge-compositor/windows.json`, part `G19`). The protocol, the limits and the file are in [the compositor's README](../../desktop/compositor/README.md). Our framework does not name its windows yet (T426, step 2).

## What the compositor offers an app in a sandbox

Flatpak gives each start a socket of its own through the compositor's security context (`wp_security_context_manager_v1`), so the compositor knows which app is asking and offers it only its part of what it has (the desktop's [design](../../desktop/compositor/docs/proposals/security-context.md); the table is `desktop/compositor/src/globals.rs`). The portal's sub-sandboxes get the same. A compositor without the protocol would get the ordinary socket from Flatpak, and nothing would say so.

The list is [`os/tests/offered-globals`](../tests/offered-globals): each Wayland global, who is offered it (every program, every program but a sandboxed app, the shell's own pieces, or one named program of the desktop), who ruled that ([D240](../../decisions/D240-what-every-app-may-do-on-the-desktop.md) for most of an app's), and the highest version looked at. The one for text input is offered only once a person has added a typing method ([D469](../../decisions/D469-programs-may-take-text-from-a-typing-method.md)). Some names say "not ruled" or "open": they are offered as the table has them, and nobody has decided it.

Two checks hold it:

- `os/tools/offered-globals-check`, in the first minute of every run, with no image: names and who is offered each, against the table at the commit `os/elements/rouge/compositor.bst` pins. So a move of the pin that brings a new global changes the list in the same commit. It does not see versions.
- Integrity G21 (`os/tests/offered-guest.py`), in the running image: what a program, a Flatpak app and a portal's sub-sandbox each find, by name both ways and by version, and that the compositor knows the two sandboxed ones by the app's id.

A new global, or a new version of one, is not added to the list to make a check pass: a new version can bring new requests. It is looked at, and who may have it is ruled first.

The socket `inherit-wayland-socket`, which hands an app a connection its starter already had, is never given: no ceiling may list it (`os/tools/flatpak-ceiling-lint`), and G21 sees that an override and `flatpak run --socket=` do not give it.

## The video decoder

An app that may use the graphics card is also given the computer's video
decoder, where the image's device rules list one, and never the camera
(D442; `os/docs/flatpak-ceiling.md`). The decoder's files go with the person
in front, as the camera does: a background person's app decodes new video
with the processor.

## The folders of an app

An app's files are in `~/apps/<id>/` (T756, [D513](../../decisions/D513-app-data-cache-and-temporary-folders.md)). For a Flatpak, `flatpak run` makes the folders (`FLATPAK_APP_DATA_DIR=~/apps/{id}` and the patches `0005` and, for `home/`, `0016` in `os/patches/flatpak/`); for an app of the image, the launcher does (`os/files/kit-launcher/kit-react`), at each start that finds one missing.

| Folder | The app's variable | In history and backups | An app of the image |
| --- | --- | --- | --- |
| `data/` | `XDG_DATA_HOME` | yes | the same |
| `cache/` | `XDG_CACHE_HOME` | no | the same |
| `tmp/` | `TMPDIR`, and a Flatpak's `/var/tmp` and `/tmp` | no | the same, but `/var/tmp` and `/tmp` are the system's |
| `reserved/` | `ROUGE_RESERVED_DIR` | no | the same |
| `config/` | `XDG_CONFIG_HOME` | yes | the session's settings folder |
| `.local/state/` | `XDG_STATE_HOME` | yes | the session's state folder |
| `sandbox/` | `FLATPAK_SANDBOX_DIR`, files shared with a sub-sandbox | yes | none |
| `home/` | `HOME`: it stands where the person's Home would be | yes | none: it has the person's |

### An app of the image

- **Whose they are.** The id is the image's (`app-id`, beside the bundle), whatever the environment or the arguments say. Every start goes through the launcher: the app's unit, its desktop entry, a terminal. The app has no sandbox, so the folders are a convention and not a barrier.
- **How an app asks for them:** `appFolders()` of `@rouge-kit/system`, never the variables. It says when there is none (its answer for `reserved/` is the framework's half, T2063).
- **When one cannot be had** (no room for a subvolume, a link or a file in its place), the app starts all the same. That variable is as the session has it (`ROUGE_RESERVED_DIR` is not set), `appFolders()` answers `undefined`, and the journal has a line that names the folder. No link is followed, and nothing in its place is changed. A `cache/` that history would keep is not given, and no plain folder stands in for `reserved/`.
- **The session's own values** are beside the app's, in `HOST_XDG_DATA_HOME` and `HOST_XDG_CACHE_HOME` (empty where the session sets none). The session's data folder is also first in `XDG_DATA_DIRS`, so that the handlers, fonts and icons that the person added are found.
- **What the app starts.** A helper for its own work inherits the app's folders. Another program must not: it would keep its files in the app's folder, and Flatpak would work out an app's `xdg-data` and `xdg-cache` permissions from it. So a file is opened with the framework's opener, which starts the program with the session's own values. An app that runs a person's commands, such as a terminal, gives them the two `HOST_` values back under their plain names, and no `TMPDIR`.
- **What a library writes** in `XDG_DATA_HOME`, such as a handler that GIO adds, lands in the app's folder, where the session does not look.
- **What it costs:** with `data/`, `cache/` and `tmp/` there, about 1.5 ms a start, 4 to 5 ms on a busy machine (300 starts each way on the build machine, 2026-12-23). `reserved/` adds about 0.4 ms, the reading of its mark: a median of 1.69 ms to Node without it and 2.09 ms with it, against 1.22 ms for a piece with no folders (300 starts each, taken in turns, the build machine idle, 2026-12-27).

### Both

- **What a Flatpak sees.** Each of the seven is a mount of its own, 0700 (`reserved/` only where it is as it should be). The rest of `~/apps/<id>/` is hidden: `app.toml` (the app's record) and `.ld.so/` (Flatpak's cache of the app's library list). An app cannot replace one of the seven by a link. `--persist` keeps its folders in `data/`. `home/` is shown as the app's Home alone (below).
- **A Flatpak's own Home (`home/`, T2297, [D448](../../decisions/D448-every-app-has-a-home-of-its-own.md)).** What an app saves in its Home, by a Save dialog of its own or without asking, is there at its next start. Before, that Home was in memory and went with the app.
  - It is an ordinary folder, 0700, opened as the others are: with a link in its place the app does not start. It is made at an app's first start after the update.
  - The app has it as its Home only. `~/apps/<id>/home` is not there for it.
  - The person's own Home is no more to be seen than before. What an app is given of it (`user/`) is mounted in this Home, beside `apps/` and `config/`, which hold what they always did. Those two are in memory: what an app writes directly in them goes with it, as before.
  - On the disk each of these leaves an empty folder of its name in `home/`, and so does a folder that the app declares.
  - An app that had `user/` at one start and not at the next finds an empty folder there that it cannot write. So it cannot take the folder for the person's and save in its own Home what it says is in theirs. The name is not removed: that would take the person's folder from a copy of the app that still runs with it.
  - An app without `user/` may make a folder of that name itself, and its files there are kept. When the person's folder comes to stand there, the app's is renamed to `user.set-aside`, so that nothing is hidden, and the journal says so. While another copy of the app runs, that waits for the next start.
  - A folder that an app declares (`--persist`) stays in `data/`. If the app had left a link, a file or a folder with something in it in its place in `home/`, that is renamed to `<name>.set-aside`, not followed and not deleted, and the journal says so.
  - Flatpak leaves out a declared folder below one that the person's Home does not have, such as `.local/share/x`. Such a folder went with the app before. It is now a folder of `home/` like any other, and kept.
  - An app that declares its whole Home (`--persist=.`) has it in `data/`, as before, and gets no `home/`.
  - Copies of the app that run at once share it, and so does one that the app starts through the portal. One started shut off (`--sandbox`) has a Home in memory.
  - The file portals do not know the folder: an app cannot hand a file in its Home to another app by the "open with" portal. It could not before either.
- **The app's own secret (D418, T1536).** `~/apps/<id>/secret`, 64 bytes, made by `rouge-secrets` when the app first asks the portal for it (`os/services/secrets/`). The app does not see the file. It goes where the folder goes: deleted with `--delete-data`, back with a restore. An Electron or Chromium app does not yet use it for its own cookies and passwords, which it locks with a key built into it: what protects those is that no other app can read the folder, and the folder's encryption.
- **Out of history.** `cache/`, `tmp/` and `reserved/` are btrfs subvolumes, which a snapshot of `apps` leaves out. The app's start makes them, as the person, if they are missing. It also repairs the empty placeholders of a restored snapshot, and replaces a plain folder by a subvolume, whose files are then lost. Off btrfs `cache/` and `tmp/` are plain folders, and there is no `reserved/`. A Flatpak's start also replaces a link or a file at one of the three by the folder; a link's target is not touched.
- **Room set aside (`reserved/`, T2062, [D554](../../decisions/D554-window-state-reserve.md)).** For the small database that remembers windows, which has to take a small change on a full account.
  - The folder is marked no-copy-on-write, so that room set aside in a file there stays the file's own. The mark is set while the subvolume is empty and has another name: it is never at `reserved/` without it.
  - One found without the mark, as a copied or restored account leaves, is made anew. What it held is deleted, and the journal says so.
  - `ROUGE_RESERVED_DIR` not set is an ordinary answer: the framework says that no room is set aside, and does not fall back to `data/`. A value from another app is always cleared. A sub-sandbox started with `--sandbox` has none, as it has none of the app's folders.
  - The folder has no checksums, so the framework checks the database as it opens it and starts a new one if it is damaged. Only what may be lost goes there.
  - With the account's data space full the folder is still made, since a subvolume takes metadata. With that used up too it may not be, and the app starts without it; the next start tries again.
  - Setting the room aside is the framework's. An app could keep other things there, out of history, as it can in `cache/`; nothing limits its size.
- **A Flatpak's `/tmp` (T2546, [D474](../../decisions/D474-temporary-files-in-one-folder-for-ten-days.md); patch `os/patches/flatpak/0019`)** is `tmp/` too. It is 0700 and the person's, as the `/tmp` it had before was, and `nosuid,nodev` as the person's folder is; programs can be run from it.
  - Copies of the app that run at once, and what it starts through the portal, share it, as they shared the one before. A copy started with `--sandbox` has a `/tmp` of its own in memory. An app given the host's `/tmp` (`--filesystem=/tmp`, which the image's ceiling gives to none) has that one. `--filesystem=host` does not take in `/tmp`.
  - Flatpak mounts over `/tmp/.X11-unix` at each start. A link or a file left there is removed first.
  - **What an ended app left that says it is running goes before its next first start (T2802; patch `0022`).** In its sandbox an app has the same process number each time, so an old lock would name a living process. When no copy runs, the top of `tmp/` loses its sockets, and the files named `*.lock`, `*-lock`, `*lockfile` or `*.pid` that are empty or begin with a line that is a number. Other files, a `Cargo.lock` among them, subfolders and links stay. A second copy, started while one runs, removes nothing, and a start waits about 3 s at most for another's clearing.
    - Not covered: a lock in a subfolder, one that is a folder or a link, one with other words in it, and one outside `tmp/`.
  - A socket's path has 108 bytes at most; inside the app it is the short `/tmp/…`.
  - A player's picture that an app names by a path in `/tmp` is read from this folder (`desktop/system/artwork`).
- **When `tmp/` is emptied (D474).** Closing an app, a crash, or signing out and in again deletes nothing.
  - At a person's first sign-in after a restart, before any app starts: `rouge-app-tmp-empty.service` in their service manager, which leaves a mark with the kernel's boot id in `~/config/xdg/state/rouge-app-tmp/` and does nothing while it is there. What it removes is in `/usr/share/rouge/app-tmp/empty.conf`. No link is followed.
  - While they are signed in, their manager's daily `systemd-tmpfiles-clean.service` deletes what nothing has touched for 10 days, so that a computer that only sleeps is covered. It runs `/usr/libexec/rouge/app-tmp-clean` after its usual cleaning (`os/files/presets/rouge-app-tmp-clean`).
  - **A running app's folder is left alone as a whole.** Running: the person's manager has an active `app-*` unit with its id (a Flatpak's scope, an app of ours' service). `systemd-tmpfiles` cannot see that a sandboxed app still listens on an old socket there, and removes it; a lock taken with `fcntl` does not hold it off. So the age rule is not a line in `user-tmpfiles.d`. Without the list of units nothing is cleaned.
  - Not covered: an app that starts between that look and the cleaning, and an app of ours run without a unit named after it (from a terminal).
  - **Sign-in waits for the emptying:** 1.6 to 2.4 s with 100,000 small files, against 0.2 s with an empty folder (a build machine, 2026-12-29).
  - A file in a folder that an app made read-only is not removed.
- **Moving files.** A rename between two of the folders fails ("Invalid cross-device link"): a program copies instead. Write a file's temporary copy beside its destination.
- **`flatpak uninstall --delete-data <id>`** deletes the whole folder, the record included. Without an id it does so for every folder in `~/apps` that holds a `data/` and is not an installed Flatpak. That takes in Files and any app that waits to be installed again after a restore, so nothing of ours runs it.
- **An app that its maker renamed.** At the first start under the new id, Flatpak moves the old folder to the new name, `app.toml` included, and leaves a link at the old one. It does so only if the new folder does not exist yet. So the store must not write `app.toml` in the new folder before that start: the app would begin with no data of its own.
- **A test account from before this change** starts its Flatpaks afresh. Their old files stay in `~/apps/<id>/data/` under `data/`, `config/`, `cache/` and `.local/`, and may be deleted by hand. Nothing moves them. Files' database does not move.

## Nothing is installed for the whole machine

A Flatpak is installed in a person's account (`~/config/flatpak`) and nowhere else. Flatpak's system helper, which installs for the whole machine, is not in the image: not its program, its unit, its bus name, its polkit actions and rule, nor its user. `os/elements/rouge/flatpak.bst` leaves it out, and `os/tools/flatpak-ceiling-lint no-helper` checks each image, for the sources too.

- **`flatpak install <app>`** goes to the account.
- **Sources** are the account's too. The image has none for the whole machine: with a second Flathub there, Flatpak asks which of the two is meant, or fails. The one that each account gets is `/usr/share/rouge/flatpak/remotes/flathub.flatpakrepo`.
- **With `--system`** it ends in an error, for an administrator too: "No remote refs found", or "Permission denied" for a file. Test `F2` of `os/tests/accounts.py` checks it.
- **`/var/lib/flatpak`** holds the image's overrides, which our Flatpak applies to every account's apps (D108). It is in memory, and new at every start.

## The ids kept for the image's own apps

An app installed as a Flatpak may not take an id of ours (T527, D227). The list is `/usr/share/rouge/flatpak/reserved-ids` (`os/files/flatpak/reserved-ids`), in every image: one name a line, today `com.rougeos`, which stands for itself and every name under it. Our Flatpak holds to it (`os/patches/flatpak/0007`).

- **Where they come from.** An app, a platform or an extension under such an id is started only from the Flatpak installation the image carries, `/usr/share/rouge/flatpak/core`. That path is compiled in: no variable and no file in `/etc/flatpak/installations.d` moves it. The TEST/dev image carries it (T515, [app-delivery.md](app-delivery.md), "The image's own installation"); no product image does yet.
- **Their updates.** Until T2312 is built, our apps change with the system's updates only, and a copy from our own source is refused too.
- **With what.** The app's platform, and the extensions of both, are looked for in that installation alone. `--app-path`, `--app-fd`, `--usr-path`, `--usr-fd` and the portal's forms of them are refused, an empty `/app` included.
- **Installing.** Nothing under such an id is installed or updated anywhere else. It is refused as soon as the id is known, whether it comes from a source, a `.flatpakref`, a bundle or an image: before a source is added, and before it is downloaded.
- **A new name.** A source can say that an app has a new name, and Flatpak then installs that one in its place and moves the data to it. It does neither for an id of ours, and downloads nothing: `~/apps/<id>/` stays with the image's app. A former id that is not a valid name is refused.
- **What the person reads.** "com.rougeos.Notes is part of the system, and this is another copy of it, which was not started." The step at sign-in (below) removes the other copy when it is not newer than the image's.
- **If the list cannot be read,** every id counts as kept, so that only the image's apps start. It is read as strictly as the ceiling ([flatpak-ceiling.md](flatpak-ceiling.md), "The files"), and a list with no name in it is a fault. `os/tools/flatpak-ceiling-lint reserved` checks it in each image.
- **When the list grows,** a computer may already have an app from elsewhere under the new name. Before our app takes that id, a step must remove the other copy and move its `~/apps/<id>/` aside, since ours would otherwise start on the other app's data (T515; not built).
- **A developer.** `kit-react dev` is no Flatpak and does not change. A packaged build of one of our apps needs an id outside `com.rougeos`.
- **A test** that installs an app of ours puts another list over the image's with a bind mount, as root (`os/tests/app-delivery-guest.py`). Test `F17` of `os/tests/accounts.py` checks the rule, with a stand-in for the image's installation.

What the compositor and our services may rely on, and what they may not, is in [service.md](service.md), "An app of ours, by its id".

## The step at sign-in

Flatpak takes an account's copy of an app before the image's, whatever their age. So at each sign-in, before anything of the session starts, an account's copy that is not newer than the image's is removed (D403). `rouge-apps --sweep`, `rouge-apps-sweep.service` (`os/services/apps/src/sweep.rs`).

- **Which pieces.** Apps and extensions under a kept id that the image also has, on the same branch. Never a platform, driver or translation of another's, nor an app the image does not have.
- **Not newer** means: the same commit; or both commits have a real time and the account's is not later. A build stamped 2011-11-11 has no real time. The image's are stamped `app-date` (`os/include/delivery.yml`), which follows the pinned commit (`os/tools/app-date-check`).
- **What cannot be judged stays,** and the journal says so.
- **Data stays.** Flatpak is not asked to delete data, and the program can write nothing but the account's Flatpak folder (Landlock).
- **What goes** is exactly the chosen refs, in one Flatpak transaction that also prunes, so their room is given back. A runtime that is left unused stays.
- **Flatpak's triggers** (menu, icon and file-type caches) are run by the step itself, since without them the caches go on naming the removed copy. They run without Flatpak's sandbox, under the step's own limits: they can write the account's Flatpak folder, read `/usr`, `/etc` and `/proc`, and open no TCP connection; Unix sockets stay reachable. What they read there is what the account's own apps export. A mark in the folder has a cut run's triggers run at the next sign-in.
- **When.** The unit is wanted by `default.target` and ordered before `basic.target`. With no copy under a kept id its conditions fail and no process starts. The sign-in goes on when the step is done, or after 5 s. It has no session bus (the bus starts later), so a call to it cannot hang.
- **After going back** to an older image the removed copy does not come back: the older image's copy runs.

## The list of system apps

`/usr/lib/rouge/system-apps.list` (`os/elements/apps/system-apps.bst`): one app id a line, `#` comments. These are our own system apps (D85's refinement, spec 32 section 3.1): apps of the image that may run with no window and no status icon, and are left out of the list of what runs in the background. It holds Files alone (D225, point 2); another app goes on it only by name, on the owner's word.

Its element checks each id against the apps it is built with: an app under `/usr/lib/rouge/apps` that declares `kit.runsWithoutWindow`, with its unit in `/usr/lib/systemd/user`. So an app is added to the list and to the element's `build-depends` in one change.

What reads it: the session's background service (spec 32, section 3.1, and the caller check of section 1.2), which is not built yet. Until it is, nothing reads the file; it is shipped in the form `kit/docs/proposals/app-lifetime.md` (section 8, "The base system") gives.

## The checks

- **At build time**, in the element: the commit, the declaration, the four files' names and the lines the session depends on; in `system-apps.bst`, each id against the image's apps. `os/tools/own-elements check` (in lint) fails on an element in no cache list; `os/tools/product-absent` on an app element in a product image.
- **The desktop entries' MIME cache** (lint, both architectures, `os/tools/desktop-entries-check`; [desktop-entries.md](desktop-entries.md)): the app's entry is in it with no step of its own. An entry that declares `MimeType=` is checked to be found by GIO for each kind, and refused if a kind is an executable, a shared library or a desktop entry (T576); Files declares `inode/directory` (apps T557), and its element checks that the generated entry says `MimeType=inode/directory;` and that its Exec ends with `--files %F`.
- **In a running session**, integrity G8 (recorded by `t_play`, with G7, in the `play` group, x86_64), for Files:
  - before the session, as root: the image's own copy of the framework's command, given the app's declaration and its installed icon, writes the four files byte for byte as installed; modes and owners; the link and the drop-in; the list; `desktop-file-validate` on the entry;
  - after sign-in: the unit active in `app.slice`, ordered after and part of `graphical-session.target` and wanted by it, its main process started `--windowless`, owning the app's name on the session bus, with no window;
  - before any launch, as the user: `gio mime inode/directory` names `com.rougeos.Files.desktop` as the default and among the registered applications; `gio open /usr`, outside Files' Home (`$HOME/files`), is refused: `gio` prints "this app opens only what is in Files" and exits 2 (Files declares `kit.opensWithin`, T630, T631), and no window opens for 10 s, the same process still running;
  - an `Activate` on `org.freedesktop.Application` (busctl, as the user) opens one window in that same process; a second `Activate`, and the strip's opener (a start from outside the unit), reach the same process and leave the one window;
  - the app's data folder under `~/apps/<id>/` is the person's, mode 700;
  - every running app has its own temporary folder, named in `TMPDIR`, the person's, mode 700; one in memory is gone when the app stops;
  - after `rouge-session stop`, the app is no longer running and its unit is neither active nor failed;
  - in the next session, with Files started again with no window: `gio open` of a folder made for the check under `$HOME/files` opens one window in the same process, and Files' database (`windows.sqlite`, table `open_windows`, read-only as the user) gains one row whose path is that folder. The window's title is recorded, not judged.
  - then the folders of an app of the image (T756), by `os/tests/app-folders-guest.py`, in two parts:
    - the launcher alone, in a home made for the check and with a program in node's place that says what it was started with: two ids, a piece of the desktop, a second start, twenty first starts at once, a snapshot and a start in the restored one, plain folders, a start that was cut off, no subvolume to be had, links, no `~/apps`, a font the person added;
    - the apps that run (Files, the demo, Messages as from a terminal): their variables and folders, Files' cache after it is started again, a snapshot of `~/apps`, what sign-in empties, and a folder that the framework's opener, with Files' own variables, opens in the program the person chose, which must have the session's values;
  - at the end of that session (after G10), a cold start: with `KIT_TRACE_LAUNCH=1` set in the user's manager for that start only, Files' unit is stopped and the session's `Activate` makes the bus start it; one window opens in a new process that owns the name. G8 prints that start's two trace lines from the unit's journal, `first-commit` (the first batch with content applied to the open window) and `first-frame` (the frame that put it on screen), each with its `ms` from the launcher's start (`KIT_LAUNCHED_AT`), or "not seen" for a line that did not come within 30 s. The figures are recorded, not judged: under software rendering in a VM they say little (T633, kit T590). Reading them:
    - only the process is cold: Files ran before in the same boot, so its files are in the page cache;
    - `KIT_LAUNCHED_AT` is set once the launcher's JavaScript runs, so the unit's fork, the `kit-react` script and Node's own start are not in the figure;
    - at 96c35739 one window can write each line twice, under a millisecond apart; G8 prints the first of each, and all the lines after them. The first reading was 103.2 ms and 134.7 ms (base run 51263598847, x86_64).

  For the next app, add its id to the same checks, or a G-numbered record of its own in the same session if it needs more.

  On aarch64 no integrity job runs in CI (no KVM on the hosted runners). G7 to G10 are run by hand on the Mac's VM (`os/tools/mac-vm test G7`, [mac-vm.md](mac-vm.md)): all four passed on 2026-12-23 with the aarch64 TEST image of main's run 51227671453 (the desktop at 0b640296).

- **A sandboxed caller**, integrity G10 (task T591, kit T584; recorded by `t_play` in G8's second session): the tests' Flatpak app, given a talk to `com.rougeos.Files` for that run only (a grant file in the machine's `/var/lib/rouge/flatpak/grants/` and `flatpak run --talk-name`; the image's ceiling has no such line), calls `Activate` with `gdbus` from inside its sandbox. With Files running, the answer is the error `com.rougeos.Launch.Sandboxed`, no window opens and the process is the same. With Files stopped, the bus starts its unit for that call, the start refuses it the same way, and no window opens. The session's own `Activate` after them is taken, with one window. What the bus's start does after its refusal is recorded only.
- **What an app of the image starts**, integrity G12 (T657; same session), from a unit with an app's name: a Flatpak app, which holds the permission it asks for; a file of the unit's `TMPDIR` handed to it; the example service's word on who calls; Podman, with the person's range of ids.

Not checked yet (app-lifetime.md, section 8, "The base system", items 3 and 4): a Flatpak app's own `Activate` the same way, and a sandboxed caller on each other way Flatpak starts a process (`flatpak-spawn`, the portal's sub-sandboxes). They need a Flatpak test app that is D-Bus activatable.

## The helper for system values

An app that reads a system value (the battery, the sound output: `@rouge-kit/system`, D228) starts the framework's helper `kit-system` as its child, on a pipe. `kit/system.bst` builds it from `desktop/system`, a Cargo workspace of its own, at the same commit as the module (its first build step refuses another), and installs it as `/usr/lib/rouge/kit/kit-system`, root's and 0755: beside the native module, in the folder the launcher's `KIT_ADDON` names, where the package looks for it. It holds no privilege, opens no socket and takes no bus name; it reads UPower on the system bus and runs `/usr/bin/pw-dump` and `/usr/bin/wpctl` as the app's user, and links glibc and libgcc_s only. The image's launcher clears `KIT_SYSTEM_HELPER` and `KIT_SYSTEM_TOOLS`, which in a checkout name another helper and other sound tools. An app's element needs nothing for it: the helper is in every image that has the framework.

- Its crates: all of the lock's are vendored (Cargo resolves a lock for every platform, so a folder with only the compiled ones fails an offline build); the build fails if the crates compiled are not exactly the list of record in `desktop/system/README.md`, which the framework's coordinator keeps with the lock. Their licence files go to `/usr/share/licenses/rouge-kit-system`.
- Its check: integrity G9, recorded by `t_play` with G7 and G8: where it is, its mode, owner and capabilities, what it links, the two sound tools; then, as the signed-in user, `kit-system power` and `kit-system sound` each print their protocol line and a line of the exact shape within a second, and end when their input closes.

The same element builds `rouge-menus` (`desktop/system/menus`, T741, T2454) from the same crates and installs it beside the helper: the desktop's reader of the apps' menus. The desktop's program starts it as its child, for the first window that has menus, because its piece says `app_menus = yes` (`kit/launcher.bst`); so it has no unit here. It takes the name `com.rougeos.Menus` on the person's own bus, so a change to it goes to both outside readers. G9 looks at where it is, its mode, owner and capabilities, and starts it by hand in a session: it says its first line, and ends when its input closes.

## The picture of the song that plays

The menu bar gets it through the same helper (`player.artwork`), which asks a second program of the framework's, `/usr/lib/rouge/kit/kit-artwork`: one run for one picture, started by a socket of the person's service manager (task T882). `kit/system.bst` builds both, from the same workspace and at the same commit. The socket, the unit, its limits and the threat list are the service `rouge-now-playing`: [os/services/now-playing/README.md](../services/now-playing/README.md). Its check is integrity G14.

A sandboxed player's picture may be a file in its `/tmp`, its runtime folder, or `data`, `cache` or `tmp` (its `TMPDIR`) of `~/apps/<id>`. A player outside a sandbox, an app of ours included, sends the picture inside its message (`data:`).

## Pictures and PDF pages an app does not trust

An app gets the pixels of a picture, or of a page of a PDF, from the base's picture helper, `/usr/libexec/rouge/picture-helper` (task T675), through the framework's one call. It decodes in a sandbox made for that one file. [picture-helper.md](picture-helper.md) has the interface, the limits, what an app's unit must allow, and the check, integrity G11.

## Moving the pin

Everything built from our repository moves together: the elements of point 1 above, those of `delivery/` that have the source with them, `framework.bst`, `test-app.bst`, `app-store.bst`, `notes.bst`, `terminal.bst`, `preview.bst`, `cosmos.bst`, `web-engine.bst`, `app-store-catalog-reader.bst` and `files-trial.bst` ([app-delivery.md](app-delivery.md)), the portal's service (`services/portal/portal.bst`, T1292) and `rouge/desktop-fonts.bst`. `os/tools/own-elements check`, which every run does, refuses two commits among them. `os/tools/bst source fetch --deps none kit/node-host.bst kit/system.bst rouge/compositor.bst services/portal/portal.bst` after moving the refs vendors each of the four elements with Cargo sources again at the new commit, and fails with the new digest where a workspace's lock changed: write that digest as the `cargo-vendor` ref and fetch once more ([cargo-source.md](cargo-source.md), "When the ref is checked"). A change of `desktop/system/Cargo.lock` comes with a change of its README's list, which the helper's build holds it to. Then read `kit/docs/changes.md` since the old pin for what the image's tests read (app ids, window flags now in package files, colours), and the app's README for a changed build command.

## Asking whether it is you

An app, such as a password manager, can ask polkit whether the person at the screen is who they say (task T2530). **Only the test image answers for now** (spec 26, section 18.6): in every other image polkit refuses the names to every caller but root, which it refuses nothing.

A sandboxed app needs the person's yes to ask at all: the permission `reauthentication`, with its switch on, in the dialog at the app's first start ([flatpak-ceiling.md](flatpak-ceiling.md#whether-it-is-you), D475). Its package declares `org.freedesktop.PolicyKit1=talk` in `[System Bus Policy]`; it may give a reason in `[X-Sandbox-Permissions]` (`reauthentication=...`). The service that answers reads that answer at each question too, so that a no given while the app runs shows no prompt.

The names are in `os/files/auth-actions/auth-actions.list`, one a line: the action, the app ids that may use it, and a word for what is asked (`reauthenticate`, `unlock`, `command_line`, `ssh_agent`). The image holds the list at `/usr/share/rouge/auth-actions/`, and `rouge/auth-actions.bst` makes the polkit file from it. An app cannot add a name of its own.

A yes gives nothing on the system: nothing of ours asks these names before allowing something. Every action is `no` outside the session at the screen and `auth_self` in it, so the person's own password each time, with nothing stored and no annotation.

To add a name, add its line to the list in a reviewed change. A name that needs more than `auth_self` is the owner's to decide, and does not belong in this list. Then:

    python3 -I os/tools/auth-actions-lint list os/files/auth-actions/auth-actions.list
    python3 -I os/tools/auth-actions-lint self-test

The element's build and the lint of every built image run `auth-actions-lint check`: the policy file against the list, and no other `.policy` or `.rules` file of the image that defines or opens a listed name. A rules file is a program, so the check reads only for the names; the image test (AQ1) asks polkit itself.
