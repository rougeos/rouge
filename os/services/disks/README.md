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
| `src/disks.rs` | The rules: who has what open, how a volume is opened, what has to be true before a disk may be taken out. |
| `src/records.rs` | What is known of each disk: whether everything is on it, and whether somebody was told of a loss. |
| `src/view.rs` | What each person's file says. |
| `src/base.rs` | What the rules ask of the computer. The tests put one of their own in its place. |
| `src/real.rs` | The computer: the five files below together. |
| `src/bus.rs` | udisks and the sign-in service, on the system bus. |
| `src/device.rs` | The kernel and udev: numbers, errors, what is mounted, the flush. |
| `src/file.rs` | A person's folder and file. |
| `src/views.rs` | The small program that makes a second person's folder, and writes a volume out. |
| `src/asleep.rs` | Whether a Windows sleeps on an NTFS volume, read from the volume itself. |

At every message of udisks or of the sign-in service, everything is read again. So nothing rests on having heard each message, or on their order. What is open is what the kernel says is mounted, so a service that starts again finds what the one before it left.

A disk is there a moment before what is on it is known. The kernel has it before its partitions, and gives a card or a disc in a drive that stays a new number before anybody has looked at it. udisks tells of nothing to be read then, or of what was there before. Which of them it means can be told: at each event, systemd's rules give a disk and each partition a link with the number that the disk had (`/dev/disk/by-diskseq/…`), and udisks hands the links on. A disk is shown once udisks has it and every partition that the kernel has found, all with the disk's present number.

- If a partition or a number is missing, it is waited for. After five seconds the disk is shown as it is known then.
- If a number is another one, what udisks says is of the disk before. That is never shown, however long a drive takes to read its next disc. The kernel sends an event with each new number, which ends it.
- A disk that is shown already, with nothing open, stays as it was meanwhile. One with something open is always shown as it is.

A list can miss a disk that is still there. What was under way with it ends as `gone` then, and the disk that is back in the next list starts anew, under the same number. The end of the first says nothing of what goes on with the second.

What a reader of the file may rely on: `not_readable` is not a state that passes in a moment. It can be shown at once, as a volume's name can, without a wait of the reader's own. The one exception is a disk whose partitions take longer than those five seconds to be found.

One thing cannot be read again: whether everything that was written is on a disk. For each disk the service keeps one word for that, and one count: what the disk had counted before a volume of it was opened to be written to. They are in `/run/rouge/disks/errors.json`, which nobody else can read, for the next process, and stay for a disk that is off the list for a while. Each change is kept before udisks or the disk is asked anything for it.

| The word | What it says |
| --- | --- |
| `clean` | Everything is on it, and nothing else uses it. This alone is `safe`. A disk that was never opened is so. |
| `written` | Something was opened that can be written to. With the count from before that. |
| `closing` | The same, and an opening, a rest or an eject is under way, or none has ended well since one began. Without a count, nothing was open that can be written to. |
| `lost` | Something may be missing on it, and nobody was told. |
| `told` | Somebody was told, and nothing was opened since. A further eject still ends `failed`. |
| `read` | Somebody was told, and since then only something was opened that cannot be written to. |

**`lost` ends in two ways alone.** Somebody was told: an eject has ended `failed`, somebody who is signed in can read that, nothing of the disk is open any more, and no other eject has begun. Or the disk is gone. No opening, no closing and no new process of the service changes it.

**A count begins anew only where nothing can be untold:** from `clean`, `told` and `read`, and from `closing` without a count.

**The next process takes `closing` with a count for `lost`.** It does not know how far the one before it had come, and the kernel says once that it could not write something, and not again. So after a process that ended in the middle of an opening or a closing, or after an eject that has failed because something used the disk, or while something was still open and something else had been closed before (another volume at rest, or what one of several people had open, at their sign-out), an eject can say `failed` once though nothing is missing. One `failed` too many is better than one too few.

One place in the code says that everything is on a disk, at the end of a closing that has the disk's turn still. A closing whose disk was off the list meanwhile says nothing good of it any more.

If the next process finds a file that it cannot read, it takes every disk for `lost`, and the next eject of each ends `failed`, never `done`. The file keeps 256 disks; of one that is older than those, the same holds.

An opening:

