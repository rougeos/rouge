---
id: T2922
title: Sound: USB speakers are completely silent below 25% volume
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T07:00Z
---

## Goal

USB speakers plugged into the M1 Air (Image 34) sound 100% muted below ~25% volume, whereas on macOS the same USB speakers remain audible and smooth below 25%.

Owner, 2026-12-31 (M1 Air on Image 34):

To debug on the M1 Air right now: I plugged in some USB speakers. They work, and volume control works, but anything under 25% volume sounds 100% muted. On mac the same speakers don't have the same problem.

Inspect the live USB audio sink on the M1 Air (with mac-coordinator: wpctl inspect, pw-dump channelVolumes/softVolumes, ALSA mixer TLV/dB range) and check how Rouge's volume slider / desktop/system maps slider percentage to PipeWire/ALSA volume (checking for double cubic scaling, steep ALSA hardware dB curve, or hardware mixer mute cutoff) compared to macOS CoreAudio's volume taper.

## Choice

While your USB speakers are plugged in: is 40% on Rouge about as loud as 25% on your Mac?

Why they go silent: Rouge turns speakers down much faster than macOS does at the low end of the slider. At 25% Rouge plays about as loud as your Mac does at 4%, which is why you hear nothing. Nothing is broken in the speakers.

The repair makes the slider act as on the Mac for speakers like these. By our numbers, 25% will then sound like 40% does today. Playing some music at 40% now tells us if that is right.

The laptop's own speakers do not change.

1. About the same. That is the loudness we build.
2. Still too quiet. We make the low end louder.
3. Too loud. We make it a little quieter.

Lean: 1

## Answer

- 2026-12-31T10:12Z wrote: Told through the lead coordinator, not pressed by the owner: match the volume curve of macOS on all outputs.

## Done when

- [ ] Capture live PipeWire node properties, channelVolumes, and ALSA hardware mixer TLV/dB range of the USB speakers at 10%, 20%, 25%, 50%, and 100% volume on the M1 Air.
- [ ] Identify the exact cause of silence below 25% (e.g. double cubic scaling, ALSA hardware mixer dB range, or PipeWire soft-volume/channel-volume mapping) and fix cleanly across desktop/system and/or OS WirePlumber config.
- [ ] Verify smooth audibility down to low percentages (e.g. 5-10%) on USB speakers without regressing built-in speakers, with automated checks on both architectures.

## Log

- 2026-12-31T10:03Z started
- 2026-12-31T10:03Z What the code does: the slider asks the sound server for 25%, once, on the usual cubic scale. That is 36 dB below full; 20% is 42 dB below and 10% is 60 dB below. There is no second curve on top.
  - So either the speakers' own volume control goes silent in its lower part, or it reports a range that is not true, or the usual curve is too low for these speakers.
  - The Mac coordinator is asked for the live readings, without changing anything. Trying other levels needs the owner's yes, since they are listening.
- 2026-12-31T10:06Z Cause found, from the live readings (nothing was changed on the laptop).
  - The speakers' own volume control reaches from 0 down to 45 dB below full, and it does all the work. It is set exactly as we ask, and it is not muted.
  - Our slider at 25% asks for 36 dB below full, at 18% the control is at its lowest. macOS, by the sample code that Apple published, spreads the slider over the range that the speakers report: 25% is about 22 dB below full, 10% about 31. So our 25% is about the 4% of macOS.
  - Not known: whether the speakers go fully silent at 36 dB below, or are only too quiet to hear. The repair is the same.
  - The repair: a gentler curve for outputs that report such a short range. The computer's own speakers keep theirs.
