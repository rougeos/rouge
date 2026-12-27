# rouge-disks: external disks

What Files and the desktop speak to about the disks that a person plugs in (task T2034). They never speak to udisks, which does the mounting underneath: only this service does ([os/files/disks-rights](../../files/disks-rights) closes it to everybody else). What a program has to do is in [external-disks.md](../../docs/external-disks.md).

- `/run/rouge/disks/<user ID>/state.json` says how things are, to that person alone.
- `/run/rouge-disks/disks` takes the calls, one a connection: open a volume, eject a disk.
- [com.rougeos.Disks.varlink](com.rougeos.Disks.varlink) is the truth for names, limits and ends. [examples.jsonl](examples.jsonl) has one line for every one of them.

## How it is made

| File | What |
| --- | --- |
| `src/messages.rs` | The interface's words as types. A call is read straight into them. |
| `src/main.rs` | Who may call, and the threads. |
| `src/hub.rs` | Where the threads that serve callers and the main one meet. |
| `src/disks.rs` | The rules: whose a disk is, how a volume is opened, what has to be true before a disk may be taken out. |
| `src/view.rs` | What each person's file says. |
| `src/base.rs` | What the rules ask of the computer. The tests put one of their own in its place. |
| `src/real.rs` | The computer: the three files below together. |
| `src/bus.rs` | udisks and the sign-in service, on the system bus. |
| `src/device.rs` | The kernel and udev: numbers, errors, what is mounted, the flush. |
| `src/file.rs` | A person's folder and file. |

At every message of udisks or of the sign-in service, everything is read again. So nothing rests on having heard each message, or on their order. What is open is what the kernel says is mounted, so a service that starts again finds what the one before it left.

One thing cannot be read again: how many errors a disk had counted before a volume of it was opened to be written to. The service keeps these numbers for its next process, in `/run/rouge/disks/errors.json`, which nobody else can read. It writes them before it asks udisks to open anything. If the next process finds a file that it cannot read, it does not know what any disk there had counted, and an eject of those ends `failed`, never `done`, until a volume is opened anew.

An opening:

1. The disk is held open to read. While it is, its name goes to no other disk.
2. udisks looks at the volume again. That gives its folder a name that was never there before.
3. udisks opens it for the person. If the folder's number is not newer than step 2, the volume is closed again and the call fails.

An eject:

