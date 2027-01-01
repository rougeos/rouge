# Copying a folder: what Files needs from the framework

**State: accepted; the one operation is built** (T1164, 2026-12-24). How it works now is in
[packages/fs](../../packages/fs/README.md#createfolderdirectory-name--mode-). The walk is Files'.

Each line says how it is known. **Seen**: tried on made-up folders, on Linux (btrfs, which a person's home is on, ext4,
the memory file system, a container's layers) and on macOS. **Read**: in the source of Linux 7.4. **Assumed**: neither.

## The answer

- **One new operation: make a folder and get it back open.** The rest can be done on Linux with `node:fs` and the
  operations there are. On macOS Node cannot work from an open folder (seen): Files copies no folders there.
- **Asking whether one folder is inside another is not the protection.** The copy itself has to look, at each folder.
- **Two things no operation can give**: the tree as it was at one moment, and proof later that a folder is whole.

## The operation

```ts
const made = await createFolder(directory, name, { mode: 0o700 });
if (made.kind === "created") {
  made.folder; // open, as openRegularFile's file: { fd, close }
}
```

| `kind` | |
| --- | --- |
| `created` | Made, and `folder` is open. |
| `exists` | An item has the name: a file, a folder (an empty one too), a link, a broken one. Nothing is merged. |
| `unproven` | Made, but another item took the name before it was open, or it could not be opened: `reason` says which. The new folder may be left, empty. |
| `unsupported` | Nothing proves an item there: a share, a FAT stick, macOS. |
| `noSpace`, `invalidName`, `failed` | Nothing was made. A parent that was removed is `failed`, `ENOENT` (seen). |

**Known to be the one just made.** Neither system has one call for both (read; seen on macOS), so another folder can
come between the two. The operation then looks at the open folder: it must be the person's, empty, and not older
than the call.

- Seen: another program swapped the folder without a pause, 1,150,000 rounds on four file systems. The wrong one was
  opened 3,218 times. Its date of birth gave it away every time, and the right folder was never refused.
- "Empty" alone missed all 1,506 swaps for an older empty folder. It is for a volume that keeps no date of birth.
- What is left: an empty folder of the person's, made in that same moment. Nothing in it can be lost.
- With `node:fs` alone there are 36 µs between the calls, and 5 to 7 ms when Node's four threads are busy; with
  nothing between them 2 µs (seen). That, and one tested place for the look, is why it is worth an operation.

## What Files does with what there is (Linux)

| Step | With | |
| --- | --- | --- |
| List an open folder, names as bytes | `opendir("/proc/self/fd/N", { encoding: "buffer" })`, a part at a time. What is made after it began may be missing | seen |
| Know each item, and a volume mounted below | `identifyEntries(folder, names)`: `otherMount` | seen in its checks |
| Open a folder of the source | `open` with `O_DIRECTORY` and `O_NOFOLLOW`, then compare its identity | seen |
| Ask whether the destination is in the source | `stat` of `/proc/self/fd/N/..`, `/../..` and on, by `dev`, `ino` | seen |
| Copy a link as a link | `readlink` and `symlink` with bytes; a taken name is refused | seen |
| Rights and date of a folder | `copyAttributes`, then the date, once it is filled | seen |

**Never into itself.** Before it lists a folder of the source, Files compares it with every folder the copy has made,
by identity. If it is one of them, the copy stops.

- Seen: this ends all cases. The destination is inside the source, or the copy, or a part that is still being filled,
  is moved into the source meanwhile: each went on without an end. A finished part moved there was copied twice (T1175).
- Looking before the start finds only the first. Comparing the top folder misses the parts; comparing the open folders
  misses the finished ones.
- A finished part that is moved away is missing from the copy. Comparing what a folder holds with what was made in it,
  before it is closed, tells (seen, T1175).

## Each case

| Case | Comes to |
| --- | --- |
| An ordinary new folder | Done (seen). |
| The name is taken | Refused, `exists`; both as they were (seen). |
| A link in the source | Never followed (seen). Copied as a link or left out: a choice. |
| A folder above the destination is moved | Done, in the open folder at its new place (seen). Files looks and says so. |
| The destination is removed | Stops, `failed` with `ENOENT` (seen). |
| A folder of the source is moved before its turn | `missing`: the copy is not whole. An open one is read on (seen). |
| An item is moved from a part still to come to one that is done | **Not known**: the copy lacks it. Both folders' dates have changed (seen), if Files compares them at the end. |
| A name that is not text | Kept, byte for byte (seen). A FAT or exFAT stick refuses it (read), so does macOS (seen). |
| `a` and `A` in one folder, to a stick | The second is `exists` (assumed; seen on macOS). |
| Into itself or a folder in it | Refused before the start; stopped if it comes about later (seen). |

## Bounds

- **Depth**: two folders are open for each level. Node raises its limit to the most the system allows (read), and
  2,000 levels were open at once (seen). Proposed: 128 levels, counted with the bytes before anything is made.
- **A volume mounted below** the source: refused before the start, or left out and said. A btrfs subvolume, such as
  an app's cache, is a folder like any other (seen).
- **A network folder that does not answer** can hold one of Node's four threads, as it can when Files shows it (read).
- **A share or a FAT stick as the destination**: Files refuses it before the start, as it does for one file today. A
  share cannot take a file without a risk of replacing; neither gives an identity.

## A copy that stopped

What Files can say with certainty: the source is as it was, nothing was replaced, and each file was whole when it got
its name. While it runs, it also knows which items are done.

What it cannot say from the disk: that a folder is whole, that all in it is from the copy, or, after a power cut, that
the last names were kept. So Files writes down the identity of the top folder and "not finished" as it begins.

- **The final name at the start**: what stays is a folder that looks finished.
- **The final name at the end**: what stays has the other name. `moveWithoutReplacing` gives the final one, with
  the folder's identity as `item`, compared right before the move. `exists` can come after all the work.
- **Cleaning up** needs nothing new where there is a Trash: `moveToTrash` with that identity takes the whole folder, and
  what others put in it is not lost. Deleting item by item goes by name and could take another program's file.

## For Apps and the owner

When the final name is given; links; a volume below; what to say of a source that changed; and whether an unfinished
folder stays or goes to the Trash. Attributes and access lists come with
files, and with folders by `copyAttributes`. Not kept: hard links.
