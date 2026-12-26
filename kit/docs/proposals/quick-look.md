# Quick Look: what an app calls, and what the framework lacks

**State: partly built** (T102). Built: the panel in the caller's own window
(`packages/components/src/quickLook.tsx`), and Space from a focused list. The rest is still
proposed, and its motion waits for the owner.

Accepted by the kit coordinator on 2026-12-23.
Kit's part only: the panel's look and its first sample are the Files app's (T650), decoding is the
base system's (T640), and the path of decoded pixels is T642.

Everything about our code was read on `main` at `5b2fd15d2`, not run. **(D)** marks Apple's public
documentation. "The caller" is the app whose files are shown.

## 1. The interface

A component, like `Popover` and `Window`. Rendering it shows the panel, new props update it, and
removing it dismisses it. There is no `show()` to call in the wrong order.

```tsx
import type { OpenFile } from "@rouge-kit/fs"; // T690: a descriptor and `close`

export interface QuickLookItem {
  /** Names this content, not the file: give another id when the file's content changes, also when
   *  it is replaced under the same name. While the id stays the same, the file is not read again. */
  readonly id: string;
  readonly name: string;
  /** Its MIME type as the caller knows it: a hint. The decoder trusts only the bytes. */
  readonly kind: string;
  /** A small picture the caller already holds, shown until the file's own is ready. It stays the
   *  caller's: the panel never releases it. */
  readonly thumbnail: DecodedImage | undefined;
  /** Opens the file, read only. Called at most once each time the item is shown; the framework
   *  closes the file, also when it comes after the item or the panel has gone. `signal` fires when
   *  the item is no longer shown: an open that is still waiting can stop. */
  readonly open: (signal: AbortSignal) => Promise<OpenFile>;
}

export interface QuickLookProps {
  readonly item: QuickLookItem;
  readonly testID?: string;
  /** The person asked, in the panel, for the item before or after. */
  readonly onStep: (by: -1 | 1) => void;
  /** The person asked, in the panel, to open the item with its app. */
  readonly onOpen: () => void;
  /** Dismissed. The panel draws nothing from here on; the caller removes it. */
  readonly onClose: () => void;
}
```

In Files:

```tsx
const [isLooking, setLooking] = useState(false);
const { item } = useQuickLookItem(path, selected); // Files' own controller

useCommandHandler(ShowQuickLook, () => setLooking(!isLooking), { isEnabled: item !== undefined });

{isLooking && item && (
  <QuickLook item={item} onStep={selectNext} onOpen={openSelected} onClose={() => setLooking(false)} />
)}
```

- **The caller owns the selection.** The panel never moves it. `onStep` is a request: the caller
  selects another row, or does nothing at the end of the list. Files also clears `isLooking` when
  nothing is selected, so that a later selection does not bring the panel back.
- **An open file, never a path.** `open` returns a file that is already open. It is a function and
  not a handle, so that holding an arrow key opens nothing for the items passed over, and so that
  one side, the framework, always closes it. Anything but a regular file is refused.
- **The thumbnail is pixels,** T642's `DecodedImage`, which the caller holds and the panel never
  releases. Files' stored thumbnails are private to Files (T636), so no cache path is ever handed
  over.
- **The sample needs no file.** Reading and decoding sit in a controller of the framework's. A
  canvas entry replaces it with `<Fakes>` and gives generated pictures; the interface is the same.

## 2. The three answers to T651

| The panel is drawn in | What `<QuickLook>` does |
| --- | --- |
| The caller's own process | Draws the panel itself, over the caller's window. Only the decoder is another process. |
| The running Files process | Draws nothing. It holds one connection to Files for as long as it is mounted, sends each item's name, kind, thumbnail and open file, and turns what comes back into the three handlers. |
| The desktop | The same, with the desktop's shell at the other end. |

The interface holds for all three because the props are data and three handlers. Its limits:

- **No `children`.** An app cannot draw its own preview inside the panel, since elements do not
  cross to another process. An app that adds a kind needs a registered previewer (section 7).
