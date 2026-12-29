# Showing a video (`useVideo`, `<Video>`)

An app shows a video file with one hook and one element (T2632), both of `@rouge-kit/components`:

```tsx
const video = useVideo(file);   // a path, as a launch or a drop gave it
<Video video={video} />
<Button onPress={video.isPlaying ? video.pause : video.play}>…</Button>
```

A packaged app that plays sound says so: `"playsSound": true` in its `kit` section
([making-an-app.md](making-an-app.md), "An app that plays sound").

## What the hook tells

| Field | What it is |
| --- | --- |
| `state` | `opening`, then `ready` (the first picture is shown) and `ended` (at the end, paused there). `unsupported`: no kind of video that may play here, or no player or decoder on this computer. `unreadable`: the file cannot be read or is broken, or the decoder ended in the middle. `busy`: the app's share of the system's decoder is in use, or the machine has no room for the pictures (below) |
| `isPlaying` | whether it is playing. False at the start and at the end |
| `duration` | in seconds, once ready; `undefined` when the file does not say |
| `position` | in seconds; new about four times a second while playing |
| `play()` | plays; from the end, begins again |
| `pause()` | |
| `seek(seconds)` | goes to that place; paused, its picture is shown. Asked while the file opens, it is done once it is ready, so an app that resumes where the person was calls it in an effect |

`file` is the path as `onLaunch` or a drop gives it, a `string` or a `Buffer`; pass it on as it is.
Another file, and the end of the component, stop the sound and let the file go. **Call the hook in
what shows the video, inside its window**: a hook above the `<Window>` goes on playing when the window
closes, as long as the app runs.

## The element

