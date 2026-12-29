# rouge-metadata-room

Gives the metadata of the computer's btrfs partition its room, once, so that
the partition's own bookkeeping always has that room, whatever the files take.
The requirement and how much: spec 26 section 10, "The metadata's room".

    rouge-metadata-room <mount point> [<seconds>]

It takes any mount of the partition. It reads how much of the metadata is held,
makes what is missing, says one line and ends. With the room there it writes
nothing. Given seconds, it ends with 0 also when there is too little free space
or the seconds are over; a later start goes on. The seconds bound the making:
deleting the filler comes after them, and a unit's own time limit is the outer
one.

If a run with a limit gets nowhere (it holds no more than it found, and either
its time ran out or it wrote filler and then had no room for another chunk), it
leaves `metadata-room/slow`: the version of the system (`VERSION_ID` of the
boot image), held and wanted in bytes, and for want of room the free space too.
It is written before the filler goes, and not by a run that had a cut run's
filler to delete. A later limited run that finds the same ends at once ("not
tried again at a start of this version"). It tries again when the system's
version is another one, when held or wanted differ and, after want of room, once
one more chunk, twice, is free. A run with no limit always tries and removes
the file.

A run with no limit ends with 3 when the room is not all there, so that a disk
being built fails and the installer says it.

The reserve is a soft limit: it is looked at before each piece of filler, but
other programs write too, and may take free space below it meanwhile.

## How

- A metadata chunk is handed back by btrfs only when nothing in it is used,
  and data never goes into one.
- So each chunk of the room holds an **anchor**: an empty read-only
  subvolume, whose tree is one block that is never written again. It is made,
  and its block's place read at once: in a chunk not yet held, it is made
  read-only, committed and read again, and only then counts; else it is
  deleted.
- To get a chunk, a **filler** of small files (16 kB each, kept inside the
  metadata) is written, then deleted. It is written only while a chunk may be
  taken: while two copies of one are unallocated and the free space after it
  stays above the account service's reserve.

In the partition's top level, root's alone:

    metadata-room/        0700
    metadata-room/1 ...   the anchors
    metadata-room/fill/   the filler, only while a run lasts
    metadata-room/slow    only after a limited run that got nowhere

A run that is cut leaves filler, and perhaps an anchor that is not finished:
the next run deletes both first. Anchors already good stay.

When the given mount is of a subvolume, the program mounts the top level for
itself, in a mount namespace of its own, gone when it ends.

It is run by `rouge-metadata-room.service` at each start and by `rouge-install`
on a new partition. Never run a balance on such a partition, or `resize` it to
a smaller size: both move trees, the anchors' too. (Should it happen, the next
run finds anchors sharing a chunk, deletes the extra ones and makes the room
again, if there is free space.) Nor turn on the kernel's
own taking back of metadata chunks
(`/sys/fs/btrfs/<id>/allocation/metadata/`: `bg_reclaim_threshold`,
`dynamic_reclaim`, `periodic_reclaim`), which SV15 checks are off.

## Tests

    cargo test                                                   # the decisions, with a fake partition
    sudo -E cargo test --test root -- --ignored --test-threads=1 # real btrfs on loop devices

On the image: SV15 (`os/tests/service-guest.py`).

It depends on `libc` only. GPL-3.0-only (`LICENSE`).
