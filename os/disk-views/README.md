# rouge-disk-views

One more person's folder on an external volume that somebody has open (tasks T2305, D456). Ann has a stick open, Bob comes to the screen and opens it too: Bob gets a view, a second mount of the same volume in a folder of Bob's own.

udisks opens no volume that is open already, and [rouge-disks](../services/disks/README.md), which decides who may open what, has no right to mount. So it asks this small program, which runs as root, for that one thing and for its end.

It has one more thing to ask: to have a FAT or exFAT volume written out every few seconds while it is open for writing. rouge-disks cannot do that itself, as it gets into nobody's folder (see its README, "Written out while open").

| File | What it does |
| --- | --- |
| `src/main.rs` | One call: who asks, what is asked, the answer. |
| `src/ask.rs` | The one line each way. |
| `src/look.rs` | What has to be so before anything is done, from the kernel's files and udev's record. |
| `src/people.rs` | Whose number that is, who is at the screen, and whether whoever asked still waits. |
| `src/views.rs` | The two things that it does, step by step. |
| `src/sys.rs` | The kernel's calls. |
| `units/` | The socket and the unit. |

## What is asked and answered

One line on `/run/rouge-disk-views/views`, then the end of what the caller has to say:

    make 41 1 1002 812300417
    take-away 41 1 812300417
    write-out 41 1

The disk's number (the kernel's `diskseq`), the partition's (0: the disk has none), the person's, and a new one for the folder's name, which no other view has. At the end of one that number is enough: the account can be gone by then. The answer is `done`, `busy`, `refused` with one word why, or `failed`. It has no path in it, and none is ever asked for: the folder is `/run/media/<name>/<start of the computer>-41-p1-v812300417`, which both sides know. Only a view's name has the `v`.

## Making one

It is told numbers, and finds everything else itself. It goes no further unless all of this is so:

1. The number is a person's account (1000 to 60000), and that person is the one in front at the seat, by the sign-in service's word.
2. A disk has that number now, and udev's record calls it external.
3. Its partition is mounted in the folder of some person below `/run/media`, under a name that says this start of the computer, this disk and this partition. A card's reader keeps its name and numbers when the card is changed, and what was open of the card before can be there still. The name tells them apart.
4. The kind is FAT, exFAT, NTFS, ext2 to ext4, or Btrfs. Discs are left out, because the kernel allows no other owner of the files on them; every other kind, because it was not tried.
5. That person has no folder of this volume yet.
6. Whoever asked still waits for the answer.

What the first look refuses is refused at once. Then, one call at a time for each volume. A call waits for its turn, looks again, and goes by what is so then:

- It opens the first person's folder, and goes on only if that is the mount that was found, by the kernel's number of it. A person's own program can have mounted something over their folder. Then it takes the next person's, and if none can be reached, the answer is `refused changed`.
- It copies that mount, attached nowhere yet. No program can be started from the copy, whatever holds for the first one, and what the first one does not allow, such as writing, the copy does not either. A copy can be made of a view too: the kernel lets the copy have another owner in place of the view's. (Tried with exFAT on 7.4, the kernel of our image, and with FAT, exFAT, NTFS, ext4 and Btrfs on 7.2.)
- It makes the person's folder below `/run/media` if there is none, as udisks makes it, and in it the new one. Empty ones that a call before has left for this volume go.
- It looks at 1 to 6 again, and that the first mount still allows what it did, and puts the copy into the new folder.

On Btrfs the disk can say itself that only a part of it is shown (another Linux keeps its files in `/@`). A view shows the same part. A Btrfs volume that lies on two disks is opened for nobody, so a second person cannot open it either: with both disks plugged in, rouge-disks calls it not readable on each and refuses the call (tried in a virtual machine).

**Whose files they are.** FAT and exFAT keep no owner, so the volume was opened with one for all files. In a view that one is the person whose view it is: everything is Bob's own in Bob's folder and Ann's own in Ann's, and nothing changes on the disk. NTFS is opened in the same way, but a file on it can have an owner's number on the disk all the same (from another Linux, or an image from before T2459). In a view such a file is nobody's: it can be read, and not changed. On ext4 and Btrfs the disk itself says whose a file is, and that holds in every folder alike.

If Ann closes hers and opens the volume again while Bob goes on, Ann's new one is a view too, made from Bob's. In it everything is as it was for Ann at first.

## Writing one out

`write-out` is the one call that lasts. The program answers `begun`, and does nothing if that cannot be said. Then, round after round, the first at once: it looks again, opens the top folder, says `round` and waits for an empty line (the caller has on record that a round is under way), calls `syncfs` on the volume, and says `ok`. Then it waits 5 s. When the caller says that it has said everything (it shuts its side of the connection), the program answers `done`. It goes on only while a disk with that number is there, udev's record calls it external, and the partition is FAT or exFAT and mounted for writing in some person's folder under this disk's name; otherwise it ends with `refused` and the word. Who is at the screen does not matter: nothing is shown or opened for anybody.

It opens the top folder of the volume for each round and closes it after, so between rounds it holds nothing. It takes the first mount through which the folder can be reached and opened. FAT and exFAT let nobody but the owner into that folder, and the program has no right to pass that by: it opens it with the file-system user of that person (`setfsuid`), and reads nothing. `failed` says that the writing out itself failed. A round in which nothing is waiting writes nothing. A disk that hangs holds up this one process and nothing else.

## Taking one away

