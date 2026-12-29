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
around it, whatever its size. It draws no control, takes no pointer, keys or focus, and says nothing
of a file it cannot play: the app reads `state` and says it. `label` is its accessible name (default
"Video"); `className`, `style` and `testID` are the box's.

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

The check is the behaviour part `video` (`packages/components/test/video.py`).
