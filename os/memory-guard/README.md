# rouge-memory, the memory guard

When memory runs out, apps are paused and the person chooses what to end (spec 32 section 2.2; D173, D197). The guard watches, pauses and goes on. It chooses no victim; the one thing it ends by itself is a system app of ours that has no window ([below](#what-has-no-window-goes-first)).

**Apps are paused only in an image that has the desktop**, which asks what to end (`rouge/memory-pausing.bst`: the TEST and dev images for now). Elsewhere the service only writes to the journal when it would pause apps and when it would go on: it has no capability and no socket, and nothing listens at `/run/rouge/memory` or `/run/rouge/memory-accounts`.

**A computer with under 3072 MiB of memory is only watched** (`PAUSE_MEMORY` in `src/rule.rs`, T1542). The limits are fixed sizes: with 2048 MiB a person's apps were paused at sign-in, and room never came back. The guard reads MemTotal once, at its start, says in the journal that it only watches, and pauses nothing; its sockets still answer, and the desktop is told that nothing is paused. `rouge-memory-small.service` masks `systemd-oomd`'s later limits there, so that oomd acts as in an image without the desktop. Where MemTotal cannot be read, the computer counts as large enough.

## The rule

`src/rule.rs` holds the rule, as pure functions, and every number with its reason.

- Room is MemAvailable, plus what zram can still take: `(SwapFree - 10 % of SwapTotal) x (1 - price)`, and no more of that free swap than there is anonymous memory to move into it. The price is the worse of 1/ratio and what a byte swapped out lately cost: what zram's memory grew by (`mem_used_total` in its `mm_stat`), and at least what did not compress at all (`huge_pages_since`), against `pswpout` in `/proc/vmstat`; the last 10 s, once 64 MiB went out. Reading back and freeing can only lower it. The 10 % is the guard's own margin. Without swap, or with a swap that is not zram, MemAvailable alone.
- Memory is short when room is under 1 GiB, or when all work has waited for memory more than 25 % of the last 20 s and room is under 2 GiB.

A pressure file that cannot be read makes the stall not known: room alone can then say memory is short, and nothing says it is calm. A gap longer than the stall's window starts the window anew. An order from the person (go on, end) is never followed by a judgement on the figures from before it. "Go on" halves the limits for a minute; after the end of the last paused unit the next look is 3 s off, at the whole limits.

The traces in `src/rule/` are readings recorded in trials; the unit tests replay them.

## Pausing

Every `.scope` and `.service` with processes under `app.slice`, `user.slice` and `background.slice` of every person who can be asked (below) is frozen, largest first, by its `cgroup.freeze` alone: the person's service manager is told nothing. Never a slice. Nothing under `session.slice` (the desktop) or `rougeinstall.slice` (apps being downloaded and installed, T2605: a pause would stop it in the middle of a write; its memory is bounded by the slice itself, `os/files/memory/rougeinstall.slice`) is paused, listed or offered. Units that appear while paused are frozen the same way. 512 of a person's at most.

`src/guard.rs` keeps one table. An entry says what is wanted of a unit (paused, running or ended) and what is known of it (its file, its group). "Go on", an end and a sign-out change only what is wanted; one function compares the two and does what is next.

| Wanted | What is done until it is so |
| --- | --- |
| paused | Its file written |
| running | Its file thawed, tried again after 5 s where that failed |
| ended | Its file thawed, then `cgroup.kill`, and looked at until it is gone, for 10 s at most: what still has processes then was started again by its manager, or cannot die, and is not listed any longer. Where the kill fails, or it is not known whether there is anything to kill, it goes on instead and `End` answers `Failed`. An empty group is not killed |

A unit leaves the table when its group is gone, or when it is not wanted paused and its file reads thawed. Until then the desktop is told of it: also one that was ended and is not gone, and one whose thaw is still being tried, and `paused` stays true with it.

A person's manager must go on answering, so a unit that it is busy with is not left frozen (`src/procs.rs`, from `/proc/PID/stat`, which needs no right):

- **While it is being started.** Right after a freeze, a unit that holds a child of the manager which has not run its program yet (parent, the kernel's flag, the manager's memory) is thawed. Where the manager cannot be read, nothing of that person is frozen.
- **While it changes.** At each look, a frozen unit whose processes are others than at its freeze is thawed.

Both look at the groups below the unit too; a unit with more than 512 of them is not paused. What was thawed so stays in the list the desktop is told and is frozen again at the next look but one. A unit that tells its manager when it is ready (`Type=notify`) and is paused before it has, can run out of its start time.

A service manager does not know that a unit is paused, so it does not refuse to stop or restart one: the unit is then ended after its stop timeout, with no chance to save. Whoever stops an app in an orderly way has it thawed first, as End, a sign-out (`Release`) and the guard's own end do. At a shut-down the guard is stopped, and has thawed everything, before a person's manager or session is told to stop (`Before=rouge-memory.service` on `user@.service` and `rouge-session@.service`), so that paused apps get their `SIGTERM`.

The list in `/run/rouge-memory/frozen` is the table, written before anything is frozen. It is thawed on "go on", when the service stops (`ExecStopPost=`, after a crash too), at its next start, for one person before their sign-out, and for one whose desktop is gone. A stop that could not thaw everything fails and keeps the list: after a crash the service is started again and tries anew; after a stop by hand the next start does. A list that cannot be read is not written over; one with a damaged line is kept beside it as `frozen.bad`.

The guard speaks to no person's bus. (It loads libsystemd to ask logind about sessions.)

## What has no window goes first

D225, point 3: when memory is short, and before anything is paused or asked, an app that all of these are true of is sent `SIGTERM` (`src/apps.rs`, `Core::waits` in `src/turn.rs`):

- Its unit is `app.slice/app-<id>.service`, no instance, with an id in `/usr/lib/rouge/system-apps.list`: our own system apps, from the read-only `/usr`. Another maker's app, a development environment and an agent have other names. (A person's own program can put itself in such a unit: by D183 it is the person, and this only ends it sooner.)
- **Every watching desktop of its person says it has no window** (`Windowless`, below). What is not said has a window.
- No process of it has a line, of any kind, in the login service's list of work under way (T859), asked there with 100 ms to answer. No answer, or a line that does not say its process: nothing is ended. A line taken just after another ended can be missing for 0.9 s (T859's log).
- It was not asked before and is still there, and there is at least 256 MiB of room (so also under the halved limit after "go on").

