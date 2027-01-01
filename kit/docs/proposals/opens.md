# What an app opens: an open launch the app does not declare is refused before it runs

**State: built** (T558). How it works now is in [app-structure.md](../app-structure.md), "Launches".

It follows the launches of [app-lifetime.md](app-lifetime.md), section 4, as
built in T486's step 2 ([app-structure.md](../app-structure.md), "Launches"). The coordinator chose
option C below, and ruled on the points marked with its date. What was still to be
measured then is marked so.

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
- At most 256 kinds. The launcher refuses more when the app is built or started, with a line
  naming the bound; the native side takes the same number (`MAX_DECLARED`), and a test on each
  side reads the other's.
- A malformed entry is refused when the app is built or started, with a message naming the field.

## The kind of a path

- A folder: by `stat`, which follows links, so a link to a folder is a folder.
- A file: by the MIME database's globs, read from the file's name (`globs2` under
  `/usr/share/mime`; the base system has confirmed that the image ships it). Never by reading the
  file's content.
- The name is the one the person gave, links followed only to tell a folder from a file. So a link
  named `fake.png` to `/etc/passwd` is taken by an app that opens `image/png`, and a link named
  `latest` to `photo.png` is refused by it as `application/octet-stream` (as designed, the kit
  coordinator, 2026-12-22).
- Globs are ranked as the shared MIME-info specification says: all of them compete, one that keeps
  case (`:cs`) against the name as given and the others against it lowercased; the weightiest win,
  then the longest pattern, then, at the same weight and length, the one that keeps case. So
  `archive.tar.Z` is `application/x-tarz` (`*.tar.Z`), not `application/x-compress` (`*.Z:cs`), and
  `main.C` is C++.
- The database is always the image's: no variable moves it, so a caller that sets a start's
  environment cannot hand it one of its own. It is read before the first path of an open is judged
  whenever the app declares a kind outside `inode/`, so that an open gets one decision whatever
  the order of its paths. A line of its files that is not text is left out, the rest kept.
- A file whose name no glob matches: `application/octet-stream`.
- Where the database is missing (a development machine without it), every file is
  `application/octet-stream`, and the start says so once in its log.
- A path that cannot be `stat`ed is refused, with its own name.
- An open of several paths is refused whole if any one is not of a declared kind: the error names
  the first path refused, and the app is given nothing (the coordinator, 2026-12-22).
- An open is judged path by path, in the order given: each path its name (`BadPath`)
  and then its kind. The refusal is the first path's that fails, so a kind refused at the first
  path is reported before a name refused at the second.
- `OpensNothing` names no path, on purpose: it is about the app, not the path, and it is answered
  before any path is read.

The kind may change between the check and the app's own open (the path is replaced). The check
is a gate on what the app is asked to do, not a guarantee about the file: the app still opens the
path itself and handles what it finds.

Subclasses (`text/x-python` is a `text/plain`) follow the database's `subclasses` file, in the
first build (the coordinator, 2026-12-22): an editor that declares `text/plain` takes a script.
The chain is followed to a fixed depth, so that a loop in the file ends, with a test for one.

Every file counts as an `application/octet-stream` in the end, and an app that declares that kind opens any file.
`application/*` does not follow that last step (T942): it stands for the kinds that are applications, as `image/*`
does for images, and for a file of no known kind.

## The place

