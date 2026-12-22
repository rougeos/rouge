# The bar's center as a real shell piece (T555)

**Status: a proposal, read by the kit coordinator on 2026-12-22, its rulings written in; nothing
of it is built.** The design
the center draws is settled (T194, T313: `apps/prototypes/desktop/barCenter.*`, its rules in
`useBarCenter.ts`, its values in `bar-center.ts`). This says where its values come from, who
takes the keys, how it draws below the bar, and in what order to build it. Sources: **(R)** read in
our files, **(OS)** the base system's coordinator's answer of 2026-12-22, read on main's
development image in the test lab (nothing tried on aarch64 or on a laptop), **(S)** public
specifications.

## Decided (before this proposal)

- The center holds the overlay's pill or the now-playing panel under the bar, never both, with
  the prototype's motion and rules (owner, T194, 2026-12-22: "Ok that's much better. Ship it.").
- No app may take the volume or brightness keys: the compositor does (T555's brief).
- A key pressed while the menu bar is away (restarting) is lost for that moment. No service of
  ours owns the levels: WirePlumber owns the volume, the kernel the brightness; Settings will talk
  to them as the bar does, through the same crate (kit coordinator, 2026-12-22).
- The visualizer reads a real spectrum by frequency band, at a modest rate the shell animates
  between (owner, T313, 2026-12-21: "It doesn't have to be display rate, we can animate in between
  points."); the prototype uses 26 bands at 20 readings a second.

## Proposed

### 1. Where each value comes from

| Value | Source on a running session | Read, set, told of changes |
|---|---|---|
| Volume, mute, the output's name and kind | PipeWire 1.6 with WirePlumber (OS) | libwireplumber: the default sink is WirePlumber's `default.audio.sink` metadata; its node's volume and mute; its description, form factor and active port give the name and the kind (laptop, headphones, speaker, display). Registry events tell of every change, the ones made elsewhere too (a setting, a headset plugged in). (OS) |
| Microphone mute | the same, `default.audio.source` | the same (OS) |
| Screen brightness | the kernel's backlight class; logind | read `/sys/class/backlight/NAME/{brightness,max_brightness}`; set with logind's `Session.SetBrightness("backlight", NAME, v)` on the system bus, no root for the active session; no signal: a udev change event tells of another's change (OS) |
| Keyboard light | UPower's `KbdBacklight` (system bus) | get, set and its `BrightnessChanged` signal; logind's `SetBrightness("leds", …)` the other way (OS; not tried: no such light where it was read) |
| Caps Lock | the compositor's keyboard state | a line on the piece's feed (section 2) (OS: nothing of the base needed) |
| Title, artist, state, artwork, position | MPRIS on the session bus (S: MPRIS D-Bus Interface Specification) | each `org.mpris.MediaPlayer2.*` name's `Player` properties and `PropertiesChanged`; `Previous`, `PlayPause`, `Next`; `Position` with `Rate` and `Seeked`. The player shown: the last to start playing. A sandboxed app may own its MPRIS name with no grant (OS) |
| Spectrum | a PipeWire capture stream on the default sink's monitor | an unsandboxed session process may open it under WirePlumber's default policy (OS; not tried). 26 bands by frequency, 20 a second, computed in the piece, only while the indicator shows something playing. A sandboxed app cannot and should not (OS) |

Kit has no D-Bus or PipeWire binding today (R: `git grep` in `kit/crates`, `kit/packages`). The
menu bar reads the battery from sysfs in TypeScript (R: `apps/shell-menubar/src/useBattery.ts`);
the rest needs native code, written as one crate that Settings uses too, not as the bar's private
module: **`rouge-system`**, in `desktop/system/` (D-Bus through a pure-Rust client; libwireplumber
and libpipewire, both in freedesktop-sdk, a build dependency of the element that builds it, to be
told to the image's agent (OS)). The bar reaches it through controller hooks (`useVolume`,
`useBrightness`, `useNowPlaying`, `useSpectrum`) that the prototype's fakes already stand for.

**The native code and the hybrid proposal** (`kit/docs/proposals/hybrid-components.md`, T395,
deferred by D224). The bar is the first app with Rust of its own, but it needs no Rust
*component*: its Rust reads and sets values and hands plain data to hooks. So it uses none of that
proposal's component mechanisms (the `#[component]` declaration, the generated TSX, options A to
C). The part that applies is its section 7: one crate per app (7.1), built by the element that
builds the bundle and installed beside it under `/usr/lib/rouge/apps/<name>` (7.7), loaded by the
framework at start as a library with a C interface carrying JSON (L1, 7.2 and 7.3), with the
versions checked (7.4). None of that exists yet: **nothing ships an app's own Rust in the image
today.** That is a brick of its own, with its own task, before step 2 (section 4); step 1 needs
none of it.

### 2. The keys

Today our compositor forwards every key to the focused client but Ctrl+Alt+F1 to F12 (R:
`desktop/compositor/src/state.rs`, `key_input`); nothing in the base handles volume or brightness
keys (OS). Proposed:

- The compositor keeps the keys `XF86AudioRaiseVolume`, `LowerVolume`, `Mute`, `MicMute`,
  `XF86MonBrightnessUp`, `Down`, `XF86KbdBrightnessUp`, `Down`, and the media keys `XF86AudioPlay`,
  `Next`, `Prev`, as it keeps the VT keys: no client sees them.
- It writes each to the feed of the piece whose file asks (`keys = system`, beside `feed = yes`;
  R: `feed.rs`, `pieces.rs`). Only a piece file in the root-owned shell.d folders may ask (R:
  `pieces.rs`, `trusted`), never a client's request, as for the feed itself. A line a key:
  `{"key":"volumeUp","repeat":false}`. A held key repeats at the seat's rate, written by the
  compositor, since no client repeats a key it never got. Caps Lock's state goes the same way,
  `{"capsLock":true}`, at each change.
- Caps Lock is a state and fits the feed as it is: the latest wins, and a state the piece already
  has is not sent again (R: `feed.rs`). A key is an event: two presses are two steps of volume. So
  key lines are queued in order, not replaced, and bounded (past a few dozen not yet read, the
  oldest go, with one log line), sent at once rather than at the feed's 16 ms spacing.
- This is a new thing a client learns from the compositor: both outside readers read the change
  before it merges (the coordinator starts them, from the diff and a prompt that names nothing of
  ours).
- The menu bar applies the change (sets the volume through WirePlumber, the brightness through
  logind) and shows the pill from the value it then reads back, so a change made elsewhere shows
  the same way.

### 3. Drawing below the bar

The center draws to 8 + 90 points under the bar's 28 (the panel; the pill is 44), and its shapes
grow out of the bar's own black and the item's box, in one motion. Proposed: **the menu bar's
surface is made taller, its reserved space staying 28**, rather than a second surface or a popup:
the motion crosses the bar's edge, which two surfaces would have to keep in step frame by frame.

What kit needs for it, both in `ShellSurface` (`kit/docs/shell-surfaces.md`):

- **The reserved space apart from the thickness** (a `reservedThickness`, or the like): the
  layer surface's exclusive zone is independent of its size (S: wlr-layer-shell), and the backend
  already sends a zone of its own (R: `crates/backend-rune/src/shell.rs`, `zone`).
- **`pointer="regions"`**: only elements marked as taking the pointer (the bar, the item, the
  panel) take it; elsewhere presses and hover reach the windows under. The pill takes no pointer;
  the keyboard stays `never`. The renderer at our pin has click-through for a whole surface and
  nothing by region (the kit coordinator read it at the pin). So this is ours to build: the backend
  sets the layer surface's input region (`wl_surface.set_input_region`, core protocol) from the
  marked elements, at each change of their boxes. It needs the renderer's accessor to its Wayland
  surface, which the blur (T530) and overlay surfaces (T535) agents are preparing for the next
  pin: step 1 depends on that pin.
- **The bar's own 28 points declared opaque** (`wl_surface.set_opaque_region`), so that nothing
  under them is drawn.

The cost: a transparent surface the screen's width and about 130 points tall above the windows,
its empty part never drawn. It is the first form, always there, on the condition of step 1's
measure; if it costs, the surface grows only while something is out under the bar. Blur behind
windows (T530) must not treat its empty part as a material region; its agent is told. T535's
popups are not needed: a piece's popup (its P5) is not started, and neither the pill nor the panel
waits for it.

### 4. The order to build it, smallest first

1. **Caps Lock.** First the compositor's side, which needs no pin: the keys kept, the `capsLock`
   line, `keys = system`. Then, on the renderer's next pin (the surface's accessor): the taller
   surface with its input and opaque regions, and the pill in the running bar. The owner presses
   Caps Lock on the real desktop and sees the settled pill; a click under the empty part of the
   surface reaches the window. Measured before it lands: the compositor's frame time with the
   taller transparent surface against today's bar, on the CPU painter and on the GPU, with a
   window moving under it.
   - Then the brick of section 1: an app's own Rust built, shipped and loaded (its own task).
