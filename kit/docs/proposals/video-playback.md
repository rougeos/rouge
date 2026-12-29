# Playing a video file (T1749)

A study. Stages 1 to 3 are built (T2627: `kit.playsSound`, `crates/video` and its check, `tests/play.rs`;
T2632: `useVideo` and `<Video>`, [video.md](../video.md)), and of stage 4 the code (T2636: the dmabuf way,
`Frame::form` with the colors, the turn and the pixel's shape, silence without a sound server), not yet
tried on a machine with a decoder; the proof at the end came before them. "Read" means read in the source at our pins,
"measured" means the proof's run, "believed" means neither.

## The recommendation

Play with **GStreamer from the apps' runtime**, in a small Rust crate of the kit that hands each picture
to the `surface` element as a dmabuf. GStreamer keeps sound and picture together, does pause and seek,
and reaches the video decoder by the two ways our hardware has. Which formats play is the owner's choice
(below), and the crate enforces it: what the runtime would decode by itself is more than nothing chosen.

## What is there at our pin (read)

- Packaged apps run on the freedesktop Platform (`kit/packages/cli/node/package.mjs`), and the image
  holds `freedesktop-sdk.bst:platform.bst` too. At 26.08.6 that has GStreamer 1.28.6 with the base,
  good, bad, ugly, libav and Rust plugin sets, FFmpeg's libraries, dav1d, libvpx, Opus, libva and
  PipeWire. The bad set is built with `va` and `v4l2codecs`; the good set with PulseAudio.
- The Platform's FFmpeg has a fixed list of decoders, and H.264, H.265, VC-1 and VVC are switched off.
- The `codecs-extra` extension of the Platform has a second FFmpeg with every decoder, x264 and x265,
  configured `--enable-gpl`. It is on the library path of an app that has it, and it came with the
  Platform on our first install from Flathub (`os/docs/app-delivery.md`). So on a usual machine
  GStreamer's libav plugin would decode H.264 in software today without anyone having chosen that
  (believed: not tried in an app).
- There is no OpenH264 element in the SDK.

## Three ways

| Way | For | Against |
| --- | --- | --- |
| **GStreamer pipeline** | in the runtime; clock, sync, pause and seek are its own; `va` and V4L2 decoders in one pipeline; LGPL; a Rust binding under MIT or Apache-2.0 (believed) | a large library with plugins chosen at run time, so what decodes has to be restricted and checked |
| **FFmpeg's libraries, our own player** | exact control of what decodes; fewer moving parts to ship | we write the queues, the audio clock, the sound output, seek and dmabuf export: the parts that go wrong, for no gain an app sees. No H.264 hardware path with the Platform's build, whose H.264 decoder is off (believed) |
| **The web view's `<video>`** | exists as an engine | a whole browser (about 270 MB) for a file; which codecs is the engine build's matter; the app controls it through a page |

libmpv is not in the Platform and is GPL unless built otherwise (believed), so it is not considered.

## Licenses

- Our framework is MIT OR Apache-2.0 and links nothing GPL (D477).
- GStreamer and its base and good plugins are LGPL-2.1-or-later (believed, from the project's word). We
  link them as shared libraries of the runtime and ship no copy.
- The Platform's FFmpeg is configured without `--enable-gpl` (read), so it is the LGPL build.
- `codecs-extra` is the point to decide: we would link nothing of it, but GStreamer would load a GPL
  library into the app's process, also into a third party's app that is not GPL-compatible. Whether that
  is acceptable is a licensing question for the owner, not something this page settles.
- Patents are a separate matter from copyright. H.264, H.265 and AAC carry patent claims in some
  countries. Who owes what when the runtime or a chip does the decoding is not verified here and wants
  a lawyer's word.

## Which formats may play: the owner's choice

**Chosen on 2026-12-29 ([D479](../../../decisions/D479-video-formats-chip-first-then-the-systems-decoders.md)):** B,
and where there is no chip, software H.264 and H.265 from a decoder of the system's in a process of its
own. `codecs-extra` is not loaded into the app. The table is what was asked.

| Choice | Plays | Costs |
| --- | --- | --- |
| A. Free formats only | WebM and MP4 or Matroska with VP8, VP9, AV1; Opus, Vorbis, FLAC, MP3 | nothing added. Most videos from phones and cameras (H.264, H.265) do not play |
| B. A, and H.264 and H.265 on the chip only | the same, and common videos where the computer has a decoder | no GPL code; not in a virtual machine or on a machine without the decoder; patent position to be asked |
| C. B, and software H.264 and H.265 from `codecs-extra` | nearly everything, everywhere | GPL code in the app's process; patent position to be asked; processor load and battery |

AAC is in the Platform's own FFmpeg (read), so under every choice it decodes unless we refuse it: the
owner says yes or no to it with the rest. Whatever is chosen, the crate holds it as a list: it ranks
decoders out and refuses other streams as unsupported.

## What a sandboxed app needs

- **Sound.** `sockets=pulseaudio` in the package. The generator writes `sockets=wayland;` only, so this
  is a change (`kit.playsSound` in the app's `package.json`, say). D190 gives playing with no question.
  The same socket would carry recording, which stays shut until a yes by the sound server's rule
  (T2299, T1740; `os/docs/flatpak-ceiling.md`).
- **The video decoder.** `devices=dri`, which the package already asks. It brings the decoder's files
  too where the computer has one (D442, patch 0013).
- **On a Mac** the decoder is V4L2 and stateless. GStreamer's `v4l2codecs` elements use it as it is
  (D442's record); our VA-API translator (D444) is for players that want VA-API.
- **On other cards** the `va` elements go through libva. Believed: GStreamer takes only drivers on its
  own list unless `GST_VA_ALL_DRIVERS` is set, which would matter for Nvidia's driver. To be tried on
  each machine (T2071).
- **The file.** It comes read-only through `kit.opens`. The crate opens it once and gives GStreamer the
  descriptor, so the name's bytes are never turned into text and nothing writes to it.

## How a picture reaches the surface

Decoder -> `appsink` -> `SurfaceHold::present`, all in the native part. No picture crosses into
JavaScript.

- With a hardware decoder the sample is a dmabuf (`video/x-raw(memory:DMABuf)`, `format=DMA_DRM`), with
  its format and modifier in the caps. The crate presents it and passes the sample itself as `lent`, so
  the decoder gets the buffer back when the renderer is done. The pool needs spare buffers.
- **It is not wholly without a copy.** Decoders give NV12 (P010 for 10 bits), and our renderer copies
  those once on the graphics card while it converts them to color (read: Rune's `native_surface/linux.rs`,
  "Copy fallback"). No processor touches the pixels. Drawing without that copy needs a change to our
  renderer fork, or a plane of the screen (see [web-view-frames.md](web-view-frames.md), "A film in a
  page"). Neither is needed to start.
- **The surface needs color fields.** `Frame` says BGRA and sRGB only. YCbCr needs the matrix and the
  range (and later the transfer for HDR), or colors are slightly wrong.
- A decoder on the processor gives pictures in memory: the pipeline converts them to BGRA and the
  backend uploads them. That is one conversion and two copies a picture, about 8 MB each at 1080p. Its
  cost is not measured.
- Decoder and renderer must be on the same graphics card for the dmabuf to import. With two cards this
  is to be tried.

## The clock

The pipeline has one clock, and the sound output provides it: pictures are released by their time on
that clock (`appsink sync=true`), so they follow the sound, not a timer of ours. After release a picture
still waits for our draw and the compositor's, one or two screen frames (believed). The repair is to
release pictures that much early (`ts-offset` on the video sink), from a figure measured with the
window's `presented` answer. GStreamer's pipeline latency covers the sound's side.

## Seek

A seek always flushes (`FLUSH`, with `ACCURATE` for the exact picture, `KEY_UNIT` while a slider is dragged), which
empties the decoders and sinks before anything of the new place arrives. Pictures are presented inside
the sink's own callback, so none of the old place can follow the flush. The last picture stays on the
screen until the new one comes. While paused, the new place arrives as a preroll: the crate must present
that too, or a paused seek shows nothing (believed; the proof presents no preroll).

## The interface for an app

```tsx
const video = useVideo(file);      // the file kit.opens gave
// video.state: "opening" | "ready" | "ended" | "unsupported" | "unreadable"
// video.isPlaying, video.duration, video.position   (seconds; position a few times a second)
// video.play(), video.pause(), video.seek(seconds)
<Video video={video} />           // a surface, letterboxed
```

One picture element and one controller. Changing the file or unmounting ends the pipeline: sound stops,
the decoder and the descriptor are let go. A file with no usable picture or sound stream under the chosen
list is `unsupported`; a read or parse failure is `unreadable`. Volume, tracks, subtitles, speed and Now
Playing (D408) are not in the first version.

The crate (`kit/crates/video`) loads GStreamer by name (`dlopen`) when the first file is opened, so that an
app without video loads none of it and no build needs its headers. A module of its own could not reach the
backend's surfaces, so the crate is to be linked into the framework's module.

## Stages

1. The package asks for `pulseaudio` when the app says it plays sound.
2. `kit/crates/video`: open, play, pause, seek, position, duration, end, unsupported, over the software
   path to the surface; a hosted check that plays a generated clip, with the preroll case.
3. `useVideo` and `<Video>`, a canvas entry with fakes, and the apps' coordinator told.
4. The dmabuf path and color fields in `Frame`, tried on the machines with a decoder (T2071).
5. Measure sound against picture on a real screen and speakers, set the early release, then verify the
   packaged example on both targets and tell Apps which formats and settings worked.

Stages 2 and 3 need the owner's format choice only for the list, not for their shape.

## The proof

`kit/tests/tools/video-sync-proof`, in a hosted job. It makes a 10 s WebM (VP8, Opus) of 250 numbered
frames with a click at every tenth, plays it with a pause and a flushing, accurate seek back, and
compares each click with its frame: by their times in the stream, and by when each sink handed them over.

Measured on 2026-12-29 on a hosted arm64 runner, GStreamer 1.28.10 (run 52510659462: 15 passed, 0
failed):

| Stretch | Clicks | Click minus frame, by their times in the file | As the sinks handed them over |
| --- | --- | --- | --- |
| Playing | 7 | 0.00 ms | -0.57 to 0.04 ms |
| After a pause | 5 | 0.00 ms | -0.02 to 1.50 ms |
| After a seek from 4.5 s back to 1.2 s | 22 | 0.00 ms | -0.67 to 0.05 ms |

Also seen: the duration is 10000 ms; paused, no picture comes and the position stays; after the seek the
first picture is number 30 and none of the old place follows; the end is told after picture 249; 64 KB of
random bytes are refused with a stream error. The seek settled in 2 ms on this very small clip, which
says nothing of a real film.

The checks were seen to fail. With the sound 120 ms late the three "handed over" lines turn red (run
52503066386). With a seek that does not flush, the first picture after it is number 113 and number 30
comes later: both seek lines turn red (run 52510659462). The same seek while paused never returned and the
job ran to its time limit: **the crate must always flush**.

What it does not show: a real sound output's clock and delay (both sinks here follow the system's clock),
anything after the sink (our surface, the draw, the screen), hardware decoding, H.264, a preroll on the
screen, and the runtime's own GStreamer (the job's comes from conda-forge, because the hosted container
has none and gives no root).
