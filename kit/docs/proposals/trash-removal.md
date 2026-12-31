# Removing items from the Trash for good (T2889)

For Delete Immediately and Empty Trash in Files. It deletes a person's files with no way back.
Form agreed between Kit and Apps. Linux only.

## The call

One call removes one confirmed item. Empty Trash is a loop over the items that were in the
question; the Trash is not read again, so the set cannot grow.

Given: the open Trash folder, the item's name in `files`, its identity, and the identity of its
record in `info` if it has one. Both identities are what `identifyEntries` gave when the question
was asked. There is no way to name a path, or anything outside the Trash.

## Steps

1. Open `files`, `info` and `removing` from the Trash folder, without following a link. Each must
   be the person's own, on the Trash's volume. `removing` is ours, beside the other two.
2. Compare the item and its record with the confirmed identities. A difference: nothing is touched.
3. Move the item with one rename that never replaces, to `removing/<its name>`.
4. Compare its identity again there. If it is not the confirmed one, move it back.
5. A folder: list the whole tree once, with each entry's identity and change time.
6. Remove only what is on the list, deepest first. Before each entry its folder is opened anew
   from `removing`, without leaving it or crossing a mount, and name, identity and change time are
   compared.
7. All gone: remove the record. Anything left: move the item back to `files/<its name>`, where the
   record still names it.

## What Files sees

After every end but a crash, what survives is in `files` again, with its record. If the name was
taken meanwhile, item and record get the next free name, and the answer says it.

After a crash the item is in `removing/<name>`, and its record is still in `info/<name>.trashinfo`.
Where that record names another item by then, the recovered one takes the next free name, without
it, so that it never shows another item's origin and date.
At its next start Files calls `recoverTrashRemovals`, which moves it back to `files`. **Recovery
removes nothing.** The person can then ask again.

A folder's record gets the line `X-Rouge-Partial=true` before the first thing in it is removed, so
that a folder that is half gone says so, also after a crash. `readTrashRecord` gives `isPartial`.

## What it promises

- Only the confirmed item, by identity. A replacement under the same name stays.
- In a folder: only what was in it when its removal started. "Started" is the rename in step 3.
  What a program that has the folder open adds, writes to or moves in after that stays, with the
  folders that lead to it. An entry's change time tells: the rename of step 3 gives the time to
  compare with, from the volume's own clock. A change time later than that clock says now is no
  such time: it was given by a clock that was ahead once, so the entry was there before, and it goes
  like the rest. Without this such files could not be removed until their time had come.
- No link is followed. Nothing on another mount is removed. A file is never opened or truncated, so
  other hard links of it keep their content.
- The record goes only when nothing of the item is left.
- An answer of `removed` means the item is gone.

## What it cannot promise

- **The last moment.** Linux has no call that removes by an open item, only by folder and name. A
  program of the same person that puts something else under that very name, or writes to the file,
  between the check and the removal, loses it. The same if it moves the folder away between the
  opening and the removal. Both are a few system calls long.
- A folder's content was never confirmed piece by piece: what was put into it between the question
  and the start is removed with it.
- A file with several hard links is compared by size and modification time, since removing one
  link changes the change time of the others. A program that keeps both goes unnoticed.
- A computer clock set back during a removal can make a new entry look old: one that is stamped
  before the start, or one that was stamped before the clock went back and now stands more than a
  second ahead of it.
- An entry changed within the same clock step as the start (some milliseconds) is kept, also if it
  was there before. The answer is then `partial`; asking again removes it.
- An item without a record that was half removed has nowhere to say so after a crash. The recovery
  names it.
- A folder of more than 2,000,000 entries is refused, untouched: the list is kept in memory.
- A power cut can bring back entries that were just removed.

## Read-only folders, progress, stop

A folder that the person may not write to or read is made so for the removal, and gets its
permissions back if it stays. Progress is the number of entries removed of the number listed. Stop
is looked at before each entry; what is left goes back to `files`.
