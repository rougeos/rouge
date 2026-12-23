# The picture helper

Task T675. How a program on Rouge gets the pixels of a picture, or of one page of a PDF, that it has no reason to trust: Quick Look, Files' thumbnails, Preview, the artwork of what is playing.

**Status: a proposal, 2026-12-23. The program is not written.** This page is the interface, for its users to read before it is built. A figure is given with where it was measured; what has not been tried says so.

## In one minute

- The base has one program, `/usr/libexec/rouge/picture-helper`. Your program starts it as its child, once for each picture, with the open file as its standard input.
- It answers on its standard output: one line of JSON, then the pixels, ready for the framework's `decodedImage()`.
- It decodes in a sandbox made for that one file. If it cannot make the sandbox, it gives an error and no pixels. There is no setting that decodes without one.
- To cancel, end it.

It is not a service: it has no socket and no name on a bus, and it holds no privilege. It runs as your user, in your unit.

## The request

```
picture-helper [--facts] [--page N] (--fit WxH | --fill WxH) [--max-source SIDE] [--max-seconds S]
```

| Argument | Meaning |
| --- | --- |
| standard input | The open file: a regular file open for reading only, or a memory file sealed against writing, growing and shrinking. Never a path. The helper does not depend on the file's position. |
| `--fit WxH` | The whole picture inside W by H pixels, its shape kept. A picture made of pixels is never enlarged. A PDF page and an SVG have no pixels of their own, so they are drawn as large as the box allows. |
| `--fill WxH` | Exactly W by H pixels: the picture covers the box and is cropped at its center. A smaller picture is enlarged. |
| `--page N` | The page of a PDF, counted from 1 (the default), whatever number is printed on it. A picture has one page. |
| `--facts` | The facts alone, with no pixels. No size is given with it. |
| `--max-source SIDE` | Refuse a picture whose own width or height is over SIDE, before it is decoded. It can only lower the helper's own limit. |
| `--max-seconds S` | A shorter time limit than the helper's own. |

W and H are pixels of the display, not points: multiply by the display's scale. Sizing and cropping are done inside the sandbox.

## The answer

One line of JSON, 1,024 bytes at most with its newline, then `width` × `height` × 4 bytes, then the end.

```json
{"protocol":1,"kind":"jpeg","original":{"width":6000,"height":4000,"unit":"pixels"},"pages":1,"page":1,"width":975,"height":650}
```

| Field | Meaning |
| --- | --- |
| `width`, `height` | The pixels that follow. With `--facts` they are absent, and nothing follows. |
| `original` | The picture's own size, upright: after the camera's orientation or the page's rotation. `unit` is `pixels`, or for a PDF `points` (72 to an inch, may have decimals), measured on the page's crop box. |
| `pages`, `page` | How many pages the file has, and the one this is. 1 and 1 for a picture. |
| `kind` | What the file is, from its bytes. Its name and the type you know it by are not asked for. |

**The pixels** are what `DecodedImage` takes (T642): red, green, blue and alpha, a byte each; the alpha straight, not premultiplied; sRGB; the top row first; nothing between the rows. A PDF page is on white, so its alpha is 255 throughout.

**The facts come with the first picture**, so a viewer asks once and knows the original size and the number of pages.

**An answer is whole or it is an error.** Nothing is written before the picture is finished, so an error never comes after half of the pixels.

## Errors

An error is the same one line, with nothing after it, and the exit status is 1:

```json
{"protocol":1,"error":"noSuchPage","pages":12,"detail":"page 40 of 12"}
```

| Word | When |
| --- | --- |
| `unsupported` | Not a kind in the list below |
| `damaged` | A kind we read, but the file is broken or cut short |
| `noSuchPage` | The file has fewer pages; `pages` says how many |
| `tooLarge` | Over a limit on size or memory |
| `outOfTime` | Over the time limit |
| `cannotConfine` | The sandbox could not be made, so nothing was decoded |
| `locked` | A PDF that needs a password. This version has no way to give one. |
| `badRequest` | The caller's mistake: wrong arguments, a folder, a pipe, a file open for writing |
| `failed` | The decoder ended in a way that says nothing sure about the file |

