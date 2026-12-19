# A picture element (a proposal)

Task T252. Kit has no element that draws a picture (`packages/react/src/elements.ts` says so), so
the desktop's background draws a gradient instead of a wallpaper (T242). This note proposes
`Image`: its interface, its rules, its formats and how it is checked. Status: written 2026-12-19
on `kit/t252`, for the kit coordinator to read before anything is built.

## 1. What exists

**The renderer** (read in the fork at the pin, ec0203aa; read only) has a whole picture library
underneath, and nothing of ours uses it yet:

- **Decoding** runs on at most four decoder threads that every cache shares, never in a view or a
  frame. A handle is ready, failed (with a reason) or pending; the waker given at setup is called
  when it settles. A picture can change under an element without its view running again: the next
  frame draws what is ready.
- **Formats in our build today** (the renderer's default features, already linked by kit): PNG
  and APNG, JPEG, WebP (still and animated), GIF, BMP, ICO, and SVG (rasterized by resvg, `<text>`
  in an SVG not drawn: that feature is off). Embedded colour profiles are converted to sRGB and EXIF
  orientation applied. AVIF, JPEG XL, OpenEXR and HEIF exist behind features that are off.
- **Decoding at the drawn size**: `file_resized(path, [w, h], scale, fit)` and its bytes twin decode
  straight to the box in device pixels, with contain, cover or stretch, and never enlarge. PNG is
  resampled row by row (no full-size buffer), JPEG is decoded without a full-size RGBA buffer;
  other formats decode in full, then shrink. Options drop the copy in memory once the picture is on
  the GPU (re-decoded from the file if the GPU loses it) and skip the mip levels (a third more).
- **Sharing**: bytes are shared by content; a file by path, target size and options. A changed file
  is read again only by a new handle once the old ones are gone. Limits: 8192 pixels a side and
  256 MiB decoded, by default.
- **Drawing**: an element draws a picture stretched to its box, or `pixels_fit` with contain or
  cover, centred only, clipped to the element's corner radius. Both painters draw it (the CPU
  painter reads the same picture store as the GPU one).

**The canvas's stage** "image" background (`apps/canvas/src/backdrop.tsx`) is a stand-in: a
composition of gradients and blurred shapes, for want of this element. The materials prototypes'
"posters" are the same. Both become pictures once `Image` exists.

