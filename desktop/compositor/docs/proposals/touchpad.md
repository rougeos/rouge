# The touchpad: a pipeline of our own

Design for task T271. The owner decided that the touchpad's feel and scrolling are the
compositor's, the same for every app, at the level of macOS or better (D200), and answered:

> Yes, but after window frames and the desktop's first pieces are on the image; And we'll probably
> go for our own lib for max control. But we can take some inspiration from Google's and from the
> macOS timings in a cleanroom fashion.

And on 2026-12-22, asking where we stand:

> Are we still using libinput? I thought we might bypass it. Or is it that we interpret its
> events, and then fake the events we send to apps?

Today: yes, the stock input library reads every device, and the interim (T369, T370) puts the
compositor between its events and the apps. This document is how we get to a pipeline of our own
that reads the touchpad's raw contacts, in stages, with the alternatives laid out so that the
owner can confirm or change the lean. Section 12 holds the recommendation and section 13 the
questions for the owner.

**Status: decided, 2026-12-22 ([D222](../../../../decisions/D222-the-touchpad-is-read-by-our-own-library.md)).**
The owner chose option (c) with every stage, kept six of the eight leans of section 13 and changed
two: the scroll distance that differs between toolkits is to be solved, not accepted (solutions are
looked for in stage 2 and put to the owner before stage 3), and tap to click is on by default. The
owner's answer:

> Go, with changes to the leans (say which); Go with all the stages. Also: we need solutions for
> the scroll distance differing per toolkit. Also: Tap to click on by default.

Section 13 marks each question with what was decided. Stage 1 is task T478, stage 2 task T479.
The rest of the text is the design as proposed, brought up to that answer.

**Open: numbers measured on macOS.** Whether curves and thresholds measured on macOS through its
public interfaces (section 9.2) may be recorded as numbers in this public repository is not
decided: the owner has not said. Until they have, such numbers stay out of tracked files.

**Clean room.** Every value and rule in our pipeline comes from public documentation and from
behavior observed from outside (what an app receives for a measured stroke). Nothing is taken from
another system's own tables, private headers or disassembly. The ChromeOS gestures library's
public source was read for its structure and interface only; no code and no value from it is
here. The stock input library is MIT and its documentation and source are cited freely.

**Hardware.** The design is for any touchpad. The facts about the first target laptop's pad that
sized it were asked of the Mac hardware coordinator and are not written here; section 11 states
only what a device must give, generically.

