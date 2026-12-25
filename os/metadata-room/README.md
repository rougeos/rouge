# rouge-metadata-room

Gives the metadata of the computer's btrfs partition its room, once, so that
the partition's own bookkeeping always has that room, whatever the files take.
The requirement and how much: spec 26 section 10, "The metadata's room".

    rouge-metadata-room <mount point> [<seconds>]

It takes any mount of the partition. It reads how much of the metadata is held,
makes what is missing, says one line and ends. It ends with 0 also when there
is too little free space, or when the seconds it was given are over: the next
start goes on. With the room there it writes nothing.

If a run with a limit ends out of time with nothing more held than it found, it
leaves `metadata-room/slow` ("held wanted", in bytes; written before its filler
goes, and not by a run that had a cut run's filler to delete), and a later limited run
that finds the same two numbers ends at once: "not tried again at a start". A
run with no limit always tries and removes the file, as does a run whose
numbers differ.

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
a smaller size: both move trees, the anchors' too. Nor turn on the kernel's
own taking back of metadata chunks
(`/sys/fs/btrfs/<id>/allocation/metadata/`: `bg_reclaim_threshold`,
`dynamic_reclaim`, `periodic_reclaim`), which SV15 checks are off.

## Tests

    cargo test                                                   # the decisions, with a fake partition
    sudo -E cargo test --test root -- --ignored --test-threads=1 # real btrfs on loop devices

On the image: SV15 (`os/tests/service-guest.py`).

It depends on `libc` only. MIT (`LICENSE`).
