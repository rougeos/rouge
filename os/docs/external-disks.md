# External disks

Task T2034. How Files and the desktop see the disks that a person plugs in, open a volume, and eject a disk so that it can be taken out.

**Status: being tried.** The interface, the base's rules around it and the service `rouge-disks` are written. It is in the TEST and dev images only, until both outside readings are done.

- The interface, with every field and every end: `os/services/disks/com.rougeos.Disks.varlink`. It is the truth where this page and it differ.
- One line for each of its states and answers, for tests on both sides: `os/services/disks/examples.jsonl`.
- How the service works, and its threat list: `os/services/disks/README.md`.
- What the base gives the service: `os/files/disks-rights/`.

## What to do

| What you want | How |
| --- | --- |
| Know what is plugged in | read `/run/rouge/disks/<user ID>/state.json`, and watch it |
| Open a volume | `Open` with its `volume`, at the socket `/run/rouge-disks/disks` |
| Have a disk ready to be taken out | `Eject` with its `attachment`. All its volumes are closed |
| Let go in time | when a volume goes to `closing`, close what is open in it at once; leave a write under way alone |
| Say that an eject has ended and the disk can be taken out | when `ejected` has `done` for that attachment, with a higher number than before |
| Say whether a disk can be taken out as it is, without an eject | `taking_out` of the disk: `safe`, `not_safe` or `not_known`. For no other reason, and never because all its volumes are closed |
| Say who still uses a disk | `ejected` has `busy` with the volumes, and `held_by` with the other people who hold them. Which program it is, a person's own programs can find out for that person; this service does not say |
| Say that a disk was pulled out too early | `vanished`, unless `during_sleep` is true. Whether something may be missing on it says `was_writing` |

**Show what the file says, never what a reply said.** The file comes before the reply, so after a lost reply it tells how things are.

**An older end is not the answer.** A reader that stays plugged in keeps its last entry in `ejected`, `done` too. Remember its `eject` number before asking: only a higher one can be the end of what was asked. With no `closing` and no higher number, say that it is not known how it ended.

**`done` holds until a volume of the disk is opened again.** The entry stays, and `disks` has the volume as `opening` or `open`: then the disk is not to be taken out.

**`safe` is over when its number is.** `taking_out.since` is new each time the word changes. So a sentence, a notice or a picture that was made for one number is taken away when the file has another. Read the file again when the sentence is drawn, not only when it changes. An absent `taking_out`, a word that you do not know, a file that is not there and a reading with a lower `since` are all "not known".

**No file means "not known",** not "no disks".

## Three numbers

| | New when | Used for |
| --- | --- | --- |
| `attachment` | a disk is plugged in, or a card is put in a reader | `Eject`. The same disk put back is another one |
| `opening` | a volume is opened | whether what you hold is still good: caches, open folders |
| `number` | another disk or volume with the same name comes | showing the two apart. Never to find something by |

A label, a serial number and a file system's own number are only for showing. Two disks can have the same ones.

## Holding a volume's folder

Open the folder in these steps, and work from the open folder, never from its path again:

1. Read the file: the volume is `open` with this `opening`.
2. Open the folder, and check that it is the root of a mount.
3. Read the file afresh: still this `opening`, `open` or `closing`.

If the disk goes, what you hold gives errors. It never leads to another disk.

The folder's name is new at each opening. So a path that was kept, or a file that was handed to an app, never leads to the next disk.

## Files handed to an app

One file goes through the document portal, as from anywhere else. An app gets no whole volume.

- The app loses the file when the volume is closed, and has to be given it again after the next opening.
- An app that has the file open keeps the volume busy. The document portal is then the one that holds it, so ask the portal which app it is.
- When the app has let go, the portal still holds the file. `rouge-portal` sees to that at `closing`; nobody else need do anything.

## A volume that nobody uses

A volume can be closed when nobody uses it, so that its disk is `safe` without an eject. It is opened again at its next use, in half a second or less with most sticks (measured in a virtual machine: 0.35 to 0.8 s).

