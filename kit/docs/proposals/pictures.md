# Pictures an app did not make: `readPicture`

**State: partly built** (T681). Built: the call
([packages/pictures](../../packages/pictures/README.md)), and Files, Preview and Quick Look on it.
Flatpak apps can read pictures. Packaged PDF support is pending (T2646, section 5).

One call for every app that shows a picture or a PDF page nobody vouches for: Quick Look,
Files' thumbnails, Preview. It starts the base's picture helper (T675, `os/docs/picture-helper.md`)
with an open file and gives back pixels, or one word for why there are none. No app starts the
helper itself, and nothing is decoded in the app's process.

Agreed with the kit coordinator on 2026-12-23.

## 1. The interface

In a package of its own, `@rouge-kit/pictures`, beside `@rouge-kit/fs`: an app that only opens files
takes no picture code.

```ts
import type { OpenFile } from "@rouge-kit/fs";
import type { DecodedImage } from "@rouge-kit/react";

export type PictureFormat = "jpeg" | "png" | "webp" | "avif" | "gif" | "jxl" | "tiff" | "bmp" | "svg" | "pdf";

/** Every format, for a viewer. A list of files names the ones it wants. */
export const PICTURE_FORMATS: readonly PictureFormat[];

export interface PictureRequest {
  /** Open for reading. It stays the caller's: never closed here, and kept open until the call settles. */
  readonly file: OpenFile;
  /** Display pixels: points times the window's scale. Rounded up to whole pixels. */
  readonly size: { readonly width: number; readonly height: number };
  readonly fit: "contain" | "cover";
  /** From 1, which is the default. */
  readonly page?: number;
  /** The formats taken. Another one is `unsupported`, judged by the file's first bytes. */
  readonly formats: readonly PictureFormat[];
  /** True for every thumbnail, false for the picture being looked at. */
  readonly isBackground: boolean;
  readonly signal: AbortSignal;
  /** Told once, before the picture: what the file says of itself (T912). */
  readonly onFacts?: (facts: PictureFacts) => void;
}

export type PictureResult =
  | {
      readonly kind: "picture";
      /** The caller's, to release when nothing shows it. */
      readonly image: DecodedImage;
      readonly format: PictureFormat;
      /** The file's own size, upright. A PDF page is in points. */
      readonly original: { readonly width: number; readonly height: number; readonly unit: "pixels" | "points" };
      readonly page: number;
      readonly pages: number;
    }
  | { readonly kind: "noSuchPage"; readonly pages: number }
  | { readonly kind: "noRoom" }
  | { readonly kind: "unsupported" | "damaged" | "locked" | "tooLarge" | "outOfTime" | "failed" | "canceled" };

export function readPicture(request: PictureRequest): Promise<PictureResult>;
```

- **It answers, and does not throw, for a fault of the file or of the helper.** It throws for a
  mistake in the caller's code: a page of 0, no format, a size that is not above 0, a closed file.
- **`failed`** is everything that says nothing sure about the file: no sandbox could be made
  (`cannotConfine`), the helper refused the request, or its answer did not check out. The call logs
  which, in one of a few fixed sentences, and never the file's name or path. What the helper writes, its
  `detail` and its errors, can repeat a part of the file's content, so it is logged in development only:
  one line, in plain characters, once for each sentence.
- **`noRoom`: the app already holds 256 MiB of decoded pictures,** so these pixels are refused. It is
  no fault of the file, and `failed` would read as one. The caller shows nothing about it: it releases
  pictures that nothing shows and asks again. One picture is never over the limit by itself, since an
  answer has at most 128 MiB.
- **Sizes.** With `contain`, a side over 8,192 is lowered to it. With `cover` the size is exact, so
  one over the helper's limits is the caller's mistake.
- **On macOS and in the canvas** there is no helper: `unsupported`. A canvas entry fakes the
  controller that calls it (D209).

