# What an app opens: an open launch the app does not declare is refused before it runs

T558, 2026-12-22. It follows the launches of [app-lifetime.md](app-lifetime.md), section 4, as
built in T486's step 2 ([app-structure.md](../app-structure.md), "Launches"). The coordinator chose
option C below, and ruled on the points marked with its date; this is the design to build, with
what is still to be measured marked so.

## The problem

Every app with an id takes an open launch today: `Open` on the session bus, or
`kit-react start --open PATH`. Kit checks who the caller is and the form of the paths, then
answers the caller success and hands the paths to the app's `onLaunch`. So:

- A caller is told that a file was taken by an app that cannot open it.
- Nothing in the system knows which app opens which kind of file. Files will need that the day a
  double click on a file must open something, and so will the file portal for a sandboxed app.

The fact that shapes the answer (read in `kit/packages/cli/node/service-files.mjs` and
`kit/crates/backend-rune/src/bus.rs`): the bus starts an app that is not running on any call to
its name, `Open` included. Its service file names the app's unit (`SystemdService=`), and the bus
cannot filter by method. Our code first sees the call inside the process the bus started. And a
plain app started by its unit opens its window as it starts (its own launch is `activate`), before
the bus hands it the call it held. So a check in the running app alone cannot keep a refused
open from starting the app and showing its window.

## What "refused before it runs" means

The coordinator's ruling (2026-12-22): nothing is seen, and none of the app's own code has run. A
process of ours that lives about 50 ms and ends is acceptable. An app's module that ran for a
launch it never declared is not.

So the refusal sits in our launcher and the native module, from the declaration in the app's
package file, before the app's bundle is evaluated.

## The declaration

`kit.opens` in the `kit` section of the app's `package.json`: a list of MIME types.

```json
"kit": { "id": "com.rougeos.Files", "name": "Files", "opens": ["inode/directory"] }
```

- `inode/directory` is a folder.
- `type/*` is the only wildcard (`image/*`). No other pattern.
- None, or an empty list: the app opens nothing, and every open launch for it is refused.
- Only for an app with a window, like `kit.actions`.
- A malformed entry is refused when the app is built or started, with a message naming the field.

## The kind of a path

- A folder: by `stat`, which follows links, so a link to a folder is a folder.
- A file: by the MIME database's globs, read from the file's name (`globs2` under
  `/usr/share/mime`; the base system has confirmed that the image ships it). Never by reading the
  file's content.
- A file whose name no glob matches: `application/octet-stream`.
- Where the database is missing (a development machine without it), every file is
  `application/octet-stream`, and the start says so once in its log.
- A path that cannot be `stat`ed is refused, with its own name.
- An open of several paths is refused whole if any one is not of a declared kind: the error names
  the first path refused, and the app is given nothing (the coordinator, 2026-12-22).

The kind may change between the check and the app's own open (the path is replaced). The check
is a gate on what the app is asked to do, not a guarantee about the file: the app still opens the
path itself and handles what it finds.

Subclasses (`text/x-python` is a `text/plain`) follow the database's `subclasses` file, in the
first build (the coordinator, 2026-12-22): an editor that declares `text/plain` takes a script.
The chain is followed to a fixed depth, so that a loop in the file ends, with a test for one.

## The refusals

New names under `com.rougeos.Launch`, answered to the caller as the step 2 refusals are:

- `OpensNothing`: the app declares no kind.
- `KindNotOpened`: a path is not of a kind the app declares. The message names the kinds the app
  does declare.
- `Unreadable`: a path could not be `stat`ed.

## Where the check runs, and what has run before it

### A running app

The check runs in `kit_core::launch`, beside `check_open`, on the bus thread, before the launch is
queued for `onLaunch`. Nothing of the app's code runs for a refused open.

### An app the bus starts: option C

The unit's start gets a flag, `--from-bus`. The image's unit always passes it, because the unit is
started either by the bus, for a call it holds, or by a start through the unit, which hands its
launch to the app once its name is owned (step 2). A process started with `--from-bus`:

1. Runs the launcher: `cli.mjs` and `launch.mjs`. These read the declaration, set the
   environment, give a kept app its second start with the two pools (`keptArenas`), load the
   native module, and set the default fonts and autocorrect.
2. Claims its name (`claimInstance`, `bus.rs`), serving its object before it asks for the name, as
   today.
