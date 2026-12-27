---
id: T2134
title: Mac weekly performance review — Apple variant CI/build and M1 rev6 product bottlenecks
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-27
updated: 2026-12-27T16:43Z
---

## Goal

Measure where time, CPU, memory, and power go in both the Apple Silicon build/CI pipeline (variant=apple GitHub Actions runs on rev6/main, BuildStream element rebuild triggers, cache reuse, image and ESP bundle sizes) and the bare-metal M1 product (7.4.0-rouge-apple rev6 boot-to-session critical chain, fwextract, rouge-machine-area, audio-dsp, rouge-power, biometrics, idle power, and memory). Produce a ranked list of concrete, measured cuts and promote the ones worth doing into follow-up tasks.

## Done when

- [ ] Measure Apple variant build/CI step times, cache hit/miss triggers, image/ESP-bundle sizes, and unnecessary rebuilds
- [ ] Measure bare-metal M1 (rev6) product startup, memory, service overhead, and idle-power bottlenecks
- [ ] Log ranked list of cuts with measurements and open follow-up tasks for high-value wins

## Log

- 2026-12-27T16:43Z started
