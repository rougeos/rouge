# The video translator

Players such as VLC and mpv ask for hardware decoding through VA-API. Some video decoders are
reached another way: through the kernel's stateless V4L2 interface, with one request a picture.
This library stands between the two. It is a VA-API driver: a player loads it through libva, and
it hands each picture to the kernel's decoder.

**State:** in work. HEVC (Main and Main 10) and H.264 (Constrained Baseline, Main, High and High 10)
decode on a Mac with an M1: every picture of our own films is right. So is every public conformance film
that is not refused: all of them were played there. The kernel's virtual decoder, which decodes nothing,
checks the way through and the parameters of 8-bit films on every change, with the public films too
(`tests/conformance` lists each, with the reason where it is refused or cannot be tried that way).

## Rules

- **A film is written by a stranger, and this code runs inside the player.** A broken film ends as
  an error for one picture: no crash, no read outside the data, no wait without an end.
- **A film's numbers are held to the standard's ranges** before the kernel gets them. What the film does
  not use is given as 0, whatever the player left there.
- **Of a player's structures only what a call reads is read.** The rest may never have been written.
- **Refuse early.** A player that is refused before the first picture goes on with the processor.
  One that is refused later may show nothing, and some never change over.
- **Unsafe code is in `src/border` only.** `bits`, `formats` and `recording` forbid it, and
  `tests/unsafe_only_here.rs` holds that.
- **Written from public descriptions only:** the kernel's documentation and its V4L2 headers,
  libva's headers and documentation, and the formats' specifications. Whoever works here does not
  read the source of other programs that do this job, nor copies from media libraries or kernel
  drivers. What was taken from headers is in `NOTICE`.
