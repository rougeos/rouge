# Removing items from the Trash for good (T2889)

For Delete Immediately and Empty Trash in Files. It deletes a person's files with no way back.
Linux only.

**State: a new design, for review. The code on the branch still has the earlier form, which two
outside readings found unsafe. It must not land.**

## The change of form

The earlier form moved an item aside, to `removing/`, and moved what was left back. Most of its
faults came from those two moves: nothing on the disk tied the item to its record, its first name
and its permissions, and other programs write in `info` all the while.

**Now the item never moves.** It is removed where it is, in `files`. Its record stays where it is
until nothing of the item is left. So there is no name to take back, no record to carry, nothing to
recover at the next start, and a crash leaves an item that the Trash still shows.

## The call

One call removes one confirmed item: the open Trash folder, the item's name in `files`, its
identity, and the identity of its record in `info` if it has one. Both are what `identifyEntries`
gave when the question was asked. Empty Trash is a loop over the items that were in the question.

## Steps

Each step, and what a crash just after it leaves. There is nothing to run at the next start.

| Step | A crash after it leaves |
| --- | --- |
| 1. Open `files` and `info` below the Trash folder, following no link and crossing no mount. Each is the person's own. | All as it was. |
| 2. Open the item and the record, and compare their identities with the confirmed ones. A difference: nothing is changed. Both stay held open. | All as it was. |
| 3. Take the start from the volume's clock: the change time it gives `files` now, by setting that folder's own permissions again. | All as it was. |
| 4. A folder that the person may not write to or read is made so, through the held descriptor of step 2. | The item as it was, with the wider permissions. Nothing notes the old ones. |
| 5. A folder: list the whole tree, each entry with its identity and change time. What has a change time at or after the start is not listed. Folders inside are made writable as in step 4, each after its identity is compared. | The same, also for folders inside. |
| 6. A folder with a record: write `X-Rouge-Partial=true` through the held record, and sync it. If that is not possible, stop: nothing is removed. | The whole folder, marked as partly gone. It says too much, never too little. |
| 7. Remove what is listed, deepest first. Before each entry, walk to its folder from `files`, one name at a time, comparing the identity of every folder on the way, the item included. Then compare the entry's identity, and last its change time. | Part of the folder, in `files`, with its record, marked. |
| 8. Something is left: give the folders their permissions back through descriptors. Nothing at all was removed: cut the mark off the record again. | As after step 7. |
| 9. Nothing is left: remove the record, if the name in `info` is still the held one. | Before: a record without an item, which other programs ignore. It keeps its name taken. After: done. |

Stop is looked at before each entry. An item that is not a folder is steps 1 to 3, one comparison,
one `unlinkat` and step 9.

**What is synced:** the mark, before the first entry goes. **A power cut** may bring back entries
that were removed, and leave wider permissions. That the mark reaches the disk before any removal
does is what `fdatasync` gives; the order of the later removals among themselves is not promised.

## What it promises

- Only the confirmed item, by identity. A replacement under the same name, seen at any comparison,
  stays.
- In a folder: only what the listing found with a change time before the start. What is added,
  written or renamed afterwards stays, with the folders that lead to it. A change time later than
  the volume's clock says now, by more than a second, is from a clock that was once ahead: the
  entry was there before, and goes.
- No link is followed, nothing on another mount is removed, no file of the item is opened for
  writing, so other hard links of a file keep their content.
- Every item stays in `files` under its name, with its record, until the last of it is gone. It is
  never shown with another item's origin or date because of this call.
- A record is written into only if it has no other hard link. It is removed only if the name in
  `info` is the held record.
- A folder with a record is not half gone without its record saying so. `readTrashRecord` finds
  the mark wherever in the file it stands.
- An answer of `removed` means the item is gone.

## What it cannot promise

- **The last moment.** Linux has no call that removes by an open item, only by folder and name.
  Another program that puts something under the very name, or writes to the file, between the
  comparison and the removal, loses it. The same if it moves a folder on the way away in that
  moment, and, for the record, if it renames a file over the record's name. Programs that follow
  the Trash specification never take a name whose record exists.
- **Writes through a mapping.** A program that has a file mapped, and has written to a page before,
  can write to it again without the change time moving. The file then goes with what it wrote.
- **A folder moved out and back** after the start has no trace that can be told from the removal's
  own changes to that folder. Its files are compared one by one; the folder and what did not change
  in it go.
- **Another program's "Put Back" during the removal** can take a folder that is half removed out of
  the Trash. The removal stops finding it. Its mark goes with the record that program removes.
  The earlier form hid the item from this.
- A folder's content was never confirmed piece by piece: what was put into it between the question
  and the start is removed with it.
- A file with several hard links is compared by size and modification time.
- A computer clock set back during a removal can make a new entry look old.
- An entry changed within the same clock step as the start is kept; asking again removes it.
- A folder without a record has nowhere to say that it is partly gone.
- **A full disk.** The mark is a few bytes at the end of a small file, which ext4 is expected to
  take without new room; btrfs may refuse it. Then a folder with a record is not removed until
  there is room. Single files still go. (To be checked on a full volume.)
- The listing is refused when it would hold more than 2,000,000 entries, the item counted; reading
  one folder's names stops there too. What could not be listed is not counted.
- File identities exist only on file systems that give them; elsewhere nothing is removed.

## What Files sees

The answers are as before. `name` is always the item's own. There is no `recoverTrashRemovals`
any more, and nothing to call at start. A folder that was left partly has `isPartial`.
Stop cannot be swallowed by another listener of the same signal.

## The other form, if the item must be out of other programs' reach

Move aside as before, with this to make it safe. Each removal has one hold in `removing`, a hard
link of the record (for an item without one, an empty file), named
`<id>.record.<permissions>.<item identity>`; the item moves to `removing/<id>.item.<its name>`.
No folder and no note is made, so little new room is needed. An item goes back only to a name where
`files/<name>` is absent and `info/<name>.trashinfo` is absent or is the hold; the name in `info`
is taken first, by linking the hold there, and every error but "not found" means taken. Names in
`info` are removed only if they are the hold. After a crash, recovery finds the item or its hold,
moves the item back by the same rule, removes the hold's other names in `info`, restores the
permissions, and reports what it could not bring back.

It keeps one thing the first form gives up (Put Back by another program during a removal, and a
swap of a single file in the last moment). It costs about eight steps with a crash state each, a
recovery, and the call Apps would still have to make at start.