The first six are those asked for. The last three are additions: without them a locked PDF would be called damaged, and so would every file if an update broke the decoder.

`detail` is for a log. Part of it can come from the decoder, so do not show it or act on it. An exit with no line (the helper was ended from outside) is `failed`.

## What a caller must do

1. **Check the count.** Read the line, 1,024 bytes at most. Check that `width` and `height` are whole numbers, no larger than you asked (equal, with `--fill`). Read exactly that many bytes, then the end. Anything else is `failed`. `decodedImage()` checks sizes again.
2. **Cancel by ending the helper** (SIGTERM or SIGKILL), or by closing your end of its output. The sandbox and all in it go with it.
3. **Keep your end of the output to yourself.** The helper takes its closing as your end, which is how it ends when you are killed. Node and Rust do not pass it to other children unless told to.
4. **Start one for the picture being looked at without waiting** for thumbnails in progress.
5. **Do not start it from a unit that forbids sandboxes.** See "Units".

In Node:

```js
const file = await open(path, "r");
const child = spawn("/usr/libexec/rouge/picture-helper", ["--fit", "1040x650"], {
  stdio: [file.fd, "pipe", "inherit"],
  signal, // aborting ends the helper
});
```

## Kinds

| Kind | State |
| --- | --- |
| JPEG, PNG, AVIF, SVG | Seen to decode on our image, on aarch64 and x86_64 (T640) |
| WebP, GIF, JPEG XL, TIFF, BMP | Seen to decode with the same version of the library on another Linux system, aarch64. On our image: in the x86_64 script, not run yet |
| PDF | Seen to draw on our image, on both |
| HEIC (iPhone photos) | **Not supported.** The image has no HEVC decoder. Whether it should have one is a question for the owner |

This is the whole list. The library knows more kinds (TGA, DDS, EXR, JPEG 2000 and others); they are `unsupported`, because each is more code open to a hostile file and nobody has asked for them.

An animated GIF, WebP or PNG gives its first frame.

## Limits

These are proposed values.

| Limit | Value | Why |
| --- | --- | --- |
| Asked sides | 1 to 8,192, and 128 MiB of pixels in all | `DecodedImage`'s own limits |
| Original sides | 32,768, and 200 million pixels | The largest phone cameras give 200 million. Not measured at that size |
| Memory | 1 GiB for each process in the sandbox (address space) | Highest seen on x86_64: 243 MB, a 24-megapixel AVIF; 188 MB, a 48-megapixel JPEG; 76 MB, a PDF page 3,840 pixels high |
| Time | 10 seconds, from the start to the last byte taken | The slowest request on x86_64 was 0.29 s, a PDF page that draws a 48-megapixel JPEG. The rest is room for slow machines |
| Processor time | 20 seconds for each process, held by the kernel | Holds even if the helper is gone. AVIF decodes on several processors, so it is above the time limit |
| At once | One for the picture being looked at, plus 4 thumbnails | Advice, which the helper cannot hold. To be settled by the x86_64 script, which times 40 thumbnails at 1, 2, 4, 8 and 16 at once |

- **The memory is counted in the caller's unit.** A unit with a limit of its own must leave room for the decoder. The artwork program's unit (T677) can lower the source with `--max-source 4096`.
- **A picture within the size limits can still be `tooLarge`:** a 200-megapixel AVIF would need more than the memory limit.

## What it costs

Measured on the x86_64 test machine (24 processors, idle), at **full size**, with T640's test programs:

| | Time |
| --- | --- |
| Making the sandbox | 3.4 ms |
| JPEG, 1200 × 800 | 15 ms |
| JPEG, 24 megapixels | 131 to 144 ms |
| AVIF, 24 megapixels | 159 to 172 ms |
| PDF page of text, 1,024 pixels high | 23 ms |
| PDF page that draws a 48-megapixel JPEG | 242 to 294 ms |

### The bar: 100 ms to the first picture, at the panel's own size

The bar is the desktop's, for a 24-megapixel JPEG at about 1040 × 650. **It is not shown to be met yet.**