## 2. The interface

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
    Picture::new(Source::path(&props.path)).fit(Fit::Cover).is_decorative(true).into()
}
```

| Prop | Values | Meaning |
| --- | --- | --- |
| `source` | `{ path }`, `{ bytes }` | A file, or the bytes of one (a `Uint8Array`; `Vec<u8>` or `Arc<[u8]>` in Rust). Later `{ url }`: fetched off the frame's path into the same cache, under a policy of which hosts an app may reach; not built. |
| `fit` | `contain` (default), `cover`, `fill`, `none` | Whole and letterboxed; covering and cropped; stretched; at its own size. |
| `align` | `center` (default), `top`, `bottom`, `left`, `right`, `topLeft`, ... | Where the picture sits in its box when it does not fill it or is cropped. |
| `label` / `isDecorative` | a string / a boolean | The accessible name; or the picture says nothing to assistive technology (role none). One of the two is required. |
| `onLoad` | `({ width, height }) => void` | Settled: the picture's own size, in pixels. |
| `onError` | `({ reason }) => void` | Not found, unreadable, a format we do not decode, or over the limits. |

- **The size before it loads** comes from layout alone: the element must have both sides from its
  style, or one side and `aspect-*`. The picture's own size never changes the layout, so nothing
  moves when it arrives, and the same layout holds when it fails. An `Image` with neither is
  warned of in development and laid out as an empty view would be.
- **Loading and failure**: until the picture is ready, and when it fails, the element draws what
  its style draws (`bg-*`, a border): that is the placeholder and the fallback, with no new
  concept. `onError` lets an app replace the element. Children are allowed and are drawn over the
  picture, as over any view (a caption, a badge).
- **The rest is style**, as on any view: corners (`rounded-*` clips the picture), opacity, border,
  shadow, blur. `className` and `style` work as on `View`.

Nothing in it names the renderer or a format library: the backend maps `fit` to its own modes.

## 3. The rules

- **Never on the frame's path.** Reading and decoding run on the decoder threads; a frame draws
  what is ready and the placeholder for the rest. An app's first frame does not wait for pictures
  (but see the background's case in section 6).
- **Held at the drawn size**, not the file's, when the file is larger: the backend asks for the
  element's laid-out size times the display's scale, with the fit, no mip levels for `cover` and
  `fill`, and no copy kept once on the GPU. The wallpaper case, a 5K file (5120x2880) on a
  2560x1440 display at scale 1: 14.7 MB held (2560x1440x4), against 59.0 MB for the file's size,
  78.6 MB with its mips, and twice those if the copy in memory were kept beside the GPU's. While decoding:
  PNG needs only the output and a few rows; JPEG avoids the full-size RGBA buffer; WebP decodes in
  full (59 MB) for the moment it takes. To be measured in the build, not only computed.
- **A size that changes** (a window resized) re-decodes once the size has been still for 200 ms,
  and only when it grows past what is held or falls below half of it; meanwhile the held picture
  is drawn scaled.
- **One decode for one source at one size**: two elements with the same source and the same drawn
  size share one decode, through one cache per process. Bytes are shared by content: they cross
  from JavaScript to the native module once, beside the batch and not inside it, and are kept while
  an element uses them.
- **A file changed on disk**: nothing happens in this task. The picture read first stays until no
  element shows that source; the next element reads the file again.

## 4. Formats

PNG, JPEG, WebP and SVG are all decoded by what is already in our build, so this task adds no
library and no licence. The libraries involved and their licences: `png`, `image-webp`, the
renderer's resvg and usvg (MIT or Apache-2.0), `zune-jpeg` (MIT, Apache-2.0 or Zlib), `moxcms` for colour profiles (BSD-3-Clause or
Apache-2.0), and tiny-skia (BSD-3-Clause only), which is already in the build through the
renderer: not new, but not MIT or Apache, so whether it stands is the owner's to say. Animated GIF and
WebP show their first frame in this task. SVG text is not drawn (resvg's text feature is off and
would need the app's fonts): enough for icons and drawings, not for an SVG with words. Nothing is
missing for the four asked for, so no patch and no decoder of ours are needed for formats.

**One patch to the fork** is needed for `align`: the renderer's fitted pictures are centred only.
The patch adds an alignment to its fitting, in the one helper that both painters already share.
`fit="none"` needs no patch: a child of the picture's own size, placed by `align`, clipped by the
element.

## 5. How it is checked

- **Unit tests**: the core (the element on the wire, its props and defaults, the size rule's
  warning), the backend (the box asked for at each fit and scale, when a resize re-decodes, the
  sharing key, the alignment's arithmetic), the bytes' crossing and release.
- **Canvas entries** under Foundations: the four fits at three aspect ratios with every alignment;
  the four formats of one picture side by side; a missing file and corrupt bytes, showing the
  placeholder and the reason; a large picture (an 8K file drawn at 640 points) with its held size.
- **Behaviour checks** in the workflow, under sway: cover crops and contain letterboxes (pixels read
  at known points), a failed source shows the element's background and fires `onError`, the
  inspect interface gives the image's role, label and state (`loading`, `loaded`, `failed`) and
  the size held, and two elements with one source make one decode.
- **Test pictures** are made by a script of ours (shapes and gradients, at known colours),
  committed small, with the script beside them; the large one is made when a check runs.
- **On our image**: the desktop's background draws a wallpaper from a file, scaled to cover, with
  its memory and its time to first frame against the gradient's (829 ms, 291 MB). Which VM: to ask.

## 6. Open choices

1. **The default `fit`** (coordinator): `contain`, which never crops and never distorts, where CSS
   uses `fill`. Recommended: `contain`.
2. **No size given** (coordinator): a warning and an empty box, or the element refused. Recommended:
   a warning; a refusal would break an app for a layout fault.
3. **`label` or `isDecorative` required** (coordinator): recommended, with a warning when neither
   is given, as the size rule.
4. **`align`** (coordinator): the fork patch now, or centred only in this task. Recommended: the
   patch, which is small and in one place.
5. **The background's first frame** (coordinator): show the plain colour at once, then the
   wallpaper; or hold the surface until its picture is ready, for at most a bound. Recommended: hold
   it, for at most 1 s, so that the hand-over from the start-up picture is to the wallpaper, not to
   a flash of colour; one prop on `ShellSurface` (`isShownAfterPictures`), built with the hand-over.
6. **Animations** (coordinator): first frame only in this task. Recommended.
7. **More formats** (owner): AVIF and JPEG XL are behind features of the renderer, pure Rust, with
   licences to read before they are turned on. Recommended: not now.
8. **URLs** (owner): which hosts an app may fetch from is a policy of the system. Recommended: not
   in this task.