**It is not to be used yet.** It waits until everything that reads a document by its name again holds it open: `rouge-portal` for the apps that were given a file, and Preview.

- Say `rests: true` in `Open` only if you follow `rest` in the file. One caller that does not say it keeps the volume open for all.
- `rest: soon` is on the volume for about a second. Close the folder that you only show. Keep what the person works with: a document, a copy.
- `rest` is gone and the volume is `open`: something held it. Take the folder up again; `opening` and `folder` are the same.
- `rest: closed`: show the volume as before, and `Open` it when the person uses it. Do not open it only to show it, or it never rests.
- `taking_out` alone says whether the disk can be taken out. With `rest: closed` it can be `not_known`.
- A program that has a document open and no handle on it loses it. So hold a handle for as long as the document is open (`O_PATH` is enough).

`MayRest` is for the desktop alone: `rouge-portal` calls it. Without it nothing rests.

## Several people at one disk

If the file has `shared_open` in `can`, two or more people can have a disk open. An older service has no `can`: there, a disk with `used_by` is somebody else's, and `Open` and `Eject` are refused with `in_use`.

- **Each person has an opening of their own.** `volumes` says how things are for the reader of the file: what is `open` for Ann can be `closed` for Bob, who can open it.
- **`also_open_for` names the others,** in the order in which they came, never the reader. `used_by` is the first of them.
- **An eject is for everybody.** Whoever is at the screen can ask for it. What somebody holds stays open, for that person alone, and the end is `busy`.
- **A disk can be busy though every volume is closed for the reader.** Go by `end` and `held_by`, not by the states.
- **Say it once when somebody else has ejected the disk.** The end is in `ejected` with a new `eject` and `asked_by_other`, for everybody who had something open, also if nothing of theirs held it. Their volume is `closed`, or the disk is not listed any more. It is no fault, and nothing was lost by it.
- **`closing` is there for an eject,** and when the last of them signs out. When one of several signs out, their name goes from `also_open_for`, and that is all.
- **Not every volume can be shared.** FAT, exFAT, NTFS, ext2 to ext4 and Btrfs can. A disc and any other kind cannot: while somebody else has it open, `Open` ends `NotOpened`, and `also_open_for` says who. Say that it can be opened here once they have ejected it.
- **Whose the files are.** On FAT, exFAT and NTFS, everything in a person's own folder is that person's, whoever saved it. On ext4 and Btrfs, the disk itself says whose a file is, so one person may not be able to change what another one saved.
- **`rest` is each person's own.** With `rest: closed`, the disk can be `not_safe`, because somebody else has it open.

## What a person sees change