**The facts before the picture** (T912): Preview's window takes its size from the picture, and waits at
most 150 ms for it. The helper writes nothing before its picture is finished, a promise its callers
lean on, and a progressive photo of 48 megapixels takes 325 ms. So `onFacts` starts a second helper
beside the first, with `--facts`. It answers in 4 to 8 ms and costs the picture 1 to 3 ms, started
directly; through a Flatpak's portal a start takes 20 to 37 ms more. An early line
from the one helper was considered, and would have gained nothing that a window can use.

**The pixels themselves: `readPixels(request)`** (T768), the same request and the same answers with the
checked pixels in place of a `DecodedImage`, for a store of thumbnails (T758): one decoding gives the
picture to show and the bytes to keep. They are the caller's alone. `readPicture` is this and
`decodedImage`, for callers that need no bytes.

## 2. What an app cannot do yet: know its window's scale

`size` is in display pixels, and **an app cannot read its window's scale** (found by T668; read again
for this note: nothing in `packages/react` or `protocol.md` gives it). T668 builds `useDisplayScale`
only if the owner's answer on T685 is screen pixels. Every caller of this one needs it whatever that
answer is: asked at scale 1, a picture is soft on a Retina screen; always asked at 2, it costs four
times the memory at scale 1. **So `useDisplayScale` is built in any case, as a task of its own, before
the panel uses this call.**

## 3. How it works

1. The file is opened again, for reading only, by its number in `/proc/self/fd`. So its place, its flags
   and its locks are not the caller's, whatever a decoder does with them. The helper is started with
   `child_process.spawn`: `/usr/libexec/rouge/picture-helper`, that file as its standard input, `--fit` or `--fill`, `--page`, `--kinds` always, `--background` for a
   thumbnail. The app's JavaScript runs in a worker, so this holds up no frame.
2. The first line is read, 1,024 bytes at most. It must be JSON with `protocol` 1, `color` `srgb`, a
   format that was asked for, whole sizes above 0 and no larger than asked (equal, with `cover`), and the
   file's own size within the helper's limits. A picture has one page. An answer of another kind than was
   asked, such as pixels for the facts, is refused before there is room made for it.
3. One buffer of exactly width × height × 4 bytes is made, and the pieces are written into it as they
   come. A byte too many ends the helper at once: nothing grows with what it sends.
4. The pixels are believed when the output has ended with exactly that many bytes and the exit status
   is 0. An error word is believed with status 1. Then `decodedImage()` checks and copies them.

**Canceling.** When `signal` fires, the helper is ended and the call answers `canceled` once it has
gone. A signal that has already fired starts nothing. If the answer came just before the signal, the
picture is the caller's: it looks at its signal before showing it, and releases what it does not show.

**A helper that hangs.** Its limit of 10 s, from its start to the last byte taken, is kept by the
helper itself; the kernel ends a decoder only by its processor time, so nothing outside ends one that
sleeps. So the call has a limit of its own, **15 s**: the helper is killed and the answer is `failed`,
or `canceled` if the signal had fired. Such a helper can outlive the answer. The 5 s between are for a machine too busy to start the helper
or to end it in time: a shorter margin would take the helper's own `outOfTime`, which says more, from
the caller. At that limit the call does not wait for the helper's end, which may be what never comes.

**How many at once** is the caller's to keep, for each process: one for each picture being looked at,
which never waits, and two in the background for rows. The call holds no queue, but for one in a
Flatpak (section 5).

**The file.** The call rechecks nothing. The reader's position does not matter, and two calls may use one
open file, in turn or at the same time.

## 4. The panel (Quick Look)

- `useQuickLookPicture` calls `readPicture` with `isBackground: false` and the showing's signal, in
  place of reading the bytes. `QuickLookPicture` loses its `bytes` case.
