# The desktop's one program (T809)

**State: partly built** (T809, D236). The program runs with the menu bar as its first part
(`desktop/apps/shell`); the other parts and steps are under "The order".

The owner decided on 2026-12-23 that the
desktop's parts run as one program
([D236](../../../decisions/D236-the-desktops-parts-are-one-program.md)): the menu bar, the dock, the
notifications, the overlays and the launcher. This page says how a part is written and started, what
an error in one part does, how the program comes back when it dies, what must not run on its shared
thread, and what the menu bar's checks become.

It stands on T808 (several desktop surfaces in one process), whose agent sent a first shape of its
interface the same day. The first step here does not wait for the rest of T808.

"Read" marks what was read in the code on `main` on 2026-12-23, and "Ruled" what the kit
coordinator has ruled. What was measured since says where.

## In short

- One program, `desktop/apps/shell`, starts every part. Adding a part is one line there.
- A part stays in its own folder, with its own canvas entries. It exports one component, which
  holds its `ShellSurface`s.
- An error while a part draws stops at that part: it is mounted again, and left out after a few
  failures in a row. The others do not notice.
- An error in a timer or a promise is written to the log, and everything goes on.
- When the program dies, the compositor starts it again, and never gives it up.
- The windows do not move while a part or the program comes back: the space of the bar stays kept.
- No part does slow work on the thread they share. The list of what could be slow is below.

## What is wrong today

Two faults, read in the code. With one part a process they cost one part; with one program they
would cost all of them. The first is fixed ahead of the program, on a branch of its own
(`kit/t809-exit`); step 1 fixes the second.