- **A disk is in the file once what is on it is known.** That takes a moment after it was put in. A disc is there when its drive has read it, which can take longer. So `not_readable` can be said as soon as it is there: no screen has to wait first, to see whether it stays so. The one exception is a disk whose partitions take longer than five seconds to be found.
- **An eject has no limit in time.** Everything is written out first, which can take minutes on a slow stick. `closing.written` goes up meanwhile. How much is left is not known, so there is no percentage.
- **A write is never cut off.** An eject during a copy ends `busy`. Volumes that nobody held are closed then. The others stay open, with the same `opening` and folder as before.
- **`done` with `power: on`** is just as good: the reader or drive stays on, and the card or disk can be taken out.
- **A disk that nobody has opened is `safe`,** from the moment it is listed. The system reads what is on it and writes nothing (tried with FAT, exFAT, NTFS, ext4, Btrfs, XFS, swap and an encrypted disk, one minute each). So a person who only charges something, or changes their mind, need not eject.
- **`safe` is taken back first.** Before any volume of the disk is opened, for whomever, every file says `not_safe`. It says so for a volume that is open only to be read, too. `not_safe` does not mean that something is being written.
- **`not_known` is not `safe`.** No volume is open here, but an eject has failed, or an opening that failed can have been open for a moment. (One that surely opened nothing leaves the word as it was.) An environment that has mounted the volume a second time makes the eject fail too, for as long as it has it. It stays so for whoever signs in later, and when the service starts again. Opening a volume and ejecting the disk can settle it.
- **`failed` stays.** When the disk could not write something, each further eject of it ends `failed` too, until a volume of it is opened again. It ends so too when the service cannot know whether everything was written. The disk stays on. Say that not everything may be on it; the person can still take it out.
- **A disk that went without a `done`** is in `vanished`. With `was_writing` `yes` or `not_known`, something may be missing on it. With `no`, nothing is. Do not go by `was_open` for that: after an eject that ended `failed`, nothing is open any more, and it still is `not_known`, however much later the disk is taken out.
- **`failed` with `after_sleep`** is the milder one: the computer slept while the disk was open, and the disk has counted an error since. A good disk can do that for a sleep alone, with nothing lost, but the two cannot be told apart. Say that it is not known whether everything was written, and offer to open the disk and eject it again. If nothing else is wrong, that ends `done`.
- **A copy is finished** when its data has been written out (`fsync`), not when the last piece was handed over.
- **A copy to a slow stick goes as fast as the stick.** No more than 16 MiB wait in memory for one disk, so the progress of a copy is true but for those, and the `fsync` and the eject after it are short. Two are left out: a USB disk with 10 Gb/s and more, which is fast enough without, and Btrfs, for which the kernel counts apart. There a copy can still seem to end early, so do not leave out the `fsync`.
- **A disk is nobody's own.** Somebody else at the computer can open it too, and sees who else has it open.
- **The disk of a Windows computer can be `hibernated`.** With `read_only: hibernated`, a Windows on that disk is asleep, and changes made here would be lost when it wakes, maybe with more. That is so after its "Hibernate", and after its "Shut down" too unless Fast Startup is off. Files can be opened and copied from it. Say what ends it: start that Windows and choose Restart, or shut it down with the Shift key held.
- **On NTFS, some older files can only be read by the next person.** What one person saves, the next one can change. But a file or folder saved by an image from before this rule (T2459), or on another Linux, can carry the number of its owner. Somebody else can open, copy and rename it, and not change it or put anything into it. The copy is theirs. Say so, and offer to save a copy.
- **On NTFS, a name with a colon is refused.** Other names that Windows does not allow, such as `what?.txt`, are saved as they are.
- **After a sign-out** that person's volumes are closed by the service. The sign-out does not wait for that, so the next person may find the disk `closing`.
- **After a sleep** it depends on the port. Where it kept its power, the disk is the same one and stays open. Where it lost it, an open disk is gone and comes back as a new attachment, and `vanished` says `during_sleep`. Seen so far: the first on one real computer, with a virtual USB drive (`s2idle`); the second in a virtual machine. Not tried: a laptop, or a real stick on a port that loses its power.
- **When the service starts again,** `ejected` and `vanished` begin empty, and an open volume gets another `opening`. If the one before it ended in the middle of an opening or an eject, or after an eject that has not ended `done`, the next eject of that disk can say `failed` once though nothing is missing: one `failed` too many is better than one too few.

## What is not there

- No formatting, no unlocking of an encrypted disk, no repair.
- No program can be started from an external disk (`noexec`).
- A disk in a Thunderbolt or USB4 case is not listed: the disk service under ours counts it as inside the computer. One line in the udev rule would change that. It is left out until there is such a device to try it on.
- An SD card in the computer's own reader has no count of errors in the kernel. `done` rests on the flush alone there. When a flush fails, the kernel says it once: the card counts as "not known" from then on, and its ejects end `failed` until a volume is opened anew.
- A card in some USB readers looks like a stick. An eject then switches its reader off, and the reader has to be plugged in again.
- Not tried with real devices yet: card readers, optical drives, a stick on a port that loses its power in sleep, a disk that Windows has written. NTFS, ext4 and Btrfs were opened in a virtual machine only.
- **A share is never in the disks' `state.json`.** A folder on a server has a file of its own (T104). The desktop's portal looks at the volumes named here on the thread that serves everybody, which is right for a disk and would hold up every app for a server that does not answer (seen, T2381).

