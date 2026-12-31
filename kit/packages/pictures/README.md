# @rouge-kit/pictures

The pixels of a picture, or of a page of a PDF, that the app did not make. The base's picture helper
decodes the file in a sandbox made for it alone (T675, `os/docs/picture-helper.md`); the app gets
pixels the framework draws, or one word for why there are none. Nothing is decoded in the app's
process, and there is no way to decode without the helper.

The design, and what is still to come, is in
[docs/proposals/pictures.md](../../docs/proposals/pictures.md).

## `readPicture(request)`

```ts
import { PICTURE_FORMATS, readPicture } from "@rouge-kit/pictures";

const result = await readPicture({
  file, // an OpenFile, from openRegularFile
  size: { width: 1040, height: 650 }, // display pixels: points times useDisplayScale()
  fit: "contain",
  formats: PICTURE_FORMATS,
  isBackground: false,
  signal,
});
if (result.kind === "picture" && !signal.aborted) {
  show(result.image); // <Image source={{ pixels: result.image }} label={name} />
}
```

It is called from a controller, so that a canvas entry and a test put pictures of their own there.

- **The file** stays the caller's, who closes it once the call has settled. The helper gets it opened
  again, for reading only, so nothing it does moves the caller's place in it. The call does not look
  whether the file changed: compare `fstat` before and after if it matters.
- **`formats`** is always given. A list names the ones it draws, and a PDF named `.jpg` then starts no
  PDF decoder. A viewer gives `PICTURE_FORMATS`.
- **`signal`** ends the decoding. The answer is `canceled`, once the helper has ended. One that does not
  end is given up 15 s after its start, and can outlive the answer. An
  answer can come just before the signal: look at the signal before showing it, and `release()` a
  picture that is not shown.
- **`onFacts`**, for a window that takes its size from the picture. It is told the format, the
  file's own size, upright, and its pages, once, while the picture is still being decoded.
  - It is told before every `picture`, also one that is there at once, so an app needs only this one
    path. The picture can still fail after it.
  - It is not told when nothing is known of the file, nor once `signal` has fired: a document that was
    replaced sizes nothing.
  - Start no decoding and no request from inside it.
  - It costs a second, short run of the helper beside the first: 4 to 8 ms to the facts for photos of
    12 and 48 megapixels, whose pictures take 41 to 325 ms, and 1 to 3 ms more for the picture
    (measured on the lab's machine, idle, the files in memory). Leave it out where nothing waits for
    the size.
  - Those times are the helper's own, started directly. In an app installed as a Flatpak each start
    goes through Flatpak's portal, which adds 20 to 70 ms: the size of a photo came after 56 to 83 ms there
    ([pictures.md](../../docs/proposals/pictures.md), section 5).
  - Its size is a hint for the window. It can be a second read of the file, so where the picture's own
    size differs, the picture's is right. A window that is already shown keeps its size.
- **How many at once** is the caller's to keep, for each process: one for each picture being looked
  at, started at once, and two thumbnails with `isBackground`.
- **In a Flatpak a read can wait for its turn,** also one that nobody cancels: four helpers run at once
  there, canceled ones that have not gone yet included, and a read with `onFacts` is two.

| `kind` | What it means | To the person |
| --- | --- | --- |
| `picture` | `image`, `format`, the file's own size (`original`; a PDF page's in points), `page` and `pages` | |
| `unsupported` | Not one of `formats`; or there is no decoder here (macOS, the canvas, or a Flatpak whose framework extension has no helper; an extension from before T2647 answers so for any PDF) | No preview for this file |
| `damaged` | A format we read, broken or cut short | The file is damaged |
| `locked` | A PDF that needs a password | |
| `noSuchPage` | `pages` says how many there are | |
| `tooLarge` | Over a limit on the file, its size or memory | Too large to preview |
| `outOfTime` | Over the helper's time limit | As `failed` |
| `noRoom` | **Not the file's fault:** the app holds 256 MiB of decoded pictures | Nothing: release some and ask again |
| `failed` | Nothing sure is known: no sandbox could be made, the answer did not check out, or the helper had not ended after 15 s | This file can't be shown |
| `canceled` | `signal` fired | Nothing |

It rejects only for a mistake in the caller's code, such as a page of 0 or a closed file. The reason
of a `failed` is written to the log, in one of a few fixed sentences: never the file's name, nor a word of
the helper's, which can repeat a part of the file. Outside production the first one of each has the first
line of what the helper said beside it.

## `readPixels(request)`

The same request, the same checks and the same words, with the checked pixels in place of the picture:
for a caller that shows a picture and keeps it too, such as a store of thumbnails, with one decoding.

```ts
const read = await readPixels({ file, size, fit: "contain", formats, isBackground: true, signal });
if (read.kind === "pixels" && !signal.aborted) {
  const made = decodedImage(read.pixels); // copies them: the picture to show
  store.postMessage(read.pixels, [read.pixels.rgba.buffer]); // then the bytes can go
}
```

- **The bytes are given once.** Nothing here keeps them, and `rgba` has a buffer of its own. Transfer
  it after `decodedImage`, which needs it. There is nothing to release but the picture made of them.
- **The answer can come just before `signal` fires.** Look at the signal before storing.
- **Each answer is width × height × 4 bytes** until it is let go of. A caller near its limit of memory
  asks for fewer at a time.
- **`noRoom` is not among the answers,** since no picture is held. `decodedImage` says it, as
  `tooLarge`; the pixels can still be kept.
- What a store gives back goes through `decodedImage` too, which refuses a wrong size or length. It
  cannot see that bytes were changed: that check is the store's.
- A caller that only shows a picture uses `readPicture`.

## Tests

`yarn test` starts a program of the tests' own in the helper's place (`test/standIn.mjs`), on Linux
and macOS.

The real helper is only on the base's image, so it is checked there, by a script the image's tests
run: `node test/realHelper.mjs HELPER WORK`, with the helper's path and an empty folder. It needs
itself and `src/helper.ts`, in their places in this package, and Node alone. With `--in-flatpak` after
the folder it runs inside a Flatpak, with the helper of the framework's extension.
