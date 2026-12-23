# @rouge-kit/fs

What Node's own calls cannot do safely with a person's files. Three today: renaming an item without
ever replacing another ([D505](../../../decisions/D505-rename-without-overwriting.md)), moving one to
another folder in the same way, and opening an item only if it is a regular file. Everything else an
app does with files is `node:fs`. It runs in the app, with the app's own permissions; there is no
service behind it.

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

- **`directory`** is a directory the app opened: a `FileHandle`, or its descriptor. The rename
  happens in that directory even if its path has come to name another one, and the app may close it
  as soon as the call has returned its promise.
- **`from` and `to`** are names of single entries of it, never paths. A string is passed as UTF-8.
  A `Uint8Array` is passed byte for byte, for a Linux name that is not text.
- **It does not block.** The system's call runs on Node's thread pool, as `node:fs/promises` does.

The promise gives one of these. Only `renamed` changed anything:

| `kind` | |
| --- | --- |
| `renamed` | Done. |
| `exists` | An item has the new name: a file, a folder (an empty one too) or a link. Both are as they were. The same name twice gives this too, and so does a second hard link of the same file. |
| `missing` | No entry has the present name. |
| `unsupported` | This file system cannot promise a rename that does not replace: an SMB or an NFS share, for example. Nothing was changed. |
| `invalidName` | `name` (`from` or `to`) is not one entry's name: it is empty, `.` or `..`, holds a `/` or a NUL, or is a string with half of a surrogate pair. Refused before any call. |
| `failed` | Any other reason, as the system's `code`: `EACCES`, `EROFS`, `ENAMETOOLONG` and so on. |

- **On `unsupported`, tell the person.** A check followed by `node:fs`'s `rename` is what this call
  exists to avoid: it can replace a file created in between.
- **It rejects only for a mistake in the code**: an argument of another type, or a native module
  older than the package.
- No result holds a path or a word to show: the words are the component's
  ([app-structure.md](../../docs/app-structure.md#what-goes-where)).

## `moveWithoutReplacing(from, to)`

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
| `opened` | `file` is open for reading, at its start. `facts` are its `dev`, `ino`, `size`, `mtimeNs` and `ctimeNs` as it was opened, each a `bigint`. |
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

## Platforms

The open:

- **Linux**: the entry is pinned without being opened (`O_PATH`), its type is read from the pin, and
  only a regular file is then opened, through the pin. **A pipe or a device is never opened.** It
  needs `/proc`: without it the answer is `failed` with `ENOSYS`.
- **macOS**: a weaker promise, since its public interface has no such pin. A link is not followed and
  a pipe cannot hang the open. But a pipe or a device that takes the entry's place at the very
  moment of the open is opened and closed again, never read. Enough to develop an app on made-up
  files; not for a person's own.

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

They block, as `std::fs` does: call them away from the interface thread. The Rust interface's crate
(`crates/kit`, not started) will export them.

## Checks

- `cargo test -p kit-core fs::`: the operations, with 4,000 renames and 4,000 moves against another
  thread that creates the new name, and 4,000 opens of an entry that another thread keeps changing.
  The other volume is the memory file system at `/dev/shm`, on Linux only.
- `npm test -w @rouge-kit/fs`: the same through the native module. Without a module they are
  skipped, and say so; where `CI` is set they fail instead.
