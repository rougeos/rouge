# Input in order: a click or a key held while the app answers the one before

**State: built**, on Linux (T444). How it works now is in [threads.md](../threads.md).

Written before anything was built. The choices in it are the kit coordinator's
(2026-12-22), taken from the proposal's own picks. They are a design, not the owner's word: the
owner is told the rule and may change it.

**How claims are marked.** **(D)** read in the source, with the path. **(B)** believed: our
reading, not confirmed in a source or a run. **(M)** measured, with the run or the check.

Linux only for now (the coordinator's decision while building): on macOS the hold does nothing,
until what AppKit keeps beside an event is carried with it or checked not to matter
([threads.md](../threads.md), "macOS, not held yet").

## 1. The fault

In the worker model (the default, [threads.md](../threads.md)) the interface thread decides where a
press or a key goes from the tree it has. The app's change in answer to the input before arrives
later. So the second of two quick inputs is judged against the screen as it was, not as the app
is about to make it, and it can be lost or go to the wrong control.

Found in T440 with real pointer and key input, 20 tries each **(M)**:

- a click that enables a control, then a click on that control in one burst: the second click is
  lost 20 times of 20;
- the same clicks 10 ms apart: none lost on an idle machine, 10 of 20 with every core busy; 20 ms
  or more apart, none lost;
- Space on a control that enables a group, then Tab, in one burst: Tab skips the group 16 times
  of 20.

The renderer judges a press at pointer-down against its current tree: a disabled node gets no
press **(D)**, `crates/rune-runtime/src/runtime/input/pointer/press.rs` in our fork. A native app
handles the second input after the first one's handler, because both wait in its main thread's
queue.

The check `back-to-back` (`packages/components/test/back_to_back.py`) keeps these cases:
`pointer-burst`, `pointer-slow-app` and `keys-slow-app` (KNOWN under T444 until the patch; plain
checks on this branch, which needs the patched renderer).

## 2. The rule

A discrete input that comes while the app has an answer outstanding is held, with everything
after it, in order. It is judged against the tree once the app has answered. When nothing is
outstanding, nothing is held and nothing is delayed.

### What starts a hold

- A pointer button's press or release (any button).
- A key: press, repeat or release.
- An input method's text (commit and preedit).
- A touch's start or end.

Such an input is held when it arrives while the app has an answer outstanding:

- an event sent to the app that it has not answered: the count in `crates/backend-rune/src/busy.rs`,
  the same one the inspect interface's `act` waits on since T440;
- or a batch the app sent that is not yet applied and laid out.

In the interface-thread model the app answers inside the event, so there a hold only waits for a
batch not yet applied.

### What is held behind it

Once anything is held for a window, every input event of that window queues behind it, in order.
The order is what makes it right: a press replayed after motion that went on would land where the
pointer is now, not where it was pressed.

One exception, made while building (the coordinator asked whether scrolling should pass the
hold at all): the pointer's own movement (motion, entering and leaving, scrolling, gestures, a
touch's move) waits only behind a held pointer input, and passes held keys. Behind a held click it
must wait, because a click fed after the view scrolled or the pointer moved on would land on what
is there now. A key does not depend on where the pointer is. Scrolling never starts a hold: in
twenty fling launches with the hook set, the hook was never asked **(M)**, T444's log.

- Motion in the queue is coalesced to its last position. The position just before a held press or
  release is kept, so the press lands where it was made.
- Repeats of a held key coalesce: at most one repeat of a key waits in the queue. Under Wayland
  the repeats are made on our side, by the windowing library's timer, which stops at the key's
  release from the compositor **(B)**, whatever the queue holds. A release held behind an answer
  therefore never leaves the key repeating into the queue: the repeats already queued before it
  are coalesced into one, and the release follows them. Checked, not argued (section 6).

### When it is released

Once the app has answered everything sent before the held event, its batches are applied and the
tree is laid out:

- The queue is fed through the same path as a live event. Each event keeps its arrival time: the
  host already keeps it, for the hover it coalesces **(D)**, `crates/rune-host/src/window/handler.rs`.
- If an event fed from the queue sends a new event to the app, the queue stops again behind it.
  Each input is judged after the app's answer to the one before.
- Double clicks are counted by arrival time. Today the renderer counts an ordinary press's clicks
  by the time it handles them (`now_clock` in `press.rs`) **(D)**. The patch counts by arrival, so a
  held pair is a double click only if the person made one.

## 3. What never waits

- **Pointer motion, scrolling, gestures, enter and leave** never start a hold. They wait only
  behind an input already held, for that input's own wait.
- **Lifecycle, focus, size, scale and close requests** are never held. That is already the
  renderer's rule for its event hook: those events always reach it **(D)**,
  `crates/rune-host/src/input/window_event.rs`, `is_consumable`.
- **Nothing that takes the person out of an app passes through the queue.** The queue sits in the
  renderer's host, after the compositor (or AppKit) has decided that an event is the window's
  content's. The paths:
  - **On our compositor.** `desktop/compositor/src/pointer.rs`, `button_input` **(D)**:
    - the modifier press (the person's way out, `take_out`) is handled first, whatever grab a
      client holds, and goes to no client;
    - a press on the window's server frame (its controls, its edges) goes to `frame_press` and to
      no client;
    - a press in the window's drag region (`shape.rs`: the app's `moves_window` bar) is the
      compositor's window drag, and the client sees none.

    Keys: `key_input` keeps the system's switch keys before the client **(D)**. The compositor's
    other shortcuts, as they are added, go there too.
  - **Under sway.** sway draws the frame (the window asks for a server frame through
    xdg-decoration), moves windows with its floating modifier, and takes its key bindings before
    any client sees them **(B)**: none of these reach our process as input. On a compositor that
    offers no server frame, the windowing library draws its own frame and handles presses on it
    inside the library, before any window event is made **(B)**.
  - **On macOS.** The window's buttons and its title bar are AppKit's and are handled in the
    window's frame, before the renderer sees an event **(B)**. Command-Q takes its own path in the
    renderer's host, `macos_quit_key` in `handler.rs`, not `window_event` **(D)**. App switching
    and Mission Control are the system's.

  So a busy app's window still closes and moves.
- **One exception inside the renderer:** on macOS a press on a `moves_window` element starts the
  window drag from the renderer. That press is judged at once, never held.

## 4. The bound, and what happens when it runs out

The coordinator's choice: the bound is the busy limit (`KIT_BUSY_MS`, 1000 ms). A hold lasts at most
until the window is drawn busy ([threads.md](../threads.md), "Busy state"). There is no second
timer for a person to learn.

When the window turns busy:

- Held keys and text stay queued, in order, and are delivered when the app answers: type-ahead
  through a stall, as macOS and Windows keep it.
- Pointer presses that were held, or that arrive while the window is drawn busy, are dropped, as the
  busy layer takes them today. The person sees the window dimmed.
- A release is never dropped (found while building): a drag whose release came during a stall
  would otherwise stay held after it. Once the window is drawn busy, a held release goes at once.
  So the worst delay of a drag's release is the busy limit.
- The queue is capped at 256 events, or 10 s after the window turned busy. Past the cap it is
  dropped, with a line in the log. An app whose worker has ended drops it at once.

Today the busy layer takes no keys: they reach the focused element of the stale tree and wait in
the worker's queue **(D)**, `busy.rs`, `layer`. So this changes where keys land, not whether they
arrive.

The options not chosen:

- a short bound (100 to 250 ms), then judge late against the tree the renderer has, today's
  behaviour: a lower worst case, but a slow answer loses input again (the check's 150 ms answer,
  at a 100 ms bound);
- the busy limit, then drop everything held.

## 5. What it costs in delay

- **Nothing outstanding:** none. The check is two atomic reads per discrete event. Motion and
  scrolling see one branch: whether the queue is empty.
- **Something outstanding:** the second input waits for the rest of the app's answer, the answer's
  time less the gap between the two inputs. T440 measured an idle app answering in under 10 ms,
  and in under 20 ms with every core busy **(M)**. A person's double click, or typing at 10 keys
  a second, comes 100 ms apart or more, so it should wait nothing.
- **A slow handler** (150 ms) makes the next input wait 150 ms. Typing into a field whose change
  handler is that slow shows each key after the app's answer to the one before, as in a native
  app. That is the price of a key landing where the app's state puts it: a one-character code box
  that moves the focus on change, or Enter that moves to the next field, then typing. The field's
  run-ahead ([threads.md](../threads.md), "Where the interface runs ahead", place 1) stays for keys
  that come with nothing outstanding.

The coordinator's choice is strict order. The refinement not chosen: let keys into a focused field
pass while only that field's own change events are outstanding. It keeps typing ahead in a slow
field, but breaks the auto-advancing code box and "type, then the field is disabled".

**Typing lag must not come back.** Section 6 measures it in a real app. If ordinary typing on an
idle machine is held at all, the work stops there and the coordinator is told before it goes on.

## 6. Checks

Each is run before the patch and after it; its numbers go in the task's log.

1. **T440's cases.** `back-to-back.pointer-burst`, `pointer-slow-app` and `keys-slow-app` turn
   FIXED and lose their KNOWN marks.
2. **Typing at 15 keys a second**, with real key input:
   - into the Tasks app's answer field: how long each key was held. Expected 0 for every key;
   - into a field whose change handler takes 30 ms: the hold of each key, reported;
   - both again with every core busy.
3. **A drag** whose handlers send an event per motion, so that the app often has an answer
   outstanding:
   - the release's delay, before and after;
   - the frame times during the drag, before and after;
   - the dragged element does not jump when queued motion is fed after a held release.
4. **Key repeat** under Wayland: a key held down while the app is slow makes at most one queued
   repeat at a time, and after the release no repeat is delivered.
5. **Double clicks:** two clicks held during a slow answer, made 600 ms apart, count as two single
   clicks, not as a double.
6. **A stall:** a key typed while the app is stuck past the busy limit lands, after the answer, in
   the control the app's state puts it in.
7. **Motion and scrolling no slower:** frame times of a scroll and of a hover sweep, and the delay
   of a lone press with nothing outstanding, before and after.
8. **macOS:** checks 1, 2 and 5 on the macOS test machine before landing.

## 7. Where it lives

- **The renderer's host** (our fork, `crates/rune-host/src/window/handler.rs`, beside the hover it
  already coalesces per turn): the queue, the release, and the arrival times. Kept in as few places
  as the design allows, since upstream changes that handler often. Estimated at 200 to 300 lines.
- **One hook from the backend:** whether discrete input must wait now. The backend wakes the
  interface thread when the answer comes.
- **Our backend:** `busy.rs` gives the hook its answer (the same count as T440's act), and wakes
  the interface thread on the app's `pong` and after a batch is applied. About 40 lines.
- Nothing specific to the renderer reaches an app's author.
- The patch is handed to the coordinator under `kit/patches/rune/proposed/`, based on the fork's
  patched branch at `pin-2026-12-22f`. The coordinator pushes it to the fork. The checks above
  are listed beside the patch, for the next move of the fork. They are our behaviour parts: the
  renderer's own suite is never run.

## 8. Across windows

- **Today an app has one window per process** ([app-structure.md](../app-structure.md)). A key that
  opens a window opens another process's. The compositor gives that window the keyboard when it
  maps, and keys typed in between go to the old window. That part is the compositor's: it can hold
  keyboard input typed after the key that asked for the activation until the new window maps, then
  send that input to it. The coordinator made it its own task, T455.
- **One process with several windows** (later): the queue belongs to the process, since the
  renderer's handler sees every window. Held keys then go to the window that has the keyboard when
  they are delivered, as AppKit sends them to the key window. This is built when an app has two
  windows, not before.