Files opens only what is in the person's Files, and an app that asks for another folder is told so
(the owner's choice in T594, 2026-12-23: "Return an error so the requesting app can explain it"). So
an app may declare the one place whose files and folders it opens (T630):

```json
"kit": { "id": "com.rougeos.Files", "opens": ["inode/directory"], "opensWithin": "home" }
```

- `opensWithin` is a word the framework resolves, never a path in the package file. "home" is the
  one there is: the folder `files` in the account's folder (`$HOME/files`), which the person sees as
  Files. The word is older than that name. An unknown word, or the field without `opens`, is refused when the app is built or started.
- It holds for the whole app, every kind it opens. None: any place, as before.

A path is judged against the place before its kind, on every route, inside the bounds an open is
judged by ("A running app", below). The whole rule is one function (`Within::judge`,
`kit_core::opens`), in two steps:

1. **By its text**, its `.` and `..` worked out, with nothing of the path read. It must lie under
   Files as `HOME` gives it or under Files with its links followed. A path under neither is refused
   at once.
2. **By where it leads**, its links followed. That must lie under Files, its own links followed too.

What follows from it:

- Files itself is in Files. A folder beside it whose name begins the same (`files2`) is not.
- A link in Files that leads out of it is refused, and so is what is past it.
- A link outside that leads into Files is refused: its text is not in Files, and it is not read.
- `..` past a link is the file system's to resolve, as everywhere here: the second step sees it.
- A path written in Files that is not there is `Unreadable`, as before: a link there whose target
  is missing too, wherever it leads. A path written outside is `NotInHome` whether it is there or
  not.
- A place that cannot be found refuses every path: no `HOME`, one that is not absolute or is
  written with `..`, or an account with no `files` folder. It is looked for at each open, so one
  made later is taken.
- A Files on a disk that does not answer ends the open as `Stalled` at its 10 s. Its answer names
  the path the caller gave, and the app's log names none.
- Files behind more than one link is not covered: a path written with only some of them followed is
  refused. On our system no link leads to Files: the account's folder is one mount that nobody can
  change at its top, and `files` a folder in it ([specs/04](../../../specs/04-state-model.md),
  section 1.1), so both forms are the same there.
- The place is what the app's own environment and disk say it is. A `files` that is a link to `/`
  makes everything Files, and whoever starts the app sets its `HOME`; who can do either can start
  any program as that person.

**The Trash.** `~/trash` is refused like any other folder beside Files, while Files has no view that shows it: an open is never taken with nothing to show (T3059). The view (T2885) is to bring the exception back, for that folder itself by its own name, with Files opening the view for it.

**What a caller learns.** Less than before of a path written outside Files: nothing of it is read, so
the answer is the same for a folder, a file and nothing at all. Of one written in Files, what it
learnt before, and one thing more: whether a link there leads out. Past such a link, what is there
is `NotInHome` and what is not is `Unreadable`. Only an unsandboxed process of the same person gets that far,
and it can read both itself.

**A sandboxed app.** Files is that of the app's own process: `files` in the `HOME` its sandbox gives
it, read through the sandbox's own file system, as every path of an open already is. A sandbox
that does not show that folder refuses every open. Whose call it is changes nothing: a sandboxed
caller is refused before its paths are read (T584).

As with the kind, this is a gate on what the app is asked to do, not a guarantee: a link may be
changed between the check and the app's own open, and Files keeps its own checks.

## The refusals

New names under `com.rougeos.Launch`, answered to the caller as the step 2 refusals are:

- `OpensNothing`: the app declares no kind.
- `KindNotOpened`: a path is not of a kind the app declares. The message names the kinds the app
  does declare.
- `NotInHome` (T630): a path is not in Files, for an app that opens only what is there, or its Files
  cannot be found. The text is "this app opens only what is in Files": the rule, never the path.
- `Unreadable`: a path could not be `stat`ed.
- `Stalled`: the open's paths were not judged within `JUDGE_WITHIN` (10 s), the message naming the
  path being read then; or earlier opens still wait on such paths (four of them), and this one was
  not begun.
- `Busy` (T584): the open came while another open's paths are still being judged off the serving
  thread. Nothing of it was read or taken; our launcher sends it again every 250 ms, within its
  22 s.

## Where the check runs, and what has run before it

### A running app

The check runs in `kit_core::opens`, beside `check_open`, before the launch is queued for
`onLaunch`. Nothing of the app's code runs for a refused open.

An open is judged on a thread of its own (`Judge`), within `JUDGE_WITHIN`, 10 s (the kit
coordinator, 2026-12-22). A folder on a disk that has spun down, or on a network mount that is slow
and not dead, answers its first `stat` after seconds, and the person gets the folder. The bound is
for the mount that never answers: refused then, `Stalled`. 10 s is well under the bus's default
call timeout (25 s), so the caller gets the app's answer and not the bus's; a second start that
hands an open over waits 22 s for it: those 10, then the 10 that the app's code may take to load
(below), and room.

The serving thread waits for the verdict at most `JUDGE_INLINE`, 20 ms (T584): a `stat` from a
disk that is awake answers well inside it. Past it, the call's reply is deferred (the bus
library's `CallContext::defer`, a patch of ours, `kit/patches/rune/dbus-deferred-reply.patch`)
and a thread of its own answers it when the judging ends, the launch given under the gate as on
the serving thread. Meanwhile the serving thread takes other calls. One open is judged that way at
a time: while it is, another open is answered `Busy` before anything of it is decoded, so no
thread is begun for it. A judging begun for each `Busy` and let go would hold a place in the count
of reads below, and a launcher sending its open again would soon fill it with its own retries.
Before a judging's thread is begun, the open's count of URIs and each one's length are checked:
a judging holds at most 256 URIs of at most 12,304 bytes (a path of 4 KiB with every byte escaped),
however long it is stuck. An open of no URI is an activate, and begins none. The
cost: while one open waits on a slow folder, another waits too, even one on a disk that answers,
for up to 10 s. A written limit (the kit coordinator, 2026-12-23): a caller that keeps sending
opens of a folder that answers in a few seconds (slow, not dead) can hold the one slot most of the
time, so that other callers' opens are answered `Busy` until our launcher's 22 s run out. The
per-caller rate does not stop it, since one open at a time is enough. It takes a process of the
same person, which can do worse to them elsewhere; no fairness rule is built. At `closing`, the gate shuts and a pending open is answered `Ending` before
the name goes. A reply that the thread holding it drops unsent (a panic, an early return) is
answered `org.freedesktop.DBus.Error.Failed` by the bus library, never left to the caller's
timeout.

A `stat` on a dead mount cannot be stopped: its thread is left to it. Each such read holds a place
in the app's one count of reads (`kit_core::stuck`, T584), the judging of opens and the looks
under callers' roots together, from its beginning until its thread ends: in flight, past its
bound, or let go before its verdict (one pending at `closing`). With four under way, of either
kind, no read is begun: an open is refused at once (`Stalled`, saying that earlier reads still
wait), and so is a caller that must be looked under (`Stalled`). A judging whose thread panics is
answered `org.freedesktop.DBus.Error.Failed`, as a reply dropped unsent is: no disk was slow. So
what one client on a slow mount of its own can hold is four threads of ours in the kernel, the
deferred open's judging among them, and that open's answering thread, which waits for the
verdict at most 10 s; the serving thread is held 20 ms an open at most. The command line's own
`--open` is judged inline: it holds only that start, in the person's terminal.

### An app the bus starts: option C

The unit's start gets a flag, `--from-bus`. The image's unit always passes it, because the unit is
started either by the bus, for a call it holds, or by a start through the unit, which hands its
launch to the app once its name is owned (step 2). A process started with `--from-bus`:

1. Runs the launcher: `cli.mjs` and `launch.mjs`. These read the declaration, set the
   environment, load the
   native module, and set the default fonts and autocorrect.
2. Claims its name (`claimInstance`, `bus.rs`), serving its object before it asks for the name, as
   today.
3. Waits for the first launch, with no window and without evaluating the app's bundle. The bus
   hands the held call as soon as the name is owned.
4. Then, depending on that first launch:
   - **Once a call has come, only its outcome decides, never a timer.** Every way out of the
     handler but a launch given to the app is a refusal noted as one: an error, a body that does
     not decode, a wrong signature (checked by the handler, not before it), a method the interface
     lacks, `Ending`, a panic (the bus library catches none: the serving thread unwinds, and its
     guard marks it gone, which ends the wait too). The bounds inside it: the bus's credentials
     (200 ms), the look under the caller's own root when it is not ours (200 ms, T584), and the
     judging (10 s).
   - **A refused call:** the error goes to the caller. A refusal never brings a window forward:
     that happens only when a launch is delivered (`launches.rs`, `deliver`), which a refused call
     never reaches; this holds for a running app too. The start does not end at once. It stays
     `QUIET_FOR`, 10 s from the first refused call, serving its name with none of the app's code
     run: a call taken meanwhile is its first launch, and the start goes on with it; a refused one
     is answered, under the in-process limits, and does not move the end (T584: else one client
     could keep the start from ever ending). With none taken, an app that is not kept lets its name
     go and ends, status 0. A kept app goes on as a start with none, windowless, as at sign-in
     (T584, the kit coordinator, 2026-12-23): a message that is no launch already starts it so, and
     a start of it with no window that met the waiting start meanwhile, and was told all is well,
     is then true.
   - **Its end** is a closing's (T579; the kit coordinator, 2026-12-22, and after the second
     review that day): the signals are caught first, as the ending under way, so the manager's
     stop that follows the release is caught whenever it comes. Then the gate shuts: from then on
     every call is answered `Ending` at the top of the handler, with nothing of it read or judged
     (no question to the bus, no look at the file system), or is left unread at the close. A
     refused caller loses nothing by it: it was given nothing, and our launcher's retry is judged,
     and refused, by the next process. Then the name is let go; what the bus had routed to the
     start before the release is read until the socket has been quiet 20 ms, at most 100 ms. The
     start waits for that at most 1 s, and exits 0 either way (past it, saying so in one line).
     Under the unit (`Type=dbus`) the manager stops it the moment the name goes and queues the
     next start behind that stop.
   - **An accepted launch:** the bundle is evaluated, and the launch is the app's first, as its
     own start's is today. No caller is answered success for a launch that is not delivered.
   - **No call within the bound:** the start was not made for a launch. It may have been made by
     hand (`systemctl --user start`), or by the bus for a message that is no launch, which the bus
     library answers without our handler and so never shows us. A kept app, whose unit also passes
     `--windowless`, goes on as a windowless start does, at sign-in for instance: it evaluates its
     bundle and opens no window. An app that is not kept opens nothing (T584; the kit coordinator,
     2026-12-23): it waits as a start whose calls were refused does, its 10 s counted from the end
     of the first wait, and a launch that comes late is still taken as its first. So a start of its
     unit by hand opens nothing and ends 10 s later. To open an app from a terminal, run its
     launcher (`kit-react start`, its desktop entry's `Exec`), which hands its unit an
     `activate`.

Refused calls cannot lock the app out: no unit has a start limit they could spend (T693,
[app-lifetime.md](app-lifetime.md), section 4). Until then `QUIET_FOR` was 60 s, to be no less than
the limit's interval. Now it only bounds how often a client whose calls are refused can have an app
that is not kept started: once in 10 s. Measured in the workflow's container, over 32 starts by the
bus, each with one refused open:

| | An app that is not kept | A kept app |
| --- | --- | --- |
| Processor time of the start, up to its answer (read in steps of 10 ms) | 10 to 30 ms | 10 to 30 ms |
| Processor time in 3 s of waiting | none seen | none seen |
| Memory of its own while it waits | 28 MB | 17 MB |
| A refused open, the app stopped | 18 to 40 ms | 19 to 39 ms |
| A refused open, the start waiting | 1.3 to 2.0 ms | 1.3 to 4.3 ms |

- At 10 s, a client that never stops costs at most 0.3 % of one processor, and the memory. One
  refused call holds that memory for 10 s, not for a minute.
- Longer gains little: a valid call that finds the start waiting saves about 25 ms.
- A kept app's own code, with what it keeps ready while it has no window, runs only once this time
  is over. For Files that is its cache: another reason for a short one.

What has run before a refusal, then, is all ours: Node, the launcher's modules, the native module,
and the bus connection. The app's bundle has not been evaluated, so none of its modules has run.

The bound is to be measured, not guessed: the latest arrival of the held call after the name is
owned, over a hundred starts by the bus on the remote machine, at 2 and at 4 CPUs, and once with
the machine loaded. The bound is that figure with its margin, written in the code's comment. A
start by hand that waits about a quarter of a second before acting as `activate` is fine. Two
seconds would be a slow app.

Measured in the workflow's container: the latest call came 0.31 ms
after the name was owned over 100 starts by the bus at 2 CPUs, 0.62 ms over 100 at 4, and 6.99 ms
over 50 at 2 CPUs with the machine loaded. Through the 20 ms polling of a unit's start it was
26.6 ms over 50. The bound, `FIRST_CALL_WITHIN` in `crates/backend-rune/src/bus.rs`, is 250 ms:
about ten times the worst figure.

#### When its launches are answered

Once the app's code has loaded, and not as they are taken (T714). They are taken before any of that
code runs, so a caller was told that all was well when the code then failed, and nothing opened.

- The code loads: answered as taken. It fails: `com.rougeos.Launch.DidNotStart`, with the app's id,
  and the start ends with status 1. The process dies: the bus ends the call.
  - A part of the app may have run before its code failed, and been handed the launch.
    `DidNotStart` says that the start failed, not that nothing was done; nobody sends again by itself.
- It still loads 10 s after the first launch that waits (`LOADED_WITHIN`): answered as taken, which
  it was. An app that hangs is the desktop's to show.
- The process is told to end meanwhile (a stop signal: the end of the session, an update): a launch
  the app was not handed yet is taken back and answered `Ending`, so the caller sends it again to the
  next process and it is acted on once. One the app was handed is answered as taken. So is every one
  when the person closes or quits the app: sent again, it would open what they just closed.
- The process has no thread to serve its name with: it does not start, and those that wait are told
  `DidNotStart`.
- The first of these to happen decides, for every launch that waits, and nothing after it changes
  that (`Gate::settle`, `bus.rs`).
- An answer is sent within 50 ms of the last thing the process does on the bus, or lost. The bus then
  tells the caller `NoReply`, as when the process dies: that is "not known", never "it did not reach
  the app".
- What waits is bounded by the rate every launch passes, 50 a second from all callers: some 550
  answers of under 100 bytes.

The price is an answer that comes later by the time the code takes to load. The window does not wait
for it. Measured in the workflow's container, medians of 12 starts, against the same build answering
at once:

| | Files | A small app |
| --- | --- | --- |
| The call's answer, from the call | 55 ms, was 22 | 46 ms, was 22 |
| The first frame, from the start | 64 ms, was 65 | 34 ms, was 34 |

#### Its limits

- A held call later than 250 ms: under a load that delays it past the bound, a kept app starts
  windowless and the late call is judged as a call to a running app; an app that is not kept
  opens nothing and waits its quiet time, and the late call, taken, is its first launch.
- A start by hand is a quiet door. A kept app with no call within its 250 ms goes on windowless
  at once, as at sign-in. An app that is not kept, with no call within its 250 ms, and any app
  whose call was refused, waits for a valid one for 10 s from the end of that first wait or from
  the first refused call (later refused calls do not move it); then a kept app goes on windowless
  and one that is not kept ends. It goes on at the next valid call (accepted, the kit
  coordinator, 2026-12-22). For an app that is not kept, a call that comes once those 10 s are
  over is answered `Ending` and moves nothing, whether or not the start has yet woken to its end
  (`launches.from-bus.late-call-ending`, the hook `KIT_TEST_LATE_CALL`). For a kept app, such a
  call finds the start gone on, decided under the same lock as the time: it is an ordinary
  launch of the running app (`launches.from-bus.late-call-kept`).
- A launch taken while the start's first call, a slow open, is judged is the start's first
  launch, whatever the order: taken before that open's refusal is noted or after it, and with its
  own outcome noted before the end is decided or after it. The end is decided under the call
  state's lock and then the gate's, and reads there whether a launch was given under the gate
  (`launches.from-bus.taken-after-a-refusal`, `taken-after-the-quiet-end`, the hook
  `KIT_TEST_TAKEN_AFTER`). A start whose serving thread is gone within its first wait, with no
  call, opens nothing and ends (`launches.from-bus.gone-early-opens-nothing`); a kept app's goes on
  windowless with no name served (`launches.from-bus.kept-gone-early`), and a kept app's gone after
  a call ends as one that is not kept does (`launches.from-bus.kept-gone-after-a-call`).
- A call routed to the ending start and still unread when it exits (past the drain's 100 ms, or
  sent in the last moment) is answered by the bus with `NoReply` within a few milliseconds (seen
  on the lab machine by the base system's trials, T579). Our launcher reports it as not known to
  have reached the app, and does not send it again: it may have been taken. A call that comes
  after the release is held by the bus for the next process (`Type=dbus`; 20 of 20 in the same
  trials).
- An app that crashed holds its name until the system has written its memory out: about a second for
  Files on the lab machine, where each of 7 calls in that time was lost with it (T693). Our launcher
  looks before it sends. The kernel says of a process that its memory is being written out, or let go
  (`kit_core::launch::is_dying`), and from then on none of its code runs. It sends nothing to one like
  that, waits until it is gone (10 s at most) and has the app started.
  - So a press then is sent once, to the next process. How the app's unit ended is not asked: it cannot
    say whether the crashed app had taken the press, which may be what crashed it.
  - A crash in the moment between the look and the call is answered `NoReply`: not known, as above.
  - Measured on two hosted runners, the state covers the whole time from the crash until the name is
    free: 0.4 to 0.5 s for a program of 300 MB, 1.9 to 3.4 s for one of 1.5 GB; 10 to 110 ms after a kill.
  - A launcher that is not ours, and one in a sandbox, does not look: there the press is lost, and
    answered `NoReply`.
- A caller that is not our launcher sees the window between the end's decision and the release as
  an error: its call, routed to the ending start, is answered `com.rougeos.Launch.Ending` ("the
  app is ending: the launch did not reach it; start it again"). The open was not given to the app.
  A plain bus client (a file manager of another toolkit, `gdbus call`) must send it again to the
  app's name, which the bus then holds for the next process, or the open is lost; our launcher
  does so itself, within its second. Checked with the window held open by the checks' hook
  (`KIT_HOLD_BEFORE_RELEASE_MS`): `launches.from-bus.ending-retried`.
- A start of the app's own unit that finds its name held by a process outside the unit (a
  development copy) says so in one line and ends with status 0, so that the manager does not
  start it again and again while that process lives (T579). A
  start from a terminal in the same case ends with status 1, as before.
- The end itself, a call that lands between the decision and the release, is checked by bursts:
  valid opens sent 3 ms apart from four offsets around a quiet time of 300 ms, each delivered
  once or answered `Ending`, none hanging (`launches.from-bus.across-the-quiet-end`). The quiet
  times of the checks are set by a hook that only their build of the native module has
  (`test-hooks`, `KIT_QUIET_FOR_MS`; a test reads the image's build line for it).
- A message that is no launch (`Introspect`, `Peer.Ping`, `Properties`, a call to another path or
  interface) is answered by the bus library without the handler, and the bus library offers no
  way to see it (T584, read in rune-dbus's `server.rs`). A start the bus makes for one sees no
  call: an app that is not kept opens nothing and ends after its quiet time; a kept app goes on
  windowless, which any local process of the person's could ask of it by starting its unit
  (`launches.from-bus.no-launch.*`).
- A local client can make a start of an app that is not kept last its quiet time, 10 s, and start
  another after it: one process with none of the app's code run (Node, the launcher, the native
  module, two bus connections) at a time, and nothing else. It can no longer keep one start alive
  for good: the quiet time is counted from the first refused call.
- One misbehaving client of the same user can delay others' launches, within bounds (T584), but
  for two ways of filling the count of reads, both accepted (the kit coordinator, 2026-12-23).
  The cap is there so that a stuck read costs threads of ours no more; the refusals are its
  stated effect.
  - A caller whose own root never answers (a file system daemon of its own that hangs) can, with
    four calls in 0.8 s, fill the count, and from then on every open and every caller that must
    be looked under is refused at once, for as long as those reads stay stuck: as long as that
    daemon lives.
  - A caller with a mount that never answers can send four opens of paths on it, one at a time.
    Each is deferred, answered `Stalled` at its 10 s, and its judging thread stays in the kernel,
    holding its place. After about 40 s the count is full, and every open from every caller is
    refused `Stalled` at once, as is every caller whose root must be looked under, for as long as
    the mount hangs; during those 40 s other callers' opens are answered `Busy` (the limit above).
    A person sees opening a file in that app from elsewhere fail with the app's stalled error
    until the mount answers or the app is restarted. The app itself, its windows and its
    `Activate` go on.
  - Why both are accepted: a thread stuck in the kernel cannot be taken back; the callers that
    reach this path are the session's own processes (a sandboxed caller is refused before it,
    and opens through the portal), and such a process can already end the app.
  - A caller in our mount namespace whose root is `/` (the launcher, a terminal, the shell) is
    read from `/proc` alone, and nothing of its file system is touched. Any other caller has its
    root looked under on a thread of its own, within 200 ms; past it, the caller is refused
    (`com.rougeos.Launch.Stalled`) and the look is left to the kernel, counted with the judging
    of opens. With four under way, such a caller, and an open, are refused at once. A caller that made
    itself not dumpable, whose links under `/proc` cannot be read, is refused `UnknownCaller`, as
    before.
  - What is checked of that, and where (`launches.serving.*`): a caller in a chroot, and one in a
    chroot that holds `/.flatpak-info` (refused `Sandboxed`), with real roots on the hosted run;
    the bound and the count of stuck reads through a hook of the checks' build on any machine
    (`KIT_TEST_FOREIGN_COMM`, `KIT_TEST_SLOW_ROOT_MS`); the decision of whether a root is ours by
    kit_core's unit case. Not yet judged: a caller in a mount namespace of its own. The checks'
    containers let no process make one, and its real case is a sandboxed app on the image. The
    image's test is to judge it (a sandboxed caller refused `Sandboxed`, an unsandboxed one in its
    own mount namespace treated as the rules say), and T584 is not closed before it has been.
  - A caller is known by its unique name: allowed before, it is not asked about again; refused for
    who it is, it is refused again; refused because it could not be read, it is refused again for
    a second without a question. Each of the three is at most 256 names, the oldest forgotten
    first; a name forgotten is asked about again, so being full never allows a refused caller.
    So one connection costs at most one question a second, whatever it sends.
  - Still open: many new connections at once can use up the 100 questions a second that all
    callers share, and our launcher, a new connection each time, is then answered `TooFast`. It
    takes a process of the person's spending its own resources, and gives it no more than ending
    the app would: a written limit.
  - The serving thread is held at most `JUDGE_INLINE`, 20 ms, by an open (T584, step 3); one open
    at a time is judged off it, another answered `Busy` meanwhile, nothing of it read. What is checked
    (`launches.serving.*`, the checks' hook `KIT_TEST_SLOW_STAT_MS`): an activate taken while a slow
    open is judged (`slow-open-activate`), a second slow open answered `Busy` at once
    (`second-slow-open-busy`), and an open answered `Busy` sent again by our launcher until it is taken
    (`busy-sent-again`), a pending open answered `Ending` at `closing` (`deferred-at-closing`), and
    a reply dropped unsent answered `Failed` at once, by a panic and by an early return
    (`deferred-panic`, `deferred-early`, the hook `KIT_TEST_DEFERRED_ENDS`); nothing of an open
    answered `Busy` decoded (`busy-reads-nothing`, its body's unread bytes in a trace line), an
    open's bounds checked before its judging (`bounds-before-judging`), and a judging that panics
    answered `Failed` (`judging-panics-failed`, a path named `kit-panic*`). No reply is sent or
    dropped while a lock of the bus's is held: the checks' build writes a line when one is, and
    `launches.no-reply-under-lock` reads every app's log for it.
- A running app's closing shuts the gate from another thread, with no lock shared with a call
  already past the gate's first reading: that call is still read and judged within its bounds,
  about 420 ms at most (the credentials question, 200 ms, a new second connection included; the
  look under a root that is not ours, 200 ms; an open's inline judging, 20 ms), while the closing
  ends the process within its bound, and is answered `Ending` at the gate if the process is still
  there. An open already deferred is answered `Ending` by the closing itself. A start by the bus
  has the same window: its end is decided under the lock a call's first step takes, so a call
  that comes after it is answered `Ending` with nothing judged, but a call that came before it,
  while another call was the start's first, is still read and judged within the same bounds and
  then answered `Ending` at the gate. None is taken once the end is decided.
- A link's kind is read from the name the person gave (above).
- The path may be replaced between the check and the app's own open: the check is a gate, not a
  guarantee (above).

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
- One table of the options that take a value (`VALUE_OPTIONS`, `open-paths.mjs`) is read by every
  reader of the command line: the split at `--files` and `--`, the paths, and `cli.mjs`'s
  own. A value is never read as an option: `--app --open` is the folder
  `--open`, `--app --files /dir` the folder `--files`, and `--bundle --new-instance` a bundle,
  with no instance of its own. A test checks that every option `cli.mjs` reads a value of is in
  the table.
- After `--files` every argument is a path, one that begins with `--` too. After `--open`, such a
  value is refused as a flag taken for a path.
- `--app`'s folder follows the rules a path does: holding U+FFFD, or relative from a folder whose
  name does, it is refused.
- A name that is not valid UTF-8 is given to the app as its bytes, a `Buffer` among `onLaunch`'s paths,
  on every route (T663, the kit coordinator, 2026-12-23). Before, it was refused on every route
  (`NotText`), and so was all that came with it. A name that holds a real U+FFFD is valid UTF-8, and
  is given as text.
- On the command line, Node decodes the arguments and puts U+FFFD where a byte does not decode. A
  path that holds one, or a relative one from a folder whose name does, is read again as bytes from
  `/proc/self/cmdline` and `/proc/self/cwd` (this replaces the coordinator's word of 2026-12-22). Where
  they cannot be read it is refused by name, so that a mangled path is never opened.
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
- **Apps:** Files declares `"opensWithin": "home"` (T632). Files declares `"opens": ["inode/directory"]`, and its desktop entry's `Exec` ends in
  `--files %F` (on `main` since 2026-12-23, with its handler, T557). Before that, Files handled
  `open` as `activate`, left the paths untouched, wrote one line to its log, and said nothing in
  its UI about the paths being opened (the coordinator, 2026-12-22).

## What stays open

- **A refusal after the check.** An app may still refuse a path the check has passed. The bus's
  success then still means "taken": the app leaves its view as it was, and the caller is not
  told. And the window has come forward already: a launch that passes the check is delivered, and
  delivering it brings the window forward before the app's handler runs. The case that showed it,
  a folder outside Files asked of Files (the apps coordinator, 2026-12-22), is refused by the check
  now ("The place", T630). What is left is what only the app can judge, and there this is a
  documented limit: the app keeps its view, and the raise stands. For Files that is three cases, on
  purpose (T557; confirmed by the apps coordinator, 2026-12-23): a path in Files with a `..` in it, a
  folder reached through a link in Files, and an open of more than one folder. The way back is a reply that waits for the app's handler, bounded in time, with the window
  brought forward only once the handler has taken the launch. It needs a
  reply that is sent later, which there is since T584. For an ordinary open it is not built;
  [show-in-files.md](show-in-files.md) proposes it for a request of its own (T1041).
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
   - an empty `--open` and one with no value are refused by name;
   - a name that is not UTF-8 is given as its bytes, by the command line and on the bus (`%FF`), with
     the other paths of the call as text, and a real U+FFFD (`%EF%BF%BD`) is delivered to the folder of that name;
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
