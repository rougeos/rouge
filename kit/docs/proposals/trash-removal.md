# Removing items from the Trash for good (T2889)

For Delete Immediately and Empty Trash in Files. It deletes a person's files with no way back.
Linux only.

**The item never moves.** It is removed where it is, in `files`, and its record stays in `info`
until nothing of the item is left. Moving it aside first would hide it from other programs, but
then it has to be brought back, with its record and its permissions, after every stop and crash,
while other programs write in `info`. Two outside readings found that this went wrong in many ways.

## The call

One call removes one confirmed item: the open Trash folder, the item's name in `files`, its
identity, and the identity of its record in `info` if it has one. Both are what `identifyEntries`
gave when the question was asked. Empty Trash is a loop over the items that were in the question.
The same call, asked again with fresh identities, removes what an earlier one left. A confirmation
is good for the item's own identity, whatever happened to the folder. Open the Trash folder afresh
for each call.

## Steps

Each step, and what a crash just after it leaves. There is nothing to run at the next start.

| Step | A crash after it leaves |
| --- | --- |
| 1. Open `files` and `info` below the Trash folder, following no link and crossing no mount. Each is the person's own. | All as it was. |
| 2. Open the item and the record, and compare their identities with the confirmed ones. A difference: nothing is changed. Both stay held open. A lock of our own is taken on the record, and both are compared again: a second removal of the item waits for the first, and its Stop still stops it. | All as it was. |
| 3. A folder: take the start from the volume's clock, the change time it gives `files` now, by setting that folder's own permissions again. | All as it was. |
| 4. A folder: list the whole tree, each entry with its identity and change time. What has a change time at or after the start is not listed. A folder that the person may not write to, read or enter gets the owner's permission bits for that, through a descriptor whose identity was compared. | The item whole. Such folders may have the owner's extra bits. |
| 5. Before the first removal, look at the record once more: identity, size and change time as confirmed, or nothing is removed. A folder with a record: write `X-Rouge-Partial=true` through the held record, and sync it; a mark that is there is synced. Where that cannot be done, go on without it. | The whole item, with the mark if it was written. |
| 6. Remove what is listed, deepest first. Before each entry, walk to its folder from `files`, one name at a time, comparing the identity of every folder on the way, the item included. Then compare the entry's identity, and last its change time. | Part of the item, in `files`, with its record, and the mark if step 5 could write it. |
| 7. Something is left: give the folders their permissions back through descriptors. Nothing at all was removed: cut off the mark that this call wrote, only if the record is as that write left it and ends in it. | As after step 6. |
| 8. Nothing is left: sync `files`. Then remove the record, only if the name is still free in `files` and the record is as confirmed, or as our mark left it. Else it stays. | Before: a record without an item, which other programs ignore. It keeps its name taken. After: done. |

Stop is looked at before each entry. An item that is not a folder is steps 1 and 2, the look at
the record, one comparison, one `unlinkat` and step 8.

**Permissions.** Only the owner's own bits are added, never the group's or others'. A crash can
leave nothing else behind that was not there before, but those bits and the mark.

**What is synced:** the mark, before the first entry goes, and `files` before the record goes, so
that a power cut does not bring the item back without its record. A power cut may bring back
entries that were removed, and leave the owner's extra bits. The order of the removals inside a
folder is not promised.

## The mark, and what its absence means

The mark is the line with the value `true`. It says: **something in it may be gone: a removal of it began and did not end.** It never
stands in the way of the removal. People empty the Trash because the disk is full, and then a folder
must go. It is written **where the record can be written**: there is none, or it is not writable, or
it cannot be read, it has another hard link (then it is never written into), or there is no room for a
few more bytes:
the removal goes on without it.

- Every answer that leaves part of a folder behind says in `isMarked` whether the record says so.
- `readTrashRecord`'s `isPartial` true: something in it may be gone: a removal of it began and did
  not end. A crash between saving the mark and the first removal leaves a whole folder with it.
- `isPartial` false means nothing: after a restart nobody can tell a whole folder from a partly
  removed one whose mark could not be written.
- What is sure comes only from the answer: `removed` above 0 with `partial` or `stopped`.

## What it promises

- Only the confirmed item, by identity. A replacement under the same name, seen at any comparison,
  stays.
- In a folder: only what the listing found with a change time before the start. What is added,
  written or renamed afterwards stays, with the folders that lead to it. A change time later than
  the volume's clock says now, by more than a second, is from a clock that was once ahead: the
  entry was there before, and goes.
- No link is followed, nothing on another mount is removed, no file of the item is opened for
  writing, so other hard links of a file keep their content.
- Every item stays in `files` under its name, with its record, until the last of it is gone. This
  call never shows it with another item's origin or date.
- A record is written into only if it has no other hard link. It is removed only if the name in
  `info` is the held record.
- An answer of `removed` means the item is gone for the person, from this Trash folder. It does not
  mean that its data has left the disk: a snapshot keeps it, and after a change to the account's home
  that could not be confirmed, an old copy can stay inside the encrypted volume, readable by the
  system's administrator only, until the next sign-in. Nor is `removed` a promise across a power cut.

## What it cannot promise

- **The last moment.** Linux has no call that removes by an open item, only by folder and name.
  Another program that puts something under the very name, or writes to the file, between the
  comparison and the removal, loses it. The same if it moves a folder on the way away in that
  moment, and, for the record, if it renames a file over the record's name. Programs that follow
  the Trash specification never take a name whose record exists.
  The moment is small but real: a change of the folder that is under way at the comparison is waited
  for by the removal, which then removes what it brought. In a check that renames another file over
  the item's name at random times, up to one replacement in ten was lost this way.
- **A folder above moved while open.** If `files`, or a folder on the way to an entry, is moved
  elsewhere after it was opened, what was listed in it is still removed there.
- **Permissions changed by somebody else meanwhile.** A folder that got the owner's bits and stays gets the
  permissions back that it had when it was listed: a change made to them in between is undone. One that is moved
  away in between keeps the owner's bits.
- **A record linked at the last moment.** A hard link made to the record between the look at it and
  the write gets the mark too.
- **`info` that does not tell capitals apart** beside a `files` that does could give two items one
  record.
- **Another program that holds an advisory lock on a record** keeps the removal of that item waiting
  until it is stopped.
- **Writes through a mapping.** A program that has a file mapped, and has written to a page before,
  can write to it again without the change time moving. The file then goes with what it wrote.
- **A folder moved out and back** after the start has no trace that can be told from the removal's
  own changes to that folder. Its files are compared one by one; the folder and what did not change
  in it go.
- **Another program's "Put Back" during the removal** can take a folder that is half removed out of
  the Trash. The removal stops finding it, and the mark goes with the record that program removes.
- A folder's content was never confirmed piece by piece: what was put into it between the question
  and the start is removed with it.
- A file with several hard links is compared by size and modification time only: by change time,
  removing our own other name of it would keep it.
- A computer clock set back before the start of a removal, or during it, can make a new entry look
  old. One set back while the list is made does not make it look like one from a clock that was
  ahead.
- A file that is the item itself, written within the same clock step as it was compared, goes.
- An entry changed within the same clock step as the start is kept; asking again removes it.
- The listing is refused when it would hold more than 2,000,000 entries, the item counted; reading
  one folder's names stops there too. What could not be listed is not counted.
- File identities exist only on file systems that give them; elsewhere nothing is removed.

## What Files does

While an item is being removed, Files turns **Open** and **Put Back** off for it, in all its
windows, Undo included. That closes the "Put Back" case for Files itself, not for other programs.
It starts nothing again by itself after a restart.