1. The disk is held open to read. While it is, its name goes to no other disk.
2. udisks looks at the volume again. That gives its folder a name that was never there before.
3. With NTFS, the service looks whether a Windows sleeps on the disk (below). Then step 4 opens it only to be read.
4. udisks opens it for the person. If the folder's number is not newer than step 2, or cannot be compared, the volume is closed again and the call fails. The same is done when udisks' answer does not come. Should the closing fail too, the file says `failed` for that volume and gives no folder, though it is still mounted; an eject closes it.

**A Windows that sleeps.** When Windows hibernates, and at each "Shut down" with its Fast Startup, it keeps what it knows of its disks in `hiberfil.sys`, and goes on with that when it wakes. It does not see what was changed meanwhile and writes over it, so files are lost. The kernel's driver does not look at that file. Opening a volume for writing can write to it at once, so the service reads the file's first bytes before that, from the volume itself: the table of files, the top folder, the file.

- An empty or used-up file does not count. Any other does, also one with a word that is not known here.
- It holds for every NTFS volume of the disk: Windows had them all open.
- If it cannot be told, the volume is opened only to be read too, and the file says `not_clean`.
- It takes no time that a person notices on most sticks: 0.3 s with 5,000 files in the top folder and 1.3 s with 20,000, on a stick that reads 20 MB a second. One that takes long, however it was made, holds up its own disk and no other.
- Not seen: a Windows on an encrypted volume of the same disk, or on another disk that the volume belonged to. Nothing on this volume tells of it.
- After its own start, the service calls such a volume that is open `not_clean`.

udisks takes a name for the volume and not the disk's number. So a card that is changed at that very moment is opened in place of the one that was meant:

- One thing at a time is done under one name: an opening, a rest or an eject. What comes after it waits, also for a new card in the reader, and for a disk that a look has missed and the next one has found again. So no eject ends `done` while udisks can still open something of that disk.
- Everything that is known hangs on the number that the kernel gives each medium (`diskseq`), never on the drive or its name.
- A disk that comes under the name of one that is being opened is `closing` from the first, and not `clean`, with a count of zero: it may have lost something before anybody looked.
- What was opened by mistake is closed again at once. The disk that has the name by then is `lost`: its next eject says so.
- If somebody was given that volume of the new card meanwhile, it is theirs, and stays open.

An opening that fails changes nothing of what was known of the disk. After one that cannot be followed to its end, the disk is `lost`. One that was open for a moment, or may have been, and was closed again counts as written to. A volume that the system lets nobody write to by the time it is open, because of a fault, makes the disk `lost` too, whoever has opened it, and also when another volume was open before it.

**Several people** can have one volume open, each with an opening of their own: a folder, a number, a rest. The first one gets it from udisks. udisks opens no volume that is open already, so each further one gets a view of it, a second mount in that person's folder. The service cannot make one: it has no right to mount. It asks a small program of the base for it, and for its end: [rouge-disk-views](../../disk-views/README.md), which runs as root, is told numbers alone, and looks for itself whether that person is at the screen and the volume is open.

- The service chooses the number at the end of a view's folder. It goes up with the time since the computer's start, so no folder's name comes back. A `v` before it tells it from one that udisks made.
- What a disk has counted, and its word, belong to the disk and not to an opening. When one person's volume is closed while anything of the disk is open for somebody else, nothing is flushed and nothing compared, and the word stays `closing` if something may be written to the disk. So what was lost is said at the eject, whoever has come and gone meanwhile, and the opening of one more person begins no new account.
- Discs, and kinds that were not tried (such as XFS), cannot be shared. `Open` ends `NotOpened` then, before anything is asked, and the file says who has it.
- If the answer of the small program does not come, the view may be there. It is asked for its end then, as udisks is.
- When a disk is pulled out, udisks closes what it made, and the views stay on the kernel's list. The service has them taken away: at once, soon again, and then every minute until none is left. A view that a program holds goes too, but for one of a card whose reader stays.
- Somebody who signs out while others go on has theirs closed as in a rest: one try every three seconds, which nobody is told of. When the last of them has signed out, the disk is closed, as told below.
- An eject is for everybody. It closes the views of a volume first and what udisks made last. What one person holds keeps nobody else's open. Every file that has the disk gets the end, with who asked for it. The disk stays in the file of somebody behind until then, also when theirs is closed already.