2. **Volume.** The compositor keeps the volume keys and repeats them; the bar sets and reads the
   volume, mute, microphone and output device through WirePlumber. The owner presses the keys,
   holds one, plugs headphones in.
3. **Now playing.** MPRIS: the item, its panel and controls, exclusive with the pill. The owner
   plays something in a player that speaks MPRIS.
4. **The spectrum.** The monitor's capture, 26 bands; the visualizer follows the sound.
5. **Brightness and the keyboard light.** Checked on a laptop only: the test machines have neither.

## Open

- **Several players, and artwork from a web address** (an MPRIS `artUrl` may be `file://` or a
  web address): the kit coordinator's to rule at step 3, and the owner's only if a choice shows.
- **The notch.** Where the center goes on a screen with a notch waits for the Mac coordinator's
  reading of the compositor's display properties (T537).

## What is asked of the base system

None of it is a new service; the kit coordinator files each when its step starts. At step 2: that
the element building `rouge-system` links libwireplumber and libpipewire (in freedesktop-sdk). At
step 4: the policy, written in the base's spec, that the default sink's monitor may be captured by
the shell and not by a sandboxed app. At step 5, through the Mac coordinator: a check of
`SetBrightness` and of UPower's keyboard light on a laptop, and of the whole path on aarch64 (OS:
tried on neither).