3. Waits for the first launch, with no window and without evaluating the app's bundle. The bus
   hands the held call as soon as the name is owned.
4. Then, depending on that first launch:
   - **A refused open:** the error goes to the caller. A refusal never brings a window
     forward: that happens only when a launch is delivered (`launches.rs`, `deliver`), which a
     refused call never reaches; this holds for a running app too. A plain app ends, having shown nothing and
     run none of its code. A kept app ends too, since it was started only for that call.
   - **An accepted launch:** the bundle is evaluated, and the launch is the app's first, as its
     own start's is today.
   - **No call within the bound:** the start was not the bus's. A plain app started by hand
     (`systemctl --user start`) acts as `activate`. A kept app, whose unit also passes
     `--windowless`, goes on as a windowless start does today, at sign-in for instance: it
     evaluates its bundle and opens no window.

What has run before a refusal, then, is all ours: Node, the launcher's modules, the native module,
and the bus connection. The app's bundle has not been evaluated, so none of its modules has run.

The bound is to be measured, not guessed: the latest arrival of the held call after the name is
owned, over a hundred starts by the bus on the remote machine, at 2 and at 4 CPUs, and once with
the machine loaded. The bound is that figure with its margin, written in the code's comment. A
start by hand that waits about a quarter of a second before acting as `activate` is fine. Two
seconds would be a slow app.