- **On macOS and in the canvas only the first can work:** there is no Files process or shell of ours
  there. So the drawing in the caller's process is needed whatever the answer, and it can be built
  first without settling T651.
- **The Files process may not be running.** The interface still holds, but the first panel then
  waits for a start, and the figures of section 6 would be missed.

## 3. The rules, and what makes them hold

| Rule | How |
| --- | --- |
| A late picture never replaces a newer item | The picture's state belongs to a part keyed by `item.id`. Another id removes that part, so a late result has nowhere to go. From A to B and back to A, the second A is a new part with a request of its own, and the first A's result is dropped. Across processes each message carries the number of that showing, not the id. |
| A late picture never reopens a dismissed panel | Only the caller's render shows the panel. A result can change a mounted panel and cannot mount one. After `onClose` it draws nothing until removed and rendered again, as `Window` does (`window.tsx:18-21`). |
| A late open leaves no file open | The framework closes a file that arrives after its item or the panel has gone. |
| A late press never acts on another item | An `onOpen` or `onStep` asked for an item that is no longer shown is dropped. |
| The caller closes or crashes | In its own process, the panel is part of its window. Elsewhere, the panel lives as long as the connection, which the kernel closes when the caller ends, however it ends. |
| Two callers at once | Each mounted `<QuickLook>` is its own showing and can name no other. A window has one; a second is not drawn, and a line says so. If the design allows one panel on the screen, the older caller gets `onClose`. |
| The panel's process dies | The connection ends, and the caller gets `onClose`. The keyboard never left the caller, so nothing has to be given back. Space starts again. |

## 4. The keyboard

**The focus stays in the caller,** on the list, while the panel shows. The panel's own controls take
presses and never the focus.

- **Space** shows and dismisses (D). It is a standard command, `ShowQuickLook`, handled by the caller
  in the list's scope. While a name is being typed in the list, Space is a part of the name.
  (Corrected 2026-12-23: this page said that Space already got there. It did not: gap 10.)
- **Escape** dismisses. No table claims it, so it reaches the commands too. `<QuickLook>` handles it
  while mounted, so an app cannot forget it. In a window with a Cancel button the key never got to the
  commands: the button took it, and one Escape closed the dialog with the panel (found by T1070). So the
  panel also hears it as an overlay (`onDismiss`), before anything under it.
- **Up and Down** stay the table's own (`selectable.ts:102`): the selection moves, the caller
  renders another `item`. Left and Right, which step in Apple's panel (D), are free in a table.
- **A field keeps its keys.** A space in a focused field is text, and Escape there is the field's
  (`commands.md`, "Keys", step 1; `searchField.tsx:47`).
- Quick Look and its dismissal (`CloseQuickLook`) are standard commands (`standard.ts`), so that
  every app has one title and one key. Command-Y (D) is not bound: it fits macOS only, and elsewhere
  it is Redo.

## 5. What the framework lacks

A panel **inside the caller's window** needs no new primitive. An overlay that is not `modal` leaves
the focus and the presses to what is under it (`backend-rune/src/overlay.rs:107`), and is not closed
when the window loses the focus (`overlay.rs:48`). Gaps 1, 2 and 10 are all the sample could want.

