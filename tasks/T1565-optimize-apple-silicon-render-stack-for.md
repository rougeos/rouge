---
id: T1565
title: Optimize Apple Silicon render stack for consistent 120 Hz with headroom (including 5K)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-25
updated: 2026-12-25T22:38Z
---

## Goal

Optimize every Apple Silicon layer of the render stack so M1 (and M5) sustains 120 Hz with headroom, even with a 5K external display attached.

Owner direction (2026-12-25):
'Let's make sure we have an agent working on optimizing every layer of the render stack. Our goal is consistent 120hz, with headroom, even on something like M1, even with a 5k display attached. We're not aiming for macOS level performance, we're aiming to smoke it out the water.'

Audit and optimize all Apple Silicon hardware/kernel/Mesa layers beneath the compositor (coordinated with kit-coordinator's compositor/blur/framework work):
- aurora DRM GPU driver: pstate/DVFS ramp, idle_off_delay_ms, submission/syncobj/IRQ completion latency, workqueue scheduling, memory/UAT overhead
- apple-drm DCP scanout: compressed Apple GPU modifiers (tiled+compressed vs linear/uncompressed), hardware overlay / direct scanout capability, atomic commit / vblank deadline latency, dual-output eDP + 5K (5120x2880) memory bandwidth
- Mesa (asahi GLES + Honeykrisp Vulkan): modifier negotiation, GLES 3.1 compute / timer queries, build flags, upstream asahi/Honeykrisp performance deltas
- Kernel scheduling & IRQs: GPU/DCP/input IRQ affinity, preempt/uclamp behavior under sustained 120 Hz + 5K load

## Done when

- [ ] Complete full-stack audit of aurora GPU, apple-drm DCP, compressed modifiers, Mesa, and IRQ/DVFS paths with a ranked, measurement-backed cut list
- [ ] Profile bare-metal M1 (agx_stats pstate/busy_ns, per-process DRM fdinfo, modifier readback, GLES timer queries) and quantify every millisecond of frame and uncached-blur cost
- [ ] Land high-leverage Apple Silicon render-stack optimizations and verify sustained 120 Hz frame-time budget (<8.33 ms with headroom) including uncached real-time blur on M1 (and 5K external display when connected)
