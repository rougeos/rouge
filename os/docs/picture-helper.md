# The picture helper

Task T675. How a program on Rouge gets the pixels of a picture, or of one page of a PDF, that it has no reason to trust: Quick Look, Files' thumbnails, Preview, the artwork of what is playing.

**Status: the program is in the TEST and dev images.** Its source is [`os/picture-helper/`](../picture-helper/), its element `rouge/picture-helper.bst`, its image test G11 ([below](#the-checks)). What has not been tried says so.

Apps do not start it by themselves: the framework has one call for it (T681). This page is for whoever writes that call, and for a program outside the framework, like the artwork's (T677).

## In one minute

- The base has one program, `/usr/libexec/rouge/picture-helper`. Your program starts it as its child, once for each picture, with the open file as its standard input.
- It answers on its standard output: one line of JSON, then the pixels, ready for the framework's `decodedImage()`.
- It decodes in a sandbox made for that one file. If it cannot make the sandbox, it gives an error and no pixels. There is no setting that decodes without one.
- To cancel, end it.

It is not a service: it has no socket and no name on a bus, and it holds no privilege. It runs as your user, in your unit.

## The request

```
picture-helper (--fit WxH | --fill WxH | --facts | --sizes) [--page N] [--kinds LIST] [--max-source SIDE] [--max-seconds S]
               [--background] [--in-flatpak]
```

| Argument | Meaning |
| --- | --- |
| standard input | The open file: a regular file open for reading only, or a memory file sealed against writing, growing and shrinking. Never a path. The helper opens it again for itself, so your position in it does not matter and does not move; it must be a file your user may open. You may close your own handle as soon as the helper has started. |
| `--fit WxH` | The whole picture inside W by H pixels, its shape kept. A picture made of pixels is never enlarged. A PDF page and an SVG have no pixels of their own, so they are drawn as large as the box allows. Over 128 MiB of pixels, the answer is made smaller to stay within them. |
| `--fill WxH` | Exactly W by H pixels: the picture covers the box and is cropped at its center. A smaller picture is enlarged. A box of more than 128 MiB of pixels is a `badRequest`. |
| `--page N` | The page of a PDF, counted from 1 (the default), whatever number is printed on it. A picture has one page. |
| `--facts` | The facts alone, with no pixels. It takes the place of a size: exactly one of these and `--sizes` is given. |
| `--sizes` | The sizes of all pages of a PDF: an answer of its own, below. |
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

## The sizes of all pages

For a viewer that lays out a whole PDF before it has drawn it (Quick Look gives a wide page among tall ones its own room). It is a request of its own:

```
picture-helper --sizes [--max-seconds S] [--background] [--kinds LIST]
```

The file is standard input, as ever. `--sizes` takes the place of a size, like `--facts`: with `--fit`, `--fill`, `--facts` or `--page` it is a `badRequest`. It is for a PDF: a picture is `unsupported`.

The answer is one line of JSON, 1,024 bytes at most with its newline, then `sizes` × 8 bytes, then the end:

```json
{"protocol":1,"kind":"pdf","pages":3,"sizes":3,"unit":"points"}
```

| Field | Meaning |
| --- | --- |
| `pages` | How many pages the file has |
| `sizes` | How many sizes follow: all of them, and at most 10,000. With more pages than that, these are the first 10,000; ask for one of the others with `--facts --page N` |
| `unit` | Always `points` (72 to an inch) |

**Each size is 8 bytes:** the width, then the height, each a 32-bit float, little-endian. It is what `original` says of that page: its crop box, upright, after the page's rotation. **The sizes are always in page order, from page 1.** A list is never shorter than `sizes` says: a reading stopped by `--max-seconds` answers the error `outOfTime`, with no sizes, never a part of the list that could pass for all of it. A page whose size cannot be told is **0 by 0**; asking for it gives its error.

Three pages, A4 upright, A4 on its side and a square of 200, are the line above and these 24 bytes (as numbers: 595.32 841.92, 841.92 595.32, 200 200):

```
7b d4 14 44 e1 7a 52 44   e1 7a 52 44 7b d4 14 44   00 00 48 43 00 00 48 43
```

A caller checks it as it checks a picture: `protocol` 1; `pages` whole and at least 1; `sizes` whole, equal to the smaller of `pages` and 10,000; `unit` `points`; exactly `sizes` × 8 bytes, then the end; exit status 0; and each size either 0 by 0, or both numbers from 1 to 1,000,000,000 (the helper has checked this too). Errors are the same one line as for a picture.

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
| `jpeg`, `png`, `avif`, `webp`, `gif`, `jxl` (JPEG XL), `tiff`, `bmp`, `svg`, `pdf` | Checked by G11 on each run, on x86_64; on aarch64 by hand |
| HEIC (iPhone photos) | **Not supported.** The image has no HEVC decoder. Whether it should have one is with the owner |

This is the whole list. The library knows more kinds (TGA, DDS, EXR, JPEG 2000 and others); they are `unsupported`, because each is more code open to a hostile file and nobody has asked for them. So is a compressed SVG (`.svgz`).

- **An SVG is known by its root element,** which must begin in the file's first 4 KiB. One with a longer comment before it is `unsupported`.
- **A camera's raw file is not a kind of ours.** Canon's CR2 is `unsupported`. Others that are built on TIFF (NEF, ARW, DNG) come out as the TIFF they contain, which can be a small preview, or as `damaged`.

A picture in high dynamic range (an AVIF in PQ or HLG) is pressed into sRGB: its brightest parts come out white.

An animated GIF, WebP or PNG gives its first frame.

## Limits

| Limit | Value | Why |
| --- | --- | --- |
| Asked sides | 1 to 8,192, and 128 MiB of pixels in all | `DecodedImage`'s own limits |
| The file | 512 MiB | A decoder that is given a stream has it all in its memory |
| Sizes in one answer | 10,000 pages | 80,000 bytes. What Poppler says of that many pages, under 2 MiB, is all the decoder holds |
| Original sides | 32,768, and 200 million pixels | The largest phone cameras give 200 million. Not measured at that size |
| Memory | 1 GiB for each process in the sandbox (address space) | Highest seen on x86_64: 384 MB, a 48-megapixel JPEG at full size through the library; 243 MB, a 24-megapixel AVIF; 123 MB, a PDF page that draws a 48-megapixel JPEG |
| Time | 10 seconds, from the start to the last byte taken | The slowest seen on x86_64 was 0.60 s, a PNG of 48 megapixels. The rest is room for slow machines |
| | 250 ms more, then the helper itself is ended | For a caller that has not taken all of the answer by then: it gets no error line, or a part of the pixels, and must take that as `failed` |
| Threads | As on a machine of 4 processors, whatever the machine has. An AVIF in tiles is decoded 4 tiles at a time | A thread for each of many processors, with memory of its own, does not fit in the memory limit. See "What it costs" |
| Processor time | 20 seconds for each process, held by the kernel | Holds even if the helper is gone. Some kinds are decoded on several processors, so it is above the time limit |
| At once | One for the picture being looked at, plus 4 thumbnails, and never more than half the processors | Advice, which the helper cannot hold. See "A page of 40 thumbnails" |

- **The memory is counted in the caller's unit.** A unit with a limit of its own must leave room for the decoder. The artwork program's unit (T677) can lower the source with `--max-source 4096`.
- **A picture within the size limits can still be `tooLarge`:** a 200-megapixel AVIF would need more than the memory limit.

## What it costs

Measured with the program on the x86_64 test machine (24 processors, idle, 2026-12-23): the whole request, from a running Node process, 5 to 40 times each. The time is the middle one, with the least and the most in brackets.

### The bar: 100 ms to the first picture, at the panel's own size

Quick Look's picture area is 520 × 325 points, so 1040 × 650 pixels on a display at scale 2. The bar is for a JPEG of 24 megapixels, which comes out at 975 × 650.

| 24 megapixels, at 1040 × 650 | Time | |
| --- | --- | --- |
| **JPEG** | **91 ms** (88 to 94) | Meets the bar |
| The same in a Flatpak's sub-sandbox | 102 to 120 ms | Over the bar. See "Our own apps in a Flatpak" |
| JPEG, progressive | 229 ms (228 to 233) | Later than the bar, accepted |
| AVIF | 400 ms (391 to 403) | Later than the bar, accepted. It was 254 ms: see "Four processors, on every machine" |

So a viewer shows the thumbnail until the picture comes.

- **How a JPEG is made fast.** libjpeg-turbo, already in the image, decodes straight to 1/2, 1/4 or 1/8 of each side. The helper takes the smallest that still has a pixel for each one asked for, then reduces it. Through the picture library the same JPEG took 232 ms (an earlier version). It is C code on hostile data, inside the sandbox, with the strictest filter. A JPEG it does not take (CMYK, for one) goes through the library.
- **Where the time goes:** most of it is reading the compressed data, which no reduced size avoids, so the time follows the file's size: this one is 10 MB, a heavy one.
- **A progressive JPEG at an eighth** (T907: thumbnails of a large photo, the panel at scale 1). There the parts stored at full size come from the first value of each block alone, so the helper leaves their other passes out before libjpeg-turbo reads the file, and puts in their place a pass of a few bytes that says those values are zero: without it, libjpeg-turbo would smooth the picture and change it. The pixels are the same to the last bit. Only a file understood from start to end, with every value sent in full, is changed. At a quarter or more, every pass counts and nothing changes. In a build machine on aarch64 (2026-12-29, the middle of 15, the whole request at 520 × 325, a made-up picture of 24 megapixels), not yet measured on the test machine:

  | | Usual | Progressive, before | Progressive, now |
  | --- | --- | --- | --- |
  | 4:2:0 | 126 ms | 338 ms | 73 ms |
  | 4:4:4 | 144 ms | 416 ms | 64 ms |
- **A larger panel, 2080 × 1300** (out at 1950 × 1300, 10.1 MB of pixels): 118 ms (114 to 124).

### Other requests

| | Time |
| --- | --- |
| The smallest JPEG: what every request costs | 4.6 ms (4.0 to 6.2) |
| Its facts alone | 4.4 ms |
| The smallest PNG, through the picture library | 9.2 ms (7.9 to 11.1) |
| Artwork at 128, from a JPEG of 1200 × 800 | 9.2 ms |
| WebP of 320 × 200 | 10 ms |
| PNG of 1200 × 800, at 1040 × 650 | 32 ms |
| SVG with text, at 1040 × 650 | 32 ms |
| Thumbnail at 256, from a 24-megapixel JPEG | 76 ms |
| PDF page of text, at 1040 × 650, its facts included | 24 ms |
| PDF page that draws a 48-megapixel JPEG, its facts included | 335 ms |
| 24-megapixel JPEG at full size | 255 ms |

### A large PDF

The last page of a scan of 57 pages (500 MB), at 1040 × 650, against the only page of one of 9 MB with the same picture. G11 on x86_64, in its virtual machine of 4 processors (2026-12-27), the file in the page cache; the memory is the most that the whole request held:

| | Time | Memory |
| --- | --- | --- |
| The page of 9 MB, by a name | 0.12 s | 9 MiB |
| **The page of 500 MB, by a name** | **0.13 s** | **9 MiB** |
| The same as a stream | 0.89 s | 519 MiB |
| The sizes of the 57 pages | 0.03 s | 4 MiB |
| The sizes of 12,000 empty pages (10,000 given) | 0.07 s | not measured |

On arm64 the same parts of G11, run outside the image in a build machine: 0.10 to 0.26 s and 9 to 10 MiB for the page of 500 MB; before this change 0.98 s and 520 MiB.

### A page of 40 thumbnails

At 256 pixels, with `--background`:

| At once | From 24-megapixel JPEGs | From JPEGs of 1200 × 800 |
| --- | --- | --- |
| 1 | 3.05 s | 383 ms |
| 2 | 1.49 s | 194 ms |
| 4 | 0.76 s | 93 ms |
| 8 | 0.40 s | 66 ms |

### Four processors, on every machine

A decoder starts as many threads as it is told there are processors. On the test machine that was 24, each with a heap of its own, which filled the memory limit: a PNG, an SVG and some AVIFs failed there, and not on machines with fewer processors. So in the sandbox all threads share one heap, the kernel does not tell the number, and a small library of ours answers 4.

**It made a large AVIF slower.** Where the version before it worked, that version was faster. A 24-megapixel AVIF at 1040 × 650, on the test machine:

| | In 42 tiles | As one picture |
| --- | --- | --- |
| Before: 24 threads, a heap for each | 254 ms | failed |
| **Now: told 4 processors, one heap** | **398 ms** | **431 ms** |
| The same, told 8 | 404 ms | 429 ms |
| The same, told 24 | 410 ms | 431 ms |

- **The number of threads is not the cause:** 4, 8 and 24 take the same time.
- **The one shared heap is a likely cause,** since the threads would then wait for each other. Nobody has tried it.
- **Why the number is answered at all:** a decoder that is told nothing takes one thread. On an aarch64 machine the picture in one piece then took 1,225 ms instead of 510.

## Starting it from an app

From a Node process of 255 MB, on the same machine (measured before the program was finished, with a stand-in that did the same work):

| | JPEG at 975 × 650 | at 1950 × 1300 |
| --- | --- | --- |
| JavaScript's thread held, in all | 3.8 ms | 7.2 ms |
| Of it, by the call that starts the child | 1.0 ms | 1.0 ms |
| The pixels arrive in | 39 pieces | 156 pieces |

- **Best from a native thread.** The framework's native module can start the helper and read the pixels into their final place on a thread of its own. JavaScript's thread then pays neither the start nor the pieces.
- **The helper asks for a pipe of 1 MiB** when its output is a pipe: 11 reads instead of 156. Node's own is a socket, where that does nothing.
- **A file in memory instead of the pipe is not offered.** It was no faster, and with it the helper could not see its caller go.
- **Arrow keys held** (24 starts a second, each ended by the next): the ended one is gone in 0.4 ms (0.3 to 1.6), and nothing piles up.
- **A picture opened while 4 thumbnails are made** takes no longer on 24 processors (86 ms). On 4 processors a stand-in took 101 ms instead of 74, and 84 ms when the thumbnails were at a lower priority: hence `--background`.

## The sandbox

A fresh one for each file, made with `bwrap`:

- **Files:** `/usr` and the library cache, read-only. For all but a JPEG also the fonts' configuration and an empty `/tmp` of 1 MiB. The file comes as standard input. A PDF that is an ordinary file is also at `/document`, read only ("A PDF by a name"). Nothing else of the account is visible, and nothing else can be written to.
- **Nothing else:** no network, no session or system bus, no other process in sight, no environment of yours, no way to learn how many processors there are.
- **A system-call filter**, the memory and time limits above, and no way to gain rights.
- **It ends with the helper**, and the helper ends with its caller, whatever ended them. Files that the caller has open beside its standard ones are closed before the sandbox is made.

So a program that has the network, like the artwork's, can hand over a hostile file: the decoder has no network.

The file is standard input because a sealed memory file cannot be mounted into a sandbox: `bwrap` refuses it. As standard input both kinds work.

### A PDF by a name

Poppler reads a PDF given as a stream to its end before it draws anything, twice for a page. A file it can open by a name, it reads only where it needs to. So the time and memory of a page hardly depend on the file's size.

An ordinary file that is a PDF is therefore mounted into the decoder's sandbox as `/document` (task T1942). This is as safe as the stream for these reasons, each held by a test:

- **The name is fixed,** the same for every file. The file's own name and folder are never told.
- **The helper mounts the file it already holds open** (`bwrap --ro-bind-fd`), read only, not a path. So a file that is exchanged for another meanwhile is never read.
- **The sandbox stays without `/proc`,** where the mount's origin could be read.
- **What does not change:** the decoder reads the same bytes, has nothing else of the account, and can write nowhere.

**The stream is kept** for a memory file sealed against writing (it cannot be mounted), for a file that has no name any more, for a file system where the mount fails (the helper then starts the decoder once more, without it), and inside another Flatpak app, which has no mounts of its own. Those take the time and memory of before.

A file that gets shorter while it is read ends the decoder or gives an error, never the helper.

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

The filter is a list of what is allowed; every other call fails. Each decoder puts it on, with the limits, before it reads a byte of the file, and says so to the helper: a decoder that ended before that is `cannotConfine`. A limit of the caller's that is lower already stays. The library's own sandbox is turned off, since this one is around it.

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

- **What the call asks for:** a sandbox (flag 4) and **no network (flag 8), which must be asked for explicitly: without it the sub-sandbox has the app's own network.** The framework makes the call with the platform's own `flatpak-spawn --sandbox --no-network`.
- **What it does not ask for:** an end when the app leaves the bus (flag 16, `--watch-bus`). The signal that the portal then sends can come while the sandbox is being made, and one of 800 stayed behind for good (T1016). It is not needed: an app that dies closes the output, and the helper ends itself.
- **`--in-flatpak` tells the helper where it is.** It then starts no `bwrap`. Instead it puts its own Landlock rules, its system-call filter and its limits on the decoder. It refuses with `cannotConfine` in the app's own sandbox, in a plain start by the portal, in a sub-sandbox that has a network, and when the kernel's Landlock is missing or older than version 6 (Linux 6.12).
- **It is never a fallback.** Without the option, a helper that cannot use `bwrap` refuses.
- **To cancel,** close your end of the output. The process you would end is not your child there. The helper then ends, its decoder with it, and Poppler's command with `page` (T2647: seen in a sandboxed app, nothing left 2 s after the close, also while a page was being drawn). If it must be a signal, `SIGINT` is the one that reaches every program in the sandbox; `SIGTERM` leaves the rest running.
- **Killing `flatpak-spawn` instead cancels nothing** if the output stays open: the helper, its decoder and Poppler's command go on until the helper's own time is up, 10 s after its start or less with `--max-seconds`, and then all end (tried once with `SIGKILL` on a page that takes longer: gone 10.3 s after Poppler was first seen). So close the output, whatever else you do.
- **The cost** (x86_64 test machine, in a tiny runtime): 20 to 37 ms for the smallest picture (48 ms for the first of all), **102 to 120 ms for the 24-megapixel JPEG at 975 × 650, over the bar of 100**, and 426 ms for the AVIF. It is the portal's start that is added. The full platform may start slower: not measured.
- **Tried with the program** (a tiny runtime, 2026-12-23): in the aarch64 VM of our image and on the x86_64 test machine JPEG, PNG, AVIF, WebP, JPEG XL and SVG decode. GIF, TIFF and BMP were not tried there. A probe in the picture library's decoder's place reached none of the app's data, a file to write, a network port, a bus, another process. Started by the portal without the helper, it could write files; in the app itself it reached all of them. On the stock Platform (2026-12-25, arm64) the framework's call read a JPEG, a PNG and an AVIF, and probes reached nothing of the account, no bus and no network: the delivery test with `--stock-platform` holds this ([app-delivery.md](app-delivery.md), "On the stock Platform"), and is run by hand.

One sub-sandbox kept for many files would start each in under 1 ms. It was not chosen: with one for each file nothing lives on after a file, a bad file can never reach the next, and there is no second protocol. It is a later question, if an app of ours shows many thumbnails from inside a Flatpak.

**Pictures are in the extension** (T1017): the helper, `jpeg`, `library`, `loader` and `processors.so`, the image's own files, at `/app/lib/kit/libexec/rouge/` as the app sees it. The test is part of DL1 ([app-delivery.md](app-delivery.md)).

**PDF pages too** (T2647). The stock platform has the picture library and libjpeg-turbo, and not Poppler. The extension carries, besides the helper and its decoders, `pdfinfo`, `pdftoppm` and `libpoppler` in `libexec/rouge/poppler/` ([app-delivery.md](app-delivery.md)). With `--in-flatpak`, `page` starts the two there, with their library path for them alone, and its Landlock rules allow those three paths beside what every decoder has. The file reaches them as a stream, never by a name, so a page of a large PDF costs more there than in the image.

## The checks

- **G11**, an image test in G7's machine (`os/tests/integrity.py`, `os/tests/picture-guest.py`), as the signed-in user:
  - each answer's line, size, number of bytes and colors, and each error;
  - a probe in every decoder's place reaches nothing of the user's, no bus, no network; run plainly, the same probe reaches all of it;
  - in a decoder's place, 64 threads leave most of the memory limit free, and there are four processors, whatever the machine has;
  - a decoder that lies about its answer is not believed;
  - in a sandbox like Flatpak's, `--in-flatpak` gives pictures; without Landlock there, an error;
  - a PDF's decoder finds an ordinary file as `/document`, cannot write to it and learns nothing of its name or folder; a sealed memory file, a file with no name left and one that cannot be mounted come as a stream; a file exchanged at its path is not read;
  - `--sizes`: each page's size, the first 10,000 of 12,000, its errors, and a decoder of sizes that lies;
  - a page of a PDF of 500 MB takes at most 0.35 s and 64 MiB more than one of 10 MB; a reading of it that is canceled leaves no process; a file cut short while it is read gives a picture or an error;
  - a unit that forbids sandboxes gets an error and no pixels;
  - a decoder that never ends is stopped, and nothing of a request is left once its time, its reader or its caller has gone, with a pipe as the output and with a pair of sockets.
- **The element's own tests** (`cargo test`, on both architectures): the system-call filter under the build machine's kernel, sizing and cropping, the kinds by their first bytes, the request, the answer's line, and the passes left out of a progressive JPEG (the same pixels; a file cut short, out of order or with too many passes is left as it is).
- **By hand**, on aarch64, with the program as it is now:
  - 1,000 files of every kind, damaged at random: each gave a picture or one line of error;
  - 2,040 requests for PDF pages with fractional crop boxes, turned all four ways: each gave its page at the right size;
  - files cut short while they were decoded: `damaged`, `failed`, or the whole picture when it had been read before the cut.
- On aarch64 G11 itself runs by hand in the Mac's VM ([mac-vm.md](mac-vm.md)).

## Not in this version

- **A faster AVIF.** A few heaps instead of one, within the 1 GiB, may bring back what the one shared heap seems to cost. Not tried.
- **A part of a page at a high zoom.** A whole page can be asked for up to 8,192 pixels a side. Poppler can draw a part, so a later `--region` would leave the answer as it is.
- **Passwords, animation, the text of a PDF, wide color.**
- **macOS and the canvas.** There is no helper there, so the framework uses fakes or its own samples.
