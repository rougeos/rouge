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
  size: { width: 1040, height: 650 }, // display pixels: points times the window's scale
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

- **The file** stays the caller's, who closes it once the call has settled. The call does not look
  whether the file changed: compare `fstat` before and after if it matters.
- **`formats`** is always given. A list names the ones it draws, and a PDF named `.jpg` then starts no
  PDF decoder. A viewer gives `PICTURE_FORMATS`.
- **`signal`** ends the decoding. The answer is `canceled`, once nothing of it runs any more. An
  answer can come just before the signal: look at the signal before showing it, and `release()` a
  picture that is not shown.
- **How many at once** is the caller's to keep, for each process: one for each picture being looked
  at, started at once, and two thumbnails with `isBackground`.

| `kind` | What it means | To the person |
| --- | --- | --- |
| `picture` | `image`, `format`, the file's own size (`original`; a PDF page's in points), `page` and `pages` | |
| `unsupported` | Not one of `formats`; or there is no decoder here (macOS, the canvas, a Flatpak for now) | No preview for this file |
| `damaged` | A format we read, broken or cut short | The file is damaged |
| `locked` | A PDF that needs a password | |
| `noSuchPage` | `pages` says how many there are | |
| `tooLarge` | Over a limit on the file, its size or memory | Too large to preview |
| `outOfTime` | Over the helper's time limit | As `failed` |
| `noRoom` | **Not the file's fault:** the app holds 256 MiB of decoded pictures | Nothing: release some and ask again |
| `failed` | Nothing sure is known: no sandbox could be made, the answer did not check out, or the helper had not ended after 15 s | This file can't be shown |
| `canceled` | `signal` fired | Nothing |

It rejects only for a mistake in the caller's code, such as a page of 0 or a closed file. The reason
of a `failed` is written to the log, without the file's name.

## Tests

`npm test` starts a program of the tests' own in the helper's place (`test/standIn.mjs`), on Linux
and macOS.

The real helper is only on the base's image, so it is checked there, by a script the image's tests
run: `node test/realHelper.mjs HELPER WORK`, with the helper's path and an empty folder. It needs
itself and `src/helper.ts`, in their places in this package, and Node alone.