`<Video>` fills its parent. The picture is whole, in its proportions and in the middle, with black
around it, whatever its size: turned as the file says (a phone's video stands upright), and with the
file's shape of a pixel. It draws no control, takes no pointer, keys or focus, and says nothing
of a file it cannot play: the app reads `state` and says it. `label` is its accessible name (default
"Video"); `className`, `style` and `testID` are the box's.

Where no sound can be played (no sound server, or an app without `playsSound`) the picture plays in
silence, and nothing says so. When the sound server goes away in the middle, the player begins the
file again where it was, silent: the picture stands for a moment.

## When the decoder is busy

An app has a share of the system's decoder: four videos at once. A video past it is `busy`, and `play`
does nothing to it. Once another video is closed it plays, when it is opened anew: another file, or what
calls `useVideo` mounted again (a new `key`). Nothing in the library tries again by itself.

A connection that the decoder closes before it answers says something else: more than 32 streams of the
person's are open, or the decoder could not start. The player tries once more after half a second, and then
goes on as with no decoder at all: the video is `unsupported`.

An app says that too many videos are open and offers to try again, with a button that mounts the player
anew. It makes no loop of its own.

## What plays

The formats are the player's (`crates/video/src/decoders.rs`, D479): WebM, Matroska and MP4 with free
formats, and H.264, H.265 and AAC. H.264 and H.265 go to the video chip where it has a decoder for them,
and otherwise, with AAC on every computer, to the system's decoder (below). Where the computer has none,
they are `unsupported`. A file with a picture or sound outside the list is `unsupported` whole. It plays
on Linux only: on macOS every file is `unsupported`. Volume, tracks, subtitles and speed are not there
yet.

## In a canvas entry

Fake the hook, as any controller: `<Fakes fakes={[fake(useVideo, () => ({ state: "ended", … }))]}>`.
With `source: ""` the box stays black (`packages/components/src/video.canvas.tsx`).

## How it works

The native module keeps a thread for each open video (`crates/node-host/src/video.rs`): it opens the
file, holds the player (`crates/video`) and does what the hook asks, so that JavaScript's thread never
waits for a disk or for GStreamer to load. GStreamer is loaded when the first video of a process is
opened. Each picture goes to a surface and never through JavaScript. The surface's producer says that
its pictures are of their own size (`SurfaceClient::is_picture_only`), and the backend has the
renderer scale them into the box; a web view's surface is drawn as before, a pixel for a pixel.

A frame says how it is seen (`Frame::form`: the turn, the shape of a pixel, the colors of a YCbCr
picture), and the renderer draws it so: no pixel is moved for a turn.

- **A video chip's decoder** (`va`, V4L2) hands its pictures over as dmabufs, which go to the surface as
  they are, with the sample lent until the graphics card has read it. The decoder is asked for four
  buffers more than it needs. Where the decoder cannot give them, or the graphics card refuses one (an
  unknown format or modifier, or a chip on another card), the player says so on stderr, begins the file
  again where it was, and the pictures go through memory.
- **Otherwise** they are NV12 in memory (10 bits are cut to 8), uploaded, and made colors by the
  renderer. Of an odd width or height the last column or row is left out.

## The system's decoder

A program apart (T2628, `os/services/media`), which the player reaches on
`$XDG_RUNTIME_DIR/rouge-media/decode`, one connection for each stream. No decoder of these formats from
the runtime is ever loaded into the app.

- `decodebin` stops at the demuxer's parsed stream, which goes into an element of the player's own
  (`src/system.rs`): flushes, segments, the end and tags pass through it in their order, so the clock,
  seeking, the position and the end are the player's as for any file. The demuxer's codec data is what
  the decoder is opened with.
- `src/service.rs` is the client of version 2 of the protocol; the protocol is the base's own file
  (`os/services/media/protocol/src/lib.rs`). The decoder is waited for on the video's streaming thread
  only, never for more than 10 s, and a seek or a closing ends the wait.
- Its pictures are I420, of 8 or 10 bits, and are copied into NV12 as they come (so 10 bits are cut to
  8), with the slot released at once. Matrix, range and transfer are the stream's; what it does not say
  is the file's, then by the picture's lines. Primaries are not used. Interlaced pictures are shown
  woven, and the whole planes are shown. The pixels' shape is the one the decoder says, else the file's,
  else square; a shape past sixteen to one is not taken.
- A chip that is there and does not take a stream is left: the file begins again where it was, with the
  system's decoder.
- A packaged app reaches the socket only if it declares `"decodesVideo": true`
  ([making-an-app](making-an-app.md)), which alone gives nothing: the image grants the socket by the app's id,
  for now to `com.rougeos.Videos` alone. Without the grant such a video is `unsupported`.

The check is the behaviour part `video` (`packages/components/test/video.py`), and `crates/video`'s
own (`cargo test -p kit-video --features test-hooks`): `tests/play.rs`, and `tests/system.rs` for the
system's decoder, against a stand-in of it. With `KIT_MEDIA_SERVICE` (the built program) and
`KIT_FFMPEG` (an ffmpeg with libx264 and libx265) both play clips of their own through the real one.

### The pictures' memory

The app makes it when the decoder asks (`NeedPool`): a sealed memfd of 6 slots, all of it taken at once,
which the decoder writes into and the app only reads. It asks again when the pictures' size changes.

| Pictures | A pool |
| --- | --- |
| 1920 by 1080, 8 bits | 18 MiB |
| 1920 by 1080, 10 bits | 36 MiB |
| 3840 by 2160, 8 bits | 71 MiB |
| 3840 by 2160, 10 bits | 142 MiB |
| 4096 by 2304, 10 bits (the largest) | 162 MiB |

A film holds one pool while it plays or is paused, and for a moment a second one (at most three in all)
when its size changes. It is given back when the video is closed, another file is opened, or the video
fails. A film for which the machine has no room is `busy`: opened anew once there is room, it plays.

The decoder's messages are not trusted. A pool is made only for 1 to 6 slots of at most 32 MiB each (so
192 MiB, and 576 MiB for three); `NeedPool` more than three times with no picture between ends the
stream; the decoder's seals against a change of size are seen before the first byte is read; every
offset and stride of a picture is held to its slot; and nothing but pixels is read from the memory.

## On a machine with a video chip

No hosted machine has one, so this is a person's to run, from `kit/`, with an H.264 file:

```sh
cargo run --release -p kit-video --example chip -- FILE
```

It plays twenty seconds without a window and prints the decoder (`vah264dec`, `v4l2slh264dec`), whether
the pictures were dmabufs or memory, and the share of a processor. In a window, where the graphics card
must take the dmabufs: build the native module and the check's app, and give it the file under the name
its "Wide" button opens.

```sh
crates/node-host/build-addon.sh
(cd packages/components/test/app && node ../../../cli/node/cli.mjs build --entry video.tsx --css app.css --out dist/video.mjs)
d=$(mktemp -d) && ln -s "$(realpath FILE)" "$d/wide.webm" && VIDEO_DIR="$d" node packages/components/test/app/dist/video.mjs
```

Press Wide, then Play. The terminal says `kit: surface dmabuf ...` once when a dmabuf reached the
renderer; `kit: video: a dmabuf was refused` or `kit: surface frame: not read` says that it did not
take it. `top -p $(pgrep -f dist/video.mjs)` gives the processor's share.