The signal goes to the unit's main program (the child of the person's manager), by a process descriptor. The pause then waits **1 s at most**, and less if room falls 128 MiB below what it was at the ask, or under 256 MiB. Gone and room enough: nothing is paused. Else the pause goes on as ever, with whatever is left of the app among the rest. The guard never kills it for this: a unit with `Restart=on-failure` that is killed is started again a second later, and one that ends by `SIGTERM` is not.

## Pushing memory out

Pausing alone frees nothing. So the paused units' memory is pushed into zram (`memory.reclaim`) until 1 GiB is available: those of people who are not in front first, the largest first. 10 s for a unit, at nice 10, waiting while the services of the desktop in front are stalled. It stops before anything is thawed. A unit that gives nothing back, by its own figures against what zram took, is left. While memory is short and units are paused, it is tried again. The state says `enough: false` only while memory is still short (under 1 GiB available) and pushing out cannot help just now: no swap is left to spare, or a walk over these very units, less than 30 s ago, got nothing back from any.

`src/turn/explore.rs` tries every order of events, to a depth, over a kernel of the test's own, and checks after each what must hold.

## What pausing adds

The files in `pausing/`, laid out as `/usr/lib/systemd` is and installed there by `rouge/memory-pausing.bst`:

- the word `pause` in the unit's start line, the two sockets and the rights below;
- `MemoryMin=700M` for `session.slice` and the groups above it;
- later limits for `systemd-oomd`, which stays behind the guard (masked on a small computer, above; the 700M stay there too: a protection, not a limit that acts).

To go back to watching on a running computer, first stop the service and the two sockets, which thaws with the rights that pausing has; then mask `60-rouge-pausing.conf` under `/run/systemd/system/rouge-memory.service.d/`, `systemctl daemon-reload` and start the service (`os/tests/memory-guard-guest.py`, `pausing off`).

## Who is asked

The guard goes on only by an order, a sign-out, a desktop that is gone, or its own end. So a person's units are paused only while there is somebody to ask: **a desktop of theirs that is connected and watching** (`Watch` with `more`). When their last watching connection goes, their units stay paused for 10 s, for a compositor that starts again, and then go on. With nobody who could be asked, the guard only watches, and `systemd-oomd` is behind it as in an image without the desktop.

| Where | What happens |
| --- | --- |
| A desktop, also one behind the lock or not in front | Its compositor is asked; behind the lock the question comes after the password |
| The sign-in screen | Nothing of it is paused, and it asks nothing (a system user) |
| A desktop whose question cannot draw | The compositor ends and starts its program; signing out from the menu still lets go |
| A compositor that ends | The next one is told what is paused. One that does not come back within 10 s: theirs go on |
| A person with no desktop session (a text login, SSH, services left running) | Nothing of theirs is paused |
| A guard that starts again | It thaws first, and pauses a person's once their desktop watches |
| Nobody at the computer | Apps stay paused until someone answers (D197) |

## Known and open

- The 700 MB follow `session.slice`, while the compositor sits in the login session's scope; what `session.slice` does not use of them goes to its neighbours, apps among them; two people share one such amount.
- A desktop's own person can have programs in a text login or over SSH: they are one person, and are paused with the desktop's.

