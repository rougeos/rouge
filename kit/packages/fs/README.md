# @rouge-kit/fs

Changes to a person's files that Node's own calls cannot make safely. One today: renaming an item
without ever replacing another ([D505](../../../decisions/D505-rename-without-overwriting.md)).
Everything else an app does with files is `node:fs`. It runs in the app, with the app's own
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

## Platforms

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

The operation is `kit_core::fs::rename_without_replacing` (`crates/core/src/fs.rs`), with the same
results as `Result<(), RenameError>`. It blocks, as `std::fs` does: call it away from the interface
thread. The Rust interface's crate (`crates/kit`, not started) will export it.

## Checks

- `cargo test -p kit-core fs::`: the operation, with 4,000 renames against another thread that
  creates the new name.
- `npm test -w @rouge-kit/fs`: the same through the native module. Without a module they are
  skipped, and say so; where `CI` is set they fail instead.