Measured (remote run 20261222-204545-9b2e, the workflow's container): the latest call came 0.31 ms
after the name was owned over 100 starts by the bus at 2 CPUs, 0.62 ms over 100 at 4, and 6.99 ms
over 50 at 2 CPUs with the machine loaded. Through the 20 ms polling of a unit's start it was
26.6 ms over 50. The bound, `FIRST_CALL_WITHIN` in `crates/backend-rune/src/bus.rs`, is 250 ms:
about ten times the worst figure.

C also removes a double launch that plain apps get today. A plain app started by the bus is given
`activate` (its own start's) and then the held call. With `--from-bus` it is given only the call.

### `kit-react start --open PATH`

The launcher refuses before any start, with the same rules, and its line names the kinds the app
does declare.

Its paths must be the bus's paths (a reading by the apps coordinator, accepted by the kit coordinator, 2026-12-22). Today
`cli.mjs` passes each through Node's `path.resolve`, which folds `..` by its text: `/a/link/../x`
becomes `/a/x`, another file than the file system's when `link` is a link. The bus passes the
same path as given. So, in this build:

- An absolute path is passed verbatim, trailing slash included.
- A relative one is the start's folder, a `/`, and the path as written, with nothing folded.
- An empty `--open ""`, and an `--open` with no value, are refused with a line saying so.
- A name that is not valid UTF-8 is refused on every route, the bus included. The bus carries a
  `file:` URI of any bytes, but what an app is given (`onLaunch`'s paths) is text, so such a name
  is refused there with its own error, `com.rougeos.Launch.NotText`, and a line in the app's log;
  a call that holds one opens nothing, none of its other paths either. A name that holds a real
  U+FFFD is valid UTF-8, and the bus delivers it exactly (the kit coordinator, 2026-12-22).
- On the command line, Node decodes the arguments and puts U+FFFD where a byte does not decode,
  so a name that is not UTF-8 cannot reach the launcher intact. A path holding U+FFFD is refused
  by name, and the line tells the person to open it from Files or by a `file:` URI. On this route
  that refuses the rare real U+FFFD too, the cost of never opening a mangled path; the bus
  delivers it. The bytes are not read back from `/proc/self/cmdline` (the coordinator,
  2026-12-22).
- Giving an app a name's bytes, not text, would be a change to what `onLaunch` gives, and is not
  built now.
- A check opens the same folder through a link by both routes, and the kind is read from the same
  path text on both. The rules are written once, in Rust (`kit_core::launch`). The launcher reaches them
through the native module, which it loads before it claims the name anyway; loading it starts
nothing.

## What other callers read

- **The desktop entry** gets `MimeType=` from `kit.opens` (`inode/directory;` for Files). Every
  standard caller reads it before calling: the file portal's OpenURI for a sandboxed app, GIO, and
  xdg-open. A caller that follows the standard never asks an app for a kind it does not list, so
  the app is never started for it. Only a caller that calls the bus directly gets the start, and
  then the refusal.
- **Its Exec** ends with `--files %F` when `kit.opens` is not empty (the kit coordinator,
  2026-12-22). A launcher that does not use the bus runs it, putting the paths it opens in place
  of `%F`: none for a plain start, which is then an `activate`, or all of them, which reach the
  app as one open, so that it can refuse a call it cannot take whole. Such a launcher never starts
  the app plain for an open. `--files` is the last of the start's own flags: every argument after
  it is a path. An app that opens nothing has no `%F` and no `MimeType=`.
- **The desktop entries' MIME cache** (`mimeinfo.cache`) is not in the image today, and standard
  callers find an app for a kind only through it. The base system has filed that as its own task
  (T564). Our own launcher and Files resolve kinds by reading `kit.opens` or the entries
  themselves, and never depend on that cache.

## What it asks of others

- **Base system:** nothing new for the declaration. The generated desktop entry carries
  `MimeType=` and the unit carries `--from-bus`, both written by `kit-react service-files`, and
  the image ships them as written. The MIME cache is T564.
- **Apps:** Files declares `"opens": ["inode/directory"]`. Until then, Files handles `open` as
  `activate`, leaves the paths untouched, writes one line to its log, and says nothing in its UI
  about the paths being opened (the coordinator, 2026-12-22).

## What stays open

- **A refusal after the check.** Files opens some folders, not every folder (those under Home).
  The declaration says kinds, and the app may still refuse a path once it has been started. The
  bus's success then still means "taken": the app leaves its view as it was, and the caller is
  not told. And the window has come forward already: a launch that passes the check is
  delivered, and delivering it brings the window forward before the app's handler runs. So a
  folder outside Home, once Files declares folders, raises Files' window for a path Files then
  declines (the apps coordinator, 2026-12-22). Only the refusal by kind raises nothing. Until the
  way back exists, this is a documented limit: the app keeps its view, and the raise stands. The way back is a reply that waits for the app's handler, bounded in time, with the window
  brought forward only once the handler has taken the launch. It needs a
  reply that the bus thread can send later, and whether `rune-dbus` allows that has not been
  read. It is its own task, not part of this one.
- **Defaults by kind of file:** which app opens a kind by default, and how the person changes it.
  That is a separate design with the apps coordinator (Files, Settings) and the base system's
  coordinator (what a sandboxed app may ask to have opened). Not built here.

## The build, in order

1. `kit.opens` read and checked, with the launcher's node tests.
2. `kit_core::launch`: the kind of a path and the checks against `kit.opens`, with unit tests.
   This covers the folder, the globs, the missing database, `Unreadable`, `type/*`, subclasses,
   and a whole call refused for one path.
3. The running app's refusal on the bus, and the launcher's for `--open`, with its paths as the
   bus's (a fault on main since step 2, so it has its own check). Behaviour checks in the
   `launches` part:
   - an app that declares nothing refuses an open, and is not started;
   - one that declares folders takes a folder and refuses a file;
   - a folder reached through a link and `..` (`/a/link/../x`), by the command line and by the
     bus, names the same path to the app, before its kind is read;
   - an empty `--open`, one with no value, and a name holding U+FFFD are refused by name;
   - on the bus, a name that is not UTF-8 (`%FF`) is refused as `NotText`, with nothing else of
     the call opened, and a real U+FFFD (`%EF%BF%BD`) is delivered to the folder of that name;
   - the app started by its desktop entry's Exec line, as a launcher that does not use the bus
     runs it, with no path, one and two: an activate, then an open of each path given; and with a
     kind it does not declare: the refusal, no plain window;
   - a refused open raises nothing: the running app's window keeps its place in the order.
4. `--from-bus`, with its bound measured first. Behaviour checks in the `launches` part:
   - a refused open to an app that is not running answers the error, shows no window, and
     evaluates no bundle (the bundle writes a mark when it is evaluated);
   - an accepted one opens;
   - a start with no call acts as `activate` within the bound.
5. `MimeType=` in the generated desktop entry, and `--from-bus` in the unit, with the
   service-files tests.
6. `kit/docs/changes.md` (Act: an app that takes opens declares them), app-structure.md, and the
   apps coordinator told.

This changes what the launch service answers to any local process, so the change goes to both
outside readers before it merges, as step 2 did: a diff and a prompt naming nothing of ours, sent
to the kit coordinator.