- **A thread that ends leaves a dead bar on the screen.** An error in a timer, a promise or a
  socket's callback ends the app's thread, but not the process (`busy.rs`, `app_gone`: "the window
  is busy for good"). The compositor starts again only a process that has ended. So the bar would
  stay, its clock stopped, until the session ends.
- **An error while drawing leaves nothing.** The framework's root has no error boundary, so React
  takes the whole tree down and the process goes on with no surface.

Errors in event handlers (a press, a key) are already caught and written to the log
(`reconciler.ts`, `dispatch`). They stop nothing.

## The program

```
desktop/apps/shell/
  package.json      id com.rougeos.Shell, hasWindow false, readsShellFeed, takesSystemKeys
  src/main.tsx      the list of parts
  test/             the program's checks
desktop/apps/shell-menubar/      the menu bar, as today, less its main.tsx and its declaration
```

```tsx
// desktop/apps/shell/src/main.tsx
import { Part, render } from "@rouge-kit/react";

render(
  <>
    <Part name="menu-bar"><MenuBar /></Part>
    <Part name="notifications"><Notifications /></Part>
  </>,
);
```

- **One React tree**, the parts side by side in it. Not a tree for each part: contexts, the
  language and the appearance are then given once, and React already keeps an error inside a
  boundary.
- **One JavaScript thread**, the worker, as for every app. The drawing thread stays free when a
  part is slow, but the other parts' own logic waits.
- **`Part` is the framework's** (written by this task): one around each part, and the place where
  an error stops. Not around each surface: a part may have several, and logic above them.

### What a part is

- A package of its own in `kit/apps/`, whose main export is a component with no props.
- It mounts its surfaces itself, one or several, and unmounts one that has nothing to show. The
  launcher's panel is always mounted and drawn, and the compositor shows it (T972).
- Its logic is in controller hooks, so its canvas entries run over fakes, as the bar's do today.
- It does nothing as its modules load: no file read, no socket opened. An error there is in no
  part's tree, and ends the program at every start.
- What must outlive a crash is not kept in memory only (the notifications' list, for one). The
  program may restart at any moment.
- What arrives from outside React (the feed, a socket, a timer) is only stored by its callback,
  and worked out while drawing. A bad value then fails inside the part, which is mounted again,
  and not in a callback, whose work is lost.

The menu bar already is such a part. Mounted again, it loses an open menu and nothing else: the
focused app and Caps Lock are kept beside the tree (`desktop/apps/shell-feed`), and the sound, the battery and
the time are read again. After a restart of the program the compositor sends the feed's state again.

### What parts share

The compositor hands its feed and the system keys to a process, so the program has one of each.
Its reader is a package of its own, `@rouge-kit/shell-feed` (`desktop/apps/shell-feed`), since a second part
reads the feed (the launcher, T972). The system helper (sound) is one process for all the parts, not one each.

Every part can then read what the feed says and take the keys. They are all ours. Code that is not
ours never runs in this program, and neither does a web page.

### What stays out

- **The painter.** It draws the windows' frames and cursors, and must go on while the program
  restarts.
- **The wallpaper**: the compositor's own (T810).
- **Files**, an app of its own (D236), and **the lock screen**, whose design is still to come.
- **The development strip**, on the test image only.

## When something fails

| What fails | What the person sees | How it comes back |
|---|---|---|
| A press or key handler throws | nothing | logged, as today |
| A timer, a promise or a socket's callback throws | nothing, or something that does not update | logged; only that callback's work is lost |
| A part throws while drawing or in an effect | that part starts afresh | mounted again in the same update, so its surface stays on screen |
| The same part throws again | that part is away, its space kept empty | tried again after 1, 2 and 4 s |
| It fails a fifth time within 60 s | that part is left out, and its space given back | one line in the log; back when the program starts again |
| The app's thread ends all the same (its memory runs out) | every part goes for under a second | the program ends with status 1, and the compositor starts it again |
| The renderer or the driver crashes | the same | the same |
| A thread of the program stops answering | every part stands still, 10 to 20 s | the program ends itself, and the compositor starts it again (below) |
| The program keeps dying | every part goes, its space kept, for longer each time | started again after 100 ms, then twice as long each time, 30 s at most; never given up |

Ruled: a part that keeps failing stays down, with one line, and the others go on. The numbers for a
part are proposed here. Ruled too: the compositor waits longer each time and never stops, as an
app's unit does since T693. Its limit of three restarts in a minute was set for one part among
several; for this program a fourth death would have meant no bar, no dock and no launcher until
the person signed out. A run of a minute starts the wait over. The rule holds for every piece.

**A timer or a promise that throws.** The program goes on, as a web page does. Ending it would be
the cautious way, since what the callback left half done is not known. But a timer that throws each
minute would then blink the whole desktop each minute, and D236 says an error in one part's
interface code must stop at that part. Ruled: go on; the framework installs the handler when a
program uses `Part`, and its line names the part when it is known. The cost: a clock whose timer
throws may stand still until something draws it again. A line that repeats is written at most once
a minute.

**The space of a part that is away.** A surface removed on purpose gives its space back at once
(read: the compositor's README), and every maximized window would jump up, then down. So the
surfaces of a part that reserve space stay, with nothing in them, until the part is back. It looks
as it does while the whole program is away. `Part` does it: each `ShellSurface` tells the nearest
`Part` its props through a context, and while the part is away `Part` draws the ones that reserve
space, empty, under the same names.

**A part that never returns** (an endless loop) stops every part's logic with no error at all. The
program then ends itself (below).

## A program that does not answer

Built (T2211). The program ends itself when one of its threads stops answering, and the compositor
starts it again as after a crash. It asks for this with `"endsWhenHung": true` in its `kit`
declaration, and it is done only in a process that the compositor handed its connection, so that
something starts it again. An app that hangs is the person's to end (T662).

- **Who notices.** A thread of the program's own (`backend-rune/src/hung.rs`), from the program's
  start on. It asks the drawing thread for a turn, and that turn asks the app's thread. It takes no
  lock, so a lock that both of the others wait for does not stop it.
- **When.** One question every 10 s. One that is not answered is counted every 2.5 s: the program
  ends after 10 s, so 10 to 20 s after it began to hang. A question first asked before the first
  frame has 60 s. A program that never has a frame, in a session that starts locked, keeps 60 s for
  as long.
- **What counts as time.** The counts only: no clock is read. A computer that slept, a process or a
  debugger that stopped it, and a processor it did not get add one count, however long they were. A
  process that is traced is never ended.
- **How it ends.** With status 1 and one line, which the compositor keeps in its own line of the end:
  which thread did not answer, for how long, and each thread's state and system call. No exit
  handler, no core file (it would hold what was on the screen), and no text from the screen.
- **Again and again.** The compositor waits longer each time a run was under a minute, 30 s at
  most, and never gives up. A program that hangs some minutes after each start is started at once
  each time, for as long as it does. Each time is one line in the log. The windows, and the space
  of the bar, stay as they are all the while.
- **What is lost.** What a crash loses: an open menu, what was typed in the launcher. An app's
  notice that the desktop had not stored comes again from the portal's receiver, which is a service
  of its own, and a write to the desktop's database that was cut short is undone (it is in WAL).
- **The cost at rest.** One wake-up each 10 s of three threads. At rest the watching thread
  lets the kernel move its own by up to a second, beside others.
- **Not done.** No longer rest while nothing is drawn or heard: telling that needs more than one
  counter. It asks in a locked session and with the screen dark as at other times: the program
  knows of the lock only through the app's thread, which is the one watched.

### What was measured

On hosted machines of 4 processors, arm64 and x86_64, with an empty shader cache, under our
compositor (2026-12-27). The longest one question stood:

| | |
| --- | --- |
| At the start, idle | 1.0 to 2.3 s |
| At the start, every processor busy | 5.7 to 10.9 s |
| At the start, memory short (arm64) | 3.3 s |
| After the first frame, idle | 10 ms |
| After the first frame, every processor busy | 190 ms |

Not measured: a real graphics card (the log says how long each first frame took), a computer that
sleeps, a screen that is dark.

## What could take longer than a frame

A frame is 16.7 ms at 60 a second, and 8.3 ms at 120. The parts share one JavaScript thread and one
drawing thread, so slow work in one delays the others' answers. No part does such work itself.

| Work | Today | Where it goes |
|---|---|---|
| **Bar:** the battery's files, once a minute | blocking reads on the shared thread: 3.3 ms on the laptop, 3.6 ms at worst of 100 (2026-12-23, by the Mac work's coordinator) | stays there: well inside a frame, once a minute |
| **Bar:** the sound | in the system helper, a process of its own | stays there |
| **Overlays:** the first blur of a session | 70 ms on the drawing thread, about 0.7 s with an empty shader cache (the bar's README) | warmed at the program's start (T577); every surface waits for that thread, so it matters more here |
| **Overlays:** the picture of what is playing | found, fetched and decoded in other processes (T677, T675) | stays there |
| **Overlays:** the sound's 26 bands, 20 times a second | planned "in the piece" (`bar-center-piece.md`) | the helper that listens to the sound; the part gets the 26 numbers |
| **Notifications:** taking a notice from the bus, and keeping the list | not built; a database write is made on the app's thread and may wait for the disk | a service of its own, not a child of this program, so that notices that come while the program restarts are not lost |
| **Notifications:** a picture an app sends | not built | decoded outside, as for what is playing: it is not ours, and a broken one must not take the desktop down |
| **Notifications:** a long list | not built | the framework's template list, which draws the rows in view |
| **Launcher:** searching | not built | a process of its own; the part gets the first results |

Nothing goes to the compositor: it must never wait, and none of this is its work. A worker thread
in this program would do for plain computing. A process keeps hostile input out as well, so it is
the first choice for anything that comes from an app. The sound's helper is a child of the program
and ends with it, which is fine for values that are read again.

## Shared with T808

Agreed with its agent on 2026-12-23.

**T808 gives** the surfaces: any number of them, added and removed at run time, each with its own
level, edge, size, input and keyboard.

- A surface is known by its `name`. When one update removes a surface and mounts another of the
  same name, it stays on screen and keeps its space. (Read: true of the one surface today.)
- Two surfaces with one name: the second is not shown, with a line.
- What "busy" draws on a surface of the desktop, when all of them share a thread: its agent
  proposes it later.

**This task gives** `Part`, with its tries and the space it keeps; the handler for timers and
promises; and the end of the app's thread ending the process with status 1, in an app without a
window.

## Asked of the compositor

**Wait for every surface that reserves space** (T780). `reserves = yes` alone lets the session start
at the first such surface. With a bar and a dock in one process the dock's space could come after the
first windows, and move them. So the piece's file names those surfaces (`zones`), and the start waits
for the space of each.

Its limit of three restarts in a minute goes (above; on `kit/t809-exit`). Its first restart after
100 ms and the space it holds meanwhile stay as they are.

## Asked of the base system

- **One piece file**, `shell.shell`, and one app folder replace the menu bar's two, in the change
  that lands the program. The image starts nothing else for the parts.
- **It stays a piece the compositor starts, not a systemd unit** (agreed with the base system's
  coordinator, 2026-12-23). The compositor hands it the connection that gives it the desktop's
  rights, holds its space and restarts it in 100 ms. The name `rouge-shell.service` stays reserved
  and unused.
- **Killed for lack of memory**, the program would take the session with it today: the pieces live
  in the compositor's unit, which systemd then stops whole (tried by the base system's coordinator
  with a small unit on the test PC). `OOMPolicy=continue` goes into that unit with the next desktop
  pin (T704).

## The checks

- **The menu bar's own** (`menubar.py`) keep every line. They start the program instead of the bar's
  bundle, and find the bar by its surface's name. The bar is checked as it ships, among the others.
- **New, in `desktop/apps/shell/test`:**
  - Under our compositor, with a maximized window and a floating one: the program killed is back
    with its bar, and neither window moved, nor was sent a new size. The time is printed. The bound
    of one second is held on the test PC, since a shared runner's time proves little.
  - A test build of the program has the real bar and a second part that throws on demand. Once: the
    bar's surface and the process stay, and the part is back. Five times: it is left out, with one
    line, and the bar still answers.
  - The bar itself made to throw until it is away: the window under it does not move.
  - An error in a timer: the process and the bar go on, with one line. The thread made to end: the
    process ends with status 1. Both seen to fail first on today's bar.

## The order

0. **The thread's end ends the process, and the compositor's limit goes.** A fault on `main` today,
   so it lands by itself (`kit/t809-exit`: written, its checks running).
1. **The program, with the menu bar as its only part.** `Part`, the handler for timers and promises,
   the bar's checks moved, the new ones (`desktop/apps/shell/test/program.py`). It has one surface, so
   it needs nothing of T808. The image changes its one file.
   Written. Killed on the workflow's arm64 runner, the bar was back on screen after 456 ms, 100 of
   them the compositor's wait; after its thread's end, 460 ms. No window moved (2026-12-23).
2. **A second part.** Done: the launcher (T972). It took one line in the program, with its imports,
   its package among the dependencies, and a small file for the key that opens it. On the test PC,
   killed once with both parts in it, the program had the bar back 419 ms after the compositor
   noticed, no window moved, and the launcher opened at its key.
3. **The memory** before and after on the test PC, by the base system's coordinator. Done
   (2026-12-24): 340 MB for the desktop against 422, with the same three apps open. It is below,
   under "The memory, measured".
4. **The thread that does not answer** ends the program. Done (T2211): "A program that does not
   answer".
5. **`reserves` for several surfaces**, with the dock.

## The memory, measured

On the test PC, which has an Nvidia card, by the base system's coordinator. In MB, shared memory
divided among the programs that share it, with the same three apps open. Before is the image with
the desktop at `96c357391`; the bar alone, at `829a6291c`; the bar and the launcher, at `b6fe0bf4e`.

| | Before | The bar alone | The bar and the launcher |
| --- | --- | --- | --- |
| How long the desktop had run | 6.6 hours | 10 minutes, then 4.8 hours | 9 minutes |
| The menu bar and the background, two programs | 214 | none | none |
| The desktop's program | none | 114, then 119 | 117 |
| The development strip, still a program of its own | 106 | 112, then 112 | 113 |
| The compositor, which draws the wallpaper since T810 | 66 | 75, then 75 | 69 |
| The painter | 32 | 35, then 35 | 35 |
| **The desktop**, with about 4 of small helpers | **422** | **340, then 345** | **339** |

- **What a second part costs.** The program took 3 MB more with the launcher in it, and 45 MB of the
  card's own memory in place of 32. The launcher was ready and had not been opened.
- **What the figures do not show.** Nobody worked in the sessions of the last two readings (4.8 hours,
  9 minutes). The program's memory once the launcher has been opened was not read.
- **Where the saving is from.** The background program is gone (T810), and with it one more copy of
  Node, of V8 and of the card's driver. The launcher came without one.
- **Never read the desktop's memory at the first start after an update.** When Nvidia's driver has
  to compile our shaders, it keeps what it used for that until the process ends: a compositor with
  no screen takes 101 MB then, and 47 when the driver finds them in its cache. The first start of
  the new image read 450 for the desktop, and the next one 340.
- **Nothing is built against that** (ruled). The driver keeps its cache over updates, so it happens
  when the driver or our shaders change, and ends with that session.

## To be ruled on

- The names: `desktop/apps/shell`, `com.rougeos.Shell`, the piece `shell`.
- The notifications' service: T203's to design. This page only says why it should be one.

## To change when it lands

`shell-surfaces.md` ("One process, one piece" and "One surface per process"), the paragraph on the
shell's processes in `specs/02-desktop-environment.md`, the compositor's README, `changes.md`.
