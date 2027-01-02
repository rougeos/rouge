# A file or a text dragged out of a window (T1627)

A proposal, partly built (T1627, T2888). Built: `offer` on an element, on `List` items, on `Table`
rows and `IconGrid` items, with the whole selection; `takes` with `onDrop` and `onDragOver`. What is
built is described in [drags.md](../drags.md), "Out of the window", which is the word where the two
differ. Not built: the start and end of a drag, `picture`, `canMove`, a count on the picture, a drop
on the same window, reading a given file in a sandbox, the file's identity.
The dock's Trash needs no identity in the drag: it is agreed with Apps that Files acts only on files
which it itself offered in that drag.

## What there is

- `Draggable` moves an element inside its window. Nothing leaves the window.
- The renderer can start a drag that other programs take: file paths, text, a PNG, its own types,
  a picture under the pointer, copy or move, and an answer for how it ended. For a path it also
  offers the documents portal's `FileTransfer`, as GTK and Qt do.
- The renderer can also take files and text dropped from another program, and says when such a
  drag comes over an element and leaves it.

## What an app writes

The offer is data, set before the press. The app's code runs on another thread than the pointer, so
it is not asked at the moment the drag starts.

```tsx
<List items={files.map((f) => ({ id: f.path, title: f.name, offer: { files: [f.path] } }))} />

<View offer={{ text: note.body }} />          // not only rows

<View
  takes={["files", "text"]}                   // the other side
  onDrop={(dropped) => open(dropped.files)}   // { files } or { text }
/>
```

- An offer is `files` (absolute paths), `text`, a `picture` (a PNG's path), or several of them: the
  same thing in several forms.
- A pressed row that is selected drags every selected row's files; any other drags itself.
- `Table` and `IconGrid` take `offer` as a function of a row or an item.
- The start and end of a drag, so that an app can hold the disk while it lasts (`disks.keepFor`,
  specs/16): `onDragStart` and `onDragEnd` if they mean what `Draggable`'s do, else `onOfferStart`
  and `onOfferEnd`. The end says `"copied"`, `"moved"`, `"refused"` or `"canceled"`.

## What the person sees

- **The picture** is a picture of the pressed row, under the pointer (T1393). A count for several
  rows is left for later.
- **Copy or move.** Copy only, unless the app says `canMove`. A move is the other program's act: the
  app hears `"moved"`.
- **Escape** ends the drag (T1523): `"canceled"`.
- **Let go over nothing** that takes it: `"refused"`, and nothing changes. A drop on the window it
  came from is refused in the first form. A row dropped on a folder or a sidebar of its own window
  comes soon after, so nothing is built to forbid it.

## A sandboxed app

`FileTransfer` (`org.freedesktop.portal.Documents`) is the way, and nothing of our own is needed.
The source opens the files and gives them to the portal, which answers with a key. The drag offers
the key. The receiver trades it for paths it can read, under the document portal.

- **No new permission** is asked: a GTK app uses this today. So D184 is not reached, as far as the
  documents read. It has not been tried on our image.
- **The source side is there.** The receiving side of the renderer reads only `text/uri-list`, so a
  sandboxed app of ours would get paths it cannot open. That needs a change on our fork.
- **Reading only** for now. Writing should stay easy to add.

## What another app learns before the drop

What an app may learn of a drag before it is dropped is the owner's to rule, and this proposal does
not change it.

## What is left of the first form

1. Built: `offer`, `takes`, `onDrop`, with a check against another app of ours and a GTK 4 window.
2. Built (T2888): `Table` rows, `IconGrid` items, the whole selection, `onDragOver`, a panel of the
   desktop as the one that takes.
3. Later, each on its own: the renderer reads `FileTransfer` (checked in a sandbox), the start and
   end, `picture`, a count, `canMove`, drops within the window, and a sidebar list that both
   reorders and drags out.

## The second step: an offer that went stale

The offer is made when the row is drawn, so the path may name something else by the press: another
file renamed over it, or another disk mounted at the same place. The framework refuses that, not the
app's code.

```tsx
offer={{ files: [{ path, identity }] }}   // identity: from identifyEntries (@rouge-kit/fs)
```

- `identity` is what an app already keeps to know an item again. A path alone stays allowed, and is
  checked only for being there.
- **At the press** a worker opens each path without reading it and compares. Nothing of this runs on
  the thread that draws, which a slow disk would stop.
- **At the drag's start** it has passed, or there is no drag: a changed file, a missing one, or a
  check not finished. The row stays as it is. A name that does not come back as the same bytes fails
  here, since it is not found.
- **What was opened is held until the drag is over**, the handing over included, and let go at
  Escape, a refusal or a cancel. An open file keeps a volume from being ejected, and the eject names
  this app. Whether an external disk also needs the hold of `disks.keepFor` is settled by the test.
- **The test** mounts another file system at the offered path between the drawing and the drag, and
  renames another file over it. Both give no drag.

To settle first: whether the identity tells two mounts apart on FAT and exFAT, whose file numbers
are made up at each mount. If it does not, the offer also needs the mount's own number.
