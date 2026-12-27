---
id: T1565
title: Optimize Apple Silicon render stack for consistent 120 Hz with headroom (including 5K)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-25
updated: 2026-12-27T10:39Z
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

- [x] Complete full-stack audit of aurora GPU, apple-drm DCP, compressed modifiers, Mesa, and IRQ/DVFS paths with a ranked, measurement-backed cut list
- [x] Profile bare-metal M1 (agx_stats pstate/busy_ns, per-process DRM fdinfo, modifier readback, GLES timer queries) and quantify every millisecond of frame and uncached-blur cost
- [ ] Land high-leverage Apple Silicon render-stack optimizations and verify sustained 120 Hz frame-time budget (<8.33 ms with headroom) including uncached real-time blur on M1 (and 5K external display when connected)

## Log

- 2026-12-25T22:47Z checked: Complete full-stack audit of aurora GPU, apple-drm DCP, compressed modifiers, Mesa, and IRQ/DVFS paths with a ranked, measurement-backed cut list
- 2026-12-25T22:47Z Completed full-stack code audit of the Apple Silicon render stack (aurora GPU, apple-drm DCP, Mesa build configuration, kernel preemption/HZ/IRQ/DVFS paths, and compositor GLES/DRM modifier interface):
  - Ranked kernel/driver opportunities identified for live M1 measurement and A/B testing: inter-frame GPU idle power-gating delay, scanout modifier negotiation (compressed tiled vs linear), kernel preemption mode and timer tick resolution, GPU DVFS ramp and dma_fence_set_deadline handling, IRQ core affinity, and app-side uclamp.
  - Handed DRM plane, scanout modifier, and compositor GLES hot-path findings to kit-coordinator via direct message for joint T1566/T1563/T1567 planning.
  - Staged untracked M1 profiling script under build/t1565/ to capture live baseline and zero-rebuild boot-argument A/B readings on the next bare-metal M1 boot.
- 2026-12-26T07:44Z Completed live bare-metal M1 render-stack and scheduler profiling on main 5a715184c (all raw figures delivered to kit-coordinator and os-coordinator via direct message and kept under untracked build/):
  - Confirmed compositor and app frame pipelines run on Apple M1 GPU hardware with zero periodic GL library stall and zero TBDR regression on clear-instead.
  - Confirmed active desktop scanout falls back to uncompressed linear layout because apple-drm and stock Mesa 26.2.8 do not currently intersect on a tiled compressed scanout modifier.
  - Confirmed GPU inter-frame power-gating and lowest-clock floor are the dominant paced-120 Hz bottleneck (awake GPU already clears the 120 Hz budget including 5K uncached blur); runtime debug_flags does not override boot-time firmware delay, so fixing this requires a clean aurora kernel change (coordinated with os-coordinator).
  - Confirmed foreground thread uclamp eliminates paced CPU clock slowdown on both P- and E-cores, and preempt=full improves wakeup latency under load with zero measurable idle power cost.
- 2026-12-26T07:44Z checked: Profile bare-metal M1 (agx_stats pstate/busy_ns, per-process DRM fdinfo, modifier readback, GLES timer queries) and quantify every millisecond of frame and uncached-blur cost
- 2026-12-26T12:37Z Verified the aurora OpGuard display-deadline hold prototype on bare-metal M1 and dropped it: holding OpGuard alone does not prevent G13 firmware power-gating or improve GPU frame time.
  - Kept the apple-drm deadline-delivery fix (apple_crtc_next_vblank_start) as a clean standalone commit queued for the next kernel batch after independent and OS review.
  - Next on pristine main: measure whether G13 GPU DVFS ramps up automatically under 120 Hz-paced blur load (first-half-second late frames, steady-state frame time, and power/thermals) before considering any clock policy change.
- 2026-12-26T14:17Z M1 laptop GPU DT confirmation round complete on pristine signed 7.4.0-rouge-apple; os-coordinator approved the t8103 laptop DT update.
  - Created signed single-commit branch rouge-apple-7.4-rev5 (21e3071a55) and signed tag rouge-apple-7.4.0-rev5 on rougeos/linux-apple after independent D195/DTS review and os-coordinator pre-push read.
  - Staged local unpushed pin branch mac/kernel-rev5 (7be15d1c9) for os/elements/variants/apple/kernel.bst, waiting for main's T217 kernel build to save.
- 2026-12-26T15:02Z Pushed mac/kernel-rev5 (bc67acef7, strictly os/elements/variants/apple/kernel.bst -> rouge-apple-7.4.0-rev5) after main's T217 kernel build saved, and dispatched base.yml variant=apple variant-only=true (run 51965105363).
- 2026-12-26T16:23Z mac/kernel-rev5 (bc67acef7, rouge-apple-7.4.0-rev5) passed variant=apple CI run 51965105363 green (1h20m57s: lint, variant-check, throwaway-key seal, variant kernel cache saved); handed to os-coordinator for merge onto main.
- 2026-12-26T16:34Z mac/kernel-rev5 (rouge-apple-7.4.0-rev5, M1 laptop GPU DT perf-base-pstate=3 + idle-off-delay-ms=16) merged onto main at a03ecab85 (run 51965105363 green). Cleaned up mac/kernel-rev5 branch and worktree.
- 2026-12-26T17:51Z Verified rouge-apple-7.4.0-rev5 live on pristine main (628089d7e, run 51976227644) on bare-metal M1 laptop:
  - Booted cleanly with composefs verity, integrity lockdown, zero failed units, and zero DRM/GPU/IOMMU warnings.
  - Confirmed the shipped device tree properties are active from the image and sustained both internal-resolution and 5K 120 Hz paced uncached blur within the 120 Hz budget with zero missed frames and unchanged idle power (raw readings kept in untracked build/t1565/).
- 2026-12-27T10:39Z The Linux 7.4 uclamp_min + schedutil v2 fix (4bfad53855) landed on main in f7dd48d36 (rouge-apple-7.4.0-rev6, CI run 52084418528 green) with its upstream-tracking row in os/docs/upstream.md.
