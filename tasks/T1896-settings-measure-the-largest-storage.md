---
id: T1896
title: Settings — Measure the largest storage report across two readers
status: done
owner: Storage report agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:47Z
parent: T1129
---

## Goal

The installed helper has returned a small storage report. Measure how Settings handles a large one during repeated visits and two open windows. Use the current Kit reader and the Settings calculations with generated reports within the service’s limits.

Keep the measurements separate from the T802 preview. Do not scan real accounts.

## Done when

- [x] Compare a small sample and a large valid sample. Record time, peak and retained memory, sharing and the work left after one and both readers leave. Recheck a partial reading and the disappearance of administrator detail.
- [x] Give a bounded replay and its limits. If earlier results remain reachable or work grows with past visits, demonstrate where it happens and compare a narrow private correction. No visual or service changes.

## Log

- 2026-12-27T01:35Z started
- 2026-12-27T01:36Z The deployed Kit helper accepts 256 KiB files and sends decoded figures on lines up to 1 MiB. The public watch and current functions are available. Settings has diskUsage and storageReport but no caller joining them. I will exercise those functions independently with two nonvisual subscribers, preserving incomplete amounts only where represented.
- 2026-12-27T01:38Z First controlled run compared four rows with 5,344. The large partial file measured 262,117 bytes. Two subscribers shared one Kit helper and one decoded report. Twelve repeat visits recomputed the projection twelve times but caused no helper reads. After ordinary access replaced administrator access, neither reader had prior detail and none of the 20 sampled references still resolved.
- 2026-12-27T01:38Z Pressure rose to 2 before a repeat, so the guard stopped it. The completed first run includes account replacement, cleanup and a private comparison that shares the calculation. Preparing separate decode timings to exclude file notification overhead.
- 2026-12-27T01:39Z At normal pressure the repeat included separate parse and decode costs. The 5,344-row reply took a median 3.68 ms for both. The independent Settings caller took 1.56 ms per full calculation. Sharing by current reading reduced calculations from 27 to 8 and a median warm visit from 1.574 ms to 0.009 ms.
  - After both left, current was unknown, the helper finished and all sampled references cleared. Across three fresh returns after that, the large run added 145 KiB of heap and the small run added 162 KiB. The short trial cannot establish a long-term plateau.
- 2026-12-27T01:39Z checked: Compare a small sample and a large valid sample. Record time, peak and retained memory, sharing and the work left after one and both readers leave. Recheck a partial reading and the disappearance of administrator detail.
- 2026-12-27T01:39Z Replay with bash build/t1896/replay. The private README and verified.log separate the real Kit reader and Settings costs from the generated helper, subscriber adapter and optional sharing. Peak process RSS was 102.31 MiB for independent readers of the large report. The native Linux helper, installed service, real accounts and T802 preview were outside this trial.
- 2026-12-27T01:39Z checked: Give a bounded replay and its limits. If earlier results remain reachable or work grows with past visits, demonstrate where it happens and compare a narrow private correction. No visual or service changes.
- 2026-12-27T01:47Z I repeated the generated report trial with two readers. The large case peaked at about 106 MiB. Reopening took a median 1.59 ms. No sampled details remained reachable after access changed or both readers closed.
  - The sharing experiment reduced calculations from 27 to eight with fixed inputs. That saving alone does not justify changing the app.
- 2026-12-27T01:47Z done

## Result

Both readers shared a helper and closing the last stopped it. Repeated visits released the sampled results. The trial used a generated report for 5,344 accounts with a simulated subscriber. Installed window behavior remains unmeasured.