- **A file that changes while it is decoded.** The open file's size, `mtimeNs` and `ctimeNs` are read
  before and after. The same: the picture is shown. Changed once: the thumbnail stays and it is
  decoded once more. Changed both times: the icon and the ordinary line for a file that cannot be
  shown, until the item has another id.
- In a folder that sends no change events, the panel shows what it read until it is opened again. One
  line in the component's doc says so.
- The picture is released when its showing ends.
- After this step the panel may be used on a person's own files, and `changes.md` says so.

## 5. In a Flatpak

The app uses the same call (T1016). Flatpak's portal starts the framework extension's helper in a
fresh sandbox for each open file, without access to the app's other files or the network. On the
stock Freedesktop Platform 26.08, this call decoded JPEG, PNG and AVIF on x86_64 and arm64 (T1017).

**PDF in Preview (T2646).** The helper currently returns `unsupported` for a PDF in a Flatpak.
The extension omits the `page` decoder. In the image, this decoder runs Poppler's
`pdfinfo` for page details and `pdftoppm` for pixels. These GPL programs run as separate processes
and use `libpoppler`. The stock Platform lacks those programs.

On December 29 the lead coordinator approved including Poppler 26.11.0 in a separate folder
with its own notice and license texts (T2647, [D477](../../../decisions/D477-gpl3-with-permissive-kit-and-cla.md)).
The estimated cost per shared extension includes the decoder, both programs, the library and the
license texts. The x86_64 estimate uses the arm64 decoder size.

| Architecture | Installed | Download |
| --- | ---: | ---: |
| arm64 | 5.69 MB | 2.15 MB |
| x86_64 | 6.07 MB | 2.39 MB |

