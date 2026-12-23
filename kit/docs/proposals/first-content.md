# A window's first presentation waits for its first content

T590, 2026-12-23. The kit coordinator ruled on the choices below the same day (marked "ruled").
This is the design to build. What is still to be measured is marked so.

## The problem

An app's window is first presented with nothing in it, and its content follows a frame later. The
apps side measured it in Files (their T589, 2026-12-23): 12 interleaved starts a case, on Linux
arm64 under a compositor with the CPU painter. The first presented frame held an empty list in 11
of 12 starts on main, and in 12 of 12 with Files' new opening code. The complete rows came 44 to 46
ms later (median), and 52 ms at most. An earlier series on main found 36.5 to 85.7 ms, median 67.6.
A reopen in a running Files showed its rows in its first presentation 36 times of 36: the blank
frame comes only with a start.

The owner's rule for Files is that it opens instantly (2026-12-16). A window that flashes empty
reads as slower than one that appears with its content.

It is the framework's to fix, not Files'. The window's first frame is drawn at the first commit,
and an app whose content is read asynchronously (a folder's entries) commits it later. The apps
side also found that claiming the window before the launch is handled does not, by itself,
guarantee content.

## What happens today (read, not measured)

- A visible start's window is made with the process (`crates/backend-rune/src/lib.rs`: `App::new`,
  not windowless). Its first frame is drawn and presented at the first commit, whatever the tree
  holds then.
- A live query answers at once: `useLiveQuery` is `useSyncExternalStore` over a synchronous
  `current` (`packages/live-query`). An app whose first content is its database has it at its first
  commit.
- A folder's entries are read asynchronously, so Files' first commit is an empty list.
- The reconciler already waits for the app's first `<Window>` before it shows or hides the window a
  visible start made (`syncWindow`, `hasClaimed`, T569).

## What "has content" means

Three ways were looked at:

1. **React's own notion.** The first presentation waits for the first commit in which the
   `<Window>` is claimed and no Suspense boundary under it shows its fallback.
2. **A sign from the app**, on the window: `<Window isLoading={…}>`.
3. **Quiet after the first commit.** The window is presented once the JavaScript thread has been
   idle for some time after the first commit. Apps need to say nothing, but it is a guess: every app
   is held, and an app whose content needs two commits is still wrong.

**Ruled: 2 is built first, `<Window isLoading>`.** It is the smallest piece that lets Files open with
its rows. It is explicit and can be checked, and a wrong use is bounded: a sign that is never
cleared costs the bound, and a forgotten one costs today's blank frame.

- No hook of ours is added. The app's own component passes its controller hook's state:
  `<Window isLoading={folder.isLoading} onClose={…}>`. The controller hook (D209,
  [app-structure.md](../app-structure.md)) says whether its first result has come, as it already
  does for its own UI.
- A `<Window>` with no `isLoading` is shown at its first commit, as today (ruled). No app is held that
  did not ask.
- `isLoading` is for the first content only (ruled). Once the window has been shown, a later `true`
  does not hide it. A check proves this.

**Option 1 is not built now (ruled).** It changes how apps are told to load data: today that is
controller hooks and live queries (D209), not `use(promise)`. That pattern must first be agreed
with the apps coordinator and shown to the owner as developer experience. It may come as a second
step. The reconciler would know that a boundary under the window shows its fallback from its own
host operations. A Suspense boundary that suspends on a mount commits its fallback in place of its
children, and React hides already-mounted children with `hideInstance`. Both pass through the host
config the reconciler implements. The window's claim would count the fallbacks shown under it, and
the gate below would wait while the count is not zero. Nothing of this is built.

## The bound

**Ruled: 150 ms from the window's first commit**, one constant, counted once. That is about one
and a half times the slowest gap measured (94 ms), and well under the point where opening feels
slow. At the bound the window is shown with what it has: its loading state, as the app draws it.
A launch, or another commit during the hold, never moves the bound.

## Where the gate is

Two places were looked at:

- **a. Draw, but do not present, until released.** The surface is made and configured at the
  start, as today, and frames are drawn, but the first buffer's commit waits. A Wayland window is
  mapped at its first buffer; on macOS the window would be ordered in at the release. The release
  costs at most one frame. It needs a patch to the renderer on our fork.
- **b. The window is opened when it is released.** This is the path an app that runs without a
  window already takes: the backend's `window` request and the renderer's `App::open`. No patch is
  needed, but the surface and the compositor's first configure come after the content, not before.

**Ruled: b first**, measured on both painters and on macOS against the Done-when: from the start to
the first frame with content must be no later than main's second frame. A renderer patch (a) is
made only if b's numbers fail that. Then it is brought to the coordinator as a file under
`kit/patches/rune/proposed/`, with the numbers, before anything else.

**No entrance animation is added (ruled).** The held window appears as a window does today.

How b is built:

- A `<Window isLoading>` that is true at its claim holds the window that a visible start made: the
  reconciler does not send its first `window` request until the first commit in which `isLoading`
  is false, or until the bound.
- A start that would show a window it may hold has to start with none and open it. To be measured:
  whether every visible start can take that path at no cost (the backend cannot know, at the start,
  whether the app will ask to be held), or only an app that declares it.

  *To measure*: from the `open` request to the first presented frame, on a start made windowless and
  opened at its first commit. Compare it with main's first commit to its first presented frame, and
  with main's second frame, on both painters and on macOS.

## While the window is held

- **A close.** The person cannot close a window that is not shown. A quit that comes another way (a
  launch's `quit` action, a signal, the session's end) runs `closing` as it does today. Nothing waits
  on the gate, and the gate goes with the window.
- **A second launch.** It is delivered to `onLaunch` as today. Its activation token is kept for the
  window when it is shown (`launches::keep_token`). It does not restart the bound.
- **An app that runs without a window and opens one later** (Files' reopen) is held the same way. The
  gate passes at once when its first commit already has content, so a reopen costs nothing.

## The checks

- A fixture app whose content comes from an asynchronous read of about 50 ms, with `isLoading` set
  until it comes. The first presented frame holds the content. Frames are matched by their sequence
  (`present.rs`, `frame_drawn`), with the apps side's recipe of the scroll recording's named keys.
  It runs on both painters under a compositor, and on macOS. It fails on main.
- The same app with a read of 2 s: the window is presented at the bound, showing its loading state.
- A shown window whose `isLoading` turns true again stays shown.
- A `<Window>` with no `isLoading` is shown at its first commit, as on main.
- A second launch during the hold is delivered, and a quit during the hold ends the process. Nothing
  hangs.
- The measurement: from the start to the first frame with content, against main's second frame,
  interleaved.
