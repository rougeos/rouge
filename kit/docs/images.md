# Images

`Image` draws a picture from a file, from bytes or from pixels already decoded, fitted to its box
(tasks T252 and T642). The box comes
from its style alone, so nothing moves when the picture arrives or fails; until its first picture
can be drawn, and when one fails, the element draws what its style draws. Reading and decoding never run
on the frame's path, and a picture is held at the size it is drawn at, not the file's.

## What a developer writes

```tsx
// Props.
interface WallpaperProps {
  readonly path: string;
}

// Style.
const Picture = tiwi(Image)`
  w-full
  h-full
  bg-[#3d4a5c]
`;

// Component.
export const Wallpaper: FC<WallpaperProps> = props => {
  const { path } = props;
  return <Picture source={{ path }} fit="cover" isDecorative />;
};
```

The Rust form, proposed (only `tiwi!` and the core's types, `kit_core::image`, exist in Rust
today; the rest is designed in spec 13, section 5):

```rust
// Props.
pub struct WallpaperProps { pub path: PathBuf }

// Style.
tiwi! {
    Picture = Image "
        w-full
        h-full
        bg-[#3d4a5c]
    "
}

// Component.
pub fn wallpaper(props: &WallpaperProps) -> Element {
    Picture::decorative(Source::path(&props.path))
        .fit(Fit::Cover)
        .on_error(|e: &ImageError| match e.kind {
            FailKind::NotFound => log::info!("no wallpaper at {}", props.path.display()),
            _ => log::warn!("wallpaper: {}", e.detail),
        })
        .into()
}
```

In Rust the constructor takes the name or says the picture is decorative
(`Picture::labeled(source, "…")`, `Picture::decorative(source)`), as the TypeScript union does.

| Prop | Values | Meaning |
| --- | --- | --- |
| `source` | `{ path }`, `{ bytes }`, `{ pixels }` | A file, the bytes of one (a `Uint8Array`), or a `DecodedImage` ("Decoded pixels", below). |
| `fit` | `contain` (default), `cover`, `fill`, `none` | Whole, with spare space on two sides; covering the box, the overflow cropped; stretched to the box; at its own size, a pixel a point, cropped by the box. |
| `align` | `center` (default), `top`, `bottom`, `left`, `right`, `topLeft`, `topRight`, `bottomLeft`, `bottomRight` | Where the picture sits when it does not fill the box (`contain`, `none`), or which part is kept when it is cropped (`cover`, `none`). |
| `label` or `isDecorative` | a string, or `true` | What the picture shows, for assistive technology; or it says nothing (role none). One of the two, never both: giving neither does not compile. An empty label is warned of. |
| `onLoad` | `({ width, height }) => void` | The next frame draws the picture, and so does every frame with what the app changes in answer; its own size in pixels. |
| `onError` | `({ kind, detail }) => void` | It cannot be drawn. `kind` is one of `notFound` (no file at the path), `unreadable` (permissions, not a regular file, a read error), `unsupported` (not a format we decode), `corrupt` (a broken file of a format we decode) and `tooLarge` (over the limits); `detail` is text for a log, not to branch on. Both are also printed on standard error. |

`className`, `style`, `testID` and children work as on a view. Children are drawn over the picture
(a caption, a badge).

## How it behaves

- **The box.** Give the element both sides in its style, or one side and an aspect ratio
  (`aspect-video`, `aspect-[4/3]`). The picture's own size never sets the box. An image without
  either is warned of in development and laid out as an empty view would be; it is never refused.
- **Loading and failure.** Until its first picture can be drawn, and when one fails, the element
  draws its style alone (`bg-*`, a border): that is the placeholder and the fallback. `onError` lets
  an app put something else there.
- **Another picture in the same element** takes the place of the one before it when it can be drawn,
  with no empty frame between them (T1146). Until then the one before stays, fitted as the new one
  is to be. An app that wants the box empty meanwhile gives the new picture an element of its own,
  with a `key`. Both pictures are held for that time.
- **Style.** Corners (`rounded-*`) clip the picture; opacity, shadows and blur apply as on any view.
  A border is drawn over the picture, along its edge, and takes no room from it.
- **Off the frame's path.** Files are read and pictures decoded on the renderer's decoder threads.
  A frame draws what is ready. An app's first frame does not wait for its pictures. On a GPU a
  picture with a side over 512 pixels also goes up on a thread of the renderer's, after it is
  decoded: only then is it drawn, told by `onLoad` and `shown` to inspect, and only then does
  inspect's `idle` answer (T1146). It is waited for 2 s at most, in case the GPU was lost: it is told
  as loaded then all the same, with a line on standard error. A picture of 24
  megapixels (6000x4000, 96 MB at four bytes a pixel) is drawn 14 to 54 ms after it was decoded on a
  hosted macOS machine's GPU, and 28 to 76 ms on a software one. The frames meanwhile are as many as when
  it was not waited for (204 and 206 in the same time, on the software one). In an element that had
  another picture, both are held until then.
- **Held at the drawn size.** A fitted picture is decoded straight to its box at the display's
  scale, with no smaller levels, and its copy in memory is dropped once it is on the GPU (it is
  decoded again from its source if the GPU loses it). A 5K file (5120x2880) as a wallpaper on a
  2560x1440 display at scale 1 is held as 2560x1440: 14.7 MB, against 59.0 MB at the file's size
  (78.6 MB with smaller levels, twice that with a copy kept in memory). While it decodes, PNG needs
  only the output and a few rows, and JPEG no full-size RGBA buffer; WebP decodes whole first. A
  picture with `fit="none"` is decoded at its own size.
- **A box that changes size** is decoded for again once it has been still for 200 ms, and only
  when it has grown past what is held or fallen below half of it on both axes; until the new one can
  be drawn, the held picture is drawn scaled. One timer at most is pending for all of a window's pictures while
  boxes move, however many pictures and frames.
- **The kind of a failure** is found from the source, on a thread of its own and only once a
  picture has failed: the decoder's error is text and says as a fact only whether a file was
  missing. The file is opened and its start read (up to 1 MiB); the renderer's header probe says
  its format and whether its size is within the limits; where no header is recognized, its first
  bytes say whether it starts as a format we decode does (then `corrupt`) or not
  (`unsupported`). A decode that fails inside a sound header (a truncated payload) is `corrupt`.
- **One decode for one source at one size.** Elements with the same source, fit and box share one
  picture (an alignment does not change it). Bytes are held by the array's identity, not its
  content: keep one `Uint8Array` (in state, a memo or a constant) rather than making one at each
  render, which hands the bytes over again and decodes them again. They cross from JavaScript to
  the native module once, beside the batches, and are dropped after the batch in which no element
  uses them any more.
- **A file changed on disk** changes nothing: the picture read first stays until no element shows
  that source, and the next element reads the file again.

## Decoded pixels

A file that is not trusted is decoded in a process of its own, confined, and only its pixels come
back. The app makes a picture of them and gives it to an `Image`, or to a table for a row's icon
(`TableColumn.picture`):

```tsx
const made = decodedImage({ width, height, rgba });
if (made.kind === "decoded") {
  thumbnails.set(path, made.image);
}

<Image source={{ pixels: made.image }} label={name} />
```

- **What it takes.** `rgba` is four bytes a pixel (red, green, blue, alpha), the alpha straight and
  not premultiplied, the top row first, with nothing between the rows. The colors are **sRGB**: the
  decoder converts. A color space would come later as a field of `DecodedPixels`, absent meaning
  sRGB as now.
- **It is untrusted data, and nothing on this path decodes any format.** The answer is a union:
  `decoded` with the picture, or the kind of the refusal, so a picture that exists can be drawn.
  `corrupt`: a side that is zero, negative or no whole number, or a length that is not width × height
  × 4 (checked arithmetic). `tooLarge`: a side over 8192 pixels, more than 128 MiB, or more than
  256 MiB with every other picture the process holds this way. A refused picture leaves nothing
  behind.
- **One copy.** `decodedImage` copies the pixels once, to the native module, where the renderer shares
  them. The app's array is not kept: let it go, or write the next picture into it, which changes no
  picture made before. An element or a record names the picture by a number, so nothing of its
  pixels crosses again at a render.
- **How long they live.** While something holds them: the `DecodedImage`, an element or a row that
  shows it, a batch on its way. The JavaScript engine is told their size, so it collects dropped
  pictures as the memory they are and not as the small objects it sees. It still collects when it
  chooses, so a viewer that goes from one large picture to the next calls `release()` on the one it
  leaves. A thumbnail does not need it.
- **`release()`** lets go at once. What shows the picture keeps it until its next render, so it may
  be called in the handler that sets the next picture, with no empty frame between. Given to an
  element or a row after that, it draws nothing: an `Image` its box alone, with `notFound` to
  `onError`; a table's row its icon. A development build says so once on standard error.
- **Drawn by the frame that is given them.** There is no loading state, so a picture that arrives
  replaces what stood there with no frame of neither.
- **The size to ask for** is the size drawn: the box in points times the display's scale
  (`useDisplayScale()`), each side rounded up. A larger picture is scaled down by the GPU from its
  full size with no smaller levels, which costs its whole memory and is less even than a decode at
  the right size; a much larger one shimmers.
- **A new picture is a new object.** The object is what an element and a table compare. Give the same
  one for the same picture (keep it, do not make it at each render) and nothing is sent; give another
  under the same row and that row alone is sent again, and the first one's pixels go with it.

In Rust an app holds what `kit_core::image::put_pixels` answers, an `Arc<Pixels>` or the kind of the
refusal, and names it by its number; the rest is the same.

What the pixels cost, measured in the test app on Linux (`decoded_pixels.py`; the process's private
memory after a collection, the app's array let go):

| A picture of | Its pixels | Held | Shown |
| --- | --- | --- | --- |
| 2000 by 3000 | 24 MB | once, in the core | twice (1.8 to 2.05 times): the core's and the painter's, which is the texture on a GPU and a page of the CPU painter's without one. Taken away and released, it leaves nothing. |
| 32 by 32 | 4 KiB | once, in the core, with about 480 bytes of objects (2,000 of them; the process grows by 9 KiB each while they are made, the holes the app's arrays leave) | a table's row takes the same pixels again in the page that the window's small images share. 60 rows in view are under 1 MB. |

While `decodedImage` runs, and until the app's array is collected, the array is one more. 200 pictures
of 4 MiB made and dropped one after another, 800 MiB with no `release()`, never held more than
48 MiB at once. The allocator may keep up to 64 MiB of free room after such a run, and uses it for the
next.

### A picture at the size it is shown

An app that makes its picture (a page, a drawing) asks for it at the size of its box, and again when
that changes. `useViewSize` gives the box in points. With `when: "settled"` a window whose edge is
dragged asks once, when the drag rests; the picture held is stretched meanwhile.

```tsx
export const usePagePicture = controller(function usePagePicture(box: RefObject<HostNode | null>, page: number): DecodedImage | undefined {
  const size = useViewSize(box, { when: "settled" });
  const scale = useDisplayScale();
  const [picture, setPicture] = useState<DecodedImage>();

  // Whole pixels: a box that changes by less than one asks for nothing.
  const width = size && Math.round(size.width * scale);
  useEffect(() => {
    if (width === undefined) return;
    const request = new AbortController();
    // The app's own; it answers `undefined` when it is cancelled.
    void drawPage(page, width, request.signal).then(p => {
      if (p) setPicture(p);
    });
    return () => request.abort();
  }, [page, width]);

  return picture;
});
```

`width` is `undefined` in the first render, before there is a layout, so nothing is asked for at a
size that is then replaced. An `Image` given a file or bytes does all of this by itself.

For a window that opens on such a picture, give `<Window isLoading={!picture}>`. The window then waits
for it, 150 ms at most, and the size and the scale are known meanwhile: a picture made in that time is
in the first frame. With `initialContentSize` the size is the one the window opens at. When that is read
from the file, mount the box in the render that gives it: one there before is told its size in the
window as it was, and a picture is asked for that nobody sees.

### Our own drawings

The library's icons in colors (`drawnIcons`: a folder, the kinds of file) are SVGs that our own code
writes, since a folder's colors follow the accent. `drawOwnSvg(svg, side)` makes the pixels of one, a
`DecodedImage`, at once and on the thread that asks (`@rouge-kit/react/own-svg`,
`crates/backend-rune/src/own_svg.rs`). So a row's icon is there in the row's first frame, and ten thousand
rows name the same few pictures.

- **Not for a file, and not for an app.** What came from outside is decoded in the confined process
  ([packages/pictures](../packages/pictures)). A text over 32 KiB is refused (our largest is 7 KB), and
  so is a drawing that is not square. It is no part of what `@rouge-kit/react` exports.
- **What it costs**, on a hosted arm64 runner, each the middle of eight drawings:

  | The tile, in points | At scale 1 | At scale 2 |
  | --- | --- | --- |
  | 16 | 0.3 ms | 0.4 ms, 6 KB |
  | 48 | 0.7 ms | 2.6 ms, 56 KB |
  | 64 | 1.4 ms | 4.3 ms, 100 KB |
  | 96 | 2.6 ms | 9.3 ms, 225 KB |

- **`useDrawnIcons` of the library is what draws them**, for `Table`, `List`, `IconGrid` and `FolderIcon`:
  one picture for each icon, size, accent and scale, whoever shows it.
- **All in the frame that first shows them.** A control draws what it asks for before that frame, which
  comes later for it: a late frame is preferred to one with empty places (D70). A folder with six kinds of
  file that opens in the grid at 96 points, with nothing drawn yet, from the press to the frame with its
  tiles (`tests/bench/drawn_icons.py`, the middle of @ROUNDS@ on one hosted runner):

  | | Scale 1 | Scale 2 |
  | --- | --- | --- |
  | signs | @S1@ ms | @S2@ ms |
  | drawings | @D1@ ms | @D2@ ms |

  All 14 kinds at 96 points and scale 2 would take about 130 ms. Drawing them a few in a frame, the rest
  later, was tried: the first tiles came sooner, the last icon no sooner, and pages opened with holes.
- **What is kept.** Of the sizes that no control shows any more, the last two stay, so that a person who
  goes from the list to the grid and back, or opens a window again, does not wait for the same drawings.
  Of the grid's sizes they weigh 4.6 MB at the most, at scale 2 with all 14 kinds at 96 and at 64 points;
  six kinds, 2 MB.

## Formats

PNG (and APNG's first frame), JPEG, WebP and SVG, and also GIF, BMP and ICO: all decoded by what
the renderer already links (no library was added for images). Color profiles are converted to
sRGB and EXIF orientation is applied. Animated GIF and WebP show their **first frame only**. SVG
`<text>` is not drawn (the text of an SVG would need the app's fonts). AVIF, JPEG XL and HEIF are
not decoded. Sources up to 8192 pixels a side.

## On the wire and in inspect

The element's kind is `image`, its prop `image` (`docs/protocol.md`). Bytes go through the native
module's `putBytes(id, data)` and `dropBytes(id)`, and the prop names them by number. Its events
are `load` and `loadfailed`. The inspect interface gives an image its role (`image`), its label,
its fit as its value and its state among its states: `loading`, `shown` or `failed`. A decorative
image is not in the accessibility tree, so not in inspect's.

`KIT_IMAGE_TRACE` prints a line per settled picture, per picture asked for (`request`), per large
picture on its way to the GPU (`upload`) and per settle timer started (`docs/environment.md`).

## Later, not built

- **A URL source** (`{ url }`): fetched off the frame's path into the same cache, under a policy
  of which hosts an app may reach, which is the system's to set.
- **A background that waits for its picture.** A shell surface could stay hidden until its
  pictures are ready, for at most a bound (1 s), so that the hand-over from the start-up picture is
  to the wallpaper and not to a flash of its plain color. It belongs to the hand-over's own task.
  Today the background shows its plain color, then the wallpaper.
- **Animations**, more formats, a picture that follows its file on disk.

## Checks

- `crates/core` (`cargo test -p kit-core`): the prop and its defaults, every alignment, the size a
  picture is held at and when a resize decodes again, the bytes kept and dropped, the warnings,
  the kind of a failure from what was found, and the signatures of the formats we decode; for
  decoded pixels, every size and length that is refused, the bounds, one copy held while a batch, an
  element or a record has it, and the shape fitted in a box.
- `packages/react/test/decodedImage.test.mjs`: what an `image` prop, a record and a template carry of
  a decoded picture, refused and released ones.
- `packages/components/test/decoded_pixels.py`, the part `decoded-pixels`: the fits, the array
  written over and given away, the release, what a page of 2000 by 3000 costs, and 200 pictures of
  4 MiB dropped with no release. `table_pictures.py`, the part `table-pictures`: pictures in a table's rows.
- `packages/components/test/drawn-icons.test.mjs`: our own drawings in rows and tiles: each drawn once,
  there in the first frame, and let go but for the last two sizes. `drawn_icons.py`, the part `drawn-icons`: each beside the same SVG drawn by the
  renderer alone, at three scales. `tests/bench/drawn_icons.py`: what they cost beside signs.
- `packages/components/test/images.py`, the behaviour part `images` (second shard), under sway:
  cover crops the sides, contain letterboxes, cover aligned left keeps the left end, a missing
  file draws the box alone and says why, each failure's kind (a missing file, a corrupt one,
  bytes that are no picture, a folder, a header over the limits), bytes draw as the file does,
  two elements of one source at one size draw from one picture, another source in the same box is
  drawn (given to the same element, and to a new one with its `testID`), a box widened through 30 sizes
  is decoded for once after it stops with its timers bounded, and inspect gives the state and the
  fit.
- `packages/components/test/large_images.py`, the part `large-images`, in a window drawn on a GPU, with
  files of 24 megapixels: what an app draws at `onLoad` is never in a frame without the picture; another
  file, and a larger decode for a box that has grown, never leave an empty frame; a picture taken
  once the window is idle has it; one unmounted on its way to the GPU, and a GPU that never answers.
- The canvas's group **Images**: fits, alignments, formats, failures, an 8K picture drawn at 640,
  rounded corners and a shadow, an icon from 16 and 32 pixel files and an SVG.
- Test pictures: `tests/data/pictures`, made by `tests/tools/make-pictures.py` (shapes and
  gradients of ours).
