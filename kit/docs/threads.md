# Where the app's JavaScript runs

How the framework places the app's JavaScript and the drawing loop on threads, what each model
costs and gives, and what the window shows when a script is stuck (specs/13-app-framework.md,
section 4; Q85).

## The models

| Model | Drawing loop | App's JavaScript | How to ask for it |
| --- | --- | --- | --- |
| **Worker** (default) | the main thread | a worker thread with its own event loop | nothing; `launch({ thread: "worker" })` |
| Interface thread (option; Linux) | the process's main thread | the same thread: Node's event loop is run from inside the drawing loop | `kit-react start --interface`, `launch({ thread: "interface" })`, `KIT_THREAD=interface` |
| Single context (Linux, comparison only) | a thread of the native module's own | Node's main thread | `kit-react start --single` |

The owner's decision (D76, 2026-12-16, superseding the trial of D71): "It's okay if we keep
the JS in a worker thread. That's technically what happens in Chrome. Blocked JS doesn't block
scrolling for example. We just need to make sure the JS code updated the UI in one pass, and not
do async list load or anything like that." The worker model is the default for built apps, dev
mode and the canvas, on every platform. The interface-thread model stays as an option: it works
on Linux, and on macOS it does not draw a real window's first frame (below, "Not done yet").
The conformance suite runs in the default model; one run in the interface model on Linux is an
optional job (`KIT_THREAD=interface tests/conformance/run.sh`).

An app that runs without a window (`kit.runsWithoutWindow`, docs/app-structure.md) runs in a
worker only: the interface-thread model runs Node's loop through the window's state, which such
an app gives up while it has no window, and the launcher refuses the other two for it (T486).

### Short turns (T1578, Linux)

