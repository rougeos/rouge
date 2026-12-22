# The bar's center as a real shell piece (T555)

**Status: a proposal for the kit coordinator, 2026-12-22; nothing of it is built.** The design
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
the rest needs native code: a small Rust module of the menu bar's own (D-Bus through a pure-Rust
client; libwireplumber and libpipewire, both in freedesktop-sdk, a build dependency the image's
element then has, to be told to its agent (OS)), behind controller hooks (`useVolume`,
`useBrightness`, `useNowPlaying`, `useSpectrum`) that the prototype's fakes already stand for.

### 2. The keys

Today our compositor forwards every key to the focused client but Ctrl+Alt+F1 to F12 (R:
`desktop/compositor/src/state.rs`, `key_input`); nothing in the base handles volume or brightness
keys (OS). Proposed:

- The compositor keeps the keys `XF86AudioRaiseVolume`, `LowerVolume`, `Mute`, `MicMute`,
  `XF86MonBrightnessUp`, `Down`, `XF86KbdBrightnessUp`, `Down`, and the media keys `XF86AudioPlay`,
  `Next`, `Prev`, as it keeps the VT keys: no client sees them.
- It writes each to the feed of the piece whose file asks (`keys = system`, beside `feed = yes`;
  R: `feed.rs`, `pieces.rs`): `{"key":"volumeUp","repeat":false}`. A held key repeats at the
  seat's rate, written by the compositor, since no client repeats a key it never got. Caps Lock's
  state goes the same way, `{"capsLock":true}`, at each change.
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
  panel) take it; elsewhere presses and hover reach the windows under. The renderer offers this
  (R: its overlay input `Regions`, in a copy of its source whose revision I did not match to our
  pin: to check first); kit maps it and marks the elements. The
  pill takes no pointer. The keyboard stays `never`.

The cost: a transparent 1440 by about 130 point surface above the windows, its empty part never
drawn. T535 (anchored overlays as popups) is not needed: it confirmed that a piece's popup
(its P5) is not started and that the pill or the panel need not wait for it.

### 4. The order to build it, smallest first

1. **Caps Lock.** The taller surface with regions; the compositor's `capsLock` line; the pill in
   the running bar. The owner presses Caps Lock on the real desktop and sees the settled pill; a
   click under the empty part of the surface reaches the window.
2. **Volume.** The compositor keeps the volume keys and repeats them; the bar sets and reads the
   volume, mute, microphone and output device through WirePlumber. The owner presses the keys,
   holds one, plugs headphones in.
3. **Now playing.** MPRIS: the item, its panel and controls, exclusive with the pill. The owner
   plays something in a player that speaks MPRIS.
4. **The spectrum.** The monitor's capture, 26 bands; the visualizer follows the sound.
5. **Brightness and the keyboard light.** Checked on a laptop only: the test machines have neither.

## Open

- **Who applies a key when the menu bar is away** (restarting, or not running): lost for that
  moment (proposed), or a small service of the session's own that owns the levels and that the
  bar only shows. The second would also serve a settings app.
- **The notch.** Where the center goes on a screen with a notch needs the notch's width from the
  compositor's display properties (T537); not read yet.
- **Artwork.** An MPRIS `artUrl` may be `file://` or a web address; whether the shell fetches a
  web address at all.
- **Several players.** Which one the indicator follows when two play.

## What would be asked of the base system (for the kit coordinator to file)

None of it is a new service. (1) A check of `SetBrightness` and of UPower's keyboard light on a
laptop, and of the whole path on aarch64 (OS: tried on neither). (2) That the shell's element may
link libwireplumber and libpipewire at build time (in freedesktop-sdk). (3) The policy, written in
the base's spec: the default sink's monitor may be captured by the shell, not by a sandboxed app.
