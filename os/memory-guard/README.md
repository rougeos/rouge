# rouge-memory, the memory guard

When memory runs out, apps are paused and the person chooses what to end (spec 32 section 2.2; D173, D197). The guard watches, pauses and goes on. It chooses no victim and ends nothing by itself.

**As shipped, pausing is off.** The service only writes to the journal when it would pause apps and when it would go on. It has no capability and no socket: nothing listens at `/run/rouge/memory` or `/run/rouge/memory-accounts`. It is switched on when the desktop has the dialog.

## The rule

`src/rule.rs` holds the rule, as pure functions, and every number with its reason.

- Room is MemAvailable, plus what zram can still take: `(SwapFree - 10 % of SwapTotal) x (1 - price)`, and no more of that free swap than there is anonymous memory to move into it. The price is the worse of 1/ratio and the share of what was swapped out lately that did not compress at all (`pswpout` in `/proc/vmstat` against `huge_pages_since` in zram's `mm_stat`, both only ever counting up; the last 10 s, once 64 MiB went out). The 10 % is the guard's own margin. Without swap, or with a swap that is not zram, MemAvailable alone.
- Memory is short when room is under 1 GiB, or when all work has waited for memory more than 25 % of the last 20 s and room is under 2 GiB.

A pressure file that cannot be read makes the stall not known: room alone can then say memory is short, and nothing says it is calm. A gap longer than the stall's window starts the window anew. An order from the person (go on, end) is never followed by a judgement on the figures from before it. "Go on" halves the limits for a minute; after the end of the last paused unit the next look is 3 s off, at the whole limits.

The traces in `src/rule/` are readings recorded in trials; the unit tests replay them.

## Pausing

Every `.scope` and `.service` with processes under `app.slice`, `user.slice` and `background.slice` of every signed-in person is frozen, largest first: by its `cgroup.freeze`, then through the person's service manager (`FreezeUnit`). Never a slice. Units that appear while paused are frozen the same way. 512 of a person's at most.

`src/guard.rs` keeps one table. An entry says what is wanted of a unit (paused, running or ended) and what is known of it (its file, its group, the last word to its manager and whether that was answered). "Go on", an end, a sign-out and an answer change only these; one function compares them and does what is next.

| Wanted | What is done until it is so |
| --- | --- |
| paused | Its file written, its manager told. One that its manager will not freeze is starting: let get on, 5 s at a time, 30 s in all |
| running | Its file thawed and its manager told, tried again after 5 s where that failed |
| ended | Its manager thaws it first (1 s at most; at once on "go on" or a sign-out), so that a unit with a fixed name can be started again; then `cgroup.kill`. A kill that fails leaves it running, and an empty group is not killed |

A unit leaves the table when its group is gone, or when its file reads thawed and its manager has answered the thaw.

The list in `/run/rouge-memory/frozen` is the table, written before anything is frozen. It is thawed on "go on", when the service stops (`ExecStopPost=`, after a crash too), at its next start, and for one person before their sign-out. A list that cannot be read is not written over; one with a damaged line is kept beside it as `frozen.bad`.

Each person's manager is told by a small process of its own (`rouge-memory tell UID`), which runs wholly as that person, with 8 MiB for its data, first in line for the out of memory killer, 5 s for a line and 20 s for a batch. The guard reads nothing from a person's bus. (It does load libsystemd, to ask logind about sessions.)

## Pushing memory out

Pausing alone frees nothing. So the paused units' memory is pushed into zram (`memory.reclaim`) until 1 GiB is available: those of people who are not in front first, the largest first. 10 s for a unit, at nice 10, waiting while the services of the desktop in front are stalled. It stops before anything is thawed. A unit that gives nothing back, by its own figures against what zram took, is left. While memory is short and units are paused, it is tried again. The state says `enough: false` only while memory is still short (under 1 GiB available) and pushing out cannot help just now: no swap is left to spare, or a walk over these very units, less than 30 s ago, got nothing back from any.

`src/turn/explore.rs` tries every order of events, to a depth, over a kernel and managers of the test's own, and checks after each what must hold.

## Switching it on

The files are in `pausing/`, installed under `/usr/share/rouge/memory-pausing/` where nothing reads them. Copy `system`, `user` and `oomd.conf.d` into `/run/systemd/`, reload the system's and each person's manager, restart `systemd-oomd` and `rouge-memory`. They give:

- the word `pause` in the unit's start line, the socket and the rights below;
- `MemoryMin=700M` for `session.slice` and the groups above it;
- later limits for `systemd-oomd`, which stays behind the guard.

Still to be settled when it is switched on:

- the 700 MB follow `session.slice`, while the compositor sits in the login session's scope (T1317);
- what `session.slice` does not use of them goes to its neighbours, apps among them;
- two people share one such amount.

## The socket

Varlink, interface `com.rougeos.MemoryGuard`, on two sockets. `/run/rouge/memory` is open to every local process and answered only to the leader of a session that our sign-in opened, which hands the connection to the compositor; a session holds two connections: one to watch, one for orders. `/run/rouge/memory-accounts` is root's own (0600), answered only to the account service, and takes `Release` alone.

- `Watch` with `more`: `{"paused": bool, "enough": bool, "units": [{"id", "app", "name", "kind", "bytes", "yours"}]}` (`enough` false: pausing cannot free enough just now, only ending helps), at once and at each change. `kind` is `app`, `container`, `service` or `scope`. The caller's own units are listed; everybody else's are one entry of kind `others` with a size. A watching connection takes no other call.
- `End(id)`: ends one of the caller's own paused units (`cgroup.kill`).
- `Resume()`: goes on. The limits are then halved for a minute.
- `Release(uid)`: the account service's, on its own socket: that person is signing out. Their units are thawed and left alone until their slice is gone, or a minute. The account service calls it first in every sign-out and waits 1 s at most; no answer or an error is one line in its journal, and the sign-out goes on. With no socket (pausing off) it says nothing.

Errors: `NotAllowed`, `NotFound`, `Failed`, `InvalidCall`.

## Threats

The service runs as root. With pausing off it has no capability, writes nothing but its empty list's folder and reads only the kernel's figures and the control group file system. With pausing on:

| It keeps | Why |
| --- | --- |
| `CAP_DAC_OVERRIDE` | `cgroup.freeze`, `cgroup.kill` and `memory.reclaim` of a person's units are that person's files |
| `CAP_SETUID`, `CAP_SETGID` | The process that speaks to a person's manager becomes that person, for good |

Its loop runs before ordinary programs (`SCHED_FIFO` 1, set by the unit; the threads that talk to managers and push memory out do not). A loop that spun would take one processor, of which the kernel keeps 5 % for everything else.

Who can reach the desktop's socket: every local process may connect; a sandboxed app does not see `/run/rouge`. Everyone but a session's leader is closed before anything is read. The account service's socket is apart, so that no one stands in front of a sign-out there. Refusals are logged once in a hundred. A program that connects without end does not keep the loop awake: after eight callers were turned away in one go, the desktop's socket is not looked at for 50 ms; the account service's socket and the open connections go on.

| From | To it | Through it |
| --- | --- | --- |
| A hostile app (sandboxed) | Nothing: no socket. It can use memory until the guard pauses, as any app can | Nothing |
| A hostile program of the person | It can fill its own control groups with units and links. Paths are opened from the person's manager's folder downwards with `openat2`, following no link and crossing no mount; a unit is acted on only while its control group is the one that was listed; the walk is bounded in depth and in number. A unit's name is data: an argument of a D-Bus call, never part of a command line, and only an app's id from it goes to the journal. What answers in a bus's place is read by that person's own process alone: it can fill or stop that one and no other. A bus that does not answer delays the telling of its own person only, and delays no freezing | By D183 it is the person: it can thaw its own units, and it can act as the session's leader only by being it |
| Another person's program | Their connections are their own session's | It sees one line with a size for other people, never a name. `End` refuses a unit that is not the caller's. `Resume` thaws everybody's: that is the one thing it can do to another person, and it pauses again if memory stays short |

When it cannot tell, it refuses the caller and pauses nothing: a reading that fails is not a shortage, and a list that cannot be written freezes nothing.

## Not here

Choosing a victim, ending anything by itself, settings, history, disk swap, and D225's rule for a system app without a window (marked in `src/guard.rs`).

## Checking it

`cargo test` here (Linux). On a booted image, test MG1 (`os/tests/memory-guard-guest.py`).
