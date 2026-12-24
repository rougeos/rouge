---
id: T1137
title: Settings — Read and change automatic brightness through the power service
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T00:38Z
parent: T498
---

## Goal

Settings T498 needs one Automatic brightness switch for display and keyboard together on systems where OS T601 offers it. The power service owns the preference and remembers manual keyboard brightness per person. Use the existing system value pattern and coordinate the capability and change notifications with T601.

On supported hardware, subscribe to the value, turn it off and see an acknowledged value. On hardware without the capability the control should be absent. A failure to read the service cannot stand for a disabled preference.

## Done when

- [ ] Coordinate availability, current value and writes with T601. Expose the smallest interface a Settings page needs. Keep brightness policy and saved values with the power service.
- [ ] Show confirmed changes, a failed write, external changes, unavailable hardware and recovery. Share the contract and trial results with Apps T498 and the T372 design.
