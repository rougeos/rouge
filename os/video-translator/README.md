# The video translator

Players such as VLC and mpv ask for hardware decoding through VA-API. Some video decoders are
reached another way: through the kernel's stateless V4L2 interface, with one request a picture.
This library stands between the two. It is a VA-API driver: a player loads it through libva, and
it hands each picture to the kernel's decoder.

**State:** in work. 8-bit HEVC (Main) and H.264 (Constrained Baseline, Main, High) go through the
driver into the kernel's virtual decoder, which checks the way through and the parameters but decodes
nothing. HEVC's Main 10 and H.264's High 10 are written and have not played anywhere yet: the virtual
decoder has no 10-bit layout. No real decoder has been tried.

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
| `src/driver.rs` | What a player opened: films, pictures, buffers. libva's calls end here |
| `src/decoder.rs` | Finds the kernel's decoder, and the pictures' memory with the layout it asks for |
| `src/queue.rs` | One film's way through the decoder: requests and waiting |
| `src/places.rs` | Which picture lies in which of the decoder's places, and which are still read |
| `src/formats/` | One file a format: from what a player sent to what the kernel wants |
| `src/bits.rs` | Reads the bits of a film's headers |
| `src/border/` | libva's and the kernel's structures, and all unsafe code |
| `src/recording.rs` | What a player sent for a film, as bytes, for tests and fuzzing |
| `fuzz/` | One fuzz target a format |

## Adding a format

A format is one file in `src/formats/` with one type that implements `Format`
(`src/formats/mod.rs`). `hevc.rs` is the example.

`start` is called once, before the first picture. It gets the decoder's controls (`Abilities`) and
the film's profile, size and depth. It returns what opens the decoder (`Opening`), or a `Refusal`.
Refuse here all that can be known here. `ways` says how data is handed over: it is set on the
decoder, never in a request. `sequence` is made from the film's size and depth alone: the decoder
chooses its pictures' layout by it, and refuses it at once if the film is beyond it.

`size` gives the size that a picture's own parameters state. The decoder is opened again when a
film goes on in another size, or states a little more than the player's surfaces have (1088 rows
for 1080). Leave it out if the format's own rounding covers that.

`picture` is called for each picture. `Sent` holds libva's structures as bytes, none of them
checked. It returns one `Request`, or several when the decoder takes one slice at a time. Choose
whole pictures only where the most slices that any film may have fit: a film may start with one
slice a picture and have hundreds later, and then it is too late to change over.

- `References` gives a decoded picture's timestamp, which is how the kernel finds it. Ask for
  every picture that the player lists, also one that this picture does not use: one that is not
  asked for may lose its place in the decoder. One that is asked for keeps it until this picture
  is done. A picture that was never decoded has no timestamp; choose a stand-in, or return
  `Fault::Reference`.
- A tool that the controls cannot carry is `Fault::NotOffered`, with its name.
- Size, depth and colour in the picture's parameters must be those of the film: the pictures'
  memory was made for them.

The steps:

1. Add libva's structures to `src/border/va_abi.rs` with `readable!`, and the kernel's to
   `src/border/kernel_abi.rs` with `writable!`. Bit fields are plain numbers. Hold the sizes and
   some offsets against what a C compiler says, as the HEVC block there does, and add libva's
   structures to `tests/libva_layout.rs`. Name the header or the documentation page.
2. Write the format, with tests from bytes made by hand.
3. Add its entry to `KINDS` in `src/formats/mod.rs`: the kernel's name for the film's data, the
   profiles with their depths, the menus to ask the decoder for, and how to make one. Nothing else
   of the driver changes.
   - A profile is offered only if the decoder opens with **each** of its depths. The player learns
     the film's depth with the first picture, when it is too late to refuse.
   - `menus` names the kernel's list of the decoder's profiles for the format. `start` asks it with
     `Abilities::takes`, which says yes, no, or nothing when the decoder has no such list. HEVC's
     profiles are tried when it says nothing, because the opening sequence shows depth and size. A
     profile that the opening cannot tell from another one needs a yes.
4. Add `fuzz/targets/<format>.rs`, starting from a sane picture, and run it for a minute.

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
- `fuzz/run hevc 60` (or `h264`): one format's fuzz target for a minute. The stable compiler is enough.

- `tests/virtual-decoder FORMAT FOLDER`: generated films through this library and through
  GStreamer, into the kernel's virtual decoder (`visl`), which traces each control that it gets.
  Both programs must have meant the same (`tests/compare-traces`), picture by picture and slice by
  slice. The films are played again by a slow decoder with as few places for pictures as can do. A
  decoder that stops answering must not hold up the player or a second film. And mpv plays a film. It installs packages
  and loads kernel modules: only for a machine that is thrown away. The workflow
  `video-translator` runs it on x86_64 and arm64. A new format needs a file in `tests/formats`, an
  entry in `FORMATS` of `compare-traces`, and its name in the workflow's list.
- `tests/needs LIBRARY GLIBC`: what the built library asks of a system.
- `tests/loads LIBRARY`: whether it loads next to glibc 2.33, in a container of an old system.
- `tests/pack LIBRARY FOLDER` makes a folder for a computer with a real decoder, and
  `tests/real-decoder` is the script in it (`run`): each film is decoded by the processor and by the
  decoder, and every picture must have the same checksum. Nothing is installed there. The plainest
  film goes first, and a fault of the kernel or a decoder that does not answer ends the try. The
  folder names the decoder's kernel driver, and the script opens that driver's two files only: on
  such a computer another video file may be a camera.
