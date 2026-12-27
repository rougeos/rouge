---
id: T2006
title: Setup and Settings — Distinguish an early refusal from a replaced connection attempt
status: done
owner: Setup reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:24Z
parent: T1971
---

## Goal

OS T898 distinguishes an early refusal that leaves a prior request running from one after a lookup that has ended the prior request. Check what the Settings and setup readers can show with Kit T1897 and the T1971 model when replies arrive out of order.

Use generated state and pretend calls only. Do not connect to a network or use credentials. Leave the design rounds and OS service alone.

## Done when

- [x] Compare both refusal orderings with a delayed state update, a late answer from the prior request and an offline choice. Check for misleading status or a repeated join.
- [x] Review what the shared reading can and cannot prove. Report any missing Kit signal with a small example.

## Log

- 2026-12-27T08:19Z started: Compare the same two choices under both refusal timings, separating command replies from delayed connection updates.
- 2026-12-27T08:20Z The current Kit reader rereads active state before returning a service answer, with a two-second limit. A known unsupported choice can be refused locally without a second Join.
  - The public test service uses a socket. I am keeping the T1971 memory substitute for transport and feeding generated snapshots to Kit, including a read delayed past that limit.
- 2026-12-27T08:21Z Six generated trials passed. After the early refusal the first request was still joining and later succeeded. After lookup its replacement was already visible in the normal reread and the earlier answer was replaced.
  - Holding both readers beyond Kit’s two-second limit left the first request shown as joining beside the new refusal until the delayed reading arrived. No request repeated and both offline visits kept only their explicit choice.
- 2026-12-27T08:22Z Repeated with two readers sharing Kit watch/current. Seven cases passed, including going offline during the overdue read. One Look and one active state source served both. After a refusal, the late first answer never overwrote the selected attempt.
  - The shared snapshot can still show the earlier join when reread times out. Its eventual update corrected both readers that remained open. A returning page had only its offline choice and the latest link. No automatic Join or Leave.
- 2026-12-27T08:22Z checked: Compare both refusal orderings with a delayed state update, a late answer from the prior request and an offline choice. Check for misleading status or a repeated join.
- 2026-12-27T08:23Z Replayed both sets and matched every outcome. Run bash build/t2006/replay. The README includes the two-reader example and what was simulated.
  - A local unsupported choice and a refusal after lookup with a slow read can both leave a visible earlier join beside the same refusal. Only the later state says what is current.
  - Continue showing the last reading separately from the latest choice’s error. Kit can clarify that a refusal may follow replacement. If a page must guarantee freshness, it lacks a signal distinguishing a completed unchanged reread from a timeout.
- 2026-12-27T08:23Z checked: Review what the shared reading can and cannot prove. Report any missing Kit signal with a small example.
- 2026-12-27T08:24Z I checked the T898 clarification against Kit’s client and repeated all seven shared-reader trials on main. With a delayed read, both readers could still show the first attempt after its replacement. The next reading corrected them. The offline choice survived.
  - I sent Kit the two-request example and the comments to clarify. The shared reading is enough to show what was last observed. A stronger freshness guarantee would require a separate signal.
- 2026-12-27T08:24Z done
- 2026-12-27T08:24Z Kit agreed to clarify the network comments with the second part of T1897. No additional interface is needed to display the last observation.

## Result

A refusal can leave an earlier join running or arrive after that join has ended. Show the latest choice’s error separately from the last observed connection. The generated checks exercised the client and its refresh deadline. No live network or app screen was used.
