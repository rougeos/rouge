# A file or a text dragged out of a window (T1627)

A proposal. Nothing here is built.

## What there is

- `Draggable` moves an element inside its window. Nothing leaves the window.
- The renderer can start a drag that other programs take: file paths, text, a PNG, its own types,
  a picture under the pointer, copy or move, and an answer for how it ended. For a path it also
  offers the documents portal's `FileTransfer`, as GTK and Qt do.
- The renderer can also take files and text dropped from another program. The framework offers
  neither side.

## What an app writes

The offer is data, set before the press. The app's code runs on another thread than the pointer, so
it is not asked at the moment the drag starts.

```tsx
<List
  items={files.map((f) => ({ id: f.path, title: f.name, drag: { files: [f.path] } }))}
  onDragEnd={(ids, result) => {}} // "copied", "moved", "refused" or "canceled"
/>

<View drag={{ text: note.body }} />          // not only rows
<View
  takes={["files", "text"]}                   // the other side
  onDrop={(dropped) => open(dropped.files)}   // { files } or { text }
/>
```

- An offer is `files` (absolute paths), `text`, a `picture` (a PNG's path), or several of them: the
  same thing in several forms.
- A pressed row that is selected drags every selected row's files; any other drags itself.
- `Table` rows and the icon grid's items take the same `drag` field.
- `onDragStart` and `onDragEnd` let an app hold the disk while the drag lasts (`disks.keepFor`,
  specs/16).
- The prop `drag` is taken (an element that springs back). The names to settle: `offer` or
  `dragData`.

## What the person sees

- **The picture** is a picture of the pressed row, under the pointer (T1393). A count for several
  rows is left for later.
- **Copy or move.** Copy only, unless the app says `canMove`. A move is the other program's act: the
  app hears `"moved"`.
- **Escape** ends the drag (T1523): `"canceled"`.
- **Let go over nothing** that takes it: `"refused"`, and nothing changes. A drop on the window it
  came from is refused too, unless a later need says otherwise.

## A sandboxed app

`FileTransfer` (`org.freedesktop.portal.Documents`) is the way, and nothing of our own is needed.
The source opens the files and gives them to the portal, which answers with a key. The drag offers
the key. The receiver trades it for paths it can read, under the document portal.

- **No new permission** is asked: a GTK app uses this today. So D184 is not reached, as far as the
  documents read. It has not been tried on our image.
- **The source side is there.** The receiving side of the renderer reads only `text/uri-list`, so a
  sandboxed app of ours would get paths it cannot open. That needs a change on our fork.
- **Read only, or read and write?** The renderer asks for reading only. D239 gives read and write for
  a file a person gives from Files. Whether a drag is such a gift is a question for the coordinator.

## What another app learns before the drop

As the compositor has it now (`desktop/compositor/src/pasted.rs`): the rule for what is copied does
not cover what is dragged. A window under the pointer is offered every type and may read each one
before any drop. This proposal does not change that; it is the owner's to rule.

## The smallest first form

1. `drag` on an element and on a `List` item (files and text), `onDragEnd`, and `takes` with
   `onDrop`. No renderer change.
2. A check: a test app's row dropped on a second test app and on a GTK 4 window (unpacked as the
   toolkit check does it), one drag let go over nothing, one ended by Escape.

Then, each on its own: the renderer reads `FileTransfer` (checked in a sandbox), `Table` and the
icon grid, `picture`, `canMove`, and a sidebar list that both reorders and drags out.
