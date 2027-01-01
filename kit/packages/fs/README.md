# @rouge-kit/fs

What Node's own calls cannot do safely with a person's files. Thirteen today: renaming an item without
ever replacing another ([D505](../../../decisions/D505-rename-without-overwriting.md)), moving or
copying one to another folder in the same way, making a folder and having it open, giving it what another folder has beside its content, opening a folder
below an open one without leaving it, moving an item to the Trash and back, removing one from it for good, opening one only if it
is a regular file, knowing later whether an item is still the same one, holding items through an
action and letting go of a volume's, and telling which links lead to a folder inside the person's
home. Everything else an app does with files is `node:fs`. It runs in the app, with the app's own
permissions; there is no service behind it.

## `renameWithoutReplacing(directory, from, to)`

Node's `rename` replaces what already has the new name, and looking first leaves time for another
program to create it. This one renames an entry of an open directory only if the new name is free,
in one call of the system's.

```ts
// src/useRename.ts
import { constants } from "node:fs";
import { open } from "node:fs/promises";
import { renameWithoutReplacing, type RenameResult } from "@rouge-kit/fs";
import { controller } from "@rouge-kit/react";

export interface RenameController {
  readonly rename: (from: string, to: string) => Promise<RenameResult>;
}

export const useRename = controller(function useRename(folder: string): RenameController {
  const rename = async (from: string, to: string) => {
    const directory = await open(folder, constants.O_DIRECTORY | constants.O_RDONLY);
    try {
      return await renameWithoutReplacing(directory, from, to);
    } finally {
      await directory.close();
    }
  };
  return { rename };
});
```