Sources were read on 2026-12-21 and 22. Each claim is marked:
**(P)** primary: the project's own documentation or source code, or a protocol's text;
**(S)** secondary: a bug report, a blog, a review by others;
**(U)** not verified: from memory, an inference, or a source we could not open.
Our own measurements (T369, and the framework's recordings in `kit/docs/scrolling.md`) are named
as such. Nothing was tried on a running system for this document.

## 1. In short

- **Three ways** (D200): (a) the stock library, with our mapping and glide on top; (b) the
  ChromeOS gestures library; (c) our own library from raw contacts. All three need the same
  glide, the same stop at the touch, the same way of keeping other toolkits from gliding on their
  own, the same settings and the same measurement against macOS. Those come first (stages 1 to 4)
  and do not depend on the choice.
- **(a) stops where the library's constants are**: it gives no contacts, so no palm rules, tap
  timing, gesture thresholds or force of our own, and its stop at a touch comes tens of
  milliseconds late. **(b)** is complete and active, but C++, BSD-3-Clause (not MIT, D122) and
  tuned for other pads. **(c)** is the most work and the only one with no ceiling.
- **Chosen: (c), in stages** (the owner, 2026-12-22, D222; it was the owner's lean and the
  design's). A crate of our own, `desktop/touchpad/`, a pure
  function of device frames and time, tested by replaying recorded traces; the compositor reads
  the device and hands the library's events to apps.
- **One reader per touchpad**: inside the session a touchpad is the stock library's or ours,
  whole (the session hands out each device once). So the stage that reads contacts must also
  point, click, tap and reject palms on that device, with a per-device fallback to the stock
  library. Keyboards, mice and every other device stay on the stock library.
- **Other toolkits**: GTK, Chromium and Firefox start a glide of their own at the axis stop; Qt
  does not. Lean: the compositor sends its glide as finger movement and holds the stop back until
  after it, so that their launch is zero. It departs from one sentence of the protocol, leaves the
  edges to each toolkit, and is tried in a stage of its own before anything is built on it.
  Separately, the toolkits multiply a scroll by 1 to 12, so even one glide is not one distance;
  that is to be solved, not accepted (D222), and the solutions are looked for in stage 2.
- **Our apps**: macOS's split. The compositor decides whether a lift glides, its launch and its
  end (a touch stops it at once); the framework draws the curve and the edges, from the same
  functions, through a small protocol of ours that needs no privilege. macOS keeps its own path.
- **First thing a person feels** (stage 3): one glide in every app, stopped at a touch, still on
  the stock library's events. Our own reading of a touchpad comes at stage 5.
- **Parity** is claimed only after the measurement of section 9.2: one probe app on macOS and ours,
  on the same laptop, public interfaces only on macOS, for pointer acceleration as for scrolling.

## 2. What others do

### 2.1 The stock input library (libinput)

The library every Wayland desktop uses. MIT, so its documentation and source are fair sources
for us **(P)**. What follows was read at its main branch of 2026-12-17 (release 1.33.1).

**What a compositor gets from a touchpad.** A touchpad is a pointer and gesture device: pointer
motion, buttons, scroll amounts, and gestures (swipe, pinch, hold). It is never a touch device, so
the contacts themselves are not given at all: the touch events of the interface belong to
touchscreens **(P)** (`src/evdev-mt-touchpad.c`, which gives a touchpad the pointer and gesture
capabilities only; `src/libinput.h`, "Events from absolute touch devices"). Its plugins, new in
1.30, see the device's raw frames, but each runs in a sandbox that "cannot communicate or share
state", so they cannot hand contacts to the compositor **(P)**
[libinput: Lua plugins](https://wayland.freedesktop.org/libinput/doc/latest/lua-plugins.html).

**What a compositor can set** **(P)** (`src/libinput.h`, `src/libinput.sym`): tap to click and
its button map; tap and drag; drag lock (with a timeout, or sticky since 1.27); multi-finger tap
and drag (1.33); three-finger drag (1.27 or 1.28); the click method (button areas or finger
count) and its button map; middle-button emulation; natural scrolling; the scroll method (two
fingers, edge, a held button); disable while typing and while using a pointing stick, with their
timeouts (1.31); the device's sending of events (on, off, off while an external mouse is
plugged); left-handed; rotation; the pointer speed and the acceleration profile: adaptive, flat,
or custom (1.23), a curve of up to 64 points for motion and, separately, for scrolling. The Rust
binding our compositor uses through Smithay offers features up to 1.32 **(P)** (`input` crate,
`Cargo.toml`).

**Scrolling and its end.** Two-finger scroll amounts are in the units of pointer motion ("a scroll
value of 1 represents the equivalent relative motion of 1"), and a finger scroll "is terminated
with a scroll value of 0" **(P)** (`src/libinput.h`). On the target hardware the amounts came to
about 10.5 units per millimeter of travel at every speed, with nothing for the first 1.3 to 1.8 mm
(T369's measurement, our own). The library does no glide, on purpose: "libinput does not
implement kinetic scrolling for touchpads", and the caller should "calculate the velocity of the
scroll motion and upon finger release start a kinetic scrolling motion", and "cancel kinetic
scrolling when the pointer leaves the current widget or when a key is pressed" **(P)**
[FAQ](https://wayland.freedesktop.org/libinput/doc/latest/faqs.html),
[scrolling](https://wayland.freedesktop.org/libinput/doc/latest/scrolling.html). The hold gesture
(1.19) exists so that "a subsequent hold gesture can be used to stop that kinetic scroll motion"
**(P)** [gestures](https://wayland.freedesktop.org/libinput/doc/latest/gestures.html).

**What it does not let us change.** Each item, as blocked (no interface; only a patched copy of the
library would change it) or awkward (possible, through a channel not meant for it):

| Item | Blocked or awkward | Source **(P)** |
|---|---|---|
| Per-contact data (positions, size, pressure of each finger) | Blocked | `evdev-mt-touchpad.c` (capabilities); plugins sandboxed (`lua-plugins.rst`) |
| Palm and thumb thresholds (pressure, contact size) | Awkward: device quirks only, "not directly configurable by the user" | `touchpad-pressure.rst`, `src/quirks.h` |
| Palm edge zones, thumb zones and their timeouts | Blocked: constants in the source | `evdev-mt-touchpad.c`, `evdev-mt-touchpad-thumb.c` |
| Palm detection as a whole | Awkward: only off, through a plugin (1.30) | `lua-plugins.rst` |
| Device quirks as an interface | Awkward: "internal API and may change at any time. No backwards-compatibility is guaranteed" | `device-quirks.rst` |
| Tap timing: how long a tap may last, how far it may move, the drag and drag-lock timeouts | Blocked: constants | `evdev-mt-touchpad-tap.c` |
| Gesture recognition: the thresholds and timeouts that tell scroll, pinch and swipe apart, and start a hold | Blocked: constants | `evdev-mt-touchpad-gestures.c` |
| Two-finger scroll start and direction locking | Blocked: constants | `evdev-mt-touchpad.c`, `evdev-mt-touchpad-gestures.c` |
| The device's own timestamps | Blocked: used inside for jump detection only | `evdev-mt-touchpad.c` |
| Force clicking, pressure, haptic feedback | Blocked: on a pressure pad the library turns pressure off ("we don't do anything with it anyway"); no force-feedback interface | `tp_init_pressurepad` in `evdev-mt-touchpad.c` |
| Jump detection and hysteresis | Awkward: a quirk, a plugin | `device-quirks.rst`, `lua-plugins.rst` |
| The pointer's acceleration curve | Possible: the custom profile, in device units per millisecond, motion and scroll separately; the speed setting does not apply to it | `pointer-acceleration.rst` |
| The glide | Not the library's, by design: the caller's | `faqs.rst` |

So option (a) can own the curve of pointer and scroll speed, and the whole glide. It cannot own
taps, palms, gestures, force or any decision that needs the contacts, without carrying a patched
copy of the library.

### 2.2 The ChromeOS gestures library, and Android

Read for ideas only, as the owner allowed ("inspiration from Google's"): its structure and
interface are described here in our words; no code and no value from it is copied, here or later.

**What it is.** A C++ library that takes a touchpad's (or a mouse's) raw state and gives gestures:
pointer motion, scrolling, taps and clicks, swipes, pinch, and the speed of a fling **(P)**
[repository](https://chromium.googlesource.com/chromiumos/platform/gestures),
[README](https://chromium.googlesource.com/chromiumos/platform/gestures/+/HEAD/README.md). About
19,000 lines of library and 18,000 of unit tests, begun in 2011, maintained by Google and active in
2026: in the last months a tap handling of its own, haptic click generation on by default, a
long-press drag, and a change to stop using the device's own timestamps by default **(P)**
[log](https://chromium.googlesource.com/chromiumos/platform/gestures/+log/refs/heads/main).

**License.** BSD-3-Clause ("Copyright (c) 2011 The Chromium OS Authors"): keep the notice in source,
reproduce it with binaries, no endorsement by name **(P)**
[LICENSE](https://chromium.googlesource.com/chromiumos/platform/gestures/+/refs/heads/main/LICENSE).
No third-party code inside, apart from two Apache-2.0 test-runner files for Android **(P)**. This
repository is MIT only (D122). BSD-3-Clause is a permissive license compatible with shipping under
MIT, but taking it means a dependency under another license, its notice carried in what we ship,
and a C++ build in the compositor: that is the owner's call, not assumed here.

**What it needs.** jsoncpp (for its activity log), pthread; gtest for its tests. It does not read
devices: the caller does. Built with a plain Makefile, or Android's build files; nothing else
**(P)**.

**Its interface** (`include/gestures.h`) **(P)**:

- The caller describes the device once: the coordinate bounds, resolution, orientation range, the
  number of slots and of touches, and flags (button pad, semi-multitouch, haptic pad, reports
  pressure).
- Then it pushes one hardware state per device frame: its time, the buttons down, the finger and
  touch counts, and each contact (touch and width major and minor, pressure, orientation, position,
  tracking id, tool type finger or palm).
- It supplies three callbacks: one that receives gestures, a timer provider (the library asks to
  be called back later, for taps and for filters that look ahead), and a property provider (every
  tunable is a named property the caller can set).
- Gestures out: move (with an unaccelerated form), scroll (with a flag that stops a fling), wheel,
  button changes (with whether it was a tap, and a haptic intensity), fling, swipe with three and
  four fingers and their lifts, pinch, and metrics.
- **The fling.** The library reports only the speed at the lift ("fling start") and a "tap down"
  when a finger touches during a fling. It does not draw the glide: the consumer does. ChromeOS's
  browser animates it with its own fling curve **(S)**; Android throws the speed away (below).

**How it is organized** **(P)**: a chain of stages, each a small "interpreter" that cleans the
data or recognizes something, in this order from the device inward: logging, timestamp correction,
per-sensor position correction, sensor-specific fixes, haptic click generation, a stuck-button
guard, merged-finger handling, scaling to millimeters, metrics, noise trends in pressure and size,
split-finger correction, acceleration, sensor jumps, a resting finger's wiggle, a hysteresis box,
a short look-ahead (to fix tracking and fast finger sequences), smoothing, palm classification, the
wiggle of a physical click, fling stops, and the core recognizer (pointer, scroll, swipe, pinch,
tap and click) **(P** for the chain's order in `src/gestures.cc`; the role of a few stages is read
from their names, **U)**. Its palm rejection is rules, not a learned model **(P)**. A second, shorter chain
exists for newer devices **(P)**. This is the closest public picture of what a complete pipeline
has to handle, and section 6.3's stages were checked against it for anything missing; the
per-sensor correction and the look-ahead are the two we do not plan at first.

**Tuning per device.** Compiled-in defaults, and about 60 files of per-family and per-model
overrides in another repository, in a subset of the X configuration syntax **(P)**
[xorg-conf](https://chromium.googlesource.com/chromiumos/platform/xorg-conf). A good result on a
given pad depends on that tuning; we would have to tune for our own pads either way.

**Tests.** gtest unit tests for nearly every file; an activity log (JSON) that records the frames,
the timers, the gestures and the properties, and a tool that replays it; and a separate regression
suite of recorded device logs, each with a scoring script **(P)**
[touchpad-tests](https://chromium.googlesource.com/chromiumos/platform/touchpad-tests). Our
section 9 follows the same idea, written our own way.

**Who uses it outside ChromeOS.**

- **Android, since version 14**, for touchpads **(P)**
  [inputflinger mappers](https://android.googlesource.com/platform/frameworks/native/+/refs/heads/main/services/inputflinger/reader/mapper/).
  Android reads evdev with its own reader and builds the library's hardware state at each frame;
  maps its settings to the library's properties (pointer speed to custom acceleration curves,
  natural scrolling, tap to click, tap dragging, the right-click zone); and turns gestures into
  touch events with fake fingers: a two-finger scroll reaches apps as a two-finger swipe, and the
  fling's speed is discarded, so apps glide with their own physics **(P)**
  (`TouchpadInputMapper.cpp`, `GestureConverter.cpp`). Android's own copy is vendored as
  `external/libchrome-gestures` **(P)**.
- **X11**: ChromeOS's old X driver (`xf86-input-cmt`) and community ports to desktop Linux, all
  archived or idle since 2015 to 2020 **(P)**. Fedora declined to package it in 2014 in favor of
  the stock library **(S)**.
- No Wayland compositor and no Rust binding was found **(S**; GitHub's code search could not be
  run**)**.

So it has been embedded outside ChromeOS once in earnest (Android), by Google, with a C++ host.

### 2.3 macOS: what an app receives

From Apple's public documentation and from what our own recordings show an app receives; nothing
from the system's internals.

- A trackpad scroll reaches an app as scroll events with precise deltas, a **phase** (may begin,
  began, changed, ended, cancelled) while fingers are down, and then, if the system decides there
  is a glide, a run of events with a **momentum phase** (began, changed, ended) and no phase
  **(P)** [NSEvent.phase](https://developer.apple.com/documentation/appkit/nsevent/phase),
  [NSEvent.momentumPhase](https://developer.apple.com/documentation/appkit/nsevent/momentumphase).
- So the system decides whether a lift glides and when the glide ends; a touch during the glide
  ends the momentum at once. Observed in our recordings of the owner's hands: the momentum begins
  a median 6 ms after the lift (17 ms at the 90th percentile); a slow lift gets none; a touch ends
  it (`kit/docs/scrolling.md`, "When a lift glides" and "A plain list against AppKit").
- A native list does not simply follow those events: it starts its own glide on the first
  momentum event, draws its own curve, and stops when the momentum ends; at an edge it stretches
  and springs back by itself (`kit/docs/scrolling.md`, "The system's glide events", measured on
  842 flicks). The edge is the view's knowledge, not the system's.
- Pinch, rotate and swipe reach an app as gesture events with their own phases **(P)**
  [NSEvent](https://developer.apple.com/documentation/appkit/nsevent).
- An app may also read the fingers themselves, as touches with a position normalized to the pad
  and the pad's size **(P)** [NSTouch](https://developer.apple.com/documentation/appkit/nstouch).
  We use this only to measure (section 9.2).

This split (the system owns the decision and the timing; the view owns the edges) is the model
section 7 proposes for our own apps.

## 3. What ours does today

- The compositor takes the whole seat through the stock library (`src/udev.rs`: a udev context
  assigned to the session's seat). Every device is the library's.
- Pointer motion goes on as the library accelerates it, at the library's default speed and
  profile; no touchpad setting is applied (T370 will apply some).
- A scroll is sent to the client under the pointer as one `wl_pointer` axis frame, with its
  source; a finger scroll's terminating zero becomes the axis stop (`src/udev.rs`, `on_input`; on
  T369's branch, `src/scroll.rs`, one way in for every scroll, with a mapping set on the control
  socket).
- Gestures (swipe, pinch, hold) are dropped: the compositor does not serve the pointer-gestures
  protocol yet, though Smithay has it at version 3 **(P)** (`src/wayland/pointer_gestures.rs` in
  Smithay).
- No glide in the compositor. Each app glides its own way: our apps with the framework's
  physics, fitted to a native Mac list (`kit/docs/scrolling.md`), every other toolkit with its own
  (section 7).
- Measured on the target hardware (T369): the library gives a constant 10.5 units per
  millimeter; our renderer multiplied finger amounts by 12 (fixed on the fork, pin
  `pin-2026-12-22a`), which is why scrolling felt "way too sensitive".

## 4. Where the difficulty is

Four things make this hard. The rest is work.

1. **The other toolkits.** GTK, Chromium and Firefox each start a glide of their own when they
   receive the axis stop. A glide in the compositor is felt the same everywhere only if theirs is
   kept from starting, with the protocol every client speaks, which has no word for "this is a
   glide" (section 7).
2. **The edges.** A glide that reaches the end of a list should stretch and spring back, as a
   native Mac list does. Only the app knows where its content ends. The compositor can decide
   that there is a glide and how fast; it cannot draw the bounce. So for our apps the app draws,
   and for other toolkits the end is theirs (section 7).
3. **One reader per touchpad.** Inside the session a touchpad is either the stock library's or
   ours, whole (6.1). So there is no gentle half-step where we read contacts and the library does
   the rest; the stage that reads contacts must also click, tap and reject palms on that device
   (section 10).
4. **Taste, measured.** "The feel of macOS or better" is a person's judgment. Values can be
   learned only from outside (what an app receives for a measured stroke), so the measurement
   plan (section 9.2) is as much a part of the design as the code.

## 5. The three ways

D200 names three. They are compared on the same criteria. The estimates of work are ours, rough,
for a first version with its checks.

**(a) The stock library, with our mapping and glide in the compositor.** The interim (T369, T370)
taken as far as it goes: the library reads every touchpad; the compositor maps its scroll and
pointer amounts (its custom acceleration profile, or our own mapping after it), owns the glide
and its stop, and sets the library's options from our settings.

**(b) The ChromeOS gestures library.** Linked into the compositor; our reader feeds it each
device frame; its gestures become our events; the glide (which it leaves to its consumer) is
ours, as in (a) and (c).

**(c) Our own library, from raw contacts.** Section 6.

| | (a) Stock library + ours on top | (b) ChromeOS library | (c) Our own |
|---|---|---|---|
| Control over the glide and scroll distance | Full (the glide is ours in every option) | Full | Full |
| Control over pointer acceleration | Good: a custom curve, in the library's units | Good: its curves are properties | Full |
| Taps, clicks, drag timings | None beyond its switches (constants) | Good: properties | Full |
| Palms and thumbs | Quirks only; its rules | Good: properties; its rules | Full, from every field the device gives |
| Gestures (thresholds, finger counts) | None (constants) | Good: properties | Full |
| Force, click strength, haptics | None (it turns pressure off) | Partly: a haptic click generator | Full |
| Stop at the touch | Tens of milliseconds late (its hold gesture waits) | At the touch (its "tap down") | At the touch |
| Work to build | Small: stage 3 of section 10, plus T369 and T370 | Medium: a C++ dependency in our build, a reader, a bridge for its timers and properties, its tuning for our pads | Large: section 6, stages 5 to 7 |
| Work to maintain | Small: follow the library's releases | Medium: follow a Google library's changes, its C++ and jsoncpp in our image, tuning files of our own format | Medium to large: every pad we support is ours to tune and test |
| Risk | Low; but the feel stops where its constants are | Medium: the license and the build are the owner's call; its defaults tuned for other pads | Medium: our palm rejection and taps start behind the library's years of fixes; mitigated by traces, the regression replay (10.2) and the per-device fallback |
| What it cannot do | Anything that needs the contacts: our palm rules, tap timing, gesture thresholds, force, the stop at the touch | Change its structure; it fits our needs only through its properties | Nothing structural; its limits are our time and our tuning |
| License | MIT, already in the image | BSD-3-Clause, not MIT (D122): the owner's call | MIT, ours |

**What all three share.** The glide, its stop, the way other toolkits are kept from gliding (7),
our apps' protocol (7.5), the settings (8), the measurement (9.2). That is stages 1 to 4, built
before anything depends on which way is chosen. The choice matters from stage 5.

## 6. Our own pipeline: how it is built

This section is option (c) in enough detail to be built in stages. Nothing here is written yet.

### 6.1 Reading the device

**Which devices are ours.** Today the compositor gives the whole seat to the stock library: it
opens a udev context on the seat, and the library opens every input device it finds
(`src/udev.rs`, `Libinput::new_with_udev` and `udev_assign_seat`). To take some devices and not
others, the compositor watches udev itself and gives the library only the devices we do not take:

- The library's **path backend** takes one device at a time
  (`libinput_path_add_device`, `libinput_path_remove_device`) and opens it through the same
  callbacks as today, so through the session **(P)** [libinput: initialization](https://wayland.freedesktop.org/libinput/doc/latest/api/group__base.html).
  Smithay's backend takes any libinput context, udev or path (`LibinputInputBackend::new` in
  Smithay's `src/backend/libinput/mod.rs`; `Libinput::new_from_path`, `path_add_device` and
  `path_remove_device` in the `input` crate's `src/context.rs`) **(P)**.
- The compositor keeps one udev monitor on the input subsystem, filtered to the session's seat.
  For each device added it decides: ours, or the stock library's. For each device removed it
  closes what it opened.
- A rule in a udev file that hides devices from the library (`LIBINPUT_IGNORE_DEVICE`) was
  considered and rejected: it is fixed when the device appears, the same for every session, and
  it cannot express "fall back to the stock library" at run time.

**How a touchpad is chosen for our pipeline (lean).** A device is ours when all of these hold,
and the stock library's otherwise:

1. udev marks it a touchpad (`ID_INPUT_TOUCHPAD=1`, set by udev's `input_id` builtin) **(P)**.
2. It speaks the kernel's type B multitouch protocol (`ABS_MT_SLOT` and `ABS_MT_TRACKING_ID`) and
   is not marked `INPUT_PROP_SEMI_MT` (a pad that reports a bounding box, not contacts) **(P)**
   [kernel multi-touch protocol](https://docs.kernel.org/input/multi-touch-protocol.html).
3. Its position axes carry a resolution (units per millimeter, not zero), so that every distance
   can be in millimeters.
4. It has a button (`BTN_LEFT`) or is a button pad (`INPUT_PROP_BUTTONPAD`).
5. It is on the list of devices our checks cover (below), or the person turned our pipeline on for
   it.

The list starts with one device class, the one the first stages are tuned and tested on. A device
is added to the list when its recorded traces (section 9) pass the replay suite. When enough
devices pass, rule 5 is dropped and any device meeting 1 to 4 is ours; that is a later decision.

**The fallback, per device.** Three ways back to the stock library, in order of who decides:

- **The rule above**, at hot-plug: a device that fails it never reaches our pipeline.
- **The person**: a switch per device, "Use the standard driver for this touchpad", in Settings
  (and a command on the control socket for development). It takes effect at once: the compositor
  closes the device in our pipeline and adds it to the library's path context.
- **Our pipeline itself**, at run time: a device whose events break what the rule promised (a
  tracking id reused while still in use, positions outside the axis range, repeated
  `SYN_DROPPED`), is handed back to the stock library, with one line in the journal and a
  notice in Settings. Not silently: a fault in our pipeline is a bug to fix.

A hand-over between the two drops the device's current contacts: the fingers are treated as
lifted, a held button is released, and a glide stops. That is the same as a pad unplugged and
plugged back.

**Opening, and the one-open rule.** The compositor opens the device node through the session
(libseat, as it opens the screen and as the library opens its devices), never directly: the
session's user has no right to open input devices, and the session revokes them when it pauses.
The session manager hands out each device **once per session** ("any device can only be requested
once") **(P)** [logind's D-Bus interface](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html).
Two consequences shape the stages:

- **The stock library and our pipeline cannot both read one touchpad inside the session.** Two
  separate opens of a node would each get every event **(P)** (kernel `drivers/input/evdev.c`:
  one queue per open; `evdev_events` gives each event to every open unless one has grabbed the
  device). But the session gives one descriptor, and a copy of it (`dup`) shares a
  single queue: whoever reads first takes the events. So a touchpad is either the library's or
  ours, whole. There is no "read the contacts beside the library" stage inside the session
  (section 10 is built around this).
- **One owner hands devices out.** The compositor keeps a small registry: it takes each device
  from the session once, and gives the descriptor to its current owner, our reader or the stock
  library (whose open callback asks the registry instead of the session). A hand-over between the
  two is then a change of owner of the same descriptor, with no new request to the session.

Outside the session, for development only, a privileged recorder (section 9.1) can read a
touchpad beside the library, which is how traces are made before our pipeline takes a device.
No exclusive grab (`EVIOCGRAB`) is taken, so that such a recorder still works.

The descriptor the session gives is opened for reading and writing, which the kernel's
force-feedback interface needs: on a pad with haptic feedback, whoever owns the descriptor owns
the feedback **(P)** (kernel `drivers/hid/hid-haptic.c`; the haptic interface is in the kernel
since about 6.18 **(S)**).

**Reading.** At open: the axes' ranges and resolutions (`EVIOCGABS`), the properties, the keys
(`BTN_TOOL_*` up to five fingers), whether the device sends `MSC_TIMESTAMP`, and the clock
(`EVIOCSCLOCKID` to `CLOCK_MONOTONIC`, the clock of the compositor's frames). Then one frame at a
time, up to each `SYN_REPORT`. On `SYN_DROPPED`, the reader reads the full state again (the
slots through `EVIOCGMTSLOTS`) and hands the library one whole frame, as libevdev does **(P)**
[libevdev: SYN_DROPPED handling](https://www.freedesktop.org/software/libevdev/doc/latest/syn_dropped.html).
The reader is small and lives in the compositor; the library never touches a file.

**When the session pauses** (a switch of virtual terminal, or the session leaving the seat): the
session revokes every device it opened. The compositor first tells our pipeline that every contact
ended (fingers lifted, button released, glide stopped, any gesture cancelled), then closes the
descriptors. On resume it opens them again and starts from an empty state, as the stock library
does with `suspend` and `resume` today (`src/udev.rs`).

**Sleep and wake**: the same as a pause. A pad may also disappear and come back across a sleep;
that is a remove and an add.

**What the stock library did for a touchpad across devices**, which we lose when we take one and
must do ourselves (the library's documentation, section 2.1):

- Disable while typing: the touchpad is ignored for a short time after a key of the built-in
  keyboard. The compositor sees every key (they come through the stock library) and knows which
  keyboard is built in (udev and the bus), so our pipeline gets "a key at time t" and applies its
  own rule.
- Disable while using the pointing stick, on laptops that have one: the same, from that device's
  motion.
- The lid switch: with the lid closed, a touchpad is disabled (the library pairs it with the lid
  switch). The switch is still the library's device; the compositor passes its state on.
- Ignore the touchpad when an external mouse is plugged in: a setting the compositor applies.

### 6.2 Where the library lives

A crate of its own, **`desktop/touchpad/`**, with no dependency on the compositor, on Smithay, or on
any windowing or device code (lean). The compositor depends on it by path.

- Why a crate of its own: it can be tested alone, at the speed of plain unit tests, and replayed
  against recorded traces on any machine (a Mac included) with no device, no compositor and no
  display.
- Why not inside `desktop/compositor/src/`: the compositor's checks need a session or the headless
  backend; the library's do not, and must not wait for them.
- Why not in `kit/`: the compositor never shares a build with the renderer (AGENTS.md), and this
  is the compositor's code.
- What it may depend on: nothing beyond the standard library at first. The trace format is
  plain text (JSON lines), written by hand, so that a trace can be read in an editor.
- It is GPL-3.0-only, the repository's default (D477), and holds no code or table from another
  project (the clean-room rule of D200).

**The glide's shared part.** The curve, the launch and the rule for when a lift glides are fitted
in the framework today (`kit/docs/scrolling.md`) and drawn by the renderer. Under the design of
section 7, the compositor decides whether and how fast a lift glides, and both the compositor
(for other toolkits) and the framework (for our apps) draw the curve. So the same few functions are
needed on both sides. Lean:

- A small crate of plain math, **`desktop/touchpad/glide/`**: the launch from a list of
  movements, the lift rule, the curve's position and speed at a time. No dependency. The
  compositor uses it through the touchpad crate; the framework's backend crate (`backend-rune`)
  uses it by path to compute what it hands the renderer. This is allowed: a path dependency on a
  crate of plain math does not make either workspace a member of the other, and shares no build of
  the renderer. Open: under its GPL-3.0-only licence the framework, which is MIT or Apache-2.0
  (D477), cannot link `touchpad/glide`, so the framework's use of it is not settled.
- What keeps the two users from drifting: one set of recorded cases (the framework's existing
  fixtures, `kit/tests/data/scroll/` and `kit/tests/data/scroll-lifts/`), run from both sides. The
  touchpad crate's tests replay them through the crate; the framework's conformance check replays
  them through the renderer (`scroll_trace`, as today). Both must give the same launch and the
  same path within the tolerances the framework already uses (half a point a frame). A change of
  value on one side fails the other side's check.
- The glide engine that sends the glide to apps (section 10.1) is the compositor's, in
  `desktop/compositor/src/`, and uses the shared crate for its math; it takes scrolls from any
  source, the stock library's or ours.
- The renderer itself (our fork, another repository) keeps its own code for the curve, as today,
  held to the same cases. Moving it into the shared crate would make the fork depend on this
  repository; not proposed.

### 6.3 Inside the library

The library is a pure function of what it is given: device frames with their times, ticks of the
compositor's clock, the settings, and a few facts from outside (a key pressed, the lid closed).
It holds no clock of its own, so a replay is exact.

Its stages, in the order a frame goes through them:

1. **Device description.** Ranges, resolution, number of slots, which of pressure, contact size,
   orientation and tool type the device reports, button or button pad, force sensor. Everything
   after this stage is in millimeters, seconds and normalized units, never in device units.
2. **Frame assembly.** Each frame is the full state: every contact with its tracking id,
   position in millimeters, and what else the device gives; the finger count the device reports
   (`BTN_TOOL_*`, which may exceed its slots); the button; the frame's time. The time is the
   device's own (`MSC_TIMESTAMP`, microseconds) when it has one, otherwise the kernel's time of the
   event. Irregular gaps between frames are kept as they are, not smoothed away: speed is distance
   over real time.
3. **Contact tracking.** Each contact's age, travel, and speed, over a short window. A small
   hysteresis against sensor noise, where the device's driver does not filter it already. Jumps: a
   contact that moves farther in one frame than a finger can is treated as lifted and placed
   again.
4. **Palm and thumb.** Which contacts are intended. Evidence, from what the device gives: the
   kernel's own palm mark (`MT_TOOL_PALM`) where the driver sets it; contact size and its shape
   (major and minor axes); pressure; where the contact started (an edge zone, the bottom band
   where a thumb rests to click); how it moves (a thumb resting during a click barely moves); and
   typing (section 6.1). A contact rejected once stays rejected until it lifts.
5. **Buttons, taps and clicks.** The physical click (a button, or on a force pad a press past a
   threshold); which button a click means (by the number of intended fingers, or by the corner it
   is in, per setting); taps with one, two and three fingers; tap and drag, with or without drag
   lock; three-finger drag; on a force pad, a deeper press (force click).
6. **Motion and its mode.** From the intended contacts and how they move: nothing, pointer (one
   finger), scroll (two), pinch and rotate (two or more spreading or turning), swipe (three or
   four moving together), hold (two or more at rest). Each mode has an entry threshold and holds
   until fingers are added or lifted; a change in the number of fingers ends the mode cleanly
   (a finger lifting after a scroll does not move the pointer).
7. **Pointer motion.** The finger's speed in millimeters per second, through the acceleration
   curve, into points on the screen. The curve is ours, from the measurements of section 9, with
   the person's tracking speed as its parameter. Fractions of a point are carried, not dropped.
   The unaccelerated motion is kept too, for the relative-pointer protocol (games).
8. **Scrolling.** The two fingers' mean travel in millimeters, through the scroll mapping
   (distance and speed), into points; T369's mapping, made physical. Both axes are passed on; the
   app decides whether to lock to one (the framework locks per gesture, `kit/docs/scrolling.md`,
   "Both ways").
9. **The glide.** At the lift, the lift rule decides whether it glides, and the launch from the
   last movements (the shared crate). Then the curve, sampled at the times the compositor asks
   for (6.4). It stops at its natural end, at the next touch of any finger (at once, on the first
   frame that has a contact), at a click, or when the compositor ends it (a modifier key, the
   surface gone).
10. **Gestures.** Pinch (scale and rotation), swipe with three or four fingers, hold. Each with
    begin, update, end or cancel, as the pointer-gestures protocol wants them.
11. **Force.** On a force pad: the press's strength against the person's click strength, the
    force click, and requests for haptic feedback to go back to the device.

### 6.4 What it hands the compositor, and what the compositor hands apps

The library's output is a list of events, each with its time:

| From the library | To apps (the compositor's part) |
|---|---|
| Pointer motion (accelerated and raw) | `wl_pointer.motion`; `zwp_relative_pointer_v1` with both |
| Button press and release | `wl_pointer.button` |
| Scroll with fingers down: amount on each axis | `wl_pointer.axis` with source `finger`; our own scroll protocol to our apps (section 7) |
| Fingers lifted, with the launch if it glides | Our protocol: the lift and the launch; `wl_pointer`: see section 7 for when the stop is sent |
| Glide step (the curve between two frame times) | `wl_pointer.axis`, source `finger` (section 7); our protocol: nothing per step (our apps draw the curve) |
| Glide ended: natural end, or touched | `wl_pointer.axis_stop`; our protocol: the glide's end and why |
| Hold begin and end | `zwp_pointer_gesture_hold_v1` (pointer-gestures version 3) |
| Pinch and swipe | `zwp_pointer_gesture_pinch_v1`, `zwp_pointer_gesture_swipe_v1`, or the desktop's own gesture (switching desktops and the like), per setting |
| Force click | A key or button the desktop maps (look up a word, preview a link); later |
| Haptic request | Back to the device (force feedback), never to apps |

Natural scrolling is applied by the library (the sign of the amount), and the compositor says so
to apps that read it (`wl_pointer.axis_relative_direction`, version 9), so that a slider that
follows the fingers can do so.

**Timing at 120 Hz.** Two streams, with different clocks:

- **While fingers are down**, events follow the device, one frame of scroll per device frame
  (at the pad's own report rate), each with its device time. They are sent as soon
  as they are made: resampling to the display would add up to a frame of delay. The framework
  already takes events at their own rate and draws at the display's. `wl_pointer`'s time is in
  milliseconds; the input-timestamps protocol (`zwp_input_timestamps_manager_v1`) gives the same
  events in nanoseconds to apps that ask (Smithay does not implement it **(P**, by its absence from
  Smithay's `src/wayland/`**)**, so it is ours to add), and our own protocol carries microseconds.
- **During a glide**, there is no device event to follow. The compositor asks the library for the
  glide's step at the time each frame will be shown on the output under the pointer (the next
  presentation time its frame clock predicts), and sends that step at the start of the frame
  before it. Each step is the curve's position at that time less its position at the last one,
  computed from the curve, not accumulated, so a 120 Hz, 60 Hz or variable-rate output each get a
  smooth glide and the total is exact.

### 6.5 Latency

The budget, from the time the device reports a contact to the frame that shows it, at 120 Hz
(lean, to be measured):

| Step | Budget |
|---|---|
| Kernel event to the compositor reading it | under 1 ms |
| The library's frame (all stages) | under 0.2 ms, 99th percentile |
| The compositor sending it to the app | under 0.5 ms (sent at once, not held for the frame) |
| The app drawing it | the app's own: the framework aims at its next frame |
| The compositor showing the app's frame | one output frame (8.3 ms) at most, after the app commits |

Our part (the first three lines) is held to 2 ms at the 99th percentile. The rest is the app's and
the display's, and the framework's scrolling page measures it already (on macOS, a median of about
43 ms from event to screen, for AppKit and for our framework alike, `kit/docs/scrolling.md`, "A
plain list against AppKit").

**Measured without a camera**, all on one clock (`CLOCK_MONOTONIC`): the kernel's time of the
event (set by `EVIOCSCLOCKID`), the time the library made the output, the time the compositor sent
it, the time the app received it and the time it committed the frame (the framework's scroll
recorder logs both), and the time the frame was shown (the presentation-time protocol, which the
compositor already serves). Each step is a difference of two of these, per event, over a whole
recorded session. This misses only the sensor's own delay and the panel's.

**Measured with a camera**, for the whole of it: a phone filming at 240 frames a second, the
finger moving along a ruler on the pad and the content moving on the screen in the same picture,
the delay read from the frames. The same film on macOS, on the same laptop, gives the comparison.
This needs a person and is done once per stage that changes the path (stages 3 and 5).

## 7. One feel for every app

This is where the design could fail. What 7.1 to 7.3 say about other toolkits was read in their
source at the versions named below, by a research agent on 2026-12-21. Stage 2 (section 10) then tried
it on running windows: where the two differ, 7.4 and [toolkits.md](../toolkits.md) are right.

Versions read: GTK 4.24.2 and 3.24.52, libadwaita 1.10.0, Qt 6.12.1 (and 5.15), Chromium's main
branch at `c3980b79` (December 2026; it covers Electron apps), Firefox's main branch at `58d2c916`
(December 2026), wayland 1.26.0, wayland-protocols 1.50.

### 7.1 What the protocol says

- `wl_pointer.axis`: a scroll's value is "a vector along the specified axis in a coordinate space
  identical to those of motion events" **(P)** [wayland.xml](https://gitlab.freedesktop.org/wayland/wayland/-/blob/main/protocol/wayland.xml).
- The `finger` source: "a wl_pointer.axis_stop event will be sent when the user lifts the finger
  off the device" **(P)**.
- `axis_stop`: "This enables the client to implement kinetic scrolling" **(P)**. So the protocol
  puts the glide in the client.
- The `continuous` source is "a device generating events in a continuous coordinate space, but
  using something other than a finger", and its sequences are "unterminated by default" **(P)**.
- The hold gesture (pointer-gestures version 3): "this gesture may be used to cancel kinetic
  scrolling" **(P)** [pointer-gestures](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/unstable/pointer-gestures/pointer-gestures-unstable-v1.xml).
- No proposal for scroll phases or a momentum source from the compositor was found in either
  project's merge requests or issues **(P**, a search that may have missed one**)**. A windowing
  library's issue of 2026 states the same de facto rule: on Wayland, clients glide **(S)**
  [winit #4648](https://github.com/rust-windowing/winit/issues/4648).

### 7.2 What each toolkit does with a finger scroll and its end

| Toolkit | Points per protocol point | Its own glide after the stop | Velocity it launches from | Stop needs a gap of | Stops its glide on | Stretch at an edge | Hold gesture |
|---|---|---|---|---|---|---|---|
| GTK 4 | 2.5 | yes; no minimum; an exponential at 4 per second | the events of the last 150 ms before the stop, compositor time | more than 150 ms | any scroll event, a lone stop frame, pointer motion, a hold | a glow up to 100 px, with finger events too, released at the stop | yes |
| libadwaita swipes (back, carousels) | (GTK's) | projects to a snap point | the last 150 ms | more than 150 ms; then it snaps to the nearest point | | its own | through GTK |
| GTK 3 | depends on the page's size (about 10 for a 1,000 px page) | yes; no minimum | the last 150 ms | more than 150 ms | any scroll event | up to 100 px | no |
| Qt 6 and 5 | 1 (Quick); lines (Widgets) | **no** | | none needed | | Quick: yes, returned at the scroll's end; Widgets: no | no |
| Chromium and Electron | 12 (2.5 under a feature switch that is off by default) **(P;** whether it is scaled again later **U)** | yes; no minimum | at most the last 3 finger frames within 200 ms, timed **when they arrive at the client** | more than 200 ms with no other pointer event in it, or 3 zero-valued finger frames first | a new scroll, a hold | no (off on Linux) | yes |
| Firefox | about 4 | yes, switchable by a preference; minimum 0.5 px/ms | samples of the last 100 ms, compositor time | 100 ms or more | a hold (Firefox 134 and later), a new pan | yes, released at the pan's end | yes, bound by Firefox itself |

Sources, all **(P)** unless marked: GTK 4 `gdk/wayland/gdkseat-wayland.c`, `gtk/gtkeventcontrollerscroll.c`
(`SCROLL_CAPTURE_THRESHOLD_MS`, `scroll_history_finish`), `gtk/gtkscrolledwindow.c`
(`MAGIC_SCROLL_FACTOR`, `scroll_controller_decelerate`, `MAX_OVERSHOOT_DISTANCE`),
[gtk 4.24.2](https://gitlab.gnome.org/GNOME/gtk/-/tree/4.24.2); GTK 3 `gdk/wayland/gdkdevice-wayland.c`
(a value divided by 10), `gtk/gtkscrolledwindow.c` (`get_scroll_unit`, the same 150 ms history),
[gtk 3.24.52](https://gitlab.gnome.org/GNOME/gtk/-/tree/3.24.52); libadwaita
`src/adw-swipe-tracker.c`; Qt `src/plugins/platforms/wayland/qwaylandinputdevice.cpp`
(`isDefinitelyTerminated`, phases begin, update, end for a finger only) and Qt Quick
`qquickflickable.cpp` (no flick at the scroll's end), [qtbase 6.12.1](https://github.com/qt/qtbase/tree/v6.12.1),
[qtdeclarative 6.12.1](https://github.com/qt/qtdeclarative/tree/v6.12.1); Chromium
`ui/ozone/platform/wayland/host/wayland_event_source.cc` (`ComputeFlingVelocity`,
`kPointerScrollDataSetMaxSize`, `kFlingStartTimeout`), `wayland_pointer.cc` (`OnAxis`),
`ui/base/ui_base_features.cc` (elastic overscroll off but on Android),
[chromium c3980b79](https://github.com/chromium/chromium/tree/c3980b7950b4c79ef6eb5462144c9db81e226d42);
Firefox `widget/gtk/nsWindow.cpp` (`OnScrollEvent`), `gfx/layers/apz/src/` and
`modules/libpref/init/StaticPrefList.yaml` (`apz.gtk.kinetic_scroll.enabled`,
`apz.velocity_relevance_time_ms`, `apz.fling_min_velocity_threshold`, `apz.gtk.touchpad_hold.enabled`,
`apz.overscroll.enabled`), [firefox 58d2c916](https://github.com/mozilla-firefox/firefox/tree/58d2c916b7bc1944b9cf34f0d74ce909fbe73e65).

Two findings that are not about the glide, and that matter as much:

- **The same protocol point scrolls 1 to 12 points depending on the toolkit**, and in GTK 3 on the
  size of the page. So even with one glide, a stroke moves a GTK 4 list two and a half times as far
  as a Qt Quick list. The compositor sends what the protocol defines (points, as pointer motion);
  the toolkits multiply on their own. The owner asked for this to be solved (D222); 7.4 says how.
- **Ending a scroll later delays what toolkits do at its end**: GTK's edge glow and its release,
  Qt Quick's return inside its bounds, Firefox's snap-back, the fading of scroll bars.

### 7.3 Other compositors

None found that glides for its clients **(P** for niri's and cosmic-comp's input code, and for the
pointer code of KWin, Mutter and wlroots, read for this**)**. ChromeOS's own Wayland server sends
the axis stop when its gestures library reports the lift, and the client glides **(P)**
(`components/exo/pointer.cc`). The attempts that did glide in a compositor (a plugin and a closed
pull request for Hyprland, closed unmerged in 2026) sent the glide after the stop with the
`continuous` source, skipped the browsers so as not to glide twice there, and ended with a list
of apps to leave alone **(S)**; in GTK such a glide comes on top of GTK's own until the first
continuous event cancels it (our reading of GTK's code, **U**). That is
the failure this design must avoid, and the reason for stage 2.

### 7.4 Other toolkits: what stage 2 found, and what is built

**Decided** (the owner, 2026-12-23, answering T479: "Yes, build both"): the compositor's glide for
apps of other toolkits, and one scroll distance, by a preset for each toolkit, applied to the
touchpad only. Before that, stage 2 ran real windows of each toolkit under our headless compositor.
How it was measured, with every table, is in [toolkits.md](../toolkits.md); this section says what
follows from it.

**The glide** (section 6.3, item 9) is sent as more `wl_pointer.axis` events of source `finger`, as
if the fingers were still moving, and the stop is held back until the glide is over. Every toolkit
tried follows it: its content moves by what is sent times its own factor, within 0.5%, one frame
behind.

**How a glide ends** is where this section was wrong before. It had three rules for every ending:
both stops in one frame, three frames of value 0 before them, and a quiet gap of 200 ms.

- The first two were needed by no toolkit, and the zeros did not stop Chromium's own glide.
- The gap was needed, and 200 ms was too short: Chromium still glided in 3 of 8 tries.

What replaces them:

| The glide ends because | What is sent | Measured |
|---|---|---|
| it ran out | the stop, at once | no glide added by any toolkit (GTK 3 moves on by up to 18 points) |
| two fingers rest on the pad | the stop at once, then the hold event that says fingers rest on the pad | no glide in GTK 4 (12 tries), Chromium (16), Electron (2); Qt never glides |
| the same, in a GTK 3 app or Firefox | nothing more at once; the stop 300 ms after the last movement | GTK 3 does not know the hold event and glides without the wait (2 of 2). Firefox does, and still glided in 2 of 9 tries once the compositor did it all by itself (stage 3). With the wait, none of 8 each |
| a key is pressed | the stop 300 ms after the last movement, in every toolkit | no glide in any, with the key inside the wait (4 tries each). With the stop at once, all but Qt glide |
| one finger rests, or moves the pointer over the same window; three rest; a mouse moves | nothing: the glide goes on, as in our own apps | the whole glide in every toolkit, and nothing after it (one finger 4 tries each, a mouse 3) |
| the pointer leaves the window, whatever moves it | the stop at once, then the hold of one finger, for 100 ms; in GTK 3 and Firefox, no stop | no glide in any (3 tries each; GTK 3 and Firefox 8). With a stop at once GTK 3 glides (3 of 3) |

- **Two fingers, not one**: the rule our own apps have, which the owner tried and found right. One
  finger on the pad is most often a pointer about to move.
- **The rows of a key and of a pointer that leaves correct a mistake.** This section said that the
  stop could be sent at once there. It cannot: a stop that comes while the content moves fast is a
  flick to the app, whatever ended the glide. For a key the hold event would not be true, as no
  finger is on the pad.
- **A mouse that takes the pointer off the window** is told to the app as a finger that rested for a
  moment, which is not true. No other ending without a wait was found for Chromium.
- **In every row the content stands still from the moment the glide ends**, because nothing more is
  sent. The 300 ms delay only what an app does at the stop: its scroll bar fades that much later.
- **Why a key ends a glide**: a modifier pressed during one would otherwise zoom a browser, as the
  stock library's documentation warns **(P)**.

**The distance.** What the compositor sends to a window is divided by its toolkit's factor, for the
finger's scroll and the glide alike. A mouse wheel is not touched.

| Toolkit | Content points per point sent | After the correction |
|---|---|---|
| GTK 4 | 2.5 | 100 points for 100, within 0.2% |
| Firefox | 4 | the same |
| Chromium, Electron | 12 | the same |
| Qt Widgets | 6 in a scroll area; 5.1 in a list, which moves by whole rows | the same in a scroll area; a list is close |
| Qt Quick | 1, after the first three frames of a stroke, which it drops | none: 88 points for 100, whatever is done. To make up for the dropped frames would take a jump at the fourth |
| GTK 3 | depends on the height of what scrolls: 3.4, 5.0, 6.3 and 7.9 at 200, 350, 500 and 700 points | 100 for 100 at those four heights. The compositor knows the window's height only, so it is close where the page fills the window, and it never goes outside those measured ends |

- **The toolkit is known from the files the app's process has mapped**, never from the app's name:
  a toolkit's library, or for Chromium and Electron the engine's own data file, as their engine is
  part of the program. An Electron app whose program was renamed was known too, and so were all seven
  in a sandbox like Flatpak's. The browsers load GTK 3 as well, so a browser's mark wins. The rule and
  its table are in the compositor's README; an app is read once, before its first window appears.
- **An app of no known toolkit gets no correction**: the protocol's plain values, as today.
- **An app that mixes toolkits** (a web view in a Qt or GTK app) gets one factor for all of it.
- **Settings from outside are not used.** Firefox and Chromium take a variable; GTK, Qt and Electron
  take none that acts on the finger. Firefox's, and a settings file that Qt Widgets reads under KDE's
  theme, change the mouse wheel too. An app that had both a setting and the correction would be
  corrected twice.

**What it costs:**

- **It departs from the protocol's sentence** that the stop is sent "when the user lifts the
  finger". Apps that rely on that moment (to fade a scroll bar, to snap) see it at the end of the
  glide.
- **The edges are each toolkit's.** A glide into the end of a list arrives as fingers pulling past
  the end: GTK shows its edge effect until the stop, Firefox stretches the content and returns it at
  the stop, Chromium and Qt drew nothing. None of them bounces as a native Mac list does. Only our
  apps do (7.5).
- **A swipe that snaps** (libadwaita's back gesture and carousels) gets no flick: it follows the
  glide, then snaps to the nearest page. Read in its code, not tried.
- **A table of about five factors**, checked again at each toolkit's release with stage 2's check,
  which is run by hand.

**Not tried yet:**

- an app busy in its main thread during a glide, the case where Chromium's timing by arrival could
  break;
- an app installed by Flatpak itself, and the versions of GTK and Qt its runtime carries;
- a glide at the left edge of a browser page (it must not go back in history), a pinch right after a
  glide, a pull to refresh, and libadwaita's swipes;
- a real touchpad.

**If a toolkit's new release breaks this**, its row in the table says so and that toolkit gets its
own glide back: the stop at the lift, as on every Linux desktop. The feel then differs in that
toolkit only, and the touch still stops it where the toolkit knows the hold event.

### 7.5 Our own apps

Our apps scroll with the framework's physics, fitted to a native Mac list, with its stretch and
return at the edges, its two-way panning, and checks that hold all of it to recorded native
behavior (`kit/docs/scrolling.md`). Those edges are why our apps cannot simply take the glide as
deltas: a glide into an end would become a pull past it.

**Three ways for our apps:**

| | Our apps decide and draw, as today | The compositor decides, our apps draw (lean) | Our apps take the compositor's glide as deltas |
|---|---|---|---|
| Who decides whether a lift glides, and its launch | the framework | the compositor | the compositor |
| Who draws the curve | the framework | the framework, from the compositor's launch, with the same functions (6.2) | the compositor |
| Edges (stretch, return, a glide into an end) | right | right | wrong: a glide into an end is a pull |
| One feel with other apps | no: two deciders of the same thing | yes | yes |
| The stop at the touch | needs an event from the compositor anyway | the compositor's end event | stops by itself |
| Work | the touch event only | a small protocol, the shared crate, the framework's Linux path | none in the protocol; the framework's glide turned off on Linux |

**The lean: the compositor decides, our apps draw**, which is macOS's own split (2.3): the system
decides whether a lift glides and when the glide ends; the view draws its curve and its edges.

**The protocol.** Ours, beside `rouge-painter-v1` and `rouge-window-shape-v1` in
`desktop/compositor/protocols/`. A sketch, not a final text: a client asks for a scroll object
for its `wl_pointer`; while it has one, the compositor sends that client, for scrolls on its own
surfaces only:

- **touch**: fingers are on the pad (before any movement; the "may begin" of macOS), so a glide or
  a return can be caught at once;
- the finger scroll itself, unchanged, through `wl_pointer.axis`;
- **lift**: the fingers lifted, with the launch on each axis if the compositor decided to glide (or
  none), then `wl_pointer.axis_stop` at once, as the protocol says;
- no axis events for the glide: the client draws it from the launch;
- **glide end**: the glide is over, with why: it ran out, a touch, a key, the pointer moved;
- times in microseconds.

**What a client learns or can do by binding it.** It receives, about its own surface and only
while the pointer is over it, what `wl_pointer` already tells it, plus when fingers touch the pad
and the compositor's verdict on a lift. It sends nothing but its request for the object. So any
client may bind it, with no privilege, and it is exposed to every client (a Flatpak app of ours
included).

**Where the phases enter the framework.** Nothing about a windowing protocol appears in what a
developer writes or in the framework's core: only the backend crate names it. The protocol is bound
where the framework's Linux build speaks Wayland (today the windowing library vendored in our
renderer fork, patched there as T369's scroll fix was), and its events become the same
platform-neutral scroll phases the core already takes on macOS: the fingers' phases, and a glide
that begins and ends. On macOS the framework keeps its own path, unchanged: AppKit's phases and
momentum, with its own lift rule, as fitted (`kit/docs/scrolling.md`). What changes on Linux is
that the decision to glide and its launch come from the compositor through the protocol, instead
of being computed in the app, and they are computed with the same functions (6.2), so a check on
one side is a check on both.

**The instant stop at the next touch** reaches our apps as the protocol's touch and glide end,
sent on the first device frame with a contact (stage 5) or at the stock library's hold (stages 3
and 4, tens of milliseconds later). It closes the framework's open "catch" (T220: ours stopped 41
to 110 ms late, `kit/docs/scrolling.md`, "Follow-up").

**If our app runs on another desktop** (GNOME, KDE), the protocol is absent, and the framework
glides by itself as today, from its own lift rule. Nothing breaks.

## 8. Settings and their home

### 8.1 What a person gets

The settings people look for by name on a laptop, with the stage (section 10) that gives each its
behavior from our own code. "Interim" means it can be given while the stock library still reads
the device (T369, T370); the last column is the stage from which our pipeline gives it.

| Setting | Default (lean) | Interim | Ours from stage |
|---|---|---|---|
| Natural scrolling | on (the owner, 2026-12-15) | yes | 5 |
| Scroll speed | the measured default (T369, section 9) | yes (T369's mapping) | 5 |
| Glide after the fingers lift | on | from stage 3 (the compositor's glide, on the stock library's events) | 5 |
| Tracking speed | the measured default | yes (the library's speed) | 5 |
| Tap to click | on (the owner, D222; on `main` since T370) | yes | 5 |
| Tap and drag | off (T370: with it on, every tap waited for a second touch, and the owner found taps late) | yes | 5 |
| Drag lock (a tap-drag survives a short lift) | off | yes | 5 |
| Secondary click: two fingers, or the bottom-right or bottom-left corner | two fingers | yes (click method) | 5 |
| Three-finger drag | off | depends on the library's version (section 2.1) | 5 |
| Disable while typing | on | yes | 5 |
| Ignore the built-in touchpad when a mouse or another trackpad is connected | off | yes (send-events mode) | 5 |
| Pinch to zoom, rotate, smart zoom (two-finger double tap) | on | pinch and rotate from stage 3 (the stock library's gestures passed on) | 5 (a first form), 6 |
| Swipe between pages | on (two fingers) | in apps that do it themselves (browsers) | 6 |
| Swipe between desktops, show all windows | on (three fingers); what they do is the desktop's design | no | 6 |
| Click strength: light, medium, firm | medium | no | 7 (pads with a force sensor only) |
| Force click and haptic feedback | on | no | 7 (force pads only) |
| Silent clicking | off | no | 7 (pads with haptic feedback only) |
| Use the standard driver for this touchpad | off | (everything is) | 5 |

**Reduced motion and the glide.** The glide is not an animation the system plays; it is the
content continuing under the person's own flick, and it stops at a touch. So the reduced-motion
setting does not turn it off (lean). A person who wants no glide gets its own switch, above. This
was confirmed by the owner (D222, question 7).

**Per device or for all touchpads.** One set for all of a user's touchpads, as macOS has one set for
all trackpads, and a separate set for mice (lean). The settings that need hardware (click strength,
force click, silent clicking) are shown only when a touchpad that has it is present. Per-device
values (a built-in pad and an external one at different speeds) can come later without changing
the store, by adding a device key.

### 8.2 Who holds them

- The values belong to the user, in the user's config folder (pillar 5); their file and format are
  the Settings design's (T372, told this list on 2026-12-22).
- The compositor reads them at sign-in and applies them live when they change. Our pipeline takes
  them as one plain structure; a change applies from the next frame, and never in the middle of a
  tap or a glide.
- Until stage 5, the compositor applies the same values to the stock library where it has the
  setting (T370).
- The compositor's control socket keeps a command for each value for development and checks, as
  for the display's scale; it is not Settings' way in (the control socket is a development tool,
  `src/control.rs`).
- How Settings changes a value (a file the compositor watches, or a protocol only Settings may
  bind) is for the Settings design; lean: the file, so that the value survives a restart of the
  compositor with nothing else to keep in step.

## 9. Testing without hands, and measuring against macOS

### 9.1 Recorded traces

**The recorder.** Two forms, writing the same trace:

- **A development tool** (stage 1): a small program of the touchpad crate that reads a touchpad
  node directly, run with the privilege to open it, beside a session in which the stock library
  still drives the device. It is how traces are made before our pipeline owns a device (the
  one-open rule of 6.1 rules out recording from inside the session until then). It is run by an
  agent or the owner on a development machine (the laptop under test, with the hardware
  coordinator's agreement), and never ships in the image.
- **In the compositor** (from stage 5): a command on the control socket starts and stops
  recording a touchpad our pipeline owns.

Either records every frame as the reader assembled it (contacts, finger count, button, time), the
device's description, and the settings in force. Recording is started by a person on purpose;
nothing is recorded by default.

**The trace.** JSON lines: a header (device description: ranges in millimeters, resolution, what
the device reports, report rate; settings), then one line per frame. No device names or serial
numbers are kept: a trace that goes into the repository says only what the pipeline needs
("a button pad that reports pressure and contact size, so many contacts, at such a rate"). A trace from a person's hands is reviewed
before it is committed; it holds finger positions only.

**Replay.** The library takes a trace and ticks of a clock and gives its events; the same trace and
the same ticks always give the same events, to the bit. Replays run in the library's unit tests on
any machine, a Mac included, in milliseconds.

**What the unit tests hold**, each from a trace (recorded, or written by hand for an edge):

- Scroll: a stroke of known travel gives the mapped distance within a point; no pointer motion
  during or after a two-finger scroll; the start threshold.
- The glide: the lift rule and the launch on the framework's own recorded lifts
  (`kit/tests/data/scroll-lifts/`), the curve on its flicks (`kit/tests/data/scroll/`), the same
  cases the framework runs (6.2); the stop on the frame that brings a contact back.
- Taps: a tap, a tap that moved too far, a tap too long, a two-finger tap, tap and drag, drag lock.
- Palm and thumb: a palm resting while a finger moves (the pointer follows the finger only); a
  thumb resting in the click band during a two-finger scroll (it stays a scroll); a palm brushing
  the pad while typing (nothing).
- Modes: two fingers becoming three; one finger lifting after a scroll (no pointer jump).
- Robustness: a frame lost (`SYN_DROPPED`), a contact that jumps, a frame with more fingers than
  slots, a tracking id reused, times that go backwards (rejected).

**What the compositor's headless check holds** (`desktop/compositor/test/headless-check.py`): a
trace played through the compositor's real path (a test-only control command, as T369's
`test_scroll`) into a client, and what the client received read back: the axis events, the stop
withheld until after the glide (section 7), the hold at a touch, the gestures. It runs on the
build machines with no device.

**What only a hand can judge**: whether it feels right. Numbers bound the feel; they do not prove
it. Every stage that changes the feel ends with the owner on the hardware, as T369 does, and their
words go in the task.

### 9.2 Against macOS on the same trackpad

D200 asks for a measurement before any claim of parity. The laptop runs macOS and our OS, so the
same pad under the same hand can be measured on both. Clean room: on macOS, only what any app
receives through public interfaces; nothing read from the system's tables, settings files or
private frameworks.

**One probe app, built with our framework, on both systems** (lean). It shows a long list, a
canvas and a target, and records with its own timestamps:

| What | On macOS (public AppKit interfaces) | On ours |
|---|---|---|
| Where the fingers are | `NSTouch`: each touch's `normalizedPosition` and the pad's `deviceSize` in points, for a view that accepts indirect touches **(P)** [NSTouch](https://developer.apple.com/documentation/appkit/nstouch) (the size in physical units to be checked against a ruler) | The compositor's recorder (9.1), millimeters |
| What the pointer did | mouse-moved events: deltas and positions | the same, from `wl_pointer` |
| What a scroll gave | scroll events: precise deltas, phase, momentum phase, time **(P)** [NSEvent](https://developer.apple.com/documentation/appkit/nsevent) | `wl_pointer.axis` and our protocol |
| What a click and a tap gave | mouse-down and mouse-up | the same |
| What a gesture gave | magnify, rotate and swipe events with their phases | pointer-gestures events |
| The setting in force | the person sets the tracking and scroll speed in System Settings to a named notch and writes it down; nothing is read from the system | the compositor's settings |

The framework's recorder already logs scroll events and drawn offsets on macOS
(`crates/backend-rune/src/scroll_record.rs`); the probe adds the touches and the pointer. The
macOS part of reading touches is the backend's, like the rest of its macOS code.

**The strokes.** A person cannot be made to stroke at an exact speed, so the strokes are measured,
not imposed: a paper guide with marks at 10, 20, 40 and 60 mm laid along the pad, and the probe
asks for each length slow, medium and fast, ten times each, with a metronome on screen for the
pace. The analysis bins strokes by their measured travel and speed.

**What is compared**, per bin, as medians with their spread:

- **Pointer acceleration**: pointer speed (points per second) against finger speed (millimeters
  per second), the transfer curve, at three tracking-speed notches; and the precision end of it:
  the smallest finger movement that moves the pointer one point.
- **Scroll distance**: points against millimeters of travel, by speed; the start threshold.
- **The glide**: whether a lift glides (against the lift rule), the launch against the last
  movements, the curve, and the time from a touch to the glide's end.
- **Taps**: the longest press and the largest movement that still count as a tap; the time from a
  tap to its click (macOS waits to tell a tap from a double tap or a drag, and that wait is felt).
- **Gestures**: the travel before a swipe or a pinch starts, and the scale per millimeter of spread.
- **Palms**: scripted situations (a palm resting while pointing, a thumb in the click band), each
  counted as passed or failed on both systems.

**What parity means (lean).** For pointer and scroll, ours within 10% of macOS's median in every
bin with enough strokes; for the glide, the framework's tolerances (section 6.2); for taps and
gestures, the thresholds within 20%; for palms, no situation macOS passes and ours fails. And the
owner, trying both in turn several times, says ours is as good or better (a blind trial is not
possible on one laptop that restarts to change systems). Numbers alone are not a claim.

Whether the results may be recorded as numbers in this public repository (curves, thresholds,
pass counts measured on macOS) is open: the owner has not said, and until they have, such numbers
stay out of tracked files. The raw recordings of a person's hands stay untracked in any case.

## 10. Stages

Smallest first. Each says what a person using the laptop gets and what it unblocks. The order
follows from the one-open rule (6.1): a touchpad is the stock library's or ours, whole, so the
part every app feels (the glide and its stop) comes first, on the library's events, and our own
reading of contacts comes when it can take a device whole.

| Stage | What is built | What a person gets | Unblocks | Still on the stock library |
|---|---|---|---|---|
| 0, the interim (T369, T370, T404; done) | The compositor's scroll mapping, with its curve as the default, and touchpad settings over the stock library (tap to click on, tap and drag off) | Scrolling at a sane distance; tap to click | Measurements on the hardware; settings to carry over | Everything |
| 1, recorder, replay and probe (T478) | `desktop/touchpad/` with its trace format and replay; the recorder as a development tool; the probe app on macOS and ours (9.2) | Nothing changes | Traces for every later stage; the first measurements against macOS (scroll distance, pointer) | Everything |
| 2, the toolkit experiment (T479) | A test only: real GTK, Qt, Chromium and Firefox windows under our headless compositor, fed a glide as finger deltas (7.4); each toolkit's scroll distance measured, and the ways of making them agree tried | Nothing changes | Knowing, toolkit by toolkit, whether section 7's lean holds, and which way makes the distance agree (the owner's choice), before anything is built on it | Everything |
| 3, one glide for every app | The compositor's glide engine (below): the lift rule, the launch, the curve, the stop at a touch, the stop withheld from toolkits as stage 2 found right; pinch and swipe passed on | One glide in every app of every toolkit, stopped at a touch; the glide setting | Stage 4; the glide's measurement against macOS | Reading every touchpad (the engine takes its events) |
| 4, our apps' protocol | Our scroll protocol (7.5); the framework's Linux path takes the lift, the launch and the glide's end from it | In our apps, the glide stops at the touch as on macOS, and our apps glide as the others do | — | As stage 3 |
| 5, one touchpad read by us | The device registry and per-device choice (6.1); the library's stages 1 to 9 (6.3): contacts, palm and thumb, clicks, taps, drags, pointer and its acceleration, scroll; a first pinch and swipe, so that what stage 3 passes on for that touchpad does not regress; disable while typing, the lid; the stock library on its path backend for every other device; the in-session recorder | Our tracking, clicking, tapping and palm rejection on that touchpad; the settings of 8.1 from our code | Stage 6; measurement of pointer acceleration and taps against macOS | Every other device; on that touchpad, nothing |
| 6, gestures | Pinch, rotate, swipe with three and four fingers, hold, to apps and to the desktop | Pinch to zoom in apps; the desktop's own gestures | The desktop's gesture design | Every other device |
| 7, force | Click strength, force click, haptic feedback where the pad has them | Click strength and silent clicking on force pads | — | As above |
| 8, parity and more devices | The measurement of 9.2 in full; tuning; more devices on the list (6.1) | The claim, if the numbers and the owner say so | Any touchpad by capability | Devices not yet covered |

### 10.1 Stage 3: the part that survives

The glide engine is the compositor's, and it does not care where a scroll comes from. Its input
is one small type, fed by the stock library until stage 5 and by our library after, for each
touchpad:

```rust
/// A finger scroll as the glide engine takes it, from any source.
enum FingerScroll {
    /// The fingers moved: the amount in points on each axis, after the scroll mapping and
    /// natural scrolling; the time of the device frame, in microseconds.
    Move { time_us: u64, dx: f64, dy: f64 },
    /// The fingers lifted.
    Lift { time_us: u64 },
    /// Two fingers rest on the pad (to stop a glide; one does not, 7.4).
    Touch { time_us: u64 },
}
```

Plus three events from the compositor itself: a key pressed (a modifier ends a glide), the
surface gone, and the clock's frames. Its output is what section 7 describes: `wl_pointer` axis
events with the stop where it belongs, the hold events, and our protocol's events.

- **From the stock library (stage 3):** `Move` from its finger-scroll events after T369's
  mapping; `Lift` from its terminating zero ("a scroll sequence is terminated with a scroll value
  of 0") **(P)** [libinput.h](https://gitlab.freedesktop.org/libinput/libinput/-/blob/main/src/libinput.h);
  `Touch` from the beginning of its hold gesture of two fingers, which exists for exactly this ("a subsequent hold
  gesture can be used to stop that kinetic scroll motion") **(P)**
  [libinput: gestures](https://wayland.freedesktop.org/libinput/doc/latest/gestures.html). The
  library starts a hold only after a short wait with the fingers still (two such waits are
  constants in `evdev-mt-touchpad-gestures.c` **(P)**, a default and a quick one; when the quick
  one applies was not read, **U**), so on the library's events the stop comes
  tens of milliseconds after the touch. That is the one thing stage 5 improves.
- **From our library (stage 5):** `Move` from the two fingers' travel in millimeters through the
  scroll mapping; `Lift` when the last scrolling finger lifts; `Touch` on the first device frame
  with two contacts, so the stop is at the touch.

The engine, its checks and the toolkit handling are unchanged when the source changes. Stage 5
replaces only what feeds it.

### 10.2 Stage 5: replacing the interim on one touchpad

The first stage where our library reads a device is also the one where it must do everything
for that device, since a touchpad cannot be split between two readers inside the session (6.1).
To keep anything from regressing:

- **One device.** The device list of 6.1 holds one class of touchpad; every other device,
  external trackpads included, stays the stock library's, with the interim and stage 3's glide.
- **The switch back.** One setting per device ("Use the standard driver for this touchpad", 8.1)
  hands the descriptor back to the stock library through the registry, at once, and a fault our
  reader detects does the same by itself (6.1).
- **Who drops what.** Nothing is dropped: the stock library never sees a device we own, so it
  sends nothing for it. Our library's events enter the compositor where the library's did:
  pointer motion and buttons where they enter today (`src/udev.rs`, `on_input`), scrolls
  through the one way in (`src/scroll.rs`, from T369) into the glide engine.
- **A switch of virtual terminal, sleep and wake.** The session pauses every device; our
  pipeline ends every contact first (fingers lifted, button released, glide stopped, gesture
  cancelled), then the registry closes the descriptor. On resume the registry takes the device
  again and our reader starts from an empty state (6.1).
- **Hot-plug of an external trackpad.** It goes through the rule of 6.1; not on the list until
  stage 8, it is the stock library's, with stage 3's glide. Two pads at once each scroll through
  their own source into one glide engine: the glide is one per seat, and a touch on either pad
  stops it.
- **Regression check without hands.** In a virtual machine on the build machines (development
  only, never the image), each recorded trace is played into a virtual input device read by the
  stock library, and the same trace through our library: every click, tap and button the stock
  library reports must be reported by ours, at the same time within a tap's timeout, and the
  pointer's path must not differ in shape (only in speed, which is ours to set). Where ours
  differs on purpose (a palm it rejects that the stock library let through), the trace is marked
  with why.
- **The owner on the hardware** before it lands, as every stage that changes the feel.

### 10.3 What stays on the stock library, and until when

- Keyboards, mice, tablets, touchscreens, switches (lid, tablet mode) and every other device:
  always, unless a later design says otherwise.
- Touchpads: all of them until stage 5; then every touchpad not on our list until stage 8; and
  any touchpad whose owner turned our pipeline off for it, always.

## 11. What a device must give

The design is for any touchpad. What it needs, stated generically:

- **Required** for our pipeline (section 6.1's rule): the type B multitouch protocol with tracking
  ids; position axes with a physical resolution; a button or a button pad.
- **Used when present**, each making a part better:
  - pressure per contact (palm and thumb, a light touch against a press);
  - contact size, major and minor, and orientation (palms and thumbs by shape);
  - the kernel's palm mark (`MT_TOOL_PALM`), when the driver classifies palms itself;
  - the device's own timestamps (`MSC_TIMESTAMP`; without them the kernel's event time is used,
    which carries the delivery's jitter);
  - a finger count beyond the slots (`BTN_TOOL_*`);
  - a force sensor, a click made from force rather than a switch, a second level of force, and
    haptic feedback through the kernel's force-feedback interface;
  - a report rate of 100 Hz or more (lower works, with a coarser glide launch).
- **Not required**: a vendor's own settings interface. Where a pad's click thresholds or feedback
  are set outside the input interface (a driver's parameters), that is the hardware's own code to
  bridge to our click-strength setting, by its own coordinator, behind a small interface that
  states the setting (light, medium, firm), not the hardware's values.

Hardware facts used to size this design came from the Mac hardware coordinator for one laptop and
are not written here (AGENTS.md: no notes on how Apple's hardware interfaces behave in a public
file). What the design assumes of it is only the generic list above.

## 12. Recommendation

**Chosen by the owner on 2026-12-22 (D222), with every stage.** Of the leans below, the one on
other toolkits' scroll distance was changed (to be solved, section 7.4 and stage 2) and tap to
click is on by default; the rest stand. The recommendation as it was written:

**Option (c), our own library from raw contacts, built in the stages of section 10.** It is the
owner's lean, and the reading confirms it: the stock library cannot give us the contacts, so
everything the owner named in D200 beyond the scroll curve and the glide (palm and thumb
rejection, the click-strength setting, gestures, an instant stop at the touch) is out of reach
with (a) without carrying a patched copy of it. The ChromeOS library could do it, and is worth
reading, but it is C++ under another license, would still have to be tuned for our pads, and
would put a large part we do not control in the one path every input event takes.

What makes (c) safe to start:

- The first four stages are the same whichever way is chosen, and the first thing a person feels
  (one glide in every app, stage 3) comes before we read a single contact.
- Stage 2 tries the riskiest sentence of the design (holding the stop back from other toolkits)
  on real toolkits before anything is built on it.
- The library is a pure function, replayed against recorded traces to the bit, and from stage 5
  checked against the stock library's clicks and taps on the same traces.
- Every touchpad we have not covered stays on the stock library, and the person can send any
  touchpad back to it with one switch.

For our own apps, macOS's split: the compositor decides, the framework draws. For other toolkits,
the compositor's glide with the stop held back, if stage 2 holds (it did, 7.4). For the scroll
distance that differs between toolkits, the solutions stage 2 finds, as the owner asked (a preset for
each toolkit in the compositor, 7.4).

## 13. The questions for the owner

Each with options; the lean first. Answered by the owner on 2026-12-22 (D222): "Go, with changes
to the leans (say which); Go with all the stages. Also: we need solutions for the scroll distance
differing per toolkit. Also: Tap to click on by default." What that decided is under each.

**1. How the touchpad pipeline is built.**
- (c) Our own library from raw contacts, in stages, with a per-device fallback to the stock
  library (lean).
- (a) The stock library, with our mapping and glide on top: no contacts, so no palm, tap, gesture
  or force rules of our own.
- (b) The ChromeOS gestures library, linked in.

**Decided** (the owner, 2026-12-22, D222): (c), with every stage.

**2. The ChromeOS gestures library (BSD-3-Clause; this repository is MIT only, D122).**
- Read for ideas, never linked or copied (lean).
- Allowed as a dependency, with its notice shipped.

**Decided** (the owner, 2026-12-22, D222): the lean stands: read for ideas, never linked or copied.

**3. Other apps' glide.**
- The compositor's glide for every app, sent as finger movement with the stop held back, if the
  experiment (stage 2) holds; a toolkit where it fails keeps its own glide (lean).
- Leave every other toolkit's glide alone, as on any Linux desktop: one feel for our apps only.
- The compositor's glide even where it needs a list of apps by name.

**Decided** (the owner, 2026-12-22, D222): the lean stands, subject to the experiment of stage 2 (T479).
Confirmed on 2026-12-23 after the experiment: "Yes, build both" (the glide, and the distance).

**4. Our own apps' glide.**
- The compositor decides whether and how fast a lift glides and when it stops; the framework
  draws it and its edges (lean; macOS's split).
- The framework keeps deciding by itself; the compositor only sends the touch.
- The framework takes the compositor's glide as movement, like other apps (no bounce at an end).

**Decided** (the owner, 2026-12-22, D222): the lean stands: the compositor decides, the framework draws.

**5. Scroll distance in other toolkits** (the same movement scrolls a Qt list 1 point and a GTK 4
list 2.5, a browser up to 12).
- Accepted for apps we do not ship; fixed in those we do (our browser) (lean).
- Corrected by the compositor per toolkit, from a list of apps.

**Decided** (the owner, 2026-12-22, D222): **changed.** Not accepted: "we need solutions for the
scroll distance differing per toolkit." Solutions are looked for in stage 2 (T479) and put to the
owner before stage 3.

**6. Tap to click by default.**
- Off, as on macOS; one switch in Settings (lean).
- On.

**Decided** (the owner, 2026-12-22, D222): **changed: on by default** (on `main` already since T370).

**7. The glide and reduced motion.**
- The glide stays with reduced motion on; it has its own switch (lean).
- Reduced motion turns the glide off.

**Decided** (the owner, 2026-12-22, D222): the lean stands: the glide stays, with its own switch.

**8. Touchpad settings: one set or per device.**
- One set for all touchpads, the mouse its own (lean; as macOS).
- Per device from the start.

**Decided** (the owner, 2026-12-22, D222): the lean stands: one set for all touchpads, the mouse
its own.
