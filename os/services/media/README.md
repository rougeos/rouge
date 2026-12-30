# rouge-media: the system's video and AAC decoder

A per-person service that decodes H.264, H.265 and AAC for the framework's player (T2628, D479). One process serves one stream. In the TEST image only until both outside readings are done.

- Socket: `$XDG_RUNTIME_DIR/rouge-media/decode`, one connection a stream, 32 at the most.
- The opening is varlink (`protocol/com.rougeos.Media.varlink`); after `Open` the same socket carries the binary messages of `protocol/src/lib.rs`, whose head has the rules a client keeps. That folder is `MIT OR Apache-2.0`, the service `GPL-3.0-only`.
- Decoders: FFmpeg's own, built without the GPL (`os/elements/services/media/ffmpeg.bst`), at the junction's commit (`os/tools/media-ffmpeg-check`), in `/usr/libexec/rouge-media/lib`.
- Code: `src/session.rs` (the stream), `src/open.rs` (the opening), `src/shares.rs`, `src/shut.rs`. Unsafe code is in `src/ffmpeg.rs` (over `src/ffmpeg.c`, the one file that knows FFmpeg's structures), `src/sys.rs` (the sealed pool) and `src/shut.rs`.

## Order of things

Check the caller (`rouge-peer`), have the libraries loaded, open the files of the caller's share, close itself, and only then read the caller's bytes. The closing is twice over:

- the unit (`units/rouge-media@.service`): no new privileges, no socket of any family, no namespace, no writable and executable memory, a system-call filter;
- the program (`src/shut.rs`): Landlock with no path, no TCP, no signal or abstract socket out of its domain, and then a list of the system calls it may make, with no `open`, `socket`, `exec`, `ptrace` or new process among them, and no way to give back the place it holds. Its environment is wiped first. It asks for Landlock version 6 and ends without it, and it closes only while it has one thread, so that the decoder's threads all inherit both. A call added by a new C library or FFmpeg that is not listed fails with `EPERM`: the tests run every stream closed.

## Limits

| What | Bound |
| --- | --- |
| A stream | `MemoryMax=640M`, no swap, `TasksMax=24`, 4 decoder threads for video, 1 for sound |
| An app's streams | 4 of video and 8 of sound at once, and 4 openings, then `Busy` (`src/shares.rs`: locks on files in `$XDG_RUNTIME_DIR/rouge-media-shares/APP`, which the kernel gives back however a process ends). All that runs outside a sandbox is one app |
| All streams | `session-media.slice` 2 GB, and a quarter of the memory below it |
| Memory, measured | sixteen 1080p30 streams take about 1 GB; the bound on a machine with 2 GB is 485 MB, and about half of them run |
| At that bound | the kernel ends the largest process first: of one app's two 4K streams and another's 1080p under 450 MB, a 4K one ended, three runs of three |
| A picture | 4096 by 2304 either way up, 4:2:0 at 8 or 10 bits, judged from the stream at each change |
| A packet | 8 MB; 16 not yet taken |
| Pools | 6 slots each, 3 held at once |
| A quiet stream | no limit (a paused video); the connection's end and the shares are the bound. 60 s for each part of a message that has begun, 20 s for the opening |

## Threats

- **Who reaches the socket:** the person's own programs, and of the sandboxed apps the video player alone (`com.rougeos.Videos`; `os/docs/flatpak-ceiling.md`).
- **What it can do that the caller cannot:** nothing is meant to; it is given no file of the person's, only the connection, the journal and its own memory.
- **What it reads that the caller controls:** every byte: the call, the codec data, the packets. A hostile stream meets FFmpeg's decoders.
- **When it cannot tell** who calls: the connection is closed.

## Measuring

`cargo run --release --example play -- FILE FPS` plays a raw stream through the service in a child process (`tests/play.rs`).
