---
id: T600
title: Apple Silicon speaker protection Stage C1b, v2 lease, and Phase 2 tuning extraction (Rouge-native)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T06:40Z
---

## Goal

Build out Rouge's own speaker protection and acoustic DSP stack on Apple Silicon, privileging our own rouge-audio-dsp service (T316) and fwextract rather than adopting speakerguardd verbatim.

Stage C1b (unblocked once T595 lands in the kernel): ship declarative Apple speaker profiles under hardware/apple/audio/profiles/ and verify real-hardware lease, revoke, owner-gone=locked, and seat-user refusal on M1.

Phase 2 (taking inspiration from speakerguardd): add support in rouge-audio-dsp for the newer Speaker Protection v2 lease interface (required on spk_v2_only chassis such as M5), extend per-machine extraction to pull speaker tuning parameters alongside firmware, and drive our own hardware-agnostic PipeWire DSP and protection pipeline (D192).

## Done when

- [ ] Stage C1b Apple speaker profiles landed and verified on bare-metal M1 with T595 UID boundary active (seat-user unlock refused, SIGKILL clamps immediately)
- [ ] rouge-audio-dsp supports both legacy v1 and newer v2 kernel speaker protection lease interfaces
- [ ] Per-machine speaker tuning extraction and Rouge-native PipeWire DSP protection pipeline verified on bare-metal M1 without clipping or thermal fault

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T06:40Z started
