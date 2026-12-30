---
id: T2766
title: Built-in Speakers: dynamic WirePlumber attachment for RougeSpkLoop on sign-in and seat switch
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-30
updated: 2026-12-30T07:34Z
---

## Goal

Move Built-in Speakers (rouge_apple_speakers on RougeSpkLoop,0) from static pipewire.conf.d/50-rouge-apple.conf into an isolated WirePlumber component so Built-in Speakers always attaches cleanly after sign-in and seat switches once seat0 uaccess arrives, without risking headphone jack attachment or relaxing any PCM permissions.

## Done when

- [ ] Isolated WirePlumber component dynamically attaches rouge_apple_speakers on RougeSpkLoop playback (same node.name, description, priorities, format, latency.internal.rate) on sign-in and seat switches without affecting macaudio headphone jack attachment
- [ ] Static pipewire.conf.d/50-rouge-apple.conf removed cleanly with config.bst, allowed-paths, variant-check, and check-sources passing
- [ ] Verified live on the M1 laptop across fresh sign-in and seat switch (and sign-in screen voice session once image 31 lands)

## Log

- 2026-12-30T07:34Z started