An eject:

1. The disk's word is `closing` from here on, and so is what the file says.
2. Each volume is closed, for everybody who has it open, and before each try the service looks whether it is the same disk still. Whoever holds one has a second to let go. A write under way is never cut off (udisks' `force` is never used). Only a volume that is held is `busy`; one that does not close for another reason makes the end `failed`.
3. The service opens the disk for itself alone, which the kernel refuses while anything uses it, and has it write out what it holds. It keeps the disk so until step 4 is decided. The kernel says once only that it could not write something, so the service keeps that at once, and the word of step 1 is there if the process ends before it can. The kernel can still be writing a volume that is off its list already, after this service was started again. That is waited for until nothing was seen being written for a second. A longer gap in the writing makes the end `failed`, never `done`.
4. The disk's own count of errors is compared with the one from before the first volume was opened that can be written to. If it is not the same, or could not be read at either time, or the system has stopped the writing to a volume meanwhile, the end is `failed`, and stays so at each further eject until a volume is opened anew. After a `done`, what the disk counts is not looked at until then. The kernel counts more than lost writing here. What is certain to be none is left out, as told below. So this can say `failed` though nothing is lost, and never the other way round. Where nothing was open that can be written to, such as an optical disc, the count is not looked at.
5. The disk is switched off, or the tray is opened. A card, and a disk that shares its plug with another one, stays on.

udisks answers `ok` to a closing and to a switching off also when data was lost (seen, G29). So `done` rests on steps 3 and 4 and on nothing that udisks said.

What a disk counts while something of it is open is looked at once a second, and also when an opening ends and when an eject begins, because most of it is no lost writing:

- The kernel counts every command that ends with an error, such as a question of a program that the disk does not know. The firmware updater asks one of every disk when it starts.
- udev asks a hard disk in a USB case for its name at each event. For one without partitions, there would be one in the middle of each eject. `59-rouge-disks.rules` gives it the names that it had when it was plugged in, so it is not asked.

On a disk without a memory of its own, a higher count is left out if nothing was being written while it rose. The kernel also has the number of writings, givings back of blocks and flushes that have ended, failed ones too, and how many are under way. If two looks one after the other find none under way, and the same number ended, there was none between them. Whatever was counted between them is something else. In every other case the end is `failed`. That is kept at the look that finds it, so nothing that the disk counts later hides it, such as a count that begins anew:

- Something was being written, or a look could not tell.
- The count went down, or cannot be read any more.
- The kernel does not count (`queue/iostats` is off).
- An earlier process of the service looked last.
- The disk has a memory of its own (`queue/write_cache` is not `write through`). What was written may be in it still, and such a disk can tell of a lost writing much later, with an error to whatever it is asked then. So on one of these, a question that it does not know makes an eject `failed`. Most sticks and cards have none; many hard disks and SSDs do.

A reading that fails while nothing is written is left out too: `done` says that everything was written, and no more.

After a sleep, an eject can say `failed` though nothing is lost: a good disk can count an error for it (seen once in two sleeps, on a real computer), and that cannot be told from a write that was lost while the kernel wrote out what it held. So it is left out only if nothing was written around the sleep, by the rule above. Where a higher count is the only ground and the computer has slept since the opening, the file says so with `after_sleep`, and opening and ejecting the disk again settles it. That the computer slept is the login service's word, as for `during_sleep`; the kernel's clocks do not tell it on every computer.

Of a disk that goes without a `done`, `vanished` says whether something was still to be written. That a volume was closed says nothing here either. So it is `no` only if nothing was open for writing since the last `done`, or since a rest that ended well; the service keeps that for its next process too. It is `yes` if a volume that was open for writing was being closed, by an eject or for a rest. The kernel takes a disk's partitions away a moment before the disk. A volume that is off the list while its disk is still there therefore stays in the file as it was for two seconds, open or not. So the file never has the bare disk in its place, and `vanished` has the names that the person knows. The same holds for a name alone: it is in udev's record of the partition, and that can be gone while udisks still lists the partition. One that was open is taken for closed after the two seconds; an eject finds that out by itself.

Whether a disk can be taken out as it is, without an eject, is in every file that lists it (`taking_out`), the same for everybody:

- `not_safe` while a volume of it is open, being opened or being closed. The files say so before udisks is asked to open anything. When one of them cannot be written, the service ends and nothing is opened.
- `safe` otherwise, if nothing was open for writing since it was plugged in or since the last `done`. That all its volumes are closed is not enough.
- `not_known` in every other case: after an eject that ended `failed`, and after an opening that failed when the volume may have been open. What was open for writing is kept for the service's next process, with the errors above. So is that an eject has begun, until one has ended `done`, also where nothing was open for writing. So a new start does not turn `not_known` into `safe`, and somebody who signs in later, whose file has no word of that eject, reads the same.

**Written out while open.** What is written to a volume waits in memory, and the kernel writes it by itself after half a minute, and FAT's and exFAT's lists up to half a minute after that. A rest does not help while a program holds something open on the volume: a disk that was pulled out then lost what had been saved in the last minute. So a FAT or exFAT volume that is open for writing has its file system written out (`syncfs`) every 5 s, that one alone.

- The service cannot do that itself: it needs a descriptor of something on the volume, and it gets into nobody's folder (and is to have no way in). Nothing else that needs no right writes out one file system. So it asks [rouge-disk-views](../../disk-views/README.md) (`write-out`), with one call that lasts for as long as the volume stays open. That program holds the volume only while a round is under way.
- Nothing shows from outside that something waits to be written, so no round waits for a sign. With nothing written, a round writes nothing and asks the disk nothing. It costs a wake-up of that one process every 5 s for each such volume; the service wakes every second for an open volume anyway. A volume that rests has no rounds.
- Before each round the program says so and waits, and the service puts on record that a round of this volume is under way (in the file of the errors). After the round the record is taken back. A service that takes over and finds it takes the disk for `lost`: the round may have heard of a failed writing, which the kernel says once, and nobody else has. Between rounds there is no such record, so a restart with an idle stick says nothing, unless it falls into the moment of a round.
- A round that did not end well makes the disk `lost`, whether the program said so or the call ended. What happens before a round begins loses nothing.
- Before a volume is closed, its writing out is told to end and its end is waited for, so a round never makes a volume `busy`. An eject tells all of the disk at once, also of a volume that is not listed as open any more, and each volume waits for its own alone. When nothing has moved on that volume for 60 s, the eject ends `failed`: it has not finished. Never `done`, and no other disk or volume waits for it. A rest or a sign-out waits for a second and tries again later; the last look (quiet, asleep, signed in) comes after the end. The call stays on the books until the program really ends.
- After a sign-out that has to try again, the rounds go on between the tries.
- A call that ends by itself is made again 30 s later. No more than 16 are running at once.
- A volume that is mounted read-only is not written out.
- The other kinds are as the kernel has them.

A rest closes a volume that nobody uses, so that its disk is `safe` without an eject. It is only for an opening whose every caller agreed (`rests`):

1. Once a second the service reads the kernel's count of what was read from the volume and written to it. After five seconds without a change the file says `soon` for the volume. While the count cannot be read, it never does. What moves on a volume is counted for all together, so one that somebody uses rests for nobody. When the same person opens it again within half a minute of its rest, the next one waits twice as long, up to half a minute. So the disk is not safe and unsafe by turns for somebody who looks at one picture after the other.
2. The person's desktop answers with `MayRest`, once it holds what has to stay open. The number in the call has to be of a file that says this `soon`. Without the call nothing is closed. So a desktop that is stopped, stuck or older keeps the volume open.
3. A second after `soon` the service holds the disk, looks at all of this once more, and asks udisks once to close the volume, if still nothing has moved and it is known how things are. The kernel refuses that while anything holds the volume, whatever anybody has said. Then the volume stays as it is, with the same `opening` and folder, and the next try comes later each time, up to five minutes. If udisks ends before it answers, the service does not ask again. It looks for 20 seconds whether the volume goes, and the try lasts until then. If the volume goes after that, the file says `closed` when it has gone, and whoever needs it opens it again; the disk's word stays `closing`, so the next eject says what was lost.
4. When nothing on the disk is open any more, for anybody, steps 3 and 4 of an eject follow. Only if they end well is the disk `safe`. It stays switched on. An eject that has begun meanwhile, or the closing after a sign-out, waits for step 3 and does step 4 by itself: what a rest has found is not its word. When the computer is being switched off by then, there is no step 4. systemd has the disks write everything, nobody tells the service how that ended, and the disk is `not_known`. A step 4 that had begun before is ended, and counts.

Nobody hears how a rest has ended. So when something may have been lost in one, the disk stays `lost`, over each opening after it and for the next process too, until an eject has said it. The closing after a sign-out with nobody there does not count. An opening that an earlier process of the service has made does not rest: who had agreed is not known.

A file that an app was given is not open all the time, and the kernel knows nothing of it then. That is why step 2 needs the desktop's word and not only the kernel's (step 3).

A volume can be mounted a second time where this service does not see it, such as inside an environment with mounts of its own. udisks closes the volume then, and the file system lives on and may be written to. The kernel does not give the disk to the service alone while it does (step 3 above). So the eject ends `failed`, and the disk is `not_known` until the last of those mounts is gone and an eject has ended `done`. Tried with FAT, exFAT, NTFS, ext4 and Btrfs.

btrfs can be one file system on several disks, and the kernel writes to all of them, while an opening and an eject are of one. So a volume of that kind is not offered: it is `not_readable` on each external disk while another disk with a part of it is there, an internal one too. With only one of them there, it does not open (`failed`).

The sign-out of the last person who has something of a disk open closes it in the same way, tries every 3 s until it is closed or one of them is back, and leaves it on. When the computer is switched off, systemd closes them, and the service only says so.

## Threat list

- **Who can reach the socket.** Every local process (mode 0666). A Flatpak app does not see it by default.
- **What it can do that its caller cannot.** Have udisks open and close a volume of an external disk, and switch the disk off; read external disks as raw bytes, never write them. It has no capability and no network.
- **Who gets what.**
  - `Open`: a person's program outside a sandbox, while that person is at the screen and it is not locked. Also of a volume that somebody else has open: whoever is at the computer can read a disk that is plugged into it (D456). What the rights on the disk itself allow is the view's matter.
  - `Eject`: the same, with a locked screen too. It closes what others have open and do not hold, and tells them who did it. Somebody behind may eject a disk that they have open and nobody else has.
  - `MayRest`: whoever is at the screen, and somebody behind for a disk that they have open. It is only ever for the caller's own opening. While the computer is switched off an eject is refused; this is answered, and nothing rests. Any unsandboxed program of the person can say it in the desktop's place. What it can bring about is that a volume closes which nothing holds at that moment, and an eject does that too. An app that was given a file and has it not open would lose it.
  - Everyone else is refused, root included: it can ask udisks. Whoever is not at the screen hears `behind` before anything that would tell whether a disk is there.
  - The desktop cannot be told from that person's other unsandboxed programs ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)). Each of them can eject the person's disks.
- **Who can read the files.** That one person, by an access list on the folder, and root. The person at the screen sees every external disk: names, labels, sizes, and the account names of those who have it open. Somebody behind sees only the disks that they have open. Of another person, a file says the account name alone: that they have a disk open, hold it or have ejected it. Never a folder, a program, or which volume they have open; which one they hold is in `busy`. The numbers in a file say that something was counted, not what.
- **What it reads that others control.**
  - From a caller, one message of at most 4096 bytes within 10 s, into its type. The volume or disk in it is compared with those that are known, and never becomes a path.
  - From a disk: its maker, model, labels and kinds of file system, as udisks and udev read them. They are cut to 64 characters, and what cannot be shown is replaced. They are never logged, and never become a folder's name. The service interprets a disk's bytes itself in one place, [asleep.rs](src/asleep.rs), when an NTFS volume is opened: it only reads, no more than 64 MB and 256 KiB at once, checks each number where it is used, and has one of three answers. Otherwise it opens a disk and flushes it.
  - From udisks and the kernel, a device's name. It becomes a path under `/dev` and `/sys` only if it is letters and digits alone.
  - From the system bus, signals of udisks, of the sign-in service and of the bus itself. The bus keeps those of any other program from it ([rouge-disks.conf](../../files/disks-rights/rouge-disks.conf)). A signal of the first two has everything read again. Of what it says, one thing is used: the login service's word that the computer goes to sleep or has woken.
- **What udisks lets it do.** The bus lets it make six calls: the list, and one for each of five rights that it has on removable drives alone, in [60-rouge-disks.rules](../../files/disks-rights/60-rouge-disks.rules): look again, open for a person, close, open a tray, switch off. Not format, unlock, change partitions or repair. Which mount options may be asked for is in [mount_options.conf](../../files/disks-rights/mount_options.conf): no program can be started from an external disk.
- **What the small program lets it do.** Three things: a folder of an external volume that somebody has open, for the person at the screen; the end of one; and writing out an external FAT or exFAT volume that somebody has open. What it looks at itself is in [its README](../../disk-views/README.md).
- **What stays with udisks and the kernel.** udisks runs as root, and the kernel reads a file system that a stranger may have made. This service does not make that safer. It keeps it to external disks, and to a person at the screen who asked for it: nothing is opened by itself.
- **When it cannot tell.** How things are is not known: no file, and calls get `not_running`. Whether everything was written is not known: `failed`, never `done`. The service ends: systemd takes the files away and starts it again.
- **Limits.** 8 connections per user ID and 24 in all, root apart: 34 threads, made at the start, and up to 16 that wait for disks (`TasksMax=56`). `MemoryMax=64M`; it uses about 4. At most 32 disks with 32 volumes each.
  - An eject has no limit in time and holds its caller's connection for as long. The programs of one person can fill that person's eight, not those of others. What goes on after its caller has left counts too: with eight under way, the next call gets `busy`. An opening that has not begun when its caller leaves is not begun.
  - Each call has everything read again. A person's programs that call without a pause keep this service and udisks at work, and make the calls of others slower.
  - 16 disks that answer nothing would keep the next one waiting.
- **What it does not know.** Whether a program of root's uses an external disk past it. `safe` says nothing of that. A disk that is part of a RAID or of a volume group is not listed at all while that is running. An SD card in the computer's own reader has no count of errors in the kernel. For such a card, step 4 says nothing, and `done` rests on the flush alone. Nor can it tell when a disk says that it has everything and has not.
  - After its own start it does not know what was ejected or taken out before: both lists begin empty.
  - An error of the file system that the disk does not count is seen only by what follows it: the system stops the writing to that volume. When it comes in the middle of the closing, the volume goes before anybody can see that, and an eject can say `done`. The service may not open a person's folder, so it cannot ask the file system itself.
  - XFS and F2FS stop too, but the kernel's list of mounts does not say so (tried with Linux 7.4, where both were told to stop). If the disk has counted nothing, an eject of such a volume can say `done`.
  - Whether a volume that can only be read has stopped, or was opened so on purpose by another program or by hand. The kernel keeps a flag for each mount beside that of the file system, but the two do not tell it for certain: in this service's view every mount from before its own start has the flag, and by hand it can be set on a volume that has stopped. So the eject of a volume that somebody opened only to read says `failed`, though nothing was lost.

## Tests

`src/tests.rs` runs the rules against a computer of its own, with a clock that the test moves. `src/bus.rs`, `src/device.rs` and `src/file.rs` have theirs beside them, and every line of `examples.jsonl` is held to the code. In every one of those tests, each file that is written is looked at: none may call a disk `safe` that is in use or whose last eject failed, and none may say it at the moment when a volume is about to be opened. `src/orders.rs` goes through every order of the few things that can happen to a disk, against a small computer that knows what was lost and what a person has read. It knows nothing of the words above. Its rules:

- After a loss that nobody was told of, no file says `done` or `safe`. Nor does one while something of the disk is open, or udisks is still opening something under its name.
- What a caller was given stays open until an eject, or a rest or a sign-out of that person.
- During a shut-down, nothing is asked again and again.
- A good disk is `done` and `safe` again once its loss was told.

The things are: opened, opened by a second person, ejected, at rest, a loss, a fault, closed by somebody else, another card, a list without the disk, nobody can look, a sign-out, a shut-down, and the end of the process. Each comes at every moment of a call that is under way, while udisks answers well, late, in the wrong folder, or not at all. Every run goes through all of them up to three steps, and through those that can lose a card's one word up to five. `ORDERS=4 ORDERS_PART=0/7 cargo test no_order_hides_a_loss` goes further, in parts.

On the TEST image: G29 of `os/tests/integrity.py` (`os/tests/external-disks-guest.py`), with virtual USB disks.
