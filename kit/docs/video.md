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
| `state` | `opening`, then `ready` (the first picture is shown) and `ended` (at the end, paused there). `unsupported`: no kind of video that may play here, or no player on this computer. `unreadable`: the file cannot be read or is broken |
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

## What plays

The formats are the player's list (`crates/video/src/decoders.rs`, D479): WebM, Matroska and MP4 with
free formats, and H.264 and H.265 where the computer has a video decoder. A file with a picture or
sound outside the list is `unsupported` whole. It plays on Linux only: on macOS every file is
`unsupported`. Volume, tracks, subtitles and speed are not there yet, and a video's rotation tag and
pixels that are not square are not applied.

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

The check is the behaviour part `video` (`packages/components/test/video.py`), and `crates/video`'s
own (`cargo test -p kit-video --features test-hooks`).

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
