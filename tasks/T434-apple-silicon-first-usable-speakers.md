---
id: T434
title: Apple Silicon first usable speakers: continuous-safe kernel ceiling
status: done
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-22T13:43Z
parent: T324
---

## Goal

Ship first usable internal speakers on Apple Silicon Macs without waiting for the full active IV-sense protection daemon (T316).

After two outside reviews of the generic speaker-protection service (T316), both coordinators agree that carrying a generic OS service, fixed UID, and privileged boot oneshot just to unlock a kernel cap and hold a static continuous-safe ceiling adds unnecessary complexity on the generic image.

Requires owner approval before changing the upstream kernel driver's muted-by-default speaker safety floor on our fork (rougeos/linux-apple), followed by a bare-metal soak check per model, a D300 decision record, and a WirePlumber drop-in in variants/apple/.

## Choice

Can we enable a fixed, opt-in continuous-safe speaker volume ceiling in our Apple Silicon kernel fork (rougeos/linux-apple) for first usable speakers instead of keeping speakers muted until the full active IV-sense protection daemon (T316) is built?

What changes:
- Upstream macaudio keeps speakers muted (raw level 1) unless a userspace protection daemon holds a watchdog lease.
- With this change, speakers play up to a fixed hardware volume ceiling enforced by the kernel driver itself, with no userspace daemon watching them.

Why it is safe:
- The ceiling is chosen at a continuous-safe level with at least 3 dB of safety margin below both continuous thermal limits and worst-case resonant cone excursion limits, for any signal including continuous full-scale sine waves.

Which models:
- Strictly opt-in per model, starting only with M1 13-inch MacBook Air (J313).
- Every other Mac model keeps the upstream muted fallback by default in the driver code until its ceiling is derived and checked on that hardware.

How each model is checked on hardware before pushing:
- A continuous full-scale playback soak at the ceiling on bare-metal hardware confirming amplifier temperature (hwmon) stabilizes safely with no distortion or overheating.

Worst case if a ceiling is wrong:
- Without active IV-sense protection watching the amplifiers, a ceiling set too high can overheat or over-excursion and permanently damage the laptop's internal speakers.

Active IV-sense protection (T316) stays parked for the later stage that raises volume above the continuous-safe ceiling toward full peak headroom.

1. Approve opt-in continuous-safe kernel ceiling per verified model (starting with M1 J313 after bare-metal soak; defer T316 service until full headroom)
2. Keep speakers muted in the kernel and build a slim lease-and-ceiling userspace service (T316) now

Lean: 1

## Answer

- 2026-12-22T13:35Z wrote: Yes let's keep muted. We've already started building the rouge dsp, why do we have to wait?

## Done when

- [ ] Owner answers whether to use an opt-in continuous-safe kernel volume ceiling per verified model or keep the kernel muted and build a slim userspace lease service
- [ ] If approved: bare-metal soak on M1 13-inch MacBook Air (J313) confirms stable amplifier temperature and clean output at the continuous-safe ceiling
- [ ] Decision record D300 written and OS coordinator pre-push reading passed before pushing the kernel commit or WirePlumber drop-in

## Log

- 2026-12-22T04:54Z asked: Can we enable a fixed, opt-in continuous-safe speaker volume ceiling in our Apple Silicon kernel fork (rougeos/linux-apple) for first usable speakers instead of keeping speakers muted until the full active IV-sense protection daemon (T316) is built? What changes: - Upstream macaudio keeps speakers muted (raw level 1) unless a userspace protection daemon holds a watchdog lease. - With this change, speakers play up to a fixed hardware volume ceiling enforced by the kernel driver itself, with no userspace daemon watching them. Why it is safe: - The ceiling is chosen at a continuous-safe level with at least 3 dB of safety margin below both continuous thermal limits and worst-case resonant cone excursion limits, for any signal including continuous full-scale sine waves. Which models: - Strictly opt-in per model, starting only with M1 13-inch MacBook Air (J313). - Every other Mac model keeps the upstream muted fallback by default in the driver code until its ceiling is derived and checked on that hardware. How each model is checked on hardware before pushing: - A continuous full-scale playback soak at the ceiling on bare-metal hardware confirming amplifier temperature (hwmon) stabilizes safely with no distortion or overheating. Worst case if a ceiling is wrong: - Without active IV-sense protection watching the amplifiers, a ceiling set too high can overheat or over-excursion and permanently damage the laptop's internal speakers. Active IV-sense protection (T316) stays parked for the later stage that raises volume above the continuous-safe ceiling toward full peak headroom. (1: Approve opt-in continuous-safe kernel ceiling per verified model (starting with M1 J313 after bare-metal soak; defer T316 service until full headroom); 2: Keep speakers muted in the kernel and build a slim lease-and-ceiling userspace service (T316) now)
- 2026-12-22T13:35Z answered: Yes let's keep muted. We've already started building the rouge dsp, why do we have to wait?
- 2026-12-22T13:43Z Owner answered (2026-12-22): 'Yes let's keep muted. We've already started building the rouge dsp, why do we have to wait?'
  - Decision: skip the kernel continuous-safe speaker ceiling completely; keep internal speakers safely muted until rouge-audio-dsp (T316 / base/audio-dsp) lands.
- 2026-12-22T13:43Z done