- **Sizes are checked before the kernel is asked:** no side above 16,888 samples, and no picture
  above 35,651,584 samples (HEVC's level 6.2). The decoder's own limits come after that, from the
  decoder.

## In the image

In the dev image for Macs only. Product images wait until the decoder's driver is made ready for
apps: `os/files/product-absent` names the element and its paths, and the build stops if a product
image holds one. `os/elements/variants/apple/video-driver.bst` builds it and installs it as
`asahi_drv_video.so` (libva picks a driver by the name of the graphics driver) twice:

- in the image's own driver folder, `/usr/lib/aarch64-linux-gnu/dri`;
- for apps in a sandbox, as an unmanaged extension of their runtime's graphics extension point,
  `org.freedesktop.Platform.GL.host`, branch 1.4, in the image's own app installation. Flatpak counts
  `host` as an active graphics driver, and every runtime's extension point lists 1.4. An app finds it
  in `/usr/lib/aarch64-linux-gnu/GL/lib/dri`, with no change to it. It gets the decoder's device files
  if it may use the graphics card (Flatpak patch 0013).

`os/tools/video-driver-check IMAGE` tries both without a Mac; the Mac variant's job runs it.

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
| `fuzz/` | One fuzz target a format, and the small film that it starts from |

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

`picture` is called for each picture. `Sent` holds libva's structures as bytes, none of them checked; the
film's data is shared by all slices of a picture. It returns one `Request`, or several when the decoder
takes one slice at a time. Choose whole pictures only where the most slices that any film may have fit: a
film may start with one slice a picture and have hundreds later, and then it is too late to change over.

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
   `src/border/kernel_abi.rs` with `writable!`. Bit fields are plain numbers. Add each structure and
   number to `tests/libva_layout.rs` or `tests/kernel_layout.rs`. Name the header or the documentation page.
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
4. Write a small film by hand in `fuzz/start/<format>.rs`, with most of the format's tools switched on
   (`sent!` and `Writer` in `src/recording.rs` help). An ordinary test holds that it is translated whole:
   if it is not, the fuzzer never gets past the first check. Then add `fuzz/targets/<format>.rs`, which
   changes bytes of it, and run it for a minute.

What players were seen to do (VLC 3.0.24, mpv 0.40.0, both with FFmpeg 7.1.6):

- Slices come without start codes, each with its own parameter buffer and data buffer.
- HEVC: the counts of entry points and of bytes added against start codes are left at 0. The
  slice's header is read here for that reason.
- H.264: heights are rounded up to whole macroblocks, and 65,536 is added to the order counts.
- 10-bit H.264: `pic_init_qp_minus26` and `pic_init_qs_minus26` come with 6 x (depth - 8) added, so a
  stream that says -3 and 0 is given as 9 and 12 (FFmpeg 7.1.6). The decoder gets the stream's numbers.
  libva's header does not say which it is, and nothing sent tells the two apart for every film. A
  player that gave the stream's own numbers would be read wrong for 10 bits. None was found:
  GStreamer's `vah264dec` 1.26 gives them for 8 bits, where both are the same, and does not decode
  High 10.
- H.264: each field of a field-coded film is a picture of its own on the same surface, and the
  second lists the first as a reference. Interlaced films are refused for now (the sequence says
  `frame_mbs_only_flag` = 0): the driver does not take them yet. Nothing before the first picture
  tells a player's interlaced film from another.
- A film may cut a strip off at its left and top. FFmpeg leaves that strip in the pictures of a VA-API
  driver, and libva does not tell the driver of it, so a person sees it (`CONFWIN_A_Sony_1`,
  `CVFC1_Sony_C`). What is cut off at the right and bottom is gone.
- What a person sees of a refused interlaced film: mpv (`--hwdec=vaapi-copy`) tries three pictures, goes
  on with its own decoder and gives out every frame. FFmpeg's program ends with 0 and was not seen to do
  the same. mpv drawing with the decoder's pictures on a screen was not tried, nor was VLC.

## Tests

- `cargo test`: the parts, from bytes made by hand. The queue, the driver and the decoder run over
  `src/border/pretend.rs` there: a decoder that damages, refuses or says nothing, as the test sets it. `cargo +nightly miri test --lib` runs the same under
  Miri, which sees a read of what was never written, or two threads in one buffer. It needs
  `MIRIFLAGS=-Zmiri-disable-isolation`.
- `fuzz/run hevc 60` (or `h264`): one format's fuzz target for a minute. The stable compiler is enough.
- `tests/libva` and `tests/kernel`: our copies of libva's and the kernel's structures and numbers against
  their own headers, with a C compiler: every field's place and size. libva's in two versions, 2.22.0 and
  the base system's 2.24.1; the kernel's as the system has them.
- `tests/virtual-decoder FORMAT FOLDER`: generated films through this library and through
  GStreamer, into the kernel's virtual decoder (`visl`), which traces each control that it gets.
  Both programs must have meant the same (`tests/compare-traces`), picture by picture and slice by
  slice. The films are played again by a slow decoder with as few places for pictures as can do. A
  decoder that stops answering must not hold up the player or a second film. And mpv plays a film. It
  installs packages and loads kernel modules: only for a machine that is thrown away. The workflow
  `video-translator` runs it on x86_64 and arm64. A new format needs a file in `tests/formats`, an
  entry in `FORMATS` of `compare-traces`, and its name in the workflow's list.
- `tests/conformance/run FORMAT FOLDER FILMS`: every public conformance film of a format through the same
  way, whole and slice by slice. `tests/conformance/FORMAT.tsv` names each film with its checksum and says
  how it ends: it passes, it is refused, or it cannot be tried in this way, with the reason.
  `tests/conformance/fetch` gets the films; none is kept here. A push leaves out the refused films that
  the list marks "by hand", keeping two of each reason, and says how many; a run of the workflow by hand
  plays the whole list.
  GStreamer, which ours is held against, can crash. Such a film keeps the result of our own play, its
  line says that it was not held against GStreamer, and the end names it. More than three in a run fail
  it. Any other error of GStreamer's fails the film. Nothing is played a second time.
- `tests/needs LIBRARY GLIBC`: what the built library asks of a system.
- `tests/loads LIBRARY`: whether it loads next to glibc 2.33, in a container of an old system.
- `tests/pack LIBRARY FOLDER DECODER` makes a folder for a computer with a real decoder, and
  `tests/real-decoder` is the script in it (`run`): each film is decoded by the processor and by the
  decoder, and every picture must have the same checksum, compared without what a film cuts off at its
  sides. The processor's pictures come from FFmpeg. For HEVC they were held against the checksum that is
  published with each film: 143 of the 147 agree. FFmpeg does not read two of the others as they are
  meant (`tests/conformance/hevc.tsv`), and gets two wrong (`SAODBLK_A_MainConcept_4`,
  `SAODBLK_B_MainConcept_4`): the judge of those two is the published checksum. Then a film of each
  format is opened ten times in a row, two are played at once, and films are ended in the middle. With
  `KILL=1` the player is also killed in the middle: only when somebody is beside the computer who can
  start it again. Nothing is installed there. The plainest film goes first, and a fault of the kernel or
  a decoder that does not answer ends the try. The folder names the decoder's kernel driver, and the
  script opens that driver's two files only: on such a computer another video file may be a camera.

**Recordings.** The build with the feature `record` writes down what a player sends, one file a film, in
the folder that `VIDEO_TRANSLATOR_RECORD` names. `RECORDINGS=FOLDER cargo test --test replay -- --ignored`
translates them again without a decoder. That is for a film that goes wrong on another computer. A
recording holds the film's own data, so none is kept here.

### HEVC: what libva does not carry

These fields of the kernel's structures cannot be known through libva:

| Field | What the decoder gets | Why that is enough |
| --- | --- | --- |
| `sps_max_num_reorder_pics` | The most there can be, or 0 when the player says that nothing is reordered | It says how long a picture may wait before it is shown. The player keeps that order, and the decoder gives each picture back when it is done |
| `sps_max_latency_increase_plus1` | 0: no limit | The same |
| `video_parameter_set_id`, `seq_parameter_set_id` | 0 | The sequence goes with each picture, so its number is never looked up |
| `sps_max_sub_layers_minus1` | 0 | It says how many layers in time the film has. Every layer is decoded, whatever it says |
| `sps_max_dec_pic_buffering_minus1` | The number for the highest layer in time: libva has one number only | All layers are decoded, and the highest needs the most |
| `UNIFORM_SPACING` | Not set | libva gives the size of each tile, and the decoder gets those sizes |
| `pic_parameter_set_id` | The number in the slice's header | It is known after all |
| `DEBLOCKING_FILTER_CONTROL_PRESENT` | Set when one of the values that it brings is set | If all of them are 0, its absence means the same |
| `SEPARATE_COLOUR_PLANE` | Not set | It is for 4:4:4 only, which is refused |
| The order of the long-term pictures that a slice takes from the film's sequence | As the slice's first list names them, of the entries in use | A list that the slice's header changed may name them in another order. That matters only to a decoder that builds its lists itself, and only in a film that does both |
| `slice_act_y_qp_offset` and its two like | 0 | For a later part of the format, which no profile here has |

The sizes of a slice header's reference sets, the entry points, a slice's temporal layer and its
kind of unit are not in libva either, or players leave them at 0. They are read from the slice's
own header.

Scaling lists always come from the player, the format's default ones too. libva's header asks for that
(`va_dec_hevc.h`), so a film that uses lists and comes without them is broken.

### HEVC: what is refused, and when

At the opening, so the player goes on with the processor:

- a profile other than Main and Main 10, or one that the decoder does not list;
- a depth or a size that the decoder does not take, or a side above 16,888 samples;
- a decoder without the controls that the format needs;
- a decoder that takes whole pictures only, with neither a list of their slices nor start codes: nothing
  would say where a slice begins;
- a fifth decoder in one player when four before it have stopped answering.

At a picture, because nothing before it says so. The player gets an error for that picture:

- colour other than 4:2:0, or a depth other than the film's;
- films in several layers;
- a tile wider or higher than 256 blocks;
- more slices or entry points in a picture than the decoder has room for (a film may have up to 600
  slices);
- scaling lists, where the decoder has no control for them;
- slices without their data, or with more data in all than one of the decoder's buffers holds;
- numbers outside the standard's ranges, and a header that says something other than the player.

After such an error the picture's surface counts as never decoded, for both formats. A picture that
refers to it then gets the nearest other one, and the log says so.

A picture that is one field of an interlaced film is decoded like any other: HEVC has no other way of
decoding for it. The decoder is told which field it is.

### H.264: what libva does not carry

These too, for the same reason as HEVC's:

| Field | Given to the decoder |
| --- | --- |
| `level_idc` | The least level for the size and the number of references |
| `constraint_set_flags` | Only what makes the profile Constrained Baseline |
| `num_ref_idx_l0_default_active_minus1`, `l1` | The count of a slice that states none of its own, or 0 |
| `num_ref_frames_in_pic_order_cnt_cycle`, `offset_for_ref_frame` and its two like (order count type 1) | 0: the order counts come worked out |

### H.264: what is refused, and when

At the opening: a profile that is not Constrained Baseline, Main, High or High 10; High 10 where the
decoder does not list it, or has no layout for 10 bits; a decoder without the controls; and a decoder that
takes whole pictures only without start codes (nothing would say where a slice begins), or slices one by
one only with them.

At a picture, because nothing before it says: interlaced pictures, colour other than 4:2:0 and
monochrome, a depth other than the film's, slice groups, switching (SP and SI) slices, weights where
slices go one by one and the decoder has no control for them, and numbers
outside the standard's ranges.

libva gives neither the sequence's number nor the picture set's. The sequence is number 0; the
picture set's is read from the slice's header, and all slices of a picture must name the same.
A player that sends no scaling matrices has flat ones: nothing else is put in their place.

What a film does not use is neither checked nor handed on: the 8x8 matrices with the 8x8 transform off,
the order count's length and its "always zero" flag outside their types, the flag for mixed frames and
fields in a film of frames, and a monochrome film's depth of colour.

A film that goes on smaller in the same surfaces keeps the decoder open in the surfaces' size, and each
picture states its own, smaller one. The virtual decoder takes that (`tests/h264_smaller.rs`); no
player here was seen to do it, and no real decoder was tried with it.

### H.264: what was held against GStreamer

On the virtual decoder, by `tests/compare-traces`.

| Point | Shown by |
| --- | --- |
| Scaling lists are given in rows | The film `lists`, whose lists are not symmetrical |
| libva's reference lists are the final ones, after the film's reordering | The films `plain` and `weights`, whose lists are not in the order they start in |
| Weights | The film `weights` |
| `PFRAME` and `BFRAME`, which the documentation does not define | Every film |
| Sizes of a header's parts leave out the bytes added against start codes | The conformance film `BASQP1_Sony_C`: the first picture's slice headers hold such a byte |
| `frame_idx` is the number of a long-term reference | The conformance films `MR1_BT_A` and `MR2_MW_A`, which mark pictures long-term |
| Whether a decoder does without order count type 1's offsets | Not by this, but by a real decoder (below): it does |
| Whether `header_bit_size` would count a start code | Open: slices are given without one, and a decoder that takes slices only with one is refused |

"Full" support of a format means that each public conformance film either passes or is refused,
with the reason written beside it. None fails.

### HEVC: which film shows what

A pass on the virtual decoder means that the parameters are right, not that a picture is. All of these
pass there, and the last one is our own:

| What | Films |
| --- | --- |
| Tiles | `TILES_A_Cisco_2`, `TILES_B_Cisco_1`; with entry points `ENTP_A_QUALCOMM_1`, `ENTP_B_Qualcomm_1` |
| Rows decoded side by side (wavefront) | `ENTP_C_Qualcomm_1`, `WPP_A_ericsson_MAIN_2` to `WPP_F_ericsson_MAIN_2` |
| Slices that depend on the one before | `DSLICE_A_HHI_5` to `DSLICE_C_HHI_5`, `CAINIT_G_SHARP_3`, `CAINIT_H_SHARP_3` |
| Long-term references | `LTRPSPS_A_Qualcomm_1`; several in one picture, in the header's order: `RPS_D_ericsson_6`, `RPS_E_qualcomm_5` |
| Scaling lists | `SLIST_A_Sony_5` to `SLIST_D_Sony_9` |
| Another size in the middle of a film | `RAP_B_Bossen_2` |
| Bytes added against start codes in a slice's header | `added`, made by `tests/widen-entries`: no public film that we could read has one |

The 16 others: 10 have 10 bits and 4 have a side above 4096 samples, which the virtual decoder does not
take. FFmpeg itself reads only a part of `VPSSPSPPS_A_MainConcept_1`, and does not take
`TSUNEQBD_A_MAIN10_Technicolor_2`, which has two depths in one film.

## Shown by a real decoder

- **HEVC: `data_byte_offset` of a slice whose header holds bytes added against start codes.** The
  kernel's page says "offset (in byte) to the video data in the current slice data". The slice's data is
  handed over with its added bytes, so we count them, and on the Mac every picture is right so. GStreamer
  leaves them out, as libva does in its own field of the like (`va_dec_hevc.h`). None of the public
  conformance films that we could read has such a header. `tests/widen-entries` makes a film that has
  (`added`). The build with the feature `offset-as-read` leaves the bytes out too: with it the virtual
  decoder's test sees that nothing else differs.
- **H.264: order count type 1 without its offsets** (`BAMQ1_JVC_C`, `MR1_BT_A`): every picture is right.

## Not done

- **10 bits on the virtual decoder.** It has no 10-bit layout, so HEVC's Main 10 and H.264's High 10
  are refused there, and the test holds that. Only a real decoder shows 10-bit films.
- **Colour in 4:2:2** (NV16 and P210 pictures). libva has profiles for it for HEVC (Main 4:2:2 10)
  and, from 2.24 on, for H.264 (High 4:2:2). It is a later step for both formats, after the
  ordinary profiles have played on a real decoder. The kind of colour then goes beside `depth` in
  `Film` and in `Picture`, and the choice of layout into `open` in `src/decoder.rs`.
- **VLC with a real picture on a screen.** VLC takes this driver only if it can also show the
  decoder's pictures without a copy. For that it needs a display whose graphics take shared pictures
  (`EGL_EXT_image_dma_buf_import`), and the test machines have none. mpv is tested with pictures
  copied to the processor.
- **Interlaced H.264:** refused at the first picture, as the decoder's driver does not take it.
- **A second decoder in one computer.** The first that takes one of our formats is used for all of them.
- **A decoder that lays out HEVC's pictures and H.264's differently.** A surface that a player asks
  for before its film may then be refused with the first picture.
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
