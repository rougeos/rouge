# A window whose first size comes from its document

**Status: the design for T668, 2026-12-23.** The kit coordinator has ruled on it and the apps side
agrees (section 9). The prop is written, with the renderer's patch and the compositor's 8 points
(section 8); `useDisplayScale` is not. What an app's author needs is in
[app-structure.md](../app-structure.md#a-window-that-opens-at-its-documents-size).

**How claims are marked.** **(R)** read in our code, on main or on T590's branch, and not run.
**(P)** proposed here. **(C)** conjecture, as the design was written.

The owner's words, on Preview (T643, 2026-12-23): "Also, I think the default should be that the
window opens at the exact size of the image, except for content under the window min size (in which
case we see space around)."

## In short

- An app writes one prop: `<Window initialContentSize={{ width, height }}>`, in points of content.
  The framework adds the title bar and the insets around it.
- The value that counts is the last one given before the window is first shown. After that the
  window keeps its size, and a later value does nothing.
- A size the person set wins over it. It wins over `kit.size`. `kit.minSize` and the room on the
  screen bound it.
- A point and a screen pixel are kept apart. The prop is in points. An app that wants one image
  pixel on one screen pixel divides by the display's scale, which it cannot read today: a hook is
  proposed.
- **Two things differ from what was expected.** A picture too big for the screen should keep its
  shape, or nearly every camera photo opens with bands at its sides (section 2). And a window for
  each document needs several windows in one app, which the framework does not have (section 5).

## 1. What an app writes

```tsx
export const PreviewWindow: FC<PreviewWindowProps> = props => {
  const { document, onClose } = props;
  const { contentSize, isLoading } = useDocument(document);

  return (
    <Window initialContentSize={contentSize} isLoading={isLoading} onClose={onClose}>
      <Preview />
    </Window>
  );
};
```

```ts
/** The size of the window's content when it is first shown, in points: the area inside its title
 *  bar and insets, which the framework adds. The last value given before the window is shown
 *  counts; a later one does nothing. Leave it out for the size in the package file. */
readonly initialContentSize?: ContentSize;

interface ContentSize {
  readonly width: number;
  readonly height: number;
  /** Whether a size too big for the screen is made smaller in proportion, as a picture is.
   *  Otherwise each side is cut on its own, as a text document wants. Default false. */
  readonly isProportional?: boolean;
}
```

- **The name (P).** `initial` is what the library already calls a value read once
  (`initialScroll`, `initialSelection`). `default` is its word for an uncontrolled value.
- **What the content is (P).** The area of the window's `WindowContent`. In a `WindowFrame` with no
  `WindowContent`, what is under its bar; in a window with neither, the whole area the app draws in.
  A sidebar, a toolbar and the insets are outside it, whatever their sizes are.
- **A value that is not a size** (zero, negative, not finite) counts as none given, and a line in
  the app's log says so.
- **A later value.** In development, one line a window says that the size came after the window was
  shown and was not used. It is said once, because an app that replaces the document in its window
  changes the value for a good reason.

### Beside the package file

| | `kit.size` | `kit.minSize` | `initialContentSize` |
| --- | --- | --- | --- |
| Says | the first size of any window of the app | the smallest a window may be | the first size of this window |
| Measures | the whole window, title bar included (R) | the whole window, title bar included (R) | the content only |
| Known | before the app runs | before the app runs | once the document is read |

The two measures differ on purpose. An app knows its picture's size, not the height of our title
bar. Preview's sample adds 44 and 8 points by hand today (R), and that sum breaks when the bar
changes.

**Which size a window opens at**, the first that is given:

1. `--size` on the command line, which is for development and tests;
2. the size the person gave this window, when the app restores it (section 4);
3. `initialContentSize`;
4. `kit.size`;
5. the framework's own default.

## 2. What bounds it

In this order, on the whole window:

1. **The room on the screen:** the display less the menu bar and the dock.
2. **The minimum.** `kit.minSize` wins over everything, also over a screen smaller than it, as
   today (R).

So a small picture opens at the minimum with space around it, as the owner asked.

### A picture that does not fit

The brief leaned to cutting the window to the screen and letting the app fit its picture inside,
with no aspect work in the framework. **I propose one step more: `isProportional`.**

Take a screen with 1440 × 820 points of room, and Preview's surroundings of 16 × 52:

| Picture, in points | Each side cut on its own | In proportion |
| --- | --- | --- |
| 6000 × 4000, a camera's | window 1440 × 820, bands of 136 at the left and right | window 1168 × 820, no bands |
| 4032 × 3024, a phone's | window 1440 × 820, bands of 200 at the left and right | window 1040 × 820, no bands |
| 6000 × 500, a panorama | window 1440 × 552, bands of 191 above and below | window 1440 × 320 (the minimum), bands of 75 |
| 1200 × 8000, a long page | window 1216 × 820, bands of 542 at the sides | window 500 × 820 (the minimum), bands of 184 |

- The owner's words allow space around a picture in one case, the minimum. Cut on its own, each
  camera photo has it too.
- The app cannot do this itself: it knows neither the room on the screen nor what the framework
  adds around the content. The framework knows both at that moment, and it is one multiplication.
- Without the field, the cut stays right for a text document: a page 800 wide and 20,000 long
  should open 800 wide.

Inside the window the app still fits its picture, in both cases: `<Image fit="contain">` in a box
no larger than the picture's own size in points. The box matters. `contain` alone enlarges a small
picture to fill the window, and the space around it would be gone.

### The edge of the room

A window cut to exactly the room touches the menu bar and the dock. Our compositor leaves 8 points
at each end when it fits a window that is too big itself (R). **I propose the same 8 here**, by
having the compositor tell every app a room that much smaller. It is a question of look.

## 3. The display's scale: a point or a pixel

**A point** is the unit of every size an app writes. **A screen pixel** is a dot of the display. At
a scale of 1 they are the same. At a scale of 2, a point is 2 × 2 pixels.

Which of the two an image pixel fills at 100% is the owner's to say (T685). The prop is the same for
both answers; only what Preview passes differs:

- one image pixel is **one point**: `{ width: image.width, height: image.height }`;
- one image pixel is **one screen pixel**: the same, each divided by the scale.

What Preview's window would be, with its minimum of 500 × 320 and enough room on the screen:

| Image | Scale 1, both answers | Scale 2, a point | Scale 2, a screen pixel |
| --- | --- | --- | --- |
| 864 × 540 | 880 × 592 | 880 × 592 | **500 × 322**, 26 of space at each side |
| 320 × 200 | 500 × 320 | 500 × 320 | 500 × 320 |
| 1600 × 1000 | 1616 × 1052 | 1616 × 1052 | 816 × 552 |

The first row is worth seeing before the choice is made: with screen pixels, an 864-pixel picture
on a display of scale 2 is under the minimum width.

**Reading the scale.** An app cannot read it today: nothing in the packages gives it (R). Proposed:

```ts
const scale = useDisplayScale(); // 1, 1.25, 2: screen pixels in a point, on this window's display
```

- Preview needs it for its picture as well as its window: `<Image fit="none">` draws an image pixel
  on a point (R).
- It is right before the window is first shown. The backend knows the scale before the first
  frame (R). The app's first render may come sooner than that (C): the window then waits for the
  render that follows the scale, so that a size worked out from a wrong one is never used.
- A size that is not whole is rounded up to a whole point: 864 pixels at a scale of 1.25 are 691.2
  points, and the content is 692 wide.

**A second display.** The window keeps its size in points when it moves to a display of another
scale. `useDisplayScale` changes, and the app draws again. With screen pixels, a picture shown at
100% then takes twice the points, or half; whether Preview keeps 100% or keeps the picture fitted
is Apps' to say. Our compositor drives one display today (R), so this is seen on macOS only.

## 4. A window that is restored

**A size the person set wins.** The framework knows because the two come separately: the size kept
for a window is its own prop (T565, which names it), and `initialContentSize` stays the
document's. An app may pass both, and the kept one is used.

What T565 has to hold for this to work (P):

- The app is told of a size only when the person set it, by dragging an edge. The first size of a
  window, and a size the framework cut, are not reported. So an app that keeps what it is told keeps
  only what the person chose.
- A window nobody resized has no kept size. Reopened, it takes its size from its document again.
- The kept size is cut to the room on the screen like any other, each side on its own.

**Kept for a window, not for the app.** Preview passes a kept size only to the window it restores
(T426, D501). A new document never opens at the size another one was dragged to.

## 5. A second document

| The case | What happens |
| --- | --- |
| The app starts with a document | `initialContentSize` sizes its window |
| The app runs with no window, and a document is opened from the dock or the launcher | the app renders a `<Window>`: the same |
| The document in an open window is replaced | the window keeps its size |
| The app removes its `<Window>`, and renders another later | a new window, sized by its own prop |
| The app replaces its `<Window>` in one commit (another `key`) | the same window, which keeps its size: it is not closed and opened again (R) |
| A window for each document, side by side | **not possible yet** |
| macOS | the same prop and the same result; each start is its own process there today (R) |

**The gap.** The apps side leans to a new window for each document, and asks the owner (T685). An app
has one window for now: a second `<Window>` is not drawn, and a line says so (R). Several windows
are step 5 of [app-lifetime.md](app-lifetime.md) (its section 3), which is designed there and not
built. If the owner chooses that, Preview waits for it; this prop does not change. Until then
Preview does not replace an open document without saying so, as a way around the missing windows
(the apps side, 2026-12-23).

A new window never takes the size of the one before it in the same process. The renderer keeps the
last size asked when it makes a window again (R), so the backend gives a window without the prop
`kit.size` after one that had it, and a check covers it.

## 6. A slow document

T590 holds a window until it has content: with no limit while the app draws nothing (D230), and up
to 150 ms from the first render when it says `isLoading`. **The size may come as long as nothing was
shown. After that the window keeps its size.**

| The size is known | The window |
| --- | --- |
| before it is shown | opens at the document's size |
| before it is shown, the picture itself later | opens at the document's size with the loading state, and the picture appears in place |
| after 150 ms, with `isLoading` | opens at `kit.size` with the loading state, and stays so; the picture is fitted inside |
| never (a broken file) | opens at `kit.size` with the error |

So **the size should come before the pixels**, and this is where the time is. The base's picture
helper can give a picture's size without decoding it (T675, by its accepted interface). Decoding a
24-megapixel photo took it 92 to 261 ms, by format. The one call the framework makes to it (T681)
should therefore be able to give the original size first, as its own step. That is a request to
T681. The apps side wants it for a new Preview window where it is needed; Quick Look keeps its one
decoding call.

**How often a size comes too late is to be measured**, as the apps side asks: each such opening
misses the exact size the owner wants. Section 7 has the measurement.

`<Image onLoad>` cannot be used for this: a window that is held is not laid out, so its pictures
are not decoded and `onLoad` does not come (R).

## 7. The checks

With a fixture app whose document size, delay and minimum are arguments. On Linux on both painters,
at scales 1 and 2. Each reads the size of the **first presented frame**, and that no later frame has
another size. All fail on main, where the prop does not exist.

| Check | Judged |
| --- | --- |
| normal, 864 × 540 | the content is exactly that; the window is that and its surroundings |
| very small, 320 × 200, minimum 500 × 320 | the window is the minimum; the picture is in the middle at its own size, not enlarged |
| too big, 6000 × 4000, 6000 × 500, 1200 × 8000 | the window is inside the room; with `isProportional` the content keeps the picture's shape down to the minimum |
| with a sidebar; with no `WindowContent` | the content is what was asked |
| in screen pixels, at scale 2 and 1.25 | the window's buffer holds the picture pixel for pixel |
| late, at 100 ms and at 2 s, with `isLoading` | the first opens at the document's size; the second at `kit.size`, and stays |
| given again after the window is shown | nothing moves; one line in development |
| a kept size with it | the kept size is used (with T565) |
| a second document, from the launcher into a running app with no window, and into an open one | the first is sized by its document; the second keeps its size |
| a window after another in the same process | sized by its own prop, or `kit.size` |
| how often the size is late (measured, not judged) | real files of each format and of several sizes, opened cold and warm: the share whose size comes after the 150 ms, with the size read first and with it read from the whole decoding |
| the cost | from the release to the first frame, against the same window without the prop |

macOS: the first three, in the test virtual machine, and that the window is centered. The real
launcher and Preview itself are looked at on the image before the task is done.

## 8. How it would be built

For the kit coordinator; nothing here shows in what an app writes. This is what was read before the
code; the code is in `crates/backend-rune/src/content_size.rs` and `first_content.rs`, and the
renderer's patch in `patches/rune/README.md` ("a held window released at a size chosen from its
content").

- **The way in.** The size travels with the batch that carries the first content, beside T590's
  `loading`, and is applied before the hold is released. On macOS a release orders the window in
  before a pending size is applied (R), so the order matters.
- **What surrounds the content.** I lean to measuring it. At the release the backend lays the
  window out once without drawing, takes the difference between the window and its content element,
  and asks for the document's size plus that. Any toolbar or sidebar is then right by itself. The
  renderer has such a layout for a window that is about to be shown (`build_for_show`) (R); that it
  works during T590's hold is to be tried first. If it does not, `WindowFrame`, `WindowContent` and
  the sidebar add up what they draw, and an app's own bar would be missed.
- **The room on the screen.** Our compositor sends it with a window's first configure (R). The
  renderer uses it only for a size it chooses itself, not for one asked later (R). Without a change,
  a picture too big for the screen would be shown too big, then cut by the compositor: a visible
  resize. It needs **a small patch to our fork**: a size asked while nothing was presented is bounded
  by the room last told. On macOS the renderer already bounds a size to the visible screen (R), and
  the size is asked with centering.
- **The compositor.** It places a window at its first frame, by that frame's size (R), so a normal
  size needs no change there. The 8 points of section 2 are one.
- **A tiled or maximized window** keeps the size for when it is let go (R).
- **Elsewhere.** On X11 and Windows a window is on screen before its first content, so the change of
  size can be seen.
- **Not looked at:** the Rust interface, and a window on the canvas (which has the size of its
  entry, so the prop would do nothing there).

In order: the prop and the size on Linux with the fork's patch and the first checks; macOS;
`useDisplayScale`; then T565's kept size and T681's early size as they land.

## 9. Ruled, agreed and open

**Ruled by the kit coordinator** (2026-12-23):

1. The name `initialContentSize`, with `--size` before it.
2. `isProportional` is built: the owner allows space around a picture only at the minimum size, and
   the app cannot compute it.
3. The 8 points at the edge of the room are told to every app by the compositor, as its own commit.
4. `useDisplayScale` is designed here, and built only if the owner's answer on T685 is screen
   pixels. It is then its own commit in T668.
5. T565 reports only sizes the person set. T681's early size is an optional step.
6. The measured layout during T590's hold is tried first, since the rest leans on it. If it does not
   work, that comes back for a ruling before any size is added up by hand.
7. The fork's patch comes with a check that fails without it.

**Agreed with the apps side** (2026-12-23):

- Preview renders its document in a `<Window>` and gives `initialContentSize` in points, in
  proportion for pictures. The framework adds what surrounds it.
- A window the person resized comes back at that size.
- With no size at 150 ms, the window opens at `kit.size` with its loading state, and the picture is
  then fitted with no visible resize.

**Open.** The owner's, already asked by the apps side in T685: a point or a screen pixel, a window
for each document or one that is reused, and a PDF's first size. For a PDF kept at 920 × 620,
Preview leaves the prop out and `kit.size` applies.