- **Through the picture library it is missed.** The library decodes a JPEG whole whatever size is asked, and that alone takes 131 to 144 ms.
- **A JPEG can be decoded at a reduced size directly.** libjpeg-turbo, already in the image (3.2.1), gives 1/2, 1/4 or 1/8 of each side without making the rest. For this case it gives 1500 × 1000, which is then reduced to 975 × 650.
- **Expected: about 55 ms. This is an estimate.** On another Linux system, a busy aarch64 machine, the reduced decode took about 40 % of the library's time in the same run (135 against 321 ms). The x86_64 script measures it.
- **It does not help a progressive JPEG much**, the kind many websites serve. In that same run its reduced decode took four times as long as the ordinary one's (530 against 135 ms). A 24-megapixel one probably misses the bar.
- **It does not help an AVIF.** The library has no reduced decode, so 24 megapixels miss the bar.

What the reduced decode costs us to carry:

- No new library, no patch. libjpeg-turbo's licence is permissive.
- About eight C functions called from our Rust, a small reader for the camera's orientation, and the color profile's conversion with LittleCMS (in the image). A few hundred lines, by estimate.
- It is C code on hostile data, inside the sandbox, with the strictest system-call filter.
- A JPEG it does not take (CMYK, for one) goes through the library, at the library's speed.

## The sandbox

A fresh one for each file, made with `bwrap`:

- **Files:** `/usr`, the fonts' configuration and the library cache, all read-only, and an empty `/tmp`. The picture comes as standard input and has no name there. Nothing of the account is visible.
- **Nothing else:** no network, no session or system bus, no other process in sight, no environment of yours.
- **A system-call filter**, the memory and time limits above, and no way to gain rights.
- **It ends with the helper**, and the helper ends with its caller.

So a program that has the network, like the artwork's, can hand over a hostile file: the decoder has no network.

The file is standard input because a sealed memory file cannot be mounted into a sandbox: `bwrap` refuses it. As standard input both kinds work, a PDF page included (tried on aarch64).

What runs inside:

| For | Runs | Filter |
| --- | --- | --- |
| An ordinary JPEG | Our program with libjpeg-turbo | No new process, no socket |
| Other pictures | Our program with the image's picture library (glycin), whose own sandbox is turned off since this one is around it | Allows the library to start its decoder. **To be written:** tried so far only with a filter that allows everything |
| A PDF page | Poppler's `pdfinfo`, then `pdftoppm`, each in its own sandbox | No new process, no socket. Seen to work on both architectures |

Orientation, color profiles, sizing and cropping are done inside. Outside, the helper only counts the bytes and, for a PDF, adds the alpha. Poppler is started and never linked.

Two faults seen on the test machine that the helper guards against:

- Poppler spins for ever once its reader has gone, because a systemd unit ignores the signal that would end it. The helper restores that signal's default before it starts a decoder.
- The picture library by itself decodes with no sandbox when it cannot make one, and says so only in a warning.

## Units

The helper needs its caller's unit to allow a sandbox (T640, both architectures).

- **Works:** no restrictions (Files today), `NoNewPrivileges`, `PrivateTmp`, `PrivateNetwork`, `PrivateDevices`, `ProtectSystem` with `ProtectHome`, `MemoryDenyWriteExecute`.
- **`cannotConfine`:** `RestrictNamespaces=yes`, `SystemCallFilter=@system-service`, `RestrictAddressFamilies=AF_UNIX`; and a caller that has put itself under Landlock, which forbids mounts (from the kernel's documentation, not tried).

## Not in this version

- **A part of a page at a high zoom.** A whole page can be asked for up to 8,192 pixels a side. Poppler can draw a part, so a later `--region` would leave the answer as it is.
- **Passwords, animation, the text of a PDF.**
- **macOS and the canvas.** There is no helper there, so the framework uses fakes or its own samples.

## Questions for the readers

1. Is `--fit` right to enlarge a PDF page and an SVG?
2. Do the three added error words suit you?
3. Is one line of JSON, then bytes on the same pipe, comfortable from the framework?
4. Artwork: is `--max-source 4096 --max-seconds 3` what the unit needs?
