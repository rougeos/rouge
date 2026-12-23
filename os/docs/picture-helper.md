# The picture helper

Task T675. How a program on Rouge gets the pixels of a picture, or of one page of a PDF, that it has no reason to trust: Quick Look, Files' thumbnails, Preview, the artwork of what is playing.

**Status: the program is in the TEST and dev images.** Its source is [`os/picture-helper/`](../picture-helper/), its element `rouge/picture-helper.bst`, its image test G11 ([below](#the-checks)). The figures under "What it costs" were taken before it, with test programs in its place; what has not been tried says so.

Apps do not start it by themselves: the framework has one call for it (T681). This page is for whoever writes that call, and for a program outside the framework, like the artwork's (T677).

## In one minute

- The base has one program, `/usr/libexec/rouge/picture-helper`. Your program starts it as its child, once for each picture, with the open file as its standard input.
- It answers on its standard output: one line of JSON, then the pixels, ready for the framework's `decodedImage()`.
- It decodes in a sandbox made for that one file. If it cannot make the sandbox, it gives an error and no pixels. There is no setting that decodes without one.
- To cancel, end it.

It is not a service: it has no socket and no name on a bus, and it holds no privilege. It runs as your user, in your unit.

## The request

```
picture-helper (--fit WxH | --fill WxH | --facts) [--page N] [--kinds LIST] [--max-source SIDE] [--max-seconds S]
               [--background] [--in-flatpak]
```

| Argument | Meaning |
| --- | --- |
| standard input | The open file: a regular file open for reading only, or a memory file sealed against writing, growing and shrinking. Never a path. The helper opens it again for itself, so your position in it does not matter and does not move; it must be a file your user may open. You may close your own handle as soon as the helper has started. |
| `--fit WxH` | The whole picture inside W by H pixels, its shape kept. A picture made of pixels is never enlarged. A PDF page and an SVG have no pixels of their own, so they are drawn as large as the box allows. Over 128 MiB of pixels, the answer is made smaller to stay within them. |
| `--fill WxH` | Exactly W by H pixels: the picture covers the box and is cropped at its center. A smaller picture is enlarged. A box of more than 128 MiB of pixels is a `badRequest`. |
| `--page N` | The page of a PDF, counted from 1 (the default), whatever number is printed on it. A picture has one page. |
| `--facts` | The facts alone, with no pixels. It takes the place of a size: exactly one of the three is given. |
| `--kinds LIST` | Take these kinds only, for instance `jpeg,png,webp,avif,gif`. Another kind is `unsupported`, judged from the file's first bytes before any decoder is started: a cover that is a PDF never starts Poppler. Without it, every kind below is taken. |
| `--max-source SIDE` | Refuse a picture whose own width or height is over SIDE, before it is decoded. It can only lower the helper's own limit. It says nothing about a PDF, whose pages are measured in points. |
| `--max-seconds S` | A shorter time limit than the helper's own. |
| `--background` | The helper lowers its own priority (nice 10) before it starts the decoder. For thumbnails, so that they do not slow the picture being looked at. |
| `--in-flatpak` | Only for a helper started in a sub-sandbox of Flatpak's. See "Our own apps in a Flatpak". |

W and H are pixels of the display, not points: multiply by the display's scale. Sizing and cropping are done inside the sandbox.

## The answer

One line of JSON, 1,024 bytes at most with its newline, then `width` × `height` × 4 bytes, then the end.

```json
{"protocol":1,"kind":"jpeg","original":{"width":6000,"height":4000,"unit":"pixels"},"pages":1,"page":1,"width":975,"height":650,"color":"srgb"}
```

| Field | Meaning |
| --- | --- |
| `width`, `height` | The pixels that follow. With `--facts` they are absent, and nothing follows. |
| `original` | The picture's own size, upright: after the camera's orientation or the page's rotation. `unit` is `pixels`, or for a PDF `points` (72 to an inch, may have decimals), measured on the page's crop box. |
| `pages`, `page` | How many pages the file has, and the one this is. 1 and 1 for a picture. |
| `kind` | What the file is, from its bytes, by the names in "Kinds". Its name and the type you know it by are not asked for. |
| `color` | The color space of the pixels: always `srgb` today. It is there so that wide color can come later in the same protocol, and only to a caller that asks for it. |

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
| `damaged` | A kind we read, but the file is broken or cut short. A JPEG with a small fault inside is still shown, as other viewers do |
| `noSuchPage` | The file has fewer pages; `pages` says how many |
| `tooLarge` | Over a limit on the picture's size, the file's or memory |
| `outOfTime` | Over the time limit |
| `cannotConfine` | The sandbox could not be made, so nothing was decoded |
| `locked` | A PDF that needs a password. This version has no way to give one. |
| `badRequest` | The caller's mistake: wrong arguments, a folder, a pipe, a file open for writing |
| `failed` | The decoder ended in a way that says nothing sure about the file |

`detail` is for a log. Part of it can come from the decoder, so do not show it or act on it. An exit with no line (the helper was ended from outside) is `failed`.

## What a caller must do

1. **Believe nothing before you have checked it.** `decodedImage()` checks sizes again. Anything else than this is `failed`:
   - one line, 1,024 bytes at most, with `protocol` 1;
   - `width` and `height` whole and positive, no larger than you asked (equal, with `--fill`), and `color` as you expect;
   - exactly `width` × `height` × 4 bytes, then the end;
   - exit status 0.
2. **Cancel by ending the helper** (SIGTERM or SIGKILL), or by closing your end of its output. The sandbox and all in it go with it.
3. **Keep your end of the output to yourself.** The helper takes its closing as your end, which is how it ends when you are killed. Node and Rust do not pass it to other children unless told to.
4. **Start one for the picture being looked at without waiting** for thumbnails in progress, and give the thumbnails `--background`.
5. **Start it and read it on a thread of your own, not on JavaScript's,** where you can. See "Starting it from an app".
6. **Do not start it from a unit that forbids sandboxes.** See "Units".

In Node, the plain form:

```js
const file = await open(path, "r");
const child = spawn("/usr/libexec/rouge/picture-helper", ["--fit", "1040x650"], {
  stdio: [file.fd, "pipe", "inherit"],
  signal, // aborting ends the helper
});
await file.close(); // the helper has its own copy
```

## Kinds

| Name | State |
| --- | --- |
| `jpeg`, `png`, `avif`, `svg`, `pdf` | Checked by G11 on each run, on x86_64; seen on aarch64 |
| `webp`, `gif`, `jxl` (JPEG XL), `tiff`, `bmp` | Seen on aarch64 with the program, and on x86_64 with the library alone |
| HEIC (iPhone photos) | **Not supported.** The image has no HEVC decoder. Whether it should have one is with the owner |

This is the whole list. The library knows more kinds (TGA, DDS, EXR, JPEG 2000 and others); they are `unsupported`, because each is more code open to a hostile file and nobody has asked for them. So are a compressed SVG (`.svgz`) and a camera's raw files.

A picture in high dynamic range (an AVIF in PQ or HLG) is pressed into sRGB: its brightest parts come out white.

An animated GIF, WebP or PNG gives its first frame.

## Limits

| Limit | Value | Why |
| --- | --- | --- |
| Asked sides | 1 to 8,192, and 128 MiB of pixels in all | `DecodedImage`'s own limits |
| The file | 512 MiB | A decoder has it in its memory |
| Original sides | 32,768, and 200 million pixels | The largest phone cameras give 200 million. Not measured at that size |
| Memory | 1 GiB for each process in the sandbox (address space) | Highest seen on x86_64: 384 MB, a 48-megapixel JPEG at full size through the library; 243 MB, a 24-megapixel AVIF; 123 MB, a PDF page that draws a 48-megapixel JPEG |
| Time | 10 seconds, from the start to the last byte taken | The slowest seen on x86_64 was 0.41 s, a progressive JPEG of 24 megapixels through the library. The rest is room for slow machines |
| Processor time | 20 seconds for each process, held by the kernel | Holds even if the helper is gone. AVIF decodes on several processors, so it is above the time limit |
| At once | One for the picture being looked at, plus 4 thumbnails, and never more than half the processors | Advice, which the helper cannot hold. 40 thumbnails of 24-megapixel JPEGs took 3.0 s one at a time, 0.72 s at 4 at once, 0.37 s at 8 (x86_64, 24 processors) |

- **The memory is counted in the caller's unit.** A unit with a limit of its own must leave room for the decoder. The artwork program's unit (T677) can lower the source with `--max-source 4096`.
- **A picture within the size limits can still be `tooLarge`:** a 200-megapixel AVIF would need more than the memory limit.

## What it costs

Measured on the x86_64 test machine (24 processors, idle), from the start of the sandbox to the last byte, with test programs in the helper's place. The program itself does the same work and is still to be measured there.

### The bar: 100 ms to the first picture, at the panel's own size

Quick Look's picture area is 520 × 325 points, so 1040 × 650 pixels on a display at scale 2. The bar is for a JPEG of 24 megapixels, which comes out at 975 × 650.

| 24 megapixels, at 1040 × 650 | Time | |
| --- | --- | --- |
| **JPEG** | **85 ms** (80 to 91) | Meets the bar. Measured whole, from a running Node process |
| The same through the picture library | 232 ms | Why the helper does not use it for a JPEG |
| JPEG, progressive | 226 ms | Later than the bar, accepted |
| AVIF | 261 ms | Later than the bar, accepted |

So a viewer shows the thumbnail until the picture comes.

- **How a JPEG is made fast.** libjpeg-turbo, already in the image, decodes straight to 1/2, 1/4 or 1/8 of each side. The helper takes the smallest that still covers what was asked, then reduces it. It is C code on hostile data, inside the sandbox, with the strictest filter. A JPEG it does not take (CMYK, for one) goes through the library.
- **Where the time goes:** 73 of the 85 ms are the decode. Most of that is reading the compressed data, which no reduced size avoids, so the time follows the file's size: this one is 10 MB, a heavy one.
- **A larger panel, 2080 × 1300** (out at 1950 × 1300, 10.1 MB of pixels): 96 ms, and 75 ms for the same photo at 6 MB.

### Other requests

| | Time |
| --- | --- |
| Making the sandbox | 2 to 3 ms |
| Artwork at 128, from a small JPEG (1200 × 800) | 15 ms |
| Thumbnail at 256, from a 24-megapixel JPEG | 78 ms |
| PDF page of text, at 1040 × 650, its facts included | 20 ms |
| PDF page that draws a 48-megapixel JPEG, its facts included | 330 to 340 ms |
| 24-megapixel JPEG at full size | 125 ms |
| 24-megapixel AVIF at full size | 241 ms |

## Starting it from an app

Measured on the same machine from a Node process of 255 MB, 20 times each.

| | JPEG at 975 × 650 | at 1950 × 1300 |
| --- | --- | --- |
| The whole request | 85 ms | 96 ms |
| JavaScript's thread held, in all | 3.8 ms | 7.2 ms |
| Of it, by the call that starts the child | 1.0 ms | 1.0 ms |
| The pixels arrive in | 39 pieces | 156 pieces |

- **Best from a native thread.** The framework's native module can start the helper and read the pixels into their final place on a thread of its own. JavaScript's thread then pays neither the start nor the pieces. The large request takes 91 to 94 ms that way.
- **The helper asks for a pipe of 1 MiB** when its output is a pipe: 11 reads instead of 156. Node's own is a socket, where that does nothing.
- **A file in memory instead of the pipe is not offered.** It was no faster, and with it the helper could not see its caller go.
- **Arrow keys held** (25 starts a second, each ended by the next): the ended one and its sandbox are gone in 0.6 ms, and nothing piles up.
- **A picture opened while 4 thumbnails are made** takes no longer on 24 processors. On 4 processors it takes 101 ms instead of 74, and 84 ms when the thumbnails are at a lower priority: hence `--background`.

## The sandbox

A fresh one for each file, made with `bwrap`:

- **Files:** `/usr` and the library cache, read-only. For all but a JPEG also the fonts' configuration and an empty `/tmp` of 1 MiB. The picture comes as standard input and has no name there. Nothing of the account is visible, and nothing else can be written to.
- **Nothing else:** no network, no session or system bus, no other process in sight, no environment of yours.
- **A system-call filter**, the memory and time limits above, and no way to gain rights.
- **It ends with the helper**, and the helper ends with its caller.

So a program that has the network, like the artwork's, can hand over a hostile file: the decoder has no network.

The file is standard input because a sealed memory file cannot be mounted into a sandbox: `bwrap` refuses it. As standard input both kinds work.

**What a decoder taken over by a hostile file could still do:**

- give wrong pixels, of the size asked for, and write text into `detail`;
- use the processors until its time is over;
- use memory: up to its limit for a JPEG or a PDF. The picture library's decoders may make files in memory, which that limit does not count, so for them the bound is the time, and that they are the first to be ended when the machine runs out.

What runs inside:

| For | Runs | Filter |
| --- | --- | --- |
| A JPEG | Our program `jpeg`, with libjpeg-turbo | No thread, no process, no socket |
| Other pictures | The picture library's own decoder, which our `loader` starts after putting the filter on | Threads of its own process, and messages on the one socket it is given. No process, no new socket |
| | Our program `library`, the library's calling side. It decodes nothing | Processes, and sockets between them |
| A PDF page | Poppler's `pdfinfo`, then `pdftoppm` | No thread, no process, no socket |
| | Our program `page`, which starts them. It reads only what they print | Processes, and sockets between them |

The filter is a list of what is allowed; every other call fails. Each decoder puts it on, with the limits, before it reads a byte of the file, and says so to the helper: a decoder that ended before that is `cannotConfine`. The library's own sandbox is turned off, since this one is around it.

Orientation, color profiles, sizing and cropping are done inside. Outside, the helper reads the first 4 KiB to know the kind, checks the decoder's record of 33 bytes and passes the pixels on. It links the C library only. Poppler is started and never linked.

Two faults seen on the test machine that the helper guards against:

- Poppler spins for ever once its reader has gone, because a systemd unit ignores the signal that would end it. The helper restores that signal's default before it starts a decoder.
- The picture library by itself decodes with no sandbox when it cannot make one, and says so only in a warning.

## Units

The helper needs its caller's unit to allow a sandbox (T640, both architectures).

- **Works:** no restrictions (Files today), `NoNewPrivileges`, `PrivateTmp`, `PrivateNetwork`, `PrivateDevices`, `ProtectSystem` with `ProtectHome`, `MemoryDenyWriteExecute`.
- **`cannotConfine`:** `RestrictNamespaces=yes`, `SystemCallFilter=@system-service`, `RestrictAddressFamilies=AF_UNIX`; and a caller that has put itself under Landlock, which forbids mounts (from the kernel's documentation, not tried).

## Our own apps in a Flatpak

Preview and Photos will be Flatpaks (D402). There `/usr` is the runtime's, so the image's helper is not there, and `bwrap` cannot make a sandbox inside Flatpak's own.

**So each file gets a sub-sandbox of Flatpak's.** The framework's extension carries the helper, built from the same source. The framework's one call asks Flatpak's portal (`org.freedesktop.portal.Flatpak`, `Spawn`) to start it, so an app is written the same in both places.

- **What the call asks for:** a sandbox (flag 4), **no network (flag 8), which must be asked for explicitly: without it the sub-sandbox has the app's own network,** and its end when the app leaves the bus (flag 16).
- **`--in-flatpak` tells the helper where it is.** It then starts no `bwrap`. Instead it puts its own Landlock rules, its system-call filter and its limits on the decoder. It refuses with `cannotConfine` in the app's own sandbox, in a plain start by the portal, in a sub-sandbox that has a network, and when the kernel has no Landlock.
- **It is never a fallback.** Without the option, a helper that cannot use `bwrap` refuses.
- **To cancel,** close your end of the output, or use the portal's `SpawnSignal`. The process you would end is not your child there.
- **The cost** (x86_64 test machine, a stand-in in a tiny runtime): 24 ms for the smallest picture, 100 ms for the 24-megapixel JPEG at 975 × 650. The full platform may start slower: not measured.
- **Tried with the program** (aarch64 VM of our image, a tiny runtime, 2026-12-23): every kind but PDF decodes. A probe in the picture library's decoder's place reached none of the app's data, a file to write, a network port, a bus, another process. Started by the portal without the helper, it could write files; in the app itself it reached all of them. No image test holds this yet.

One sub-sandbox kept for many files would start each in under 1 ms. It was not chosen: with one for each file nothing lives on after a file, a bad file can never reach the next, and there is no second protocol. It is a later question, if an app of ours shows many thumbnails from inside a Flatpak.

**PDF there is a second step, after the image's helper.** The stock platform has the picture library and libjpeg-turbo, and not Poppler. Our extension then carries, besides the helper (2.9 MB with its decoders), Poppler's `pdfinfo` and `pdftoppm`, started and never linked, on the same terms as in the image, and `libpoppler`: 5.2 MB on aarch64. Every other library they need is in the platform (read from its definition at our pin, not tried). Until then a PDF is `unsupported` with `--in-flatpak`.

## The checks

- **G11**, an image test in G7's machine (`os/tests/integrity.py`, `os/tests/picture-guest.py`), as the signed-in user:
  - each answer's line, size, number of bytes and colors, and each error;
  - a probe in every decoder's place reaches nothing of the user's, no bus, no network; run plainly, the same probe reaches all of it;
  - a unit that forbids sandboxes gets an error and no pixels;
  - a decoder that never ends is stopped, and nothing of a request is left once its time, its reader or its caller has gone.
- **The element's own tests** (`cargo test`, on both architectures): the system-call filter under the build machine's kernel, sizing and cropping, the kinds by their first bytes, the request, the answer's line.
- **By hand**, on aarch64: 1,500 files of every kind, damaged at random, each gave a picture or one line of error. On aarch64 G11 runs by hand in the Mac's VM ([mac-vm.md](mac-vm.md)).

## Not in this version

- **A part of a page at a high zoom.** A whole page can be asked for up to 8,192 pixels a side. Poppler can draw a part, so a later `--region` would leave the answer as it is.
- **Passwords, animation, the text of a PDF, wide color.**
- **macOS and the canvas.** There is no helper there, so the framework uses fakes or its own samples.