- `tests/libva`: our copies of libva's structures and numbers against the headers of the libva that
  is in the base system (2.24.1), with a C compiler: every field's place and size.

Still to come: **recordings.** A recorder writes down what a player sends, in the form of
`src/recording.rs`, and `Recording::play` hands it to a format. A recording holds pieces of its
film, so none is kept here: a script makes them again from the public conformance films, fetched by
checksum.

### What libva does not carry

Two fields of HEVC's sequence cannot be known through libva, so they differ from GStreamer's:

| Field | Given to the decoder |
| --- | --- |
| `sps_max_num_reorder_pics` | The most there can be, or 0 when the player says that nothing is reordered |
| `sps_max_latency_increase_plus1` | 0: no limit |

Both say how long a picture may wait before it is shown. The player keeps that order itself, from
the film, and the decoder gives each picture back as soon as it is done. So nothing is lost in the
picture.

H.264 differs in these, for the same reason:

| Field | Given to the decoder |
| --- | --- |
| `level_idc` | The least level for the size and the number of references |
| `constraint_set_flags` | Only what makes the profile Constrained Baseline |
| `num_ref_idx_l0_default_active_minus1` | The count of a slice that states none of its own, or 0 |

### H.264: what is refused, and when

At the opening: a profile that is not Constrained Baseline, Main, High or High 10, High 10 where
the decoder does not list it, a decoder without the controls, and a decoder that takes whole
pictures only without start codes (nothing would say where a slice begins).

At a picture, because nothing before it says: interlaced pictures, colour other than 4:2:0 and
monochrome, a depth other than the film's, slice groups, switching (SP and SI) slices, and numbers
outside the standard's ranges.

libva gives neither the sequence's number nor the picture set's. The sequence is number 0; the
picture set's is read from the slice's header, and all slices of a picture must name the same.
A player that sends no scaling matrices has flat ones: nothing else is put in their place.

### H.264: what was held against GStreamer

On the virtual decoder, by `tests/compare-traces`. A real decoder has not yet shown any of it.

| Point | Shown by |
| --- | --- |
| Scaling lists are given in rows | The film `lists`, whose lists are not symmetrical |
| libva's reference lists are the final ones, after the film's reordering | The films `plain` and `weights`, whose lists are not in the order they start in |
| Weights | The film `weights` |
| `PFRAME` and `BFRAME`, which the documentation does not define | Every film |
| Sizes of a header's parts leave out the bytes added against start codes | The conformance film `BASQP1_Sony_C`: the first picture's slice headers hold such a byte |
| `frame_idx` is the number of a long-term reference | Open: no film here has one |
| Whether `header_bit_size` would count a start code | Open: slices are given without one |

"Full" support of a format means that each public conformance film either passes or is refused,
with the reason written beside it. None fails.

## Not done

- **10 bits on the virtual decoder.** It has no 10-bit layout, so HEVC's Main 10 and H.264's High 10
  are refused there, and the test holds that. An 8-bit film with the same tools is compared.
  Whether 10-bit films play is for a real decoder to show.
- **Colour in 4:2:2** (NV16 and P210 pictures). libva has profiles for it for HEVC (Main 4:2:2 10)
  and, from 2.24 on, for H.264 (High 4:2:2). It is a later step for both formats, after the
  ordinary profiles have played on a real decoder. The kind of colour then goes beside `depth` in
  `Film` and in `Picture`, and the choice of layout into `open` in `src/decoder.rs`.
- **VLC with a real picture on a screen.** VLC takes this driver only if it can also show the
  decoder's pictures without a copy. For that it needs a display whose graphics take shared pictures
  (`EGL_EXT_image_dma_buf_import`), and the test machines have none. mpv is tested with pictures
  copied to the processor.
- **Interlaced H.264:** refused at the first picture, as the decoder's driver does not take it.
- **VP9 and AV1.**

When a film does not play, `VIDEO_TRANSLATOR_LOG=1` makes the driver say on the standard error what
it found, what it refused, and why.

## Which files it opens

The driver looks for the decoder among `/dev/video0` to `/dev/video63` and the `/dev/media` files. The
kernel says only to a program that has opened a file whether a decoder is behind it, so each file is
opened to ask, a camera's too. Nothing is recorded by that. An app in a sandbox has only the files
that it was given.

`VIDEO_TRANSLATOR_FILES=/dev/videoN:/dev/mediaM` is for tests: it names the one pair to look at, and no
other file is opened. It is off unless set. If it is not two paths, nothing is opened at all.

## The app runtimes

The library is loaded inside apps, next to the glibc of the app's runtime. **It needs glibc 2.33 or
newer**, whatever it was built with. That covers the runtimes made from Freedesktop 21.08 and later:
GNOME 41 and later, and KDE's of the same age. GNOME 41, with one app, is the oldest runtime still in
use on Flathub (December 2026).

What is linked today would ask for 2.34, for functions that are much older: in that version glibc
moved libpthread and libdl into libc and gave their functions a new version. `build.rs` makes two
empty libraries with the old names and versions, and links against those. No old system is needed for
the build. `tests/needs` reads what the library asks for, and `tests/loads` loads it on a system with
glibc 2.33.