## The socket

Varlink, interface `com.rougeos.MemoryGuard`, on two sockets. `/run/rouge/memory` is open to every local process and answered only to the leader of a session that our sign-in opened, which hands the connection to the compositor; a session holds two connections: one to watch, one for orders. `/run/rouge/memory-accounts` is root's own (0600), answered only to the account service, and takes `Release` alone.

- `Watch` with `more`: `{"paused": bool, "enough": bool, "units": [{"id", "app", "name", "kind", "bytes", "yours"}]}` (`enough` false: pausing cannot free enough just now, only ending helps), at once and at each change; one who has not read the last word is told the newest once they have. `kind` is `app`, `container`, `service` or `scope`. The caller's own units are listed; everybody else's are one entry of kind `others` with a size. A watching connection takes no other call but `Windowless`.
- `End(id)`: ends one of the caller's own listed units (`cgroup.kill`). The answer comes once the kernel took the kill, or `Failed`: the unit goes on. It stays listed until it is gone.
- `Resume()`: goes on. The limits are then halved for a minute.
- `Windowless(units)`, `oneway`, on the watching connection only: `{"units": ["app-com.rougeos.Files.service"]}`, the whole set, of 16 names at most, each time; no answer. The one call a watching connection takes. It holds until the next one, or the connection's end.
- `Release(uid)`: the account service's, on its own socket: that person is signing out. Their units are thawed and left alone until their slice is gone, or a minute; `Failed`: not all of them could be thawed (it goes on being tried). The account service calls it first in every sign-out and waits 1 s at most; no answer or an error is one line in its journal, and the sign-out goes on. With no socket (no pausing) it says nothing.

Errors: `NotAllowed`, `NotFound`, `Failed`, `InvalidCall`.

## Threats

The service runs as root. Only watching it has no capability, writes nothing but its empty list's folder and reads only the kernel's figures and the control group file system. Pausing:

| It keeps | Why |
| --- | --- |
| `CAP_DAC_OVERRIDE` | `cgroup.freeze`, `cgroup.kill` and `memory.reclaim` of a person's units are that person's files |
| `CAP_KILL` | `SIGTERM` to a person's system app without a window: a kill by `cgroup.kill` would have it started again |

Its loop runs before ordinary programs (`SCHED_FIFO` 1, set by the unit; the thread that pushes memory out does not). A loop that spun would take one processor, of which the kernel keeps 5 % for everything else.

Who can reach the desktop's socket: every local process may connect; a sandboxed app does not see `/run/rouge`. Everyone but a session's leader is closed before anything is read. The account service's socket is apart, so that no one stands in front of a sign-out there. Refusals are logged once in a hundred. A program that connects without end does not keep the loop awake: after eight callers were turned away in one go, the desktop's socket is not looked at for 50 ms; the account service's socket and the open connections go on.

| From | To it | Through it |
| --- | --- | --- |
| A hostile app (sandboxed) | Nothing: no socket. It can use memory until the guard pauses, as any app can | Nothing |
| A hostile program of the person | It can fill its own control groups with units and links. Paths are opened from the person's manager's folder downwards with `openat2`, following no link and crossing no mount; a unit is acted on only while its control group is the one that was listed; the walk is bounded in depth and in number. A unit's name is data: it is never part of a command line, and only an app's id from it goes to the journal | By D183 it is the person: it can thaw its own units, and it can act as the session's leader only by being it |
| Another person's program | Their connections are their own session's | It sees one line with a size for other people, never a name. `End` refuses a unit that is not the caller's. `Resume` thaws everybody's: that is the one thing it can do to another person, and it pauses again if memory stays short |

When it cannot tell, it refuses the caller and pauses nothing: a reading that fails is not a shortage, and a list that cannot be written freezes nothing.

## Not here

Choosing a victim, settings, history, disk swap.

**The desktop does not send `Windowless` yet**, so nothing is ended this way outside the tests, where the stand-in says it. What it has to send, on its watching connection, one message ended by a NUL byte:

```json
{"method":"com.rougeos.MemoryGuard.Windowless","parameters":{"units":["app-com.rougeos.Files.service"]},"oneway":true}
```

`units`: for each id in `/usr/lib/rouge/system-apps.list`, its unit, when no client of that unit has any window (mapped or not yet mapped, minimized or on another desktop, or a layer surface) and no launch or activation of the app is under way. Sent right after `Watch`, and at each change; a unit leaves the set before its window is made, or as soon as the person asks to open it.

## Checking it

`cargo test` here (Linux). On a booted TEST image, tests MG1 (`os/tests/memory-guard-guest.py`: the guard, with a stand-in for the compositor) and MG2 (`os/tests/memory-question-guest.py`: with the desktop).