1. The file says `closing`.
2. udisks closes each volume. Whoever holds one has a second to let go. A write under way is never cut off (udisks' `force` is never used).
3. The service opens the disk for itself alone, which the kernel refuses while anything uses it, and has it write out what it holds. The kernel can still be writing a volume that is off its list already, after this service was started again. That is waited for, as long as the disk is given something to write.
4. The disk's own count of errors is compared with the one from before the first volume was opened that can be written to. If it grew, the end is `failed`, and stays so at each further eject until a volume is opened anew. The kernel counts more than lost writing here, such as a question that the device does not know. So this can say `failed` though nothing is lost, and never the other way round. What a sleep adds is left out (below). Where nothing was open that can be written to, such as an optical disc, the count is not looked at.
5. The disk is switched off, or the tray is opened. A card, and a disk that shares its plug with another one, stays on.

udisks answers `ok` to a closing and to a switching off also when data was lost (seen, G29). So `done` rests on steps 3 and 4 and on nothing that udisks said.

A sleep:

A good disk can count an error for a sleep, with nothing lost (seen once in two sleeps, on a real computer). Left in, the next eject would say `failed` for nothing. But at a sleep the kernel also writes out what it still holds, and an error of that is lost writing. So the two are kept apart:

1. While a volume is open that can be written to, the login service lets the computer wait with a sleep for this service, five seconds at the most (a `delay` inhibitor).
2. At the word of the sleep, the service has everything written out, has each such disk flush, and notes what the disk has counted. Errors up to there count.
3. From there on, errors are left out for as long as nothing is written to the disk. The first write that ends, well or not, is the end of that, and every error since the last look counts. A write that was asked for and has not ended puts the decision off. What tells is the number of bytes written: the kernel counts a flush as a write too, with none.

If the writing out takes longer than the login service waits, or the disk does not say that it has everything, nothing is left out. The same holds after this service was started again.

A sign-out closes the person's disks in the same way, tries every 3 s until nobody holds them, and leaves them on. When the computer is switched off, systemd closes them, and the service only says so.

## Threat list

- **Who can reach the socket.** Every local process (mode 0666). A Flatpak app does not see it by default.
- **What it can do that its caller cannot.** Have udisks open and close a volume of an external disk, and switch the disk off; read external disks as raw bytes, never write them. It has no capability and no network.
- **Who gets what.**
  - `Open`: a person's program outside a sandbox, while that person is at the screen and it is not locked. Not on a disk that somebody else has open.
  - `Eject`: the same, with a locked screen too. Somebody behind may eject a disk that they have open.
  - Everyone else is refused, root included: it can ask udisks. Whoever is not at the screen hears `behind` before anything that would tell whether a disk is there.
  - The desktop cannot be told from that person's other unsandboxed programs ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)). Each of them can eject the person's disks.
- **Who can read the files.** That one person, by an access list on the folder, and root. The person at the screen sees every external disk: names, labels, sizes, and the account name of somebody else who has it open. Somebody behind sees only the disks that they have open. The numbers in a file say that something was counted, not what.
- **What it reads that others control.**
  - From a caller, one message of at most 4096 bytes within 10 s, into its type. The volume or disk in it is compared with those that are known, and never becomes a path.
  - From a disk: its maker, model, labels and kinds of file system, as udisks and udev read them. They are cut to 64 characters, and what cannot be shown is replaced. They are never logged, and never become a folder's name. The service does not interpret a disk's bytes itself: it opens a disk and flushes it.
  - From udisks and the kernel, a device's name. It becomes a path under `/dev` and `/sys` only if it is letters and digits alone.
  - From the system bus, signals of udisks, of the sign-in service and of the bus itself. The bus keeps those of any other program from it ([rouge-disks.conf](../../files/disks-rights/rouge-disks.conf)). A signal of the first two only has everything read again; what it says is not used.
- **What udisks lets it do.** The bus lets it make six calls: the list, and one for each of five rights that it has on removable drives alone, in [60-rouge-disks.rules](../../files/disks-rights/60-rouge-disks.rules): look again, open for a person, close, open a tray, switch off. Not format, unlock, change partitions or repair. Which mount options may be asked for is in [mount_options.conf](../../files/disks-rights/mount_options.conf): no program can be started from an external disk.
- **What stays with udisks and the kernel.** udisks runs as root, and the kernel reads a file system that a stranger may have made. This service does not make that safer. It keeps it to external disks, and to a person at the screen who asked for it: nothing is opened by itself.
- **When it cannot tell.** How things are is not known: no file, and calls get `not_running`. Whether everything was written is not known: `failed`, never `done`. The service ends: systemd takes the files away and starts it again.
- **Limits.** 8 connections per user ID and 24 in all, root apart: 34 threads, made at the start, and up to 16 that wait for disks (`TasksMax=56`). `MemoryMax=64M`; it uses about 4. At most 32 disks with 32 volumes each.
  - A sleep waits for this service, but never longer than the login service's five seconds, whatever a disk does.
  - An eject has no limit in time and holds its caller's connection for as long. The programs of one person can fill that person's eight, not those of others.
  - Each call has everything read again. A person's programs that call without a pause keep this service and udisks at work, and make the calls of others slower.
  - 16 disks that answer nothing would keep the next one waiting.
- **What it does not know.** An SD card in the computer's own reader has no count of errors in the kernel. For such a card, step 4 says nothing, and `done` rests on the flush alone.

## Tests

`src/tests.rs` runs the rules against a computer of its own, with a clock that the test moves. `src/bus.rs`, `src/device.rs` and `src/file.rs` have theirs beside them, and every line of `examples.jsonl` is held to the code. On the TEST image: G29 of `os/tests/integrity.py` (`os/tests/external-disks-guest.py`), with virtual USB disks.
