---
id: T2897
title: Apple Silicon: hide disconnected DisplayPort audio outputs via UCM2 jack detection
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-31
updated: 2027-01-01T08:12Z
---

## Goal

External DisplayPort audio cards on Apple Silicon currently fall back to generic stereo-fallback in PipeWire and appear in the quick menu as always-available 'Built-in Audio' outputs even when no external monitor is connected.

Owner, 2026-12-30 (M1 Air on Image 34):

Also, I see 3 audio output devices. I suspect these are the 3.5 jack and the optical out? We should be able to hide devices that are not currently connected from the quick menu, even if they technically exist, and show them greyed out in the settings or something.

Add a UCM2 profile under os/files/variants/apple/ucm2/ for Apple Silicon DisplayPort audio cards that binds their output to the card's ALSA jack control so PipeWire reports accurate plugged/unplugged availability (hidden when no external display with audio is connected, and shown with a proper DisplayPort/external-display label when plugged in). Coordinate with kit-coordinator and apps-coordinator on showing disconnected outputs greyed out in Settings.

## Done when

- [x] Add UCM2 profile for Apple Silicon DisplayPort audio cards with ALSA jack-detect under os/files/variants/apple/ucm2/ and wire it in os/elements/variants/apple/.
- [ ] Verify on M1 Air that disconnected DisplayPort audio outputs disappear from the quick menu (only Built-in Speakers shown when nothing is plugged in) and appear automatically when an external DisplayPort audio monitor is connected.

## Log

- 2026-12-31T07:50Z started
- 2026-12-31T07:51Z Pushed tiny Apple-variant-only branch mac/t2897-apple-dcp-ucm2 (9177907054, based on base/joint-35 0e4921ba8f) for Image 36:
  - Added bydriver fallback in os/files/variants/apple/ucm2/ucm.conf and minimal Syntax 6 UCM2 profile Apple/AppleDCP/{AppleDCP.conf,HiFi.conf} linked from conf.d/apple_dcp/apple_dcp.conf binding SectionDevice.'HDMI' to the card's ALSA 'HDMI/DP Jack' control, plus allowed-paths entries.
  - Verified 25/25 test_variant_check.py and verified live via libasound against both DisplayPort audio cards and the 3.5 mm jack card on M1 Air.
  - Handed to os-coordinator for Image 36; live quick menu + Settings before/after external display check queued once Image 36 installs.
- 2026-12-31T07:51Z checked: Add UCM2 profile for Apple Silicon DisplayPort audio cards with ALSA jack-detect under os/files/variants/apple/ucm2/ and wire it in os/elements/variants/apple/.
- 2026-12-31T07:52Z Accepted by os-coordinator (#20695) for Image 36 (9177907054) after verifying drivers/gpu/drm/apple/audio.c and av.c report HDMI/DP Jack via snd_jack_report(SND_JACK_AVOUT) on both hotplug and display-present-at-boot. Branch mac/t2897-apple-dcp-ucm2 frozen; keeping T2897 open for live external-display verification on Image 36.
- 2026-12-31T08:13Z Note from kit-coordinator (#20708, T2898 in Desktop 85 / Image 36): when verifying with a real external DisplayPort monitor on Image 36, also check whether PipeWire keeps the same device ID across plug/unplug (route availability change) vs recreating the device with a new number.
- 2027-01-01T08:12Z Live read-only check on M1 Air Image 36 (1.20261231.10714) after sign-in:
  - wpctl status shows ONLY '68. Built-in Speakers [vol: 0.75]' in Sinks while unplugged.
  - Both disconnected AppleDCP DisplayPort outputs and the unplugged 3.5 mm jack are cleanly hidden.
  - Keeping T2897 open for external DisplayPort monitor plug/unplug verification (including kit-coordinator #20708 device-ID check).