OS checked the other library names against both Platforms. The
[packaged helper](../../../os/docs/picture-helper.md#our-own-apps-in-a-flatpak) still needs to
find the two programs in the extension and read both pages of a test PDF with the same file access.

- **Where.** `/app/lib/kit/libexec/rouge/picture-helper`, with its decoders beside it as on the image.
- **How.** The platform's own `flatpak-spawn --sandbox --no-network --directory=/` makes the
  call to the portal, with the open file and the output handed on. Kit speaks to no bus for it. The
  helper gets `--in-flatpak`, and refuses to decode in any other kind of sandbox.
- **The app's environment does not reach it:** a variable that the app set, and one it was started with, were
  not there, with `--clear-env` or without, so that option is left out.
- **What an app must declare: nothing.** Flatpak lets every app call its portals. An app that was told
  not to talk to this one (`--no-talk-name`) still read its pictures.
- **No helper in the extension, or no `flatpak-spawn` on the platform:** `unsupported`, settled before
  anything is started. After a start, an end with no answer is `failed`, a portal that refuses included:
  that cannot be told from a helper that died. Each reason is in the log once for the whole run of the
  app, and nothing is decoded another way.
- **A file from the document portal** is read as any other: only the open file is passed on.
- **Canceled:** the call closes its end of the helper's output, and the helper ends itself. `canceled` is
  answered once it has gone, which is seen by the pipe of its errors, that it holds to its end.
  - It takes about as long as the start of the sandbox: at most 57 ms on one hosted x86_64 runner, 118 to
    140 on slower ones and 91 on arm64, in 180 cancels each time. One of them took 614 ms, on a runner where a
    sandbox that does nothing took up to 341.
  - **Four helpers run at once at most,** those that are leaving included: the picture being looked at with
    its facts, and two thumbnails. The next reads wait, in order, also those that nobody cancels, and one
    that is canceled as it waits is never started. Without that they piled up where an arrow key is held:
    ten at once on the slower runner.
  - **A cancel sends no signal, and `--watch-bus` is left out.** A helper that decodes goes on to its end after
    one, up to 300 ms. And one that came while the sandbox was being made left it behind for good: one of 60
    with SIGTERM through `flatpak-spawn`, one of 800 with `--watch-bus`, whose signal the portal sends.
  - **At nine tenths of the 15 s a helper that has not ended is sent SIGINT,** the one signal the portal gives
    to all of the sandbox: it ended a program that sleeps in 4 ms. SIGTERM, SIGHUP and SIGQUIT reach only its
    outermost process and leave the rest running, and so does killing `flatpak-spawn`. A program that
    ignores SIGINT outlives the call (run 51450775698, arm64).
  - An app that dies closes the output too, so its helper ends the same way. Nothing was left behind after
    400 readers killed as they read, nor after 41 whole apps (each architecture; runs 51434846204 and
    51434856309).
- **The size first** (`onFacts`) takes two sandboxes. One that sent the size and then the picture would
  save the picture 2 to 6 ms, and the size would come no sooner: nearly all of its time is the start.

Times on hosted runners, on the stock platform (medians of 15, in ms; runs 51432170974 and 51432180528):

| | x86_64 | arm64 |
| --- | --- | --- |
| A new sandbox that does nothing | 51 | 69 |
| Of that, `flatpak-spawn` itself | 2 | 2 |
| A small PNG | 57 | 78 |
| A JPEG of 12 megapixels at 1040 × 650 | 80 | 102 |
| A JPEG of 24 megapixels at 1040 × 650 | 100 | 117 |
| The size of any of them, with `onFacts` | 56 to 60 | 78 to 83 |

The two JPEGs were made for the test and are lighter files than a camera's.

Read there: JPEG, PNG, WebP, GIF, TIFF, BMP and SVG. AVIF and JPEG XL were not tried on the stock
platform.

## 6. The checks

| Check | With |
| --- | --- |
| Each word, each field, each caller's mistake | A stand-in helper, in Node, on every platform |
| A line too long, no JSON, another protocol, a size larger than asked, a byte too few, a byte too many, output that never ends, a status of 1 after good pixels: all `failed`, and no picture is left held | The stand-in |
| Canceled before the start, in the line, in the pixels: `canceled`, and only once the child has gone | The stand-in, slow to end |
| A helper that never answers, stops in the middle or never ends; a process it leaves behind that keeps the output open: given up at our limit, and no caller waits for good | The stand-in |
| Two calls on one open file, in turn and at once, and one on a file already read to its end: the same picture | The real helper |
| One panel, twenty quick changes: never two helpers that both go on, the last item shown, no file left open | The real helper |
| A file changed during one decode, and during both | The stand-in |
| No helper on the machine: `failed`, and the log says that it is missing | None |

The stand-in is a parameter inside the package, which only its tests reach. An app's environment
cannot choose which program decodes. The real helper is only in the base's image, so its rows are a
script of kit's, `packages/pictures/test/realHelper.mjs`, that takes the helper's path and is run by
the base's image tests (agreed with the OS coordinator).

## 7. What is measured

- **The bar: 100 ms from the key press to the picture on screen**, a 24-megapixel JPEG at the panel's
  size. The helper takes 91 ms of it (the median of 20, 88 to 94; 975 × 650, a photo of 10 MB, x86_64
  test machine, a Node process), so 9 ms are left for the open, the message to the worker and the
  frame. **Not measured yet, and a miss of about one frame is expected for that photo.** The
  coordinator accepts it (2026-12-23), if the thumbnail stands until the picture is there and the
  change is not seen as a jump. An ordinary photo is measured beside it.
- **A list of thumbnails** through Node's pipe: the worker's time for each, and whether a scroll or an
  arrow key waits. A native thread is proposed only if this asks for it.

## 8. In order

1. `readPicture` with the stand-in's checks (done). Preview and Files can write against it.
2. `useDisplayScale` (section 2).
3. The panel on it (done), the real helper's checks (done), the bar measured on the image.
4. In a Flatpak (section 5): kit's side is written; the extension carries the helper with T1017.

## 9. Open

- Whether the panel shows a PDF's first page. The helper can; the panel today reads only `image/`
  kinds. It is for the round on its look (T650).