The two threads that make an app's frame, the one that draws and the one that runs its JavaScript,
each ask the kernel once, at their start, for a time slice of 0.5 ms (`crates/core/src/turns.rs`;
an app written in Rust has the first). With every processor busy, a thread that wakes then runs at
once instead of at the next tick, where the kernel lets a woken thread cut in (`preempt=full`,
which is the image's to say). It is not a larger share of the processor: the same, in shorter turns.

The compositor asks for 0.3 ms, so it still goes before an app. No other thread of the app and no
program it starts has the slice (`SCHED_FLAG_RESET_ON_FORK`, which also starts them at nice 0 if
the app runs below it). A kernel that refuses, or one before 6.12, leaves everything as it was, and
nothing is said. The check is `launcher-pools.image.turns-*`.

### A fast core (T1586, Linux)

On a computer with slow and fast cores the kernel puts a thread that has had little to do on a slow
one, at a low speed, so an app at rest draws the first frames of a scroll or an animation slowly. While
one of an app's windows is **the one in front**, the two threads that make a frame ask for the whole of
a processor's speed (a least speed of 1024, `crates/core/src/turns.rs`), and give the request back when
none is. It counts only while a thread runs, so an app at rest costs nothing. An app behind never asks:
it would cost power for something nobody is looking at.

- **In front** is the display server's word on a window, and where it says nothing, that the window or a
  popup of it holds the keyboard (`crates/backend-rune/src/front.rs`). A menu of the app, and the front
  going from one of its windows to another, change nothing. A window that is closed, hidden or minimized
  is not in front; an app with no window never is.
- **The drawing thread asks for both.** It alone knows the windows. The JavaScript thread gives it its
  number, and takes it back as it ends.
- **Nothing else gets it**: no other thread of the app and no program it starts.
- **The desktop's own pieces never ask.** A bar is in front of nothing. A piece that should draw fast
  while it is used (the open launcher) would need its own rule for when that is.
- A kernel that refuses changes nothing, and nothing is said.

The compositor asks for the same while it draws. Both were measured on real machines before being built;
the figures of real machines are not on this page. The check is the `fast-core` behaviour part.

## The interface-thread model

`crates/node-host/src/here.rs`, `packages/cli/node/launch.mjs`.

1. The launcher calls `runHere(title, width, height, args, start, drain)` while the main script
   runs. Node's own event loop has not started then (`performance.nodeTiming.loopStart` is -1,
   checked), and never starts: the drawing loop takes the thread, and Node's loop is run from
   inside it. Running Node's loop from inside one of its own callbacks would skip the handles
   the outer run had taken (libuv's `uv_run` is not reentrant), hence the check.
2. A watcher thread (`kit-node-loop`) waits on the loop's own descriptor (`uv_backend_fd`: an
   epoll set on Linux, a kqueue on macOS, read with `select` there) for at most the next timer
   (`uv_backend_timeout`). When it fires it asks the interface thread, through the backend's
   task queue, to run Node's loop once without blocking (`uv_run(UV_RUN_NOWAIT)`) and then the
   pending ticks and promise reactions (`process._tickCallback`: the call is nested inside the
   launcher's, so Node does not drain them itself). It sleeps until that is done, then waits
   again with the new timeout. Timers, I/O, `setImmediate`, worker messages and thread-safe
   functions all arrive this way. Electron runs Node inside Chromium's loop the same way.
3. Events go to the app's callback directly, on the interface thread, at the moment the backend
   emits them, followed by the ticks and promise reactions they leave. The batch the app commits
   in answer is queued before the backend's next frame. An event emitted while JavaScript is
   running below (a native call the app made) or from another thread is queued and delivered
   when JavaScript returns, in order.
4. Rows: a list that lacks a row emits `rows` and the answer is in the queue when the call
   returns. The same code path as the worker model's wait, with nothing to wait for.
5. Each run of Node's loop is bounded (16 turns while work is due at once), so a script that keeps
   scheduling work cannot keep a frame from being drawn between turns.

What it changes for app code: nothing in the interfaces. A handler that takes 50 ms holds the
drawing for 50 ms: no frame, no spinner, no momentum during it.

## Busy state

Owner (2026-12-15): "Let's have a busy state for the whole window ... when you restart the
system and it tries to reopen Windows, it shows a snapshot of the previous window with a loader
on top, so we can do something like that."

Rule: when the app has not answered for a set time, the window shows its last drawn frame with a
loader over it and takes no input until the app answers. Never empty slots, and never stale
content presented as live.

The limit is `KIT_BUSY_MS`, 1000 ms by default: a proposal. Shorter stalls stay what they are,
a pause; a loader that flashes for 300 ms would be worse than the pause.

### Who draws it

The thread that is stuck cannot draw, so who draws the loader depends on the model.

- **App on the interface thread (an option).** A stuck script holds the thread that draws. No
  frame is drawn while it runs, so the window cannot show a state the app has not produced, or an
  empty slot. The window's last frame stays on screen, because the compositor or window server
  holds its buffer, and input waits in the queue. Someone outside the stuck thread must draw the
  loader:
  - **On our OS, the compositor.** It holds the window's last buffer. It asks the app whether it
    answers (below, "The compositor's ping"), and in this model the thread that is stuck is the one
    that would. After 3 s it draws a dark layer and a spinner over the window, until the answer.
  - **On macOS, the system.** After about two seconds without the app taking events, the window
    server shows the spinning cursor over the window, and the window keeps its last frame. No
    dimming or loader is drawn. A watchdog thread could draw one through Core Animation, whose
    animations run in the render server rather than on the app's threads. The main thread would
    prepare, hidden, a layer over the window's content: a dim fill, and a ring with a rotation
    animation. The watchdog would show it in an explicit `CATransaction` and flush. Core
    Animation allows layers to be changed off the main thread this way, though AppKit's
    layer-backed views do not promise it. Not built: it needs the renderer's window or a view of
    our own beside the renderer's, and a test on the macOS machine. Through the renderer itself
    it is not possible, because the renderer draws only on its own thread, which is the stuck
    one.
- **App in a worker.** The interface thread is free, and it draws the busy state itself.
  Built in `crates/backend-rune/src/busy.rs`. The window is drawn from the next frame with a
  dimmed layer over all of it and a turning ring in the middle when:
  - a list has waited for rows past the limit (this replaces the old one-second watchdog that
    showed the list's slots empty; the frame in which the wait gave up still shows the empty
    slots, once: that frame is in the middle of its layout and cannot add the layer);
  - events have waited for the app past the limit. Every event sent to the app is counted;
    while some are unanswered, the watchdog sends a `ping` event carrying the count, at most
    every 50 ms, and the app calls `pong(count)` when it reaches it (events arrive in order, so
    it has then handled all of them). An idle app gets no pings. The inspect interface's `act`
    waits for that answer before it acts, and sends a ping of its own meanwhile, at most every
    50 ms (T440; docs/backend.md). A stuck script that no list
    waits for is covered this way: the press that started it is unanswered. The watchdog polls
    every 20 ms only while events wait (or, in the other model, while a script runs on the
    interface thread), and is parked otherwise, woken by the event that arms it (T416): an idle
    app's process does not wake for it at all;
  - the app's worker has ended (below).

  The layer takes every pointer event. It stays until the app answers: its next batch, or a
  `pong`. Either one also begins the wait anew for the events that still wait: an app that
  answers some of them is slow, not stuck, and the layer says "stuck" (T858).
- **The compositor's ping** (T662, Linux). A compositor asks a client whether it answers when the person
  acts on its window (`xdg_wm_base.ping`), and shows it as not answering when nothing comes back in
  time, 3 s on ours. The question reaches the thread that draws. That thread is free while the app's
  code is stuck, so the framework does not answer there: it waits until the app's code has turned
  (`crates/backend-rune/src/ping.rs`).
  - **Any turn counts.** For each question the app's thread gets a `ping` of our own at once. That
    one's answer, an answer to an earlier one, a batch: each shows that the code runs. An app that works
    through a long queue answers.
  - **Loading is not hanging.** Until a window of the app has shown, the framework answers for it. With no
    window open, until its code has loaded.
  - **An app whose thread has ended does not answer,** unless a new thread connects.
  - The question is also something the app has to answer, as an event is: with no event waiting, the
    window is drawn busy after the limit all the same.
  - **The window is shown stuck once.** It is drawn busy at 1 s and the compositor finds the app at 3 s. A
    window drawn busy says so to our compositor, with the frame that has the layer and until the
    first without it (`set_own_mark`, `src/shape.rs`). The compositor then draws nothing over it, and a press
    on its close button closes it as before. The rest is as for any app that does not answer: it moves
    from anywhere in it, and gets no press.
  - The behaviour check is `answering`.
- **Input at once** (T908). On Linux, in windows and shell surfaces. A key, committed text, and a
  press or release go to the app when they arrive, not with the window's next frame. Drawing keeps
  the display's pace, and motion and scrolling still go with the frames.
  - Why: while anything in the window moves (a spinner, a scroll bar fading), the next frame is up
    to a refresh away, and it leaves without the app's answer, which goes in the one after. With a
    spinner, a key that the app answers was on the screen after 40 ms and a click after 55 (medians,
    60 Hz); both are after 25. With nothing moving there is no difference on the CPU painter, 3 ms.
    On the GPU painter a click then went from 39 ms to 23.
  - It is the renderer's own setting (`platform.rs`, `INPUT_AT_ONCE`), off by default there. Not on
    macOS yet, where it has not been measured, nor in a menu that has a surface of its own.
  - `input-at-once` checks it against the same app with `RUNE_KEYBOARD_DISPATCH=batched` and
    `RUNE_POINTER_DISPATCH=batched`, which turn it off.
- **Input in order** (T444; [proposals/held-input.md](proposals/held-input.md)). On Linux only
  for now: on macOS the hold does nothing (below, "macOS, not held yet"). A discrete
  input (a pointer button, a key, input-method text, a touch's start or end) that comes while
  the app's answer to the input before it is outstanding waits in the renderer, with every input
  of its window after it, until the app has answered and the tree is rebuilt from that answer;
  then it is judged against that tree, with the time it was made. Nothing waits while that answer
  is in: typing at 15 keys a second into the Tasks app holds no key, idle or with every core busy.
  - The answer waited for is to the events a person's press, key or text made (`busy.rs`,
    `input_made`), and the batches the app sent with it; never to the streams the renderer sends
    because something scrolled, loaded or was laid out (a list's ranges and rows, scrolling,
    hovering, a drag's moves). An app can be sent those without pause, and an input that waited
    for all of them would wait for a lull: Messages' thread list sends about 190 ranges a second
    while at its end (T471), and its keys waited up to 2.9 s that way (T444's log).
  - Each of those batches is waited for by its own number, until every window it changed has taken it.
    A window takes its batches in its own turn, so a later one for another window may be drawn first:
    it does not stand in for one that is still to be taken (T1998).
  - The question is `busy::hold_verdict`, asked by the renderer for each such input: go when
    that answer is in; once the window is drawn busy, a press is dropped (the layer took it
    before) and a key waits up to 10 s more (type-ahead through a stall); otherwise wait, and the
    app is pinged at once, so the wait is its answer time.
  - The answer's arrival wakes the renderer's loop and nothing more: the answer's own batch is
    what rebuilds the tree, before the input is fed. A rebuild at the wake made every list on
    screen send its range again, an event that the next verdict then waited for, about once a
    millisecond (T444's log). `held-wait-sleeps` bounds the view's builds over a held wait (6).
  - A press is answered before its release is given to the app, so the press's own state (a row
    selected, the focus moved to a list) is drawn until the release's answer, as a person sees it
    for as long as the button is down. A press and a release sent with no time between them,
    which no pointer produces, used to show only the result. The settled checks now click as a
    person does, sampled through, and first set the scene so that the press has no state of its
    own (the row already selected, the focus already on the list); every sample is still the
    picture before or the settled one, in that order, but for the clicked control's pressed look
    inside its own bounds before the settled picture (`tests/lib/frames.py`, `click`;
    `settled.seeded.*`). The hold makes no result later: on 2 CPUs a folder opened
    34 and 46 ms (medians) after a double click's last release with it, 49 and 47 ms without;
    after a fast double click, 49 and 48 ms with it, 44 and 49 ms without (T444's log).
  - Considered and not done: drawing a press and its waiting release as one picture. The
    renderer would hold back each frame while input waits, so a burst of keys typed ahead would
    show nothing until the last was answered, and it needs a patch to how the renderer presents;
    a person's click shows the pressed state anyway.
  - Motion behind a held input is kept to its last position, and a key's repeats to one; motion,
    scrolling and gestures never start a hold, wait only behind a held pointer input (a click
    fed after the view scrolled would land on what is there now), and pass held keys. A release
    is never dropped, so nothing stays pressed; once the window is drawn busy it goes at once.
    Lifecycle, focus, geometry and close never wait, nor does what the compositor does with a
    press before any client sees it.
  - A press on a window's bar needs no rule of its own: under sway a kit window has no
    client-side move region (`.window_drag()` only where our compositor's shape protocol is,
    `crates/backend-rune/src/window.rs`), and under ours the bar is the compositor's, which moves
    the window itself, even from an app that reads nothing (`held-bar`, `shape`). Kit has no drag
    out yet.
  - `KIT_HOLD_TRACE` logs each held input (busy.rs). It changes the timing it observes: it pings
    the app after every event, so answers are known sooner than without it. A pass with the
    trace on says nothing about the same check without it; that is how the wait for a lull
    above passed on the remote machine and failed in the workflow.
  - `KIT_INPUT_HOLD=0` turns it off: a diagnostic, to measure without it, not a setting for an
    app or a person. The renderer's side is `patches/rune/input-hold.patch`, in the pin since
    `pin-2026-12-22j`.
  - **macOS, not held yet.** On macOS a handler reads, while the event is dispatched, what AppKit
    left beside it, and an event held and fed later would find it gone or replaced by a later
    event's:
    - a key's commands and direct commit: rune-window's `KeyMetadataQueue`
      (`macos/hooks.rs`) holds them in an active slot set only while `dispatch_keyboard_event`
      delivers that key (`doCommandBySelector:`'s selectors, text the input method inserted
      without marked text and the range it replaces); the host reads them with
      `take_key_commands`, `take_direct_commit` and `take_ime_replacement` as it handles the key
      (`window/host/events/window/keys.rs`, and the overlay's `window_event.rs`);
    - a composition's clauses and a reconversion's range: the view's `ime_clauses` and
      `ime_replacement` slots, one each, overwritten by the next `setMarkedText:` or
      `insertText:`, read by `take_composition` and `take_select` as the `Ime` event is handled;
    - the current event: `press_activation::for_window` asks `current_event_is_first_mouse()`
      of `NSApp.currentEvent`, and a drag out must start inside the mouse-dragged event that
      crossed the threshold (`begin_host_drag_out`); a title-bar drag uses the live event too.
    A first version carried these with the held event (taken when it is held, given back by
    the readers while it is fed: about 65 lines) and was not compiled; it is in T444's log and
    the branch's history. Carried or not, it must be checked on macOS before the hold is on
    there: typing through a slow answer, Command shortcuts, dead keys, an input method's
    composition, a click on an inactive window, a title-bar drag right after a click.

**When the app's worker ends** (T062). In the worker model the launcher's thread is held in the
drawing loop, so its JavaScript never runs again: a `worker.on("error")` or `on("exit")` there
never fires. An ending worker was silent: on the owner's Mac a canvas lost its worker to an
error thrown from a timer, the window went on drawing (hover styles, scrolling) and ignored every
click. Now:
- the app's own thread writes the error and its exit to the log as it ends
  (`{"event":"app-error","origin":…,"error":…}` and `{"event":"app-exit","code":…}`,
  `packages/react/src/reconciler.ts`);
- the native module watches the worker's environment (a Node-API cleanup hook, which runs however
  the thread ends); when it is torn down while the window is open, the backend logs
  `kit: the app's JavaScript thread has stopped …` and `{"event":"app-gone",…}`, and draws the
  window busy for good;
- with no window on screen there is nothing to draw busy and nobody to close it, so the process ends
  with status 1, and what started it starts it again (T809): our compositor a piece of the
  desktop, its unit an app kept without its window. A window still held for its first content is
  not on screen either (T306): an app that has rendered nothing yet when an error ends its thread
  ends the same way. The same holds when a kept app's thread ended under its window, once
  the person closes it;
- the canvas's control API logs `{"event":"control-closed",…}` when its record and socket go
  with the thread, or as the process ends (`onClosing`).

**When the process ends** (T432). In every model the renderer ends the process itself once its
last window has closed or it has quit, and nothing of the app's thread runs after that: not its
`exit` handlers, not `beforeExit`. The one thing that runs is the app's `onClosing` handlers,
for at most 200 ms ([app-structure.md](app-structure.md#when-the-process-ends);
`crates/backend-rune/src/closing.rs`). The backend catches SIGTERM, SIGHUP and SIGINT for it,
since Node gives signals only to the main thread, which in the worker model is held in the
drawing loop: before, a signal killed the process there with no word.

**When the app cannot load** (T384). A start whose app never loads ends at once, with one line
that names the file and says why (`kit-react start: …` or `kit-react dev: …`) and a failing exit
code, in each thread model and in dev mode (`packages/cli/node/start-failure.mjs`):
- a bundle or entry that cannot be read (it does not exist, it is a folder, no permission) is
  found before any window opens;
- a module that throws while loading is caught by the thread that loaded it, which writes the line
  and ends the process with status 1 through the native module (`exitNow`, `_exit`). In the worker
  model that thread is the worker: the launcher starts it from a few lines of text (`APP_WORKER`
  in `launch.mjs`, Node's `eval`) that import the bundle, not from the bundle's file. Text and
  not a file of its own because on the image the launcher is one bundled file with nothing beside
  it (`os/elements/kit/launcher.bst`); the part `start-failures` builds it that way and starts
  apps through it. Closing the window would not do: the renderer then ends the process itself,
  with status 0, and nothing after the drawing loop runs.
- a worker that ends after the bundle has loaded and before the app's first `render` ends the process
  too, with its own status and a line that gives the error, if there was one (T306): what the app
  awaited first was rejected, or it called `process.exit`, which in a worker ends the worker alone.
  From the first `render` on, the renderer and the native module see to it (above).
Before, such a start opened a window that stayed blank, printed nothing and never ended: the
worker's error was an event for a thread that runs no JavaScript. The check is the behaviour part
`start-failures` (`packages/cli/test/start_failures.py`).

**When a built app's first render fails** (T306). An error of a render or an effect that no boundary
catches takes React's whole tree down, while the app's thread goes on. The renderer tells the native
module (`appFailed`; `backend-rune/src/busy.rs`, `app_failed`), which looks at what the person sees:
- no window of the app is on screen (the first frame has not come, or the app runs without a
  window): the process ends with status 1 and one line, `kit: <app id> failed with no window on
  screen: …: <error>`. It would otherwise stay as a process that nobody sees, and, as its id's one
  process, take every later launch and show nothing. If the app had said that work was under way
  (`setUnfinishedWork`), the line says that it was cut short;
- its window is on screen: nothing ends, and the error is in the log, as before. The window is there
  to close. An app that runs without a window ends once that window has gone, also when it went
  with the tree.
Left as they are: a piece of the desktop, a program that goes on after errors
(`goOnAfterErrors`, T809), and dev mode, which shows the error in the window (below). A launch is
answered as taken once the app's code has loaded, which is before its first render (T714); a launch
that comes after the end starts a new process.

In dev mode an error nothing caught (a throw in a timer, a promise nobody awaited) does not end
the worker: it is logged as `app-error` and the app goes on, as a page in a browser does
(`packages/cli/node/dev-worker.mjs`). A built app ends on one, and its window shows it.

**A program reload in dev mode** (T278). An update that no module accepts on its way up to the
app's entry (an edit to a `.ts` module the entry imports, to the renderer, or a landing that
changes many files at once) makes Vite's module runner load every module again and run the entry
again, in the same worker, against the same window: it is logged as
`{"event":"program-reload"}`. The renderer is then loaded a second time beside the first. What
names nodes and batches is the thread's, not the module's (`packages/react/src/reconciler.ts`,
"the thread's window"), so the second load never gives a number the host holds; and its
`render` has the first load take its tree down before it mounts the app from nothing, logged as
`{"event":"remount"}`. State kept on the global object (the canvas's selection and settings)
carries over; React state does not, as on a page reload. Before this, the second load counted
from 1 and rendered into the first's root: the host replaced the first's nodes with the second's
and deleted them with the first's tree, and the window stayed blank (`insert: unknown child N`).

**An error that nothing catches, in dev mode** (T823). React takes the whole tree down when an error
of a render or an effect meets no boundary, and the window was blank until a later save. In dev mode
the app is now mounted again from nothing, once for each hot reload; if it throws again, the window
shows the error and the app's frames until the next hot reload, which mounts the app anew
(`packages/react/src/reconciler.ts`, "an error nothing caught"; `test/uncaught.test.mjs`). A built app
logs the error, and ends if no window of it is on screen (above). The usual cause is gone too: hooks in plain `.ts` files (an app's
controllers) are signed for React's refresh like components, so one that calls another hook after an
edit starts its component anew, where it threw before.

When the host reports a node the renderer named and it does not hold (`unknown node`, `unknown
parent`, `unknown child`), the two no longer agree, and every later batch is suspect. Each
report is counted (`stats.hostFaults`) and logged. In dev mode the app is mounted again from
nothing, once (`{"event":"remount"}`); a report again within 10 s of that is logged once
(`{"event":"host-fault"}`) and left, so that a remount that does not cure it cannot loop. A
built app only logs it: mounting it again would drop what its user has in hand.

Not built: starting a new worker in the same window. The backend accepts a new `connect` (it
clears the ended state), but the main thread cannot start one while it is held drawing; it would
need the native module to ask the main thread's loop for it.

### What is built

- `crates/backend-rune/src/busy.rs`:
  - a watchdog thread (`kit-busy`) that notices a script running on the interface thread past
    the limit, logs it, and logs when the app answers again;
  - the worker model's busy layer;
  - the inspect request `busy`, answered by the inspect interface's own threads. While a script
    holds the interface thread it still answers, with `busy`, `since`, `js_running_ms`, `shown`,
    `gone` (the app's worker has ended), `unanswered_events`, `inputs` (`key_up` and `release`: how
    many keys let go and buttons released have reached the app's windows), `limit_ms`, and `stalls`
    (each period past the limit, with its start and length).
- The conformance group `busy` (`tests/conformance/run.py`) uses a press whose handler blocks
  for 3 s (`tests/bench/threads/main.tsx`). It checks that:
  - the busy state is noticed within the limit;
  - it ends when the handler returns, with the handler's new state shown;
  - in the interface model, no frame is drawn while the script is stuck;
  - in the worker model (the default), a jump in the React list during the handler draws the window busy
    until the app answers.

## What each model costs and gives

Measured with `tests/bench/threads.py` on `tests/bench/threads/main.tsx`, in the Linux build
machine (headless compositor, software painter, 900x700 at scale 1), one run per model, load
average 0.9 to 1.4. "Gap" is the longest time between two drawn frames; "work" is a frame's own
time (update and encode, median and worst), which in the interface model includes the app's
JavaScript that ran in it.

| Script | Interface thread (option) | Worker | Single context |
| --- | --- | --- | --- |
| A press that changes state: until the new state is in the tree | 26 ms; gap 8 ms | 24 ms; gap 6 ms | 23 ms; gap 16 ms |
| A press with a 50 ms handler | 75 ms; gap 60 ms; work up to 53 ms | 50 ms; gap 53 ms | 55 ms; gap 54 ms |
| A press with a 500 ms handler | 526 ms; gap 509 ms | 514 ms; gap 506 ms | 550 ms; gap 515 ms |
| A jump in the React list during a 500 ms handler: until the list is drawn there | 433 ms; no blank frame | 430 ms (a 425 ms wait for rows); no blank frame | 436 ms; no blank frame |
| The same in the template list | 407 ms (no frame at all until the handler returns) | 3 ms | 3 ms |
| Typing: until the app holds the word; samples where the field and the app's state differ | 282 ms; 2 of 45 | 240 ms; 3 of 47 | 256 ms; 1 of 55 |
| Typing during a 500 ms handler | 45 ms; 1 of 41 | 40 ms; 11 of 47 | 40 ms; 12 of 53 |
| A window resize: until the layout follows | 28 ms | 28 ms | 24 ms |
| A fling, the script stalling 50 ms in the middle | gap 115 ms | gap 107 ms | gap 99 ms |
| A fling, stalling 500 ms in the middle | gap 522 ms (the list stops, then goes on where it stopped) | gap 110 ms (momentum goes on) | gap 86 ms |
| A spinner, the script stalling 50 ms | gap 58 ms | gap 35 ms | gap 29 ms |
| A spinner, stalling 500 ms | gap 520 ms (the spinner stops) | gap 24 ms | gap 36 ms |

Lists in the interface model, same machine, 800x600, load 1.5 to 2.1
(`tests/bench/lists.py`): no blank frame in any script. React list: a jump's frame work 16 ms
median, 25 ms worst; a glide 2.5 ms median, 24 ms at the 95th percentile, 41 ms worst; a fling
1.3 ms median, 22 ms worst; memory 161 to 233 MB. Template list: jump 6 ms median, 11 ms worst;
glide 3 ms median, 11 ms worst; fling 1.2 ms median, 5 ms worst; 171 to 193 MB. These are the
same as the worker model's within the noise of this machine (docs/lists.md).

In short:

- **Interface thread.** What it gives:
  - every frame is drawn from a state the app has produced;
  - rows come inside the frame that needs them, with no wait and no watchdog;
  - one JavaScript context.

  What it costs: any script holds the drawing for its whole length. That includes the app's own
  long handlers, a slow commit and the garbage collector's pauses. Momentum, spinners and
  transitions stop with it and go on afterwards. A stuck script freezes the window, which the
  compositor then shows busy (above).
- **Worker.** What it gives: drawing, motion and scrolling go on through a slow script.

  What it costs:
  - a second JavaScript context (about 10 MB);
  - waits for rows, and everything in "Where the interface runs ahead" below;
  - a stuck script is drawn busy once events or a list have waited for it past the limit.

## Where the interface runs ahead of the app (worker model)

With the app in a worker, the interface thread draws on its own between the app's batches.
These are the places where a frame can show something the app's state does not hold yet. With
the app on the interface thread, the app handles each event when it is emitted, on the thread
that draws, so none of them can last: a script that is slow stops the drawing instead.

**Typing, measured on drawn frames.** `tests/bench/typing_frames.py` compares, in every frame
drawn while typing, the field's text as the edits left it with the app's echo of it as the tree
held it for that frame. Worker model, Linux build machine, load 1.3 to 2.5, three runs:

| Script | What the frames show |
| --- | --- |
| 25 keys, 80 ms apart | 52 frames. For every key, one frame shows the key in the field before the app's echo; the next frame, 1.7 to 8.1 ms later, has both. 25 of 52 frames are "ahead". |
| 5 keys during a 500 ms press handler | 9 or 10 frames. The field shows the keys for 469 to 495 ms before the app has them. |

So the field always draws a key one frame before the app's answer. On a 60 Hz screen that frame
is likely shown for one refresh, as React DOM shows it too.

Closing the gap would make the frame after an edit wait for the batch that answers it, as a
list waits for rows. The `input` event already carries a sequence number the batch could
answer, and the wait limit would be a few milliseconds. The costs:
- every key is drawn 2 to 8 ms later when the app is idle;
- with a limit, a busy app still shows the key once the limit passes, so the gap closes only
  for a quick app;
- without a limit, typing freezes while the app is busy.

Not built; the owner's to decide.

The places:

1. **Text fields.** The native editor shows typed text, the caret and the selection, and IME
   composition, before the app's `onChangeText` has run. A controlled field that rejects or
   reformats input shows the raw text first. Measured: 11 of 47 samples during a 500 ms
   handler.
2. **Hover and press styles** (`hover:`, `active:`, `focus:` variants) follow the pointer in the
   backend, not the app's state.
3. **Scrolling.** The offset, momentum and rubber band, and everything bound to the offset
   (scroll-linked bindings, sticky headers), run in the backend. A list's rows are the one part
   that waits for the app.
4. **Layout on resize.** The window's new size is laid out from the last tree. A component that
   renders differently by size in JavaScript catches up a commit later.
5. **Appearance.** A light or dark switch re-resolves styles in the backend at once. Colours
   the app computes itself follow a commit later.
6. **Focus.** Tab and click move the focus in the backend before the app hears of it.
7. **Native motion.** Springs, transitions and loops run to their targets while the app is
   busy, and a change the app makes meanwhile retargets them only later.
8. **Drag** (window and element drags the backend runs) and **text selection.**
9. **Content the app computes from any of the above** (a label showing a field's length, an
   item highlighted by hover state kept in JavaScript) lags the backend's part by one commit or
   more.

## One update in one pass

D76 asks that the app's JavaScript update the interface in one pass: no frame shows part of
an update.

**How it holds.**
- The commits React makes in one task go out as one batch, at the end of the task
  (`packages/react/src/reconciler.ts`, `commitDone`).
- A batch is applied whole, on the drawing thread, in one queued update
  (`crates/backend-rune/src/lib.rs`, `submit`). A frame is drawn before it or after it, never
  in the middle.
- So a frame shows the tree as one task of the app's left it.

**Where it broke, and was fixed.** React commits a second time inside the same task when a
layout effect sets state (measure, then update). Until this change every commit was sent as it
came. The check below saw frames with the first commit and without the second:

| Version | Frames with part of an update |
| --- | --- |
| Before the fix (worker model, load 4 to 5) | 29 of 169 and 23 of 173 |
| After the fix | 0 of 169 and 0 of 174 |

**Where it can still break.** These are not one task, so not one pass:
- **Passive effects** (`useEffect`) that set state. React runs them after the commit, in a
  later task, so a frame can show the first commit alone. The same happens in a browser. Use
  `useLayoutEffect` for measure-then-update, and for `focus()` and `scrollTo()` after a change:
  calls made in the same task join the batch.
- **Updates split by the app across tasks**: a timer, a promise, data loaded later. Data loaded
  later is the asynchronous loading D76 rules out for lists (docs/lists.md).
- **Suspense fallbacks**: a fallback, then the content. Nothing in `packages/react` or
  `packages/components` uses Suspense.
- **A controlled text field that rejects an edit.** The field shows the typed text, and the
  app's value is put back a task later (`reconciler.ts`, `input`), also when the change
  handler threw; the caret is then at the end of the text. The same happens in React
  DOM. Typing is measured separately.
- **The React list's rows.** They come from the app after the core asks for a range, and the
  frame waits for them (docs/lists.md).
- **A web view's content.** Pages load on their own, as in a browser; the surface is in the
  first commit.

Nothing in `packages/react` or `packages/components` sets state in an effect. The only effects
are the web view's, which open and navigate the page.

**The check.** The conformance group `one-pass` (`tests/conformance/run.py`) uses the fixture
`tests/bench/onepass`:
- 300 steps, 7 ms apart;
- each step changes 500 boxes (colour and size), replaces half of a 50-item list, and sets a
  marker from a layout effect;
- a spinner keeps the renderer drawing at full rate.

Every frame drawn meanwhile is recorded with the props of eight of those elements, as the tree
held them for that frame: the inspect request `lists` with `record`, and `KIT_WATCH_NODES`
naming the nodes (`crates/backend-rune/src/rows.rs`, `watch`). A frame that shows one step for
some of them and another step for the rest fails the check.

## Not done yet

- **macOS, the interface model with a real window (left as found, D76).** In the macOS test VM,
  screen unlocked and the window in front, the window opened but its first frame was not drawn:
  it came 30.9 s after launch in one run (after a later wake), and not within 12 s in two cold
  launches with no input, even after activating the app; the worker model's came 99 to 106 ms
  after launch every time. The trace (`KIT_HERE_TRACE=1`): the app loads (`start`, `app
  loaded`, one `pump`), then the watcher polls the loop's descriptor with a 30 s timeout again
  and again (woken by its re-arm pipe, the loop descriptor never reported ready) and no further
  pump runs, so the first commit never reaches the window. With the VM's screen locked the same
  build drew its first frame at 123 ms (and then no more frames, as every window there). The
  suspect is the watcher's handshake in `here.rs` on macOS (`select` on the kqueue descriptor,
  whose registrations libuv applies only inside `uv_run`), not the renderer, whose wake gate is
  cleared before it drains updates; not proven.
- **Dev mode on the interface thread (not kept, D76).** A version that ran Vite in a worker of
  its own feeding the app's module runner on the interface thread worked on Linux with the same
  edit-to-screen times as the worker model, but the canvas control API's hot-update check failed
  there under load, one save behind: its wait for a saved entry file was satisfied by the
  canvas's reload before the new module had been fetched. Dropped with the model.
- **Dev mode and the canvas** run the app in a worker. For the interface model, Vite would
  stay in a worker and the app would load its modules from it through Vite's module runner,
  with a transport across threads (a `MessagePort`), so file watching and transforms never run
  on the interface thread. Hot updates would arrive as messages and run on the interface
  thread between frames.
- **Input received during a stall** is delivered when the script returns: a click made while
  the window looked stuck still lands. The compositor's busy state drops input on our OS. In
  the framework, dropping it needs the renderer to tell when an event was received; it gives
  no timestamps today.
- **The worker model's busy state** covers lists that wait for rows, events the app has not
  reached, and a worker that has ended (above); a worker that has ended is not started again.