- 2026-12-31T10:06Z asked: While your USB speakers are plugged in: is 40% on Rouge about as loud as 25% on your Mac? Why they go silent: Rouge turns speakers down much faster than macOS does at the low end of the slider. At 25% Rouge plays about as loud as your Mac does at 4%, which is why you hear nothing. Nothing is broken in the speakers. The repair makes the slider act as on the Mac for speakers like these. By our numbers, 25% will then sound like 40% does today. Playing some music at 40% now tells us if that is right. The laptop's own speakers do not change. (1: About the same. That is the loudness we build.; 2: Still too quiet. We make the low end louder.; 3: Too loud. We make it a little quieter.)
- 2026-12-31T10:11Z Owner decided (2026-12-31): match macOS CoreAudio's volume taper (CAVolumeCurve) everywhere across all audio outputs (internal speakers, headphones, USB, Bluetooth), not just short-range USB devices. Measure macOS's exact scalar-to-dB curve on the macOS test machine and apply consistently in desktop/system.
- 2026-12-31T10:12Z Owner, 2026-12-31, told through the lead coordinator: match the volume curve of macOS everywhere, on all outputs (the laptop's own speakers, headphones, USB, Bluetooth), not only on USB speakers. First macOS itself is asked what loudness it gives at each position; then all our volume controls take that curve.
- 2026-12-31T10:12Z answered: Told through the lead coordinator, not pressed by the owner: match the volume curve of macOS on all outputs.
- 2026-12-31T10:12Z The owner decided (2026-12-31): every output gets macOS's volume curve, not only the USB speakers with a short range.
  - First step: read from macOS itself what each position of its slider means in decibels, only reading, on the test machine and, if that has only a virtual output, on the owner's Mac.
- 2026-12-31T10:13Z macOS measured, only by reading. For its own speakers it spreads the slider over 63.5 dB, exactly by the curve that Apple published; for a USB output with a short range it is a straight line. No headphones or Bluetooth were connected, so these are not measured.
  - What is built: the same rule on every output, over the range that it reports, and 63.5 dB where there is none.
  - One difference on purpose: an output that reports a wider range is held to 63.5 dB, or its low end would be silent again.
  - The USB speakers at 25% go from 36 to 22.5 dB below full. The laptop's own speakers hardly change above 25% and are louder below it. 100% stays as it is everywhere.
- 2026-12-31T10:16Z Built and pushed (commit 0e4b6f8f22): macOS's curve on every output, over the range of the output's own control where it can be read, else 63.5 dB (what the Mac's speakers report). Position 0 stays silent.
  - Now: the checks on hosted runners, both processors.
- 2026-12-31T10:57Z Checks so far: the compositor's run is green on both processors; the helper's tests and the real sound server pass.
  - The framework run found old test figures (positions and the tool's figures); they are corrected and the run is repeated.
- 2026-12-31T11:37Z Every arm64 check of the framework passed, the bar's and the sound menu's included. x86_64 is running.
- 2026-12-31T12:16Z All checks are green on both processors at 86090a0ba9: the framework's run (the bar's slider and keys included), the compositor's run, the helper's tests and the real sound server.
  - Not tried on any real device yet: headphones, Bluetooth, HDMI, and the USB speakers themselves.
- 2026-12-31T12:17Z Read and joined into the desktop's 86th build. Every output now follows macOS's curve over its own range; Bluetooth headsets keep their own steps. Green on both processors.
  - How the card is asked for its range was compared with the kernel's own header: it matches.
  - Nothing gets louder by itself. After the update the same loudness shows at another position: 50% on the laptop's speakers becomes 51%, on the USB speakers 36%.
  - Left: the USB speakers plugged into a computer with this build. 25% must be 22.5 dB below full.
- 2026-12-31T12:17Z assigned: kit-coordinator
- 2026-12-31T13:20Z One check still expected the old figure: the swipe over the volume's row in the sound menu. The sound itself is as decided. Found by T2940's agent, repaired in build 86 (32e603a7f1). The early kit run of 86 was made before the curve was in, so the curve's checks are proven only by 86's next whole run.
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: USB speakers on real hardware at 25%.
- 2027-01-01T07:00Z The test PC has no USB speakers, only its screen's and its line output, so the last check has to be made on the M1 Air with the owner's speakers, with an image that has this curve (37 or later).