| | Gap | Where | Smallest fix |
| --- | --- | --- | --- |
| 1 | An `Image` takes a path or a file's bytes, not decoded pixels | `react/src/image.tsx:15` | Done (T642). The panel takes them (T102); the file's own picture is still decoded in the app until T681 |
| 2 | Holding Space shows and hides the panel at each repeat | The `key` event had no repeat bit (`keys.rs:13`); the match already honors one (`stroke.ts:51`) | Done (T102, step c): the renderer tells a key handler (`key_repeat`), so the event carries it and no patch was needed |
| 3 | A panel that leaves its window takes the keyboard | A window's popup always asks for a grab (`popups.rs:458`) | A field on `overlay` that asks for none. Not `modal: false`: a menu held open is that too |
| 4 | It cannot be centered over the window | An overlay with no anchor stays inside (`popups.rs:237`), and no side means "over" (`popups.rs:399`) | A centered placement; the renderer has one |
| 5 | Overlays in their own surface are off, and not in the image | `overlays.md`, T535 | T535's own list |
| 6 | An app cannot read the room on the screen, to size a large picture | No request for it in `packages/react` or `protocol.md` | A read of the usable area |
| 7 | An entrance from the row's place | `native.rect` takes an element (`reconciler.ts:1234`), and a table's rows are the core's | A row's rect by its key. Only if the owner wants that motion |
| 8 | Drawn by another process, it cannot be placed over the caller's window | The compositor has no way for one app to name another's window | A small protocol. In the desktop, a `ShellSurface` with `keyboard="never"` works today without it, placed against the screen |
| 9 | An open file cannot be handed to another process | Nothing in `kit/` sends one: a launch carries paths (`opens.md`), the system helper lines of JSON | One call in the native module. The decoder needs it in every answer, so its form follows T640 |
| 10 | Space never left a focused list: the renderer keeps it for pressing the focused control, and drops it when that has no press. And once it leaves, a name with a space could not be typed to find it | `view.rs:509` leaves Space out of `*`; type-select's time is in `selectable.ts` | Done (T102, step b): the list claims Space, gives it to type-select within a second of the last letter, and hands it on otherwise |

**A real second window is not proposed.** An app has one window (`reconciler.ts:335`), and our
compositor gives every new window the keyboard (`compositor/src/state.rs:1900`). A popup of the
caller's window (gaps 3 to 5) stays above it, goes with it and takes no focus. Its price: the person
cannot move or resize it as a window, which Apple's panel allows (D).

**Never blank (T590).** All that the first frame needs is in `item`, so it is drawn in the first
commit: the panel, the name, and the thumbnail enlarged, or the kind's icon if there is none. A
picture that takes long gets a progress mark; one that fails gets its reason in words. The former
item's picture is never kept under the new name. `Image` already drops it when its source changes
(`backend-rune/src/image.rs:175`), so the thumbnail lies under it to avoid an empty moment.

## 6. What is measured

The bars are proposals, not measurements. Median of 20, on the CPU painter and on the GPU painter.

| From the key press to | Bar | What is known |
| --- | --- | --- |
| The panel's first frame, name and thumbnail in it | 33 ms, worst 50 ms | A menu in its window: 23.8 ms (CPU), 26.3 ms (software GPU). In its own surface: 32.0 and 52.9 ms (`overlays.md`) |
| The picture, for a 24-megapixel JPEG | 100 ms with the decoder running, 200 ms when it must start | T640, on the x86_64 test machine: 131 to 144 ms to decode it at full size, 3 to 7 ms of a file's time for the sandbox. The bar is for the first picture at the panel's size and the display's scale, which is not measured yet; full size may follow later and has no bar |
| The next item's name and thumbnail | 33 ms | |
| The next item's picture | 100 ms; 33 ms if it was decoded ahead | As the second row |

- In its own surface, the software GPU misses the first bar today. A real GPU's figure decides.
- Two counts must be zero: frames with one item's name over another's picture, and frames with an
  empty panel. A check delays the decoder and steps through items to provoke both.
- The menu's trace (`KIT_OVERLAY_TRACE`) and the pictures' (`KIT_IMAGE_TRACE`) give most of it.

## 7. For the owner (Q163), not answered here

1. Does the panel stay inside the window at first, or may it leave it from the start?
2. Can it be moved, resized or made full screen?
3. Is its size fixed, or does it follow each picture's shape?
4. Which kinds come first after images, and what do a folder and an unknown kind show?
5. With several items selected, does it page through those only, or through the whole folder?
6. What does it offer besides the picture: zoom, open with, share, markup?
7. Can another app add a kind, and how is its previewer confined?
8. Does it appear with a motion, and from where?
9. When its caller's window goes behind another app's, does the panel go with it?
10. Should holding Space show the panel only while it is held?

Who ships the panel is T651, also the owner's.

Sources (D): Apple's Mac User Guide, "View and edit files with Quick Look", and "Mac keyboard
shortcuts", both read on 2026-12-23. The guide names Space and the close button for dismissing; it
does not mention Escape, which is the board's (T650).