A plain `umount`, never a forced one, and then the folder. If something holds it, the answer is `busy` and it stays. With the last mount of a volume the kernel writes everything out first, and the answer comes after that.

- **Something else is in the view's folder:** Bob's own program can have mounted something over the view. The kernel takes away what is on top, so that has to be the view, by the kernel's number of it. Otherwise the answer is `busy`, also for a disk that is gone. The kernel cannot be told which mount it shall take. So one that is put there in the very moment between that look and the `umount` goes in the view's place. It can only be Bob's own, because nobody else gets into the folder. The view stays, the answer is `busy`, and the journal says it.
- **One that is being made meanwhile** is waited for. rouge-disks gives a call up after 20 s and then asks for the end of what it may have made. A call whose turn comes after that finds that nobody waits for it and makes nothing.
- **One that is being taken away meanwhile** is waited for too, so nobody is told `done` while the kernel still writes.
- **A disk that was pulled out:** nothing can be written to it any more, so its views go from the list also when something holds them. That is only so if neither a disk with that number nor the device of the mount is in the system, and the program looks for itself. If it cannot tell, the answer is `busy`.
- **A card that was taken out of a reader that stays:** the kernel keeps the volume's device for as long as it is mounted, so a held view stays, with the answer `busy`, until it is let go. rouge-disks asks again every minute. What a program still saves into it is not on the card, and a program that asks for the word (`fsync`) gets an error.

## When it ends in the middle

- Before the copy is in its folder, it goes with the process. An empty folder can stay, in memory. The next call for that person and this volume removes it.
- After that, the view is on the kernel's list, which is all that rouge-disks goes by.
- Making one ends by itself after 15 s, and so does the wait of any call for another one. A call that the kernel lets nobody end, because a broken disk does not answer, holds up only its own volume, until the kernel gives the disk up or the computer is switched off. Other volumes, and what the first look refuses, do not wait for it.

**At a shut-down** nothing is asked of this program. systemd closes every folder below `/run/media`, views like the others. A call that is under way then gets a signal: a making ends where it is, and what it has made is closed with the rest. A taking away ends at once too, but for the last mount of a volume: that is in the kernel, which writes everything out before it lets the process end, and systemd waits three minutes for it. Nobody hears the answer. (Tried with a virtual stick that writes 100 KB a second and 6 MB waiting: a stop of the unit took 61 s, and the files were whole.)

## Threat list

- **Who can ask.** The socket is open to the user of rouge-disks alone (0600), and the program answers no caller but the unit `rouge-disks.service`.
- **What can be asked.** A folder of an external volume that some person has open already, for the person in front at the screen, in that person's own folder. The end of a view that nobody holds. And the writing out of an external FAT or exFAT volume that somebody has open. A disk inside the computer, a volume that is not open, a path, a mount option or a kind of file system cannot be asked for.
- **What it can do as root.** It has three rights: `CAP_SYS_ADMIN` for mounts, `CAP_SETUID` and `CAP_SETGID` for telling the kernel whose the files are in a view. The input is a few numbers, and the process ends with its answer. Of the calls that change who it is, the unit allows `setfsuid` alone (for the writing out). Of the calls that make mounts, the unit allows only a copy of one that there is, a move into a folder, and `umount`: no file system can be mounted from a device, and no other namespace entered. Nor can it send a signal, listen anywhere, take a file away, or make a link, a device or another name.
- **What its unit cannot have.** Its mounts have to be in the computer's own list. So every line of a unit that gives it a list of its own is out, such as `ProtectSystem=` and `PrivateTmp=`; the unit names them. `RestrictSUIDSGID=` is out because it breaks `openat2`.
- **What it reads that others control.** A few numbers from rouge-disks. The kernel's list of mounts, in which a person's own programs can have lines too (FUSE), any number of them, of any length and with any bytes: it is read line by line, no more than one line of 64 KB is held, and a line counts only with the volume's own numbers and its folder below `/run/media/<person>/`, where root alone makes any. udev's record of the disk, in which the disk's own label stands: only a whole line counts. No file on the disk is ever opened, only the top folder, and that without reading it.
- **Links.** Folders are opened one below the other, never through a link and never out of the one above.
- **Who gets into a view.** The folder `/run/media/<person>` is root's, and that one person may go through it. The first person's is the same, so neither gets into the other's.
- **What is not kept from anybody.** Whoever has a view can read what any person has put on a FAT, exFAT or NTFS volume. That is what using a disk together means (D456).
- **A view that is kept alive.** A program can hold a view in mounts of its own, where nobody else sees it. `umount` says it is done, and the volume lives on. rouge-disks finds that when it opens the disk for itself alone, and does not call it `done`.
- **Many calls.** 64 at once, each with 16 MB at most; rouge-disks keeps 16 volumes written at once at most.

## Tests

    cargo test                                      # what has to be so, with a computer made of files
    cargo test --no-run                             # and those of root, on real file systems on loop devices:
    sudo unshare -m --propagation private env TMPDIR=/var/tmp <the program that it names> --ignored --test-threads=1

The second need the tools that make FAT, exFAT, NTFS, ext4 and Btrfs. `tests/limit.py` measures how long the program itself waits, and says how it is run. All run in `accounts-root.yml`. On the TEST image: G29 (`os/tests/external-disks-guest.py`), through rouge-disks.

It depends on `libc` and on `rouge-peer`. GPL-3.0-only (`LICENSE`).
