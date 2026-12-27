# The video translator

Players such as VLC and mpv ask for hardware decoding through VA-API. Some video decoders are
reached another way: through the kernel's stateless V4L2 interface, with one request a picture.
This library stands between the two. It is a VA-API driver: a player loads it through libva, and
it hands each picture to the kernel's decoder.

**State:** in work. The border to the formats and HEVC's translation are here. The driver itself
(libva's calls, the kernel's queues, the pictures' memory) is next, so nothing can load this yet.

## Rules

- **A film is written by a stranger, and this code runs inside the player.** A broken film ends as
  an error for one picture: no crash, no read outside the data, no wait without an end.
- **Refuse early.** A player that is refused before the first picture goes on with the processor.
  One that is refused later may show nothing, and some never change over.
- **Unsafe code is in `src/border` only.** `bits`, `formats` and `recording` forbid it, and
  `tests/unsafe_only_here.rs` holds that.
- **Written from public descriptions only:** the kernel's documentation and its V4L2 headers,
  libva's headers and documentation, and the formats' specifications. Whoever works here does not
  read the source of other programs that do this job, nor copies from media libraries or kernel
  drivers. What was taken from headers is in `NOTICE`.
- **Sizes are checked before the kernel is asked:** no side above 8,192 samples, and no picture
  above 35,651,584 samples (HEVC's level 6.2). The decoder's own limits come after that, from the
  decoder.

## Parts

| Folder or file | What it does |
| --- | --- |
| `src/formats/` | One file a format: from what a player sent to what the kernel wants |
| `src/bits.rs` | Reads the bits of a film's headers |
| `src/border/` | libva's and the kernel's structures, and all unsafe code |
| `src/recording.rs` | What a player sent for a film, as bytes, for tests and fuzzing |
| `fuzz/` | One fuzz target a format |

## Adding a format

A format is one file in `src/formats/` with one type that implements `Format`
(`src/formats/mod.rs`). `hevc.rs` is the example.

`start` is called once, before the first picture. It gets the decoder's controls (`Abilities`) and
the film's profile, size and depth. It returns the controls that open the decoder, or a `Refusal`.
Refuse here all that can be known here. Among the controls is a sequence made from the film's size
and depth alone: the decoder chooses its pictures' layout by it, and refuses it at once if the
film is beyond it.

`picture` is called for each picture. `Sent` holds libva's structures as bytes, none of them
checked. It returns one `Request`, or several when the decoder takes one slice at a time.

- `References` gives a decoded picture's timestamp, which is how the kernel finds it. A picture
  that was never decoded has none; choose a stand-in, or return `Fault::Reference`.
- A tool that the controls cannot carry is `Fault::NotOffered`, with its name.
- Size, depth and colour in the picture's parameters must be those of the film: the pictures'
  memory was made for them.

The steps:

1. Add libva's structures to `src/border/va_abi.rs` with `readable!`, and the kernel's to
   `src/border/kernel_abi.rs` with `writable!`. Bit fields are plain numbers. Hold the sizes and
   some offsets against what a C compiler says, as the HEVC block there does. Name the header or
   the documentation page.
2. Write the format, with tests from bytes made by hand.
3. Add `fuzz/targets/<format>.rs`, starting from a sane picture, and run it for a minute.

What players were seen to do (VLC 3.0.24, mpv 0.40.0, both with FFmpeg 7.1.6):

- Slices come without start codes, each with its own parameter buffer and data buffer.
- HEVC: the counts of entry points and of bytes added against start codes are left at 0. The
  slice's header is read here for that reason.
- H.264: heights are rounded up to whole macroblocks, and 65,536 is added to the order counts.
- H.264: each field of a field-coded film is a picture of its own on the same surface, and the
  second lists the first as a reference. Interlaced films are refused for now (the sequence says
  `frame_mbs_only_flag` = 0): the driver does not take them yet. Nothing before the first picture
  tells a player's interlaced film from another.

## Tests

- `cargo test`: the parts, from bytes made by hand.
- `fuzz/run hevc 60`: one format's fuzz target for a minute. The stable compiler is enough.

Two more come with the driver:

- **Recordings.** A recorder writes down what a player sends, in the form of `src/recording.rs`.
  `Recording::play` hands it to a format. A recording holds pieces of its film, so none is kept
  here: a script makes them again from the public conformance films, fetched by checksum.
- **The kernel's virtual decoder** (`visl`). It decodes nothing and traces each control it gets.
  The same film is played through this library and through another, independent player of the
  stateless interface, and the two traces must agree. For a new format this needs its films, and
  a list of the fields that may differ, with the reason for each.

"Full" support of a format means that each public conformance film either passes or is refused,
with the reason written beside it. None fails.
