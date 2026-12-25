# rouge-metadata-room

Gives the metadata of the computer's btrfs partition its room, once, so that
the partition's own bookkeeping always has that room, whatever the files take.
The requirement and how much: spec 26 section 10, "The metadata's room".

    rouge-metadata-room <mount point>

It takes any mount of the partition. It reads how much of the metadata is held,
makes what is missing, says one line and ends. It ends with 0 also when there
is too little free space: the next start looks again. With the room there it
writes nothing.

## How

- A metadata chunk is handed back by btrfs only when nothing in it is used,
  and data never goes into one.
- So each chunk of the room holds an **anchor**: a read-only subvolume with
  three tiny files, whose tree is one block that is never written again. Its
  files are fsynced and it is made read-only and committed **before** its
  block's place is read; earlier, the tree may still move.
- To get a chunk, a **filler** of small files (16 kB each, kept inside the
  metadata) is written; after each piece an anchor is tried, kept if its block
  lies in a chunk not yet held, else deleted. Then the filler is deleted.
- A chunk is taken only while two copies of it are unallocated and the free
  space after it stays above the account service's reserve.

In the partition's top level, root's alone:

    metadata-room/        0700
    metadata-room/1 ...   the anchors
    metadata-room/fill/   the filler, only while a run lasts

A run that is cut leaves filler, and perhaps an anchor that is not finished:
the next run deletes both first. Anchors already good stay.

When the given mount is of a subvolume, the program mounts the top level for
itself, in a mount namespace of its own, gone when it ends.

It is run by `rouge-metadata-room.service` at each start and by `rouge-install`
on a new partition. Never run a balance on such a partition: it moves every
tree, the anchors' too.

## Tests

    cargo test                                                   # the decisions, with a fake partition
    sudo -E cargo test --test root -- --ignored --test-threads=1 # real btrfs on loop devices

On the image: SV15 (`os/tests/service-guest.py`).

It depends on `libc` only. MIT (`LICENSE`).
