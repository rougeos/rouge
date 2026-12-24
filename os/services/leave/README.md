# rouge-leave: sign out, restart, shut down

One call each, for the person at the screen (task T878). The desktop's menu calls it. The service itself can do nothing: a restart is the login service's, a sign-out the account service's.

Varlink on `/run/rouge-leave/socket`, one call a connection, asked with `"more": true` because there may be a second reply:

- `org.rouge.Leave.SignOut()`
- `org.rouge.Leave.Restart(evenWithOthers: bool)`
- `org.rouge.Leave.ShutDown(evenWithOthers: bool)`

## The answers

The first comes at once:

| Reply | Meaning |
| --- | --- |
| `{"parameters":{},"continues":true}` | Begun. The call stays open. |
| `org.rouge.Leave.Held` `{lines: [{who, why}]}` | The system has to finish something first, a firmware update for example. Nothing passes it. `who` and `why` are the holder's own words, in the language it was written in. |
| `org.rouge.Leave.OthersSignedIn` `{people: [{name, lines: [{who, why}]}]}` | Other people are signed in; `lines` is what their programs are in the middle of. Ask the person, then call again with `evenWithOthers: true`. |
| `org.rouge.Leave.NotAllowed` | The caller is not a program of the person at the screen, or is in a sandbox. |
| `org.rouge.Leave.Failed` `{reason}` | It did not begin (`unknown`, `refused`), or see below. |

At most ten people, three lines each, 120 characters a text. The caller's own lines are not in any answer: the desktop reads those itself and asks before it calls (T858).

After "begun", when all goes well, nothing more comes: the caller ends with its session. When it does not, the last reply is `Failed`, with the reason:

| `reason` | Meaning | When |
| --- | --- | --- |
| `signOutFailed` | The sign-out ended with an error. | At once |
| `stillSignedIn` | It ended well, and the caller is still there. | After 1 s |
| `takenBack` | The login service took the restart back. | Within a second of it, about 5 s after "begun" |
| `notYet` | It has not happened, and still may. | After 45 s for a sign-out, 10 s for a restart |

**What the caller does.** On "begun" it covers its windows. On `Failed` it takes the cover away and says so. If the connection ends without a last reply and the caller is still there, the restart is going on or this service has crashed: it waits until 45 s (sign-out) or 30 s (restart) after "begun", then takes the cover away by itself.

## How it decides

1. The person at the screen is the one whose session is the active one on `seat0`. The caller's user ID, which the kernel gives, must be theirs. The call never names a person.
2. A restart is held by a shutdown line of mode `block` or `block-weak` whose holder is root or a system account. The login service takes that account from the bus, not from what the line says.
3. It asks the login service, past the lines of people's programs only when there are some. With no line at all the login service checks again itself.
4. For a sign-out it starts `rouge-leave-signout@NAME.service`, a unit of the base's that runs `rouge-accounts signout NAME`.

**What gives it the right** is not in this folder: a polkit rule and that unit, in `os/files/leave-rights`, installed by an element of the base. A change to the service cannot widen them.

## Threat list

- **Who can reach the socket.** Every local process (mode 0666). A Flatpak app does not see it by default.
- **What it can do that its caller cannot.** Restart and power off while someone else is signed in or past someone's line, and start the one unit that signs a person out. It has no capability, no network and no state.
- **Who gets what.** A program of the person at the screen, outside a sandbox: all three calls. Everyone else, root and system services included: `NotAllowed`. The desktop cannot be told from that person's other unsandboxed programs, and is given nothing more ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)): any of them could restart the machine before, unless another person was signed in or held a line. That is what they gain.
- **A person signed in elsewhere** (another account behind the switch, or from afar) can sign nobody out and restart nothing. The same person, signed in both at the screen and from afar, is one person here: a call from afar passes.
- **What it reads that others control.** One message of at most 4096 bytes within 10 s, into its type. The names and texts of lines, from any person's program: cleaned of control characters and of those that turn the direction of writing, cut to 120 characters, never put into a command or the journal. The account name, from the login service: checked against the account service's rule before it goes into a unit's name.
- **When it cannot tell.** `Failed` with `unknown`, and nothing is begun. A list in which the caller is missing is not believed.
- **A line too long to read** (over 1 MiB) makes every answer to a restart `unknown`. Any person signed in at the computer can make one. The power button is left, and the restart of the login service's own.
- **Limits.** Four calls per user ID and 16 in all, root apart: 21 threads made at the start, and one program at most for each that serves, so `TasksMax=41`; `MemoryMax=64M` (seen: 22 MB). A sandboxed app shares its person's four, so it is refused before anything of it is read.

## What is left open

- **A gap of milliseconds.** When a person's line has to be passed, the order says "past every line". A line of the system's that starts between the look and the order does not hold then. A firmware update that begins in that moment is cut. The same for someone who signs in at that moment.
- **The login service has no separate right** for a restart through kexec or for one of the programs alone: polkit gives this user those too. The code asks for neither.
- **A folder that would not close** before a restart is reported by the account service in its log only. Nobody sees it at the next sign-in (a follow-up of T878).

## Tests

`src/tests.rs` runs a call against a login service, a `systemctl` and a `busctl` of its own. On the TEST image: `LV2` (`os/tests/leave-service-guest.sh`), beside `LV1`, which measures how long a restart takes with people's programs in the way.