## Who may do what

Only root and `rouge-disks` may speak to udisks, the disk service under ours. Each rule is a small file, and G29 (`os/tests/integrity.py`) tries the image with it and without it.

| File in `os/files/disks-rights/` | Without it |
| --- | --- |
| `rouge-disks.conf` (bus) | every program reads the labels and folders of everybody's disks |
| `60-rouge-disks.rules` (polkit) | the service may open nothing |
| `mount_options.conf` | a request may ask for a volume from which programs run; on NTFS, names with other letters are read wrong, and the next person cannot change what somebody has saved |
| `59-rouge-disks.rules` (udev) | an eject of a hard disk in a USB case, one without partitions, can end `failed` with nothing lost: udev asks the disk inside for its name at each event |
| `75-rouge-disks.rules` (udev) | the service cannot read a disk, a folder's name comes back, after a sleep the kernel can take another disk for the same one, and a copy to a slow stick seems to have ended long before it is there |

The service checks who calls: a person's own program outside a sandbox, and for most calls the person at the screen. It asks udisks for nothing but opening, closing and switching off, and does not take its word for the last two: before `done`, it opens the disk for itself alone, has it written out, and compares the disk's own count of errors.

A volume is opened by the kernel alone. The image is not built with a program that would do it in the kernel's place, such as ntfs-3g (`os/elements/rouge/disks-rights.bst`): it could still write after the volume is closed.

## The framework's client against the service

The framework's client (`@rouge-kit/system/disks`) has a trial of its own, [disksTrial.mjs](../../kit/packages/system/test/disksTrial.mjs): it finds a stick, opens it and writes to it, is refused an eject while it holds a file, lets go, and ejects. It is run by hand, because it needs two files that are not in the repository. On a Mac, with `os/tools/mac-vm` ([mac-vm.md](mac-vm.md)):

1. **The trial in one file.** Bundle it with esbuild and the settings of `kit/packages/cli/node/build.mjs` (for Node, as a module, with the `require` line of its banner).
2. **The framework's native module**, `kit_node_host.node`, of about the same commit as the client: `gh run download RUN -n kit-bin-ARM64`, from a green run of the workflow `kit`.
3. **The machine.** `mac-vm make RUN_ID` and `mac-vm start`. Put both files, `os/tests/external-disks-guest.py` and `os/tests/guest_lib.py` into `/run/g29`, readable for everybody. `python3 -I /run/g29/external-disks-guest.py setup` makes two people and signs them in, `ann` at the screen.
4. **The stick**, and no other external disk. A raw file with one partition, plugged in over the machine's `qmp.sock`: `blockdev-add` with a `node-name`, then `device_add` with `driver=usb-storage`, `bus=usb-bus.0`, that `drive`, a `serial` and `removable=true`. `external-disks-guest.py make SERIAL exfat:TRIAL` puts a file system on it. Then pull it out (`device_del`, `blockdev-del`) and plug it in again, as a person would.
5. **The trial**, as `ann`, in a unit of that person's service manager, as an app is (root becomes that person as `as_user` in `external-disks-guest.py` does):
   `systemd-run --user --wait --pipe --collect -E KIT_ADDON=/run/g29/kit_node_host.node /usr/bin/node /run/g29/disks-trial.mjs`

It prints `PASS` for `state`, `open`, `busy` and `done`. The service's journal has one line for it, `not ejected: Busy`, which is the refusal that the trial asks for.

Last run on 2026-12-28 (UTC), with the image of run 52221675647 (aarch64), the client of daccc5323 and the module of run 52211272587: all four passed, on a stick with FAT and on one with exFAT. The file that the trial had written was on the exFAT stick afterwards. Not tried: a real stick, and x86_64.