- **`directory`** is a directory the app opened: a `FileHandle`, the folder that
  [`createFolder`](#createfolderdirectory-name--mode-) gave, or a descriptor. The rename
  happens in that directory even if its path has come to name another one, and the app may close it
  as soon as the call has returned its promise.
- **`from` and `to`** are names of single entries of it, never paths. A string is passed as UTF-8.
  A `Uint8Array` is passed byte for byte, for a Linux name that is not text.
- **It does not block.** The system's call runs on Node's thread pool, as `node:fs/promises` does.

The promise gives one of these. Only `renamed` changed anything (and a `failed` with `leftAs`, below):

| `kind` | |
| --- | --- |
| `renamed` | Done. |
| `exists` | An item has the new name: a file, a folder (an empty one too) or a link. Both are as they were. The same name twice gives this too, and so does a second hard link of the same file. |
| `missing` | No entry has the present name. |
| `unsupported` | This file system cannot promise a rename that does not replace: an SMB or an NFS share, for example. Nothing was changed. |
| `invalidName` | `name` (`from` or `to`) is not one entry's name: it is empty, `.` or `..`, holds a `/` or a NUL, or is a string with half of a surrogate pair. Refused before any call. With `reason: "fileSystem"` it is a name, and [this disk does not take it](#names-that-a-fat-exfat-or-ntfs-disk-does-not-take). |
| `failed` | Any other reason, as the system's `code`: `EACCES`, `EROFS`, `ENAMETOOLONG` and so on. |

- **A change of case on a FAT or exFAT disk** (`photo.jpg` to `Photo.jpg`) is done, though the disk
  takes the two for one name. It takes two renames, through `<old name>.renaming` (or `.renaming2`
  and on, if that exists). A disk pulled out between them leaves the item under that name, where it
  shows. If the second rename fails, the old name is put back; if that fails too, the answer is
  `failed` with `leftAs`, the name the item has now: tell the person. A held item stays the same
  through it.
- **On `unsupported`, tell the person.** A check followed by `node:fs`'s `rename` is what this call
  exists to avoid: it can replace a file created in between.
- **It rejects only for a mistake in the code**: an argument of another type, or a native module
  older than the package.
- No result holds a path or a word to show: the words are the component's
  ([app-structure.md](../../docs/app-structure.md#what-goes-where)).

## `moveWithoutReplacing(from, to, { item })`

The same between two open folders: `Work/Notes.txt` goes to `Archive/Notes.txt` only if `Archive`
has no `Notes.txt`, in one call of the system's. If another program creates it meanwhile, both files
stay as they are.

```ts
const result = await moveWithoutReplacing(
  { directory: work, name: "Notes.txt" },
  { directory: archive, name: "Notes.txt" },
);
```

- **`from` and `to`** are each an `Entry`: an open `directory` and the `name` of one entry of it,
  both as for the rename. The two names can differ. Both directories may be closed as soon as the
  call has returned its promise.
- **Given `item`**, the identity [`identifyEntries`](#identifyentriesdirectory-names) gave when the
  person chose the item, another one that has come under its name since is not moved: the answer is
  `otherItem`. They are compared just before the move. The system moves by name, so an item that
  takes the name in the very short time between the two is still moved.
- **It never copies and deletes.** What to offer where a move cannot be done is the app's.
- **It gives no access.** The app needs to be allowed to write to both folders, and to a folder that
  is moved. Without that the answer is `failed`, with `EACCES` or `EPERM`.
- It does not block: it runs on Node's thread pool.

Only `moved` changed anything:

| `kind` | |
| --- | --- |
| `moved` | Done. |
| `exists` | The destination has an item of that name, of any kind. Both are as they were. |
| `missing` | The source has no entry of that name. |
| `otherItem` | The item of that name is not `item`, or nothing proves that it is: leave `item` out on a volume without identities. |
| `otherVolume` | The system does not move between these two folders. |
| `intoItself` | The entry is a folder, and the destination is that folder or one inside it. |
| `unsupported`, `invalidName` | As for the rename. |
| `failed` | Any other reason, as the system's `code`. A destination folder that was itself removed is `ENOENT` here, not `missing`. |

- **On `otherVolume`, do not tell the person "another disk".** Two folders of one disk give it too,
  where each is mounted separately (as folders shared with an app in a sandbox can be) or where they
  are btrfs subvolumes.
- On Linux, `otherVolume` can come before the names are looked at: it is then the answer also when
  the entry is gone or the name is taken.
- `intoItself`, `missing` and `unsupported` are told apart by a look at the folders after the system
  refused. If they change in that moment, the reason can be the wrong one; nothing was moved.
- The same folder given twice is a rename, and answers as one.

## `copyWithoutReplacing(from, to, { item, signal, onProgress })`

Copies one regular file to another open folder, only if its name is free there, with a count to show
and a way to stop. `from` is an entry of an open directory, or [a file that is already
open](#copying-a-file-that-is-already-open).

```ts
const stop = new AbortController();
const result = await copyWithoutReplacing(
  { directory: work, name: "Film.mov" },
  { directory: archive, name: "Film.mov" },
  { signal: stop.signal, onProgress: ({ phase, completedBytes, totalBytes }) => show(phase, completedBytes, totalBytes) },
);
```

- **Nothing has the name until the copy is whole and on the disk.** The name is then given in one call
  of the system's, which never replaces. After any answer but `copied` there is nothing new in the
  destination. The source is only read.
- **If the app ends in the middle**, nothing is left over on btrfs, ext4 or XFS: the unfinished file
  has no name, and the system gives its room back. On FAT, exFAT and macOS it is a hidden file,
  `.copy-….part`, and stays. So it does on a stick that is pulled out.
- **If another program removes or replaces that hidden file** while the copy runs, the answer is
  `failed` with `ENOENT` and the `side` `to`: nothing is given the copy's name, and what has the hidden
  name then is left alone. It is looked at right before the end, in another call than the one that
  gives the name, so a change in the very short time between the two is not noticed. Where an
  unfinished file has no name, none of this can happen.
- **Two files of one volume can share their data** (btrfs, XFS, APFS). The copy is then made at once:
  `isShared` is true, `completedBytes` is 0 and `onProgress` is not called. Show no speed.
- **Each copy has a thread of its own**, so a long one does not hold up the app's other file work. How
  many run at once is the app's choice.
- **Given `item`**, the identity `identifyEntries` gave, only that file is copied: another one that has
  come under the name is `otherItem`, and so is one that nothing proves. What is compared is the file
  that was opened, so what is copied is what was compared, whatever happens to the name meanwhile.
- Its permissions, its modification date, its attributes and its access list come with it: see
  [What comes with a copy](#what-comes-with-a-copy).
- **A file with holes** (a disk image) takes no more room as a copy on Linux, where the destination
  has holes too: blocks of zeros are not written. Its size is read through, and `completedBytes` counts
  it. macOS gives room to what is skipped: a copy that is written there can take the whole size.

**`onProgress`** is called at most every 100 ms and at each change of `phase`:

| `phase` | |
| --- | --- |
| `copying` | First at 0 bytes. `totalBytes` is the file's size when it was opened. |
| `finalizing` | All is written, and the disk is waited for. The copy can still fail. |

`completedBytes` is what reached the disk, so on a slow stick it grows at the stick's speed, and
`finalizing` is short. The count moves in steps that follow the disk's speed: where the disk writes
5 MB a second or more, it stands still for about half a second at most, and on a slower one for
longer. In two places it is of what was written, and `finalizing` can last minutes:

- on macOS;
- in a container, for a folder of the container's own layers. A folder that is mounted into it counts
  as on the system itself.

So show `finalizing` as a wait without an end in sight, never as done.

To show a speed, take it over a second or more, never between two calls: the one at 0 bytes and the
next can come at the same moment, and the count grows in steps.

**`signal`** stops the copy. Wait for the result, which alone tells how it ended: a copy that has its
name already is `copied`, and a cancel can take a moment, in `finalizing` and on a slow stick.

| `kind` | |
| --- | --- |
| `copied` | Done, with `completedBytes`, `isShared` and `notKept`, empty when all came. |
| `exists` | The destination has an item of that name. `sizes` has the `incoming` and the `existing` one, in bytes; it is missing if that item is not a regular file, or came while the file was copied. |
| `missing` | The source has no entry of that name. An open file is never `missing`. |
| `notRegular` | The entry is a folder, a link (which is not followed), a pipe or a device; or the open file is not a regular file. |
| `otherItem` | The file of that name, or the open file, is not `item`, or nothing proves that it is. |
| `sourceChanged` | The file changed while it was read. A new call reads it again. |
| `canceled` | |
| `noSpace` | The destination's volume is full, or the person's share of it. |
| `unsupported`, `invalidName` | As for the rename. `unsupported` comes before any data is copied. |
| `failed` | Any other reason, as the system's `code`, with the `side` it is about: `from` or `to`. A file of 4 GiB or more for a FAT volume is `EFBIG` with `to`, said before anything is written. (`EFBIG` with `to` means a file larger than the destination can hold, whatever the destination.) `ENOENT` with `to` is a destination folder that was removed, or its hidden file (above): try again only after the folder is opened anew. |

- `exists` is first looked for before anything is copied, and decided at the end.
- A change of the source is known by its size and its modification time. A program that sets the time
  back is not noticed.
- To move a file to another volume, do not delete the source on `copied` alone: the name may not have
  reached the disk yet. That is not part of this package today.

### What comes with a copy

| What | Comes |
| --- | --- |
| Content, modification date | Yes. A volume that cannot hold the date, as some shares, leaves the time of the copy. |
| Permissions | Read, write and run for the owner, the group and the others; never the set-user and set-group bits. FAT has none: the copy has the stick's own. |
| The group's and the others' rights | The copy's group is the person's, or the destination folder's. Where it is another than the file's, the group and the others each get only what both had: `0640` becomes `0600`, `0664` becomes `0644`, `0644` stays. In an access list the same goes for the owning group and the others; named entries stay. The copy's group is not changed: a shared folder's own group is meant. |
| Attributes (`user.*` on Linux) | Where a download came from, tags, a comment: names and values as they are. On macOS every attribute, the mark of a download among them. |
| `security.*`, `trusted.*` | Never. They are the system's own and hold rights and labels, which a copy must not be given. |
| `user.document-portal.*` | Never. They say where the file that the portal shows is, which is not true of a copy. |
| Access list (Linux) | Yes, in place of the one that the destination's folder would give. A file without one, in a folder with a default list, gets that list's named people and groups, as the folder's rule says. Its numbers are those of this computer: on a disk taken to another one they can mean other people. |
| Access list (macOS) | No. The copy has what its folder gives. |
| Owner, group | No: the copy is the person's. |

**`notKept` says what did not come**, of the copy that was made all the same:

- `attributes`: the destination takes none (FAT, exFAT, some shares), has no room for one (ext4 holds
  about 4 kB for each file, btrfs 16 kB for each value), or one could not be read. At most 64 kB is
  read of one value and 1 MiB of all.
- `accessList`: the destination takes none. The copy is then the person's alone: its group and others
  have no rights. So too a folder whose default list did not come.

A copy is its own file: to move to another volume by copying, say what `notKept` holds before the first
file is removed.

## `copyAttributes(from, to)`

Gives the open folder `to` what the open folder `from` has beside its content and its times: its
attributes, its permissions, its access list and the default one, which it gives to what is made in
it. The answer is `{ kind: "copied", notKept }`, with the words above, or `{ kind: "failed", code,
side }` when one of the two is no folder (`ENOTDIR`) and nothing was changed.

```ts
const made = await createFolder(archive, "Trips", { mode: 0o700 });
if (made.kind === "created") {
  await copyTheContent(trips, made.folder);
  const { kind } = await copyAttributes(trips, made.folder);
}
```

- **Call it when the content is there.** A folder that may not be written in would else take none, and
  its default list would say what the copies in it get.
- **Set no mode yourself.** With an access list, the group bits of a folder's mode are the list's mask
  and not what the group has: a mode set from them can give the group more than the first folder did.
- [What comes with a copy](#what-comes-with-a-copy) holds for folders too: the group's and the
  others' rights, in the default list as well, and neither the set-user nor the set-group bit comes.
  The bit that gives new items the folder's group stays as `to` has it; the group is not carried.
- Permissions that the volume does not hold stay as they are.
- It runs on Node's thread pool. Set the folder's times after it or before: it does not change the
  modification date.

### Copying a file that is already open

For a copy that must be of exactly the file that the app has looked at, or asked about: **open it
first, then ask, then copy what is open**. Give the open file as `from`:

```ts
const opened = await openRegularFile(work, "Film.mov");
if (opened.kind !== "opened") {
  return opened.kind;
}
const { file } = opened;
try {
  // Asked after the open: the answer is about a time at which the file was already held.
  if (!(await isStillAllowed())) {
    return "notAllowed";
  }
  // No name is looked up from here on.
  return await copyWithoutReplacing(file, { directory: archive, name: "Film.mov" }, { signal });
} finally {
  await file.close();
}
```

- **What is open is what is copied, whole**, whatever has the name by then: the file may have been
  renamed, replaced by another or removed. `item` is compared on the open file.
- **Once the copy has begun, only `signal` ends it early.** Nothing done to the name or the folder
  does. A change of the file's content still makes it `sourceChanged`.
- **The file is read from its beginning**, and its reading position is neither used nor moved. The
  app may go on reading from it, and may copy it twice at once.
- **It may be closed as soon as the call returns its promise.**
- `from` is any `OpenFile`, a `FileHandle` too. One that is not a regular file is `notRegular`. One
  that is not open for reading, or is closed, is `failed` with `EBADF` and the `side` `from`.

## `createFolder(directory, name, { mode })`

Makes a folder in an open one, only if its name is free, and gives it open. It is the folder that was
made, whatever comes under its name afterwards, so nothing an app writes into it goes anywhere else.

```ts
const made = await createFolder(archive, "Trips", { mode: 0o700 });
if (made.kind !== "created") {
  return made.kind;
}
const { folder } = made;
try {
  return await copyWithoutReplacing({ directory: trips, name: "Map.jpg" }, { directory: folder, name: "Map.jpg" });
} finally {
  await folder.close();
}
```

- **`folder`** is what every operation here takes as a `directory`, `createFolder` too. Whoever made it
  closes it, as a file of [`openRegularFile`](#openregularfiledirectory-name).
- **`mode`** is its permissions, less what the process's mask takes away: `0o777`, as for `mkdir`. For a
  copy give `0o700`, so that nobody else sees it half filled; when it is full, call
  [`copyAttributes`](#copyattributesfrom-to) and set the date (`futimes` with `folder.fd`).
- It does not block: it runs on Node's thread pool.

| `kind` | |
| --- | --- |
| `created` | Made, and `folder` is open. |
| `exists` | An item has the name: a file, a folder (an empty one too) or a link, whatever it leads to. |
| `unproven` | **The folder was made and may still be there**, but it is not shown to be the one that has the name. `reason` is `otherItem` (another item has it by now, or none) or `failed` (it could not be opened, for the system's `code`). |
| `unsupported` | Nothing can be held here (as [`holdEntries`](#holdentriesdirectory-names--signal-) says): a share, for example. On macOS, always. A FAT or exFAT stick takes a folder. |
| `noSpace` | The volume is full, or the person's share of it. |
| `invalidName` | As for the rename, `reason` included. |
| `failed` | Any other reason, as the system's `code`. `ENOENT` is a `directory` that was removed. |

- **Only `created` and `unproven` changed anything.** After `unproven`, tell the person that a folder can
  have been left. Do not go on in the folder of that name, and do not remove it by its name: it can be
  another program's.
- **On `unsupported`, do not begin a copy.** The answer comes before anything is made.

**What shows that it is the folder just made.** The system makes a folder and opens it in two calls, and
another program can put another one there in between. So the folder is looked at once it is open: it is on
the same volume and the person's own, it is empty, and it was not born before the call.

- What that does not tell apart is an empty folder of the person's, made in the same few milliseconds: the
  clock that files are dated by goes in steps of that size.
- **On a volume that keeps no date of birth**, as an ext4 one made with small inodes, it can also be an
  older empty folder of the person's.
- If the computer's clock is set back between the two calls, the right folder looks too old: `unproven`.

### Copying a folder with all it holds

There is no operation for it; an app walks the source and copies folder by folder
([proposals/copying-a-folder.md](../../docs/proposals/copying-a-folder.md) has each step). One rule is
easy to miss:

**Before it lists a folder of the source, the copy compares it with every folder it has made**, and stops if
it is one of them. Keep the identity of each as it is made (`identifyEntries(folder, [])`) until the copy
ends: a folder that is closed can be removed, and its number given to another. Otherwise a copy goes into
itself:

- without an end, if the destination is inside the source;
- without an end, if the copy is moved into the source while it runs, or a part of it that is still being
  filled;
- once more, if a part that is finished is moved to where the copy has not been yet.

A look before the start finds only the first. A comparison with the top folder alone misses the parts, and
one with the folders that are open misses the finished ones.

A finished part can also be moved to where the copy has been, or away. Nothing is copied twice then, but the
copy lacks it: before a folder is closed, compare what it holds with the identities of what was made in it.

## The Trash: `moveToTrash`, `putBack`, `readTrashRecord`

An item goes to the Trash with a record of where it was, and comes back only if its place is free.
Nothing is ever replaced on either way.

```ts
const trashed = await moveToTrash({ directory, name: "Map.jpg" }, trash, { path: "Trips/Map.jpg", deletedAt: new Date() });
if (trashed.kind === "trashed") {
  const record = await readTrashRecord(trash, trashed.name);
  const item = record.kind === "read" ? record.item : undefined;
  const back = await putBack(trash, trashed.name, { directory, name: "Map.jpg" }, { item });
}
```

- **`trash`** is the open Trash folder of the volume the item is on. The app opens it; the system
  makes it. An app in a sandbox does not see it
  ([D516](../../../decisions/D516-private-home-trash.md)).
- **One item a call**, each with its own answer. An app lists the Trash itself, from the folder
  `files`, and reads a record when it needs one.
- They do not block: they run on Node's thread pool.

**`moveToTrash(from, trash, { path, deletedAt }, { item })`** gives `trashed` with `name`, the item's exact name
in the Trash. A second `Map.jpg` is `Map 2.jpg` there, and a very long name is shortened; the record
has the real one. `path` is the item's place from the top of the volume, which only the app knows.
Do not give it an item that is in the Trash already: it would get a second name and a second record.

Give `item`, the identity the item had when the person saw it, and one that has come under its name
since is not moved: the answer is `otherItem`. One that comes in the last moment is
([below](#what-the-two-moves-promise)).

**`putBack(trash, name, to, { item })`** gives `restored`. After any other answer the item and its
record are still in the Trash.

- `isRecordLeft` says that the record could not be removed. The item is back, so do not try again.
- Give `item` from the record whenever it is there: a name in the Trash can be used again by another
  item, and the answer is then `otherItem`, but for the [last moment](#what-the-two-moves-promise).
  Without `item`, whatever has the name is moved.

**`readTrashRecord(trash, name)`** gives `read`, with:

| | |
| --- | --- |
| `path` | Where the item was, as bytes; absolute if it begins with `/`. |
| `deletedAt` | `YYYY-MM-DDThh:mm:ss`, in the person's time. |
| `parent` | The identity of the folder it was in, to compare with the folder of that path today ([`identifyEntries`](#identifyentriesdirectory-names)). |
| `item` | The item's own. |
| `isPartial` | True: something in it may be gone: a removal of it began and did not end ([`removeFromTrash`](#removing-for-good-removefromtrash)). False means nothing: the mark is written only where the record can be written. |

- **Each can be `undefined`.** Another program's record has no identities, nor has one from a volume
  that gives none, and a `path` or a date that cannot be meant is left out. Ask the person where the
  item should go.
- If `parent` is not the folder that has the path today, that is another folder: ask too.

The other answers:

| `kind` | From | |
| --- | --- | --- |
| `missing` | all | No such item; for a record, the item has none. |
| `exists` | `putBack` | The destination has an item of that name. |
| `otherItem` | both moves | The item of that name is not `item`, or nothing proves that it is: leave `item` out on a volume without identities. |
| `unreadable` | `readTrashRecord` | What has the record's name is not a record. |
| `noTrash` | all | The folder has no `files` and `info` that are the person's own, on its volume and not links. |
| `otherVolume`, `intoItself`, `unsupported` | both moves | As for `moveWithoutReplacing`. An item on another volume is not copied. |
| `invalidName`, `failed` | all | As for the rename. A full disk is `ENOSPC`: the item stays. |

- **The record is written first**, to the disk, and then the item is moved. If the computer stops in
  between, a record without an item is left, never an item without a record.
- The layout is the freedesktop Trash specification's, so other programs read these records and these
  calls read theirs. The identities are two lines of our own, `X-Rouge-Parent` and `X-Rouge-Item`,
  which the specification has other programs skip.
- Not here: listing. Deleting for good is [`removeFromTrash`](#removing-for-good-removefromtrash).

### What the two moves promise

- **Nothing is ever replaced, and these two moves delete no item.** That holds whatever other programs do meanwhile.
- **After any answer but `trashed` and `restored`, no item was moved.** `moveToTrash` takes the record it had
  made away again.
- **`item` is compared, and then the system moves by name: two calls.** An item that takes the name in the very
  short time between them is moved in place of the one meant, and the answer is `trashed` or `restored` all the
  same. (`moveToTrash` compares before the record is written and again after it, right before the move.)

So `trashed` and `restored` say that an item of that name was moved, and not for certain that it was `item`. Where it
matters, as before an Undo is offered, look at what arrived: compare its identity
([`identifyEntries`](#identifyentriesdirectory-names)) with `item`, in the Trash's `files` under the `name` of the
answer, or in the folder it went back to.

If it is another item:

- **After `trashed`**, its record names the item that was meant. `putBack` with the record's `item` answers
  `otherItem` and moves nothing. Without `item` it goes back, if its place is still free.
- **After `restored`**, it is in the destination and its record is gone. The item that was meant is wherever the other
  program put it.

## Removing for good: `removeFromTrash`

For Delete Immediately and Empty Trash. **There is no way back.** Linux only. What it promises and
what it cannot is in [docs/proposals/trash-removal.md](../../docs/proposals/trash-removal.md); read
it before using it.

```ts
// When the person is asked: note each item's identity and its record's.
const own = await identifyEntries(files, names);
const records = await identifyEntries(info, names.map(name => `${name}.trashinfo`));

// When they said yes: one call each, of those items and no others. The Trash is not read again.
for (const [i, name] of names.entries()) {
  const item = own.entries[i]!;
  const record = records.entries[i]!;
  if (item.kind !== "identified" || (record.kind !== "identified" && record.kind !== "missing")) {
    continue; // Say it: nothing proves which item this is.
  }
  const result = await removeFromTrash(trash, name, {
    item: item.identity,
    record: record.kind === "identified" ? record.identity : undefined,
    signal,
    onProgress: ({ removed, listed }) => show(removed, listed),
  });
}
```

| `kind` | | What is left |
| --- | --- | --- |
| `removed` | The item is gone, `entries` in all. `isRecordLeft`: its record was not removed, because it could not be, was no longer as confirmed, or the item's going could not be put on the disk first. | Nothing. |
| `missing` | No item of that name. | |
| `changed` | The item or its record is not the confirmed one. | All of it. |
| `partial` | `removed` of `listed` entries went. `isMarked`. `reason`: `kept` (content that was not there, or not so, when the removal started), `otherVolume` (a mount inside) or `failed` with `code`. | The rest, with its record. |
| `stopped` | `signal`. `removed` of `listed` entries went. `isMarked`. | The rest, with its record. |
| `failed` | Nothing was removed. `reason`: `noTrash`, `invalidName`, `otherVolume`, `unsupported`, `tooMany` (over two million entries) or `system` with `code`. | All of it. |

- **The item never moves.** What is left of it is in `files` under its name, with its record. There
  is nothing to call at start, and nothing is started again by itself. To remove the rest, ask the
  person again and call again, with the identities of that moment.
- **Open `trash` afresh for each call**, not one kept from earlier.
- **`removed` is about this Trash folder**: the item is gone for the person, which does not say that
  its data has left the disk.
- **`isMarked`** is on every `partial` and `stopped`: the record says that something in the item may
  be gone: a removal of it began and did not end (`isPartial` of `readTrashRecord`). The mark is
  written only where the record can be written, and never stands in the way of the removal. What is
  sure comes only from the answer: `removed` above 0.
- **While an item is being removed, turn Open and Put Back off for it**, in every window, Undo
  included. A Put Back would take a half removed folder out of the Trash.
- A confirmed folder is that folder with what is in it when its removal starts.

## `openRegularFile(directory, name)`

For an app that hands files it did not make to something that reads them: a thumbnail, a preview.
Between listing a folder and opening an item, the item can become a link to another file, a pipe
that never answers, or a device. This opens an entry of an open directory for reading only if it is
a regular file, and never follows a link.

```ts
const result = await openRegularFile(directory, name);
if (result.kind !== "opened") {
  return result.kind;
}
const { file, facts } = result;
try {
  return await decode(file); // reads file.fd
} finally {
  await file.close();
}
```

- **`directory` and `name`** are as for the rename: an open directory, and one entry's name as a
  string or its bytes.
- **What is opened is what had the name at one moment**, whatever becomes of the name afterwards.
- It does not block: it runs on Node's thread pool.

| `kind` | |
| --- | --- |
| `opened` | `file` is open for reading, at its start. `facts` are its `dev`, `ino`, `size`, `mtimeNs` and `ctimeNs` as it was opened, each a `bigint` with the value Node's `fstat` gives with `bigint`: `dev` and `ino` are signed there, so negative from 2^63 up. |
| `notRegular` | The entry is a link (even to a file), a folder, a pipe, a socket or a device. |
| `missing` | No entry has the name, or the file was withdrawn before it was open, as a document shared through a portal can be. |
| `invalidName` | As for the rename. |
| `failed` | Any other reason, as the system's `code`: `EACCES` and so on. |

- **Whoever opened the file closes it**, once nothing reads it any more. Only `opened` leaves
  anything open. A second `close` does nothing, and `fd` is -1 after the first.
- **Keep `file` itself for as long as its `fd` is used**, never the number alone. A file whose object
  is dropped is closed when the object is collected; in development, a warning says so.
- **Do not close `fd` with `node:fs`**, which would leave the object to close whatever is opened
  next under that number.
- **An open cannot be canceled.** An app that no longer wants the file awaits it and closes it.
- **To know whether the file changed while it was read**, compare `facts` with
  `fstat(file.fd, { bigint: true })`. Whether the name still leads to it is the app's own look at
  the folder.
- `OpenFile`, the type of `file`, is `{ fd, close }`. A `FileHandle` is one too, so what takes an
  `OpenFile` takes both.

## `identifyEntries(directory, names)`

For an app that remembers an item and later asks whether it is still the same one, as Files does
before it highlights a saved selection again
([D517](../../../decisions/D517-restoring-files-selection.md)). A name does not prove it, nor does an
inode number: once a file is gone, its number is given to another.

```ts
const { directory: folder, entries } = await identifyEntries(directory, names);
const isSame = entries.map((entry, i) => entry.kind === "identified" && Buffer.compare(entry.identity, saved[i]) === 0);
```

- **`directory` and `names`**: an open directory as for the rename, and any number of names of its
  entries, each a string or its bytes. One call for all of them. `[]` asks for the directory alone.
- **`identity` is opaque**, some tens of bytes. Keep it as it is and compare it for equality, whole.
  It means something on this computer only.
- **It opens nothing**, follows no link and changes nothing. A pipe, a folder or a file the app may
  not read has an identity like any other.
- It does not block: it runs on Node's thread pool, a single call for the whole list. An answer that
  comes too late is the app's to drop.

Each answer, the directory's and each entry's, in the order of the names:

| `kind` | |
| --- | --- |
| `identified` | `identity` is the item's. |
| `missing` | No entry has the name. Every file system can say so. |
| `unavailable` | Nothing proves which item it is. `reason` is `fileSystem` (this file system cannot; the directory and all the entries it has answer so) or `otherMount` (another volume is mounted at that name). |
| `invalidName` | As for the rename. |
| `failed` | Any other reason, as the system's `code`. |

**What it stays through, and what it does not:**

- It stays through an edit in place, a rename, a move on the same volume, a change of permissions and
  a restart of the computer.
- **It is the item's, not its content's.** Many apps save by writing a new file and giving it the old
  one's name: that is another item, with another identity.
- It is not the name's either: two hard links of one file have one identity. To find an item at its
  place, compare its name too.
- **After a snapshot is restored, every item in it has another identity.** A btrfs snapshot keeps the
  items' numbers in another subvolume. A copy, or a backup put back, is made of new items as well.
- A disk copied block by block has the identities of the first.
- **In a memory file system, such as `/dev/shm`, it ends with the mount**: nothing there lasts
  through a restart, and no identity from before it is met again.

On a stick that has no identity, [`holdEntries`](#holdentriesdirectory-names--signal-) proves an item
for as long as the app holds it.

**Which file systems prove an item** is a list, not a guess: btrfs (a person's home), ext4, XFS and
the memory file system on Linux, APFS on macOS. For what is on any other the answer is `unavailable`, whatever that one says: a
FAT or exFAT stick makes its numbers up at each mount, a network share's are the server's, and a
document shared through a portal is in a file system that is a program and may use a number again.

## `openFolder(directory, path, { signal })`

An app that has proven once which folder or disk it opened starts everything else from that open
folder: its full path can lead to another disk that has come to the same place meanwhile. This opens a
folder below an open one, by its path inside: never one outside it or on another mount, whatever is
renamed or replaced while it is looked up.

An external disk, from the folder that was proven to be its own:

```ts
const opened = await openFolder(disk, "Photos/2026");
if (opened.kind === "opened") {
  const { folder } = opened;
  try {
    // The listing, without naming the disk's path again.
    const listed = await folder.use((path) => readdir(path, { withFileTypes: true }));
    // Every call of this package takes the folder as it is.
    await copyWithoutReplacing({ directory: folder, name: "a.jpg" }, { directory: album, name: "a.jpg" });
  } finally {
    await folder.close();
  }
}
```

The answers: `opened` with `folder`, `missing`, `notFolder`, `outside`, `invalidName` (empty, absolute,
or no path) and `failed` with the system's `code`. `path` is relative, with `/` between names; `.` is
the directory itself, open once more. It may be a `Uint8Array`, for names that are not text.

- **A link is followed when it stays inside**, and is `outside` when it leads out; so is every
  absolute link, wherever it points. The app knows a link from its own listing.
- **Another mount is `outside`**: a disk or a share mounted below. A btrfs subvolume is not a mount and
  opens.
- **Where the system cannot promise this**, a kernel or a sandbox without `openat2`, the answer is
  `failed` (`ENOSYS`, `EPERM`), never a weaker open. Inside a Flatpak this is not checked yet.
- **On macOS** it works too, but follows no link at all (`outside`), and `use` answers `unsupported`.

### `folder.use(task)` and `folder.close()`

The folder has a path for Node's own calls (`readdir`, `lstat`, `watch`) only inside `use`, so that
the library knows of each use: after a close the descriptor's number can be another folder's.

- **`use(async (path, signal) => …)`** gives `used` with the `value`, `retired` after `close`, or
  `unsupported` where the system has no such path. Never keep `path` after the task has ended.
- **`close()`** ends new uses at once (`fd` reads -1, so every call answers `EBADF`), aborts the
  `signal` of the running ones, and closes when the last has ended. Never await it inside a `use` of
  the same folder. The signal is for a long task of the app's own, such as a listing. When a volume is
  being closed, a running copy or move is left alone, as [`releaseHeld`](#releasehelddirectory) says.
- **A watch** counts only while it is started: `folder.use((path) => watch(path, changed))`. An open
  watch holds nothing and does not keep the disk busy; close it with the folder.

The folder that `createFolder` gives is the same kind.

## `holdEntries(directory, names, { signal })`

For an action on items that the person chose, where nothing lasting proves them: a FAT or an exFAT
stick makes its numbers up at each mount. **An item that is held keeps its number**, so while the app
holds it, what has that number is that item. Hold at the choice, act, release.

```ts
const hold = await holdEntries(stick, ["a.jpg", "b.jpg"]);
try {
  for (const [i, entry] of hold.entries.entries()) {
    if (entry.kind === "held") {
      await moveWithoutReplacing(
        { directory: stick, name: names[i]! }, { directory: album, name: names[i]! }, { item: entry.item },
      );
    }
  }
} finally {
  await hold.release();
}
```

- **It works where `identifyEntries` does too** (btrfs, ext4, XFS, the memory file system), so an app
  needs one path. Elsewhere the answer is `unavailable`: a network share, a FUSE file system, a
  document shared through a portal, and, until a check shows otherwise, NTFS, UDF and ISO 9660.
- **It is not an identity.** It cannot be saved, compared with another, or sent to another thread, and
  says nothing after a release. To remember an item for later, use `identifyEntries` where it answers.
- **`item`** of `moveWithoutReplacing`, `copyWithoutReplacing`, `moveToTrash` and `putBack` takes a
  `HeldItem` as it takes an identity, compared in the same place. A released one is `otherItem`
  there: the app knows that it let go.
- **`held.isAt(directory, name)`** says what has the name now: `same`, `other`, `missing`,
  `released`, or `failed` with the system's `code`. Without a name it says whether the open
  `directory` is the held one, so hold the folder too (`hold.directory`). Never tell a person that an
  item changed on `released`.
- **It stays through** an edit in place, a rename and a move on the volume. It does not through
  delete and make again, a replace, or the volume being mounted again (`other`).
- **`signal`** releases the hold when it is aborted, and `releaseHeld` releases it with its volume. One
  that is collected lets go too, at no time that an app can count on: release it.

Each answer, the directory's and each entry's: `held` with `item`, `missing`, `invalidName`,
`unavailable` with a `reason` as `identifyEntries` has it, or `failed` with a `code`.

**How many.** Each held item is one open file of the process, and holds take half of the process's
limit at most. An item past that is `failed` with `EMFILE`, so that the app can still open its files.
Hold what an action is about, never a whole listing, and do a long action in parts of 1,000: hold a
part, act, release it. Holding 1,000 items took about 20 ms, of which the app's thread stood still
for 4, and 10,000 about 100 ms, still for 7 (a hosted arm64 runner).

## `releaseHeld(directory)`

**What is held keeps the volume busy**: it cannot be ejected. For a volume that
`@rouge-kit/system/disks` opened, do not use this: give `holdEntries` the signal of
`opened.untilClosing()`, so that a late call cannot let go of what was chosen since. Otherwise, when
the system says that a volume is closing:

1. Make no new holds and begin no new call there.
2. Let go at once of what no running call uses: `release()` those holds, close watchers and the files and
   directories the app has open there.
3. **Leave a running copy or move alone.** The system finds the volume busy and says so. To stop it is
   the person's own choice, made at that transfer (its `signal`).
4. When the last call there has answered, `await releaseHeld(stickDirectory)`, then close
   `stickDirectory`. With nothing running that is at once.

```ts
const onClosing = async (stick: FileHandle) => {
  watcher.close();
  await Promise.allSettled(running); // every call of this package under way there
  await releaseHeld(stick);
  await stick.close();
};
```

**Never `releaseHeld` under a running call that was given an `item`**: the call looks at the item once
more before its last step, and a released one is `otherItem`, as if somebody had changed the file.

It releases every hold that this process made on the volume of `directory`, from any thread, also one
that `holdEntries` was still making. It works where the mount was detached or the disk is gone. An
open directory keeps a volume busy as a held item does, and those are the app's to close.

## Names that a FAT, exFAT or NTFS disk does not take

`rename`, `move`, `copy`, `createFolder` and `putBack` answer `invalidName` with `reason:
"fileSystem"` before they change or write anything, for a new name with one of `* ? < > | " : \`
or a control character, with a dot at the end (on FAT, a space at the end too), which the disk
would silently drop, or that is not text where the disk is mounted to take only text. So an app can
say that this disk does not take the name.

NTFS would take them, and Windows then could not open the item, so the same names are refused there,
and those of Windows' old devices: `CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9` and `LPT1` to `LPT9`,
in any case, also with an ending. An item that has such a name already is opened as any other, renamed
to a good one, moved, put in the Trash and put back. This is the library's rule: a program that writes
there by other means is not held to it. Nothing is held on NTFS, so `createFolder` answers
`unsupported` there for a good name.

**What else differs on a stick:**

- **A link cannot be made** (`EPERM`), and names that differ only in case are one name (`exists`).
- **There is no Trash** until somebody makes its folders: `moveToTrash` answers `noTrash` for a
  folder on the stick, and the Trash of the person's home answers `otherVolume`.
- **A file of 4 GB or more does not go on FAT**: a copy answers `failed` with `EFBIG` for side `to`
  before it writes anything.
- **A disk pulled out during a copy** gives `failed` with `EIO` for side `to`. A held item of it can
  still answer `same`, and the copy's temporary file (`.copy-….part`) can stay on the disk. Release the
  disk's holds then too.
- **A read-only disk** answers `failed` with `EROFS`.
- **Times are coarse**: a time kept on FAT can be 2 seconds off, so compare sizes, not times.

## `linkedFolders(directory, names, { within, signal })`

For an app that shows a folder with links in it, and lets the person go on through a link only where it
leads to a folder inside their home.

```ts
const targets = await linkedFolders(shown, visibleLinks, { within: home, signal });
const isEnabled = targets.map(target => target.kind === "folder");
```

- **`directory`** is the open folder that is shown, and **`names`** are the exact names of links in it,
  each a string or its bytes: at most 256 a call, so ask for the rows that are visible.
- **`within`** is the open folder that a link may not lead out of. `directory` is that one or inside
  it; if not, every answer is `unknown`. Both may be closed as soon as the call has returned its promise.
- **`signal`** gives the call up, as when the person leaves the folder. The promise rejects at once with
  the signal's reason, also while a disk does not answer.
- It does not block, and it holds up no other file work: it has a thread of its own. Show the folder
  first and ask then.

One answer for each name, in their order:

| `kind` | |
| --- | --- |
| `folder` | A folder inside `within`, or `within` itself, which the app may list. `path` is its real place: the names from `within` down, each as bytes, none of them a link's. `[]` is `within`. |
| `other` | A link to a file or to a folder outside, a broken one, one that goes in a circle, or an entry that is no link. |
| `missing` | No entry has the name any more. |
| `unknown` | It could not be told: no right to look or to list, or a disk that did not answer in two seconds. Ask again when the row is shown again. |
| `invalidName` | As for the rename. |

**An answer is for the look of a row, and it can be out of date a moment later.** When the person goes
through a link, ask again for that one name. Then open the `path` of that answer from `within`, name by
name, each with `O_DIRECTORY | O_NOFOLLOW`. So what is on the screen is where the person is, whatever
became of the link.

- **It gives no access**, and opens nothing for the app. A link is never the answer to a request for a
  file: that one is chosen in the folder it is really in.
- A link may lead out of `within` and back, and an absolute one may go through a link above it: with
  `/home` a link to `/var/home`, both ways to a person's folder are the same.
- **Nothing outside is looked at** but the folders above `within`. A link to a network share elsewhere
  is `other` at once, and the share is not asked. So is a link that goes through another folder outside,
  even if it comes back.
- **A disk that stops answering holds one thread, whatever is asked.** Until it answers again, what
  leads into it is `unknown` at once, and the other links are told as ever.
- Calls take turns. Give up the one for a folder that is no longer shown.

## Platforms

Where links lead:

- **Linux**: the way is walked name by name from the root down. Each entry is pinned without being
  opened (`O_PATH`), and a link's text is walked in its place, through at most 40 links, as the kernel
  does. It needs `/proc`: without it every answer is `unknown`.
- **macOS**: every answer is `unknown`.

The hold:

- **Linux**: a descriptor that only leads to the item (`O_PATH | O_NOFOLLOW`). Compared are the mount
  (from `/proc/self/fdinfo`), the device and the number.
- **macOS**: on APFS a held item is its identity, which holds no volume busy. Elsewhere
  `unavailable`: a FAT or exFAT stick on a Mac has nothing to offer here.

The identity:

- **Linux**: `name_to_handle_at`, which gives the kernel's own handle of an item (its number, the
  generation it was made in, and its subvolume on btrfs), with the volume's UUID. btrfs is asked for
  it by its own call (`BTRFS_IOC_FS_INFO`), since it does not answer the general one
  (`FS_IOC_GETFSUUID`, Linux 6.9); before 6.9 the others are `unavailable`. All are open to any
  program.
- **macOS**: `getattrlistat`, for the item's 64-bit number and the volume's UUID.

The open:

- **Linux**: the entry is pinned without being opened (`O_PATH`), its type is read from the pin, and
  only a regular file is then opened, through the pin. **A pipe or a device is never opened.** It
  needs `/proc`: without it the answer is `failed` with `ENOSYS`.
- **macOS**: a weaker promise, since its public interface has no such pin. A link is not followed and
  a pipe cannot hang the open. But a pipe or a device that takes the entry's place at the very
  moment of the open is opened and closed again, never read. Enough to develop an app on made-up
  files; not for a person's own.

The new folder:

- **Linux**: `mkdirat`, which never replaces, then `openat` with `O_DIRECTORY` and `O_NOFOLLOW`. No call does
  both (read in the source of Linux 7.4). The date of birth is `statx`'s; the time of the call is read from
  the kernel's coarse clock, the one it dates files by, so the right folder is never the older one. The
  empty folder is read through `/proc`.
- **macOS**: `unsupported`, at once. Node cannot list an open folder or make anything in one there, so an app
  could not go on.

The rename, and the move, which is the same call given two folders:

- **Linux**: `renameat2` with `RENAME_NOREPLACE`.
  - A person's home is btrfs, a local file system: the kernel holds the directory through the check
    and the rename, whichever program creates the new name.
  - **An SMB share is always `unsupported`**, refused by its type before anything is tried. Linux
    takes the flag there, checks the new name as this machine sees it, then asks the server for a
    rename that replaces: an item another machine creates in between would be lost.
  - NFS does not take the flag: `unsupported` too.
  - A FUSE file system is as good as the program behind it, which cannot be told from here.
  - This was read in the source of Linux 7.4, not measured; every file system that was read is
    listed in `crates/core/src/fs.rs`.
- **macOS**: `renameatx_np` with `RENAME_EXCL`. Its file systems take only names that are UTF-8.
- **Three cases give the same answer on both**:
  - The same name twice: `exists`. The Mac's own call succeeds there and changes nothing, so the
    operation answers for it.
  - A second hard link of the same file as the new name: `exists`, and both links stay.
  - A change of case only (`a.txt` to `A.txt`): `renamed`, and the item has the new name.
- A Mac's usual volumes ignore case, which Rouge's do not. `b.txt` and `B.txt` are one name on such
  a volume, so with another item called `b.txt`, a rename to `B.txt` is free on Rouge only.

## In Rust

The operations are in `kit_core::fs`, with the same results:

- `rename_without_replacing` (`crates/core/src/fs.rs`): `Result<(), RenameError>`.
- `move_without_replacing` (`crates/core/src/fs/moving.rs`): `Result<(), MoveError>`.
- `open_regular_file` (`crates/core/src/fs/open.rs`): `Result<File, OpenError>`.
- `copy_without_replacing` (`crates/core/src/fs/copy.rs`): `Result<Copied, CopyError>`. It blocks until
  the end, so give it a thread; a `CopyControl` shared with it has the count and the cancel.
- `copy_attributes` (`crates/core/src/fs/attributes.rs`): `Result<NotKept, (Side, io::Error)>`.
- `create_folder` (`crates/core/src/fs/folder.rs`): `Result<File, CreateFolderError>`; its `Unproven` is
  the one after which a folder can have been left.
- `move_to_trash`, `put_back` and `read_trash_record` (`crates/core/src/fs/trash.rs`):
  `Result<OsString, TrashError>`, `Result<bool, TrashError>` (true if the record is left) and
  `Result<TrashRecord, RecordError>`.
- `identify_entries` (`crates/core/src/fs/identity.rs`): `Identities`, the directory's
  `Result<Identity, IdentityError>` and one for each name.
- `hold_entries` and `release_held` (`crates/core/src/fs/held.rs`): `Holds` of `Held`, each with
  `is_at` and `release`. A `Ticket`, taken where the call is asked for, is what a release waits for.
  The operations take `Option<Item>`: `Item::Identity` or `Item::Held`.
- `linked_folders` (`crates/core/src/fs/links.rs`): a `LinkTarget` for each name. It takes the folders
  for its own, since a thread left to a disk that does not answer keeps them.

They block, as `std::fs` does: call them away from the interface thread. The Rust interface's crate
(`crates/kit`, not started) will export them.

## Checks

- `cargo test -p kit-core fs::`: the operations, with 4,000 renames and 4,000 moves against another
  thread that creates the new name, and 4,000 opens of an entry that another thread keeps changing.
  The other volume is the memory file system at `/dev/shm`, on Linux only.
  - The new folder: 10,000 on each volume, with another thread that keeps putting an older one in its
    place.
  - The identities are checked on every volume at hand that gives them, and on the folders in
    `KIT_FS_VOLUMES` (a list as in `PATH`), which must.
  - For the links, the kernel's `/proc` stands for a disk that does not answer. `KIT_FS_HANGS` names a
    mount that really does not, which `tests/ci/fs-volumes.sh` makes.
- `cargo run -p kit-core --example identify -- FOLDER [NAME ...]`: what a volume answers, to compare
  before and after it is mounted again.
- `tools/yarn workspace @rouge-kit/fs run test`: the same through the native module. Without a module they are
  skipped, and say so; where `CI` is set they fail instead.
