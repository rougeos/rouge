---
id: T1137
title: Settings — Read and change automatic brightness through the power service
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-24
updated: 2026-12-24T05:47Z
parent: T498
---

## Goal

Settings T498 needs one Automatic brightness switch for display and keyboard together on systems where OS T601 offers it. The power service owns the preference and remembers manual keyboard brightness per person. Use the existing system value pattern and coordinate the capability and change notifications with T601.

On supported hardware, subscribe to the value, turn it off and see an acknowledged value. On hardware without the capability the control should be absent. A failure to read the service cannot stand for a disabled preference.

## Done when

- [x] Coordinate availability, current value and writes with T601. Expose the smallest interface a Settings page needs. Keep brightness policy and saved values with the power service.
- [ ] Show confirmed changes, a failed write, external changes, unavailable hardware and recovery. Share the contract and trial results with Apps T498 and the T372 design.

## Log

- 2026-12-24T01:59Z assigned: t298-bar-pictures
- 2026-12-24T02:01Z started
- 2026-12-24T02:01Z The power service's interface has come from the Mac side: every change is told as the whole state, and a failed save is an error of its own.
  - Next, before any code: half a page on what an app writes, to the coordinator.
- 2026-12-24T02:02Z Sent to the coordinator and the Mac side: what an app writes, before any code.
  - An app uses the same two hooks as for the battery and the sound. Not known, no service, not possible on this computer, and on or off are four different answers.
  - Found by reading the service: its `auto_capable` says whether light readings come now, not whether the computer can do it. After a sign-in with the switch off it is false, so a switch shown by it would be gone and could not be turned on again. Asked the Mac side for a field that says what the machine can do.
  - Waiting for the coordinator's word on the shape.
- 2026-12-24T02:07Z Built on kit/t1137-automatic-brightness, from kit/joint-g0: `brightness.automatic` with the same two hooks as the battery, the general piece under it, and a stand-in power service for tests. The coordinator agreed to the shape first.
  - Ten tests over the stand-in's socket pass: the first value, a change made elsewhere, a computer that cannot, an answer that cannot be read, a refused write, the service gone and back, a full service, one subscription for all readers. Five faults put in on purpose were each caught. The package's other tests pass.
  - The Mac side adds the field that says whether the computer can do it (`auto_brightness_capable`). Until the service has it the value is not known, so no switch shows.
  - Not tried: the real service, which is not on main yet, and a real page. D237 has its second step written down for the coordinator to read.
- 2026-12-24T02:09Z New head 32aac2df5, sent to the coordinator. The service's interface file has come from the Mac side with the field asked for, and a test holds our reader and the stand-in to it. It passes with the file in place, fails when the field is renamed there, and is skipped, saying so, until the service is in the tree.
  - On Linux (gh-51488591867, the first commit): type check, the package's 101 tests, and the brightness tests ten times in a row all pass. The second commit was run on the Mac only.
- 2026-12-24T02:10Z checked: Coordinate availability, current value and writes with T601. Expose the smallest interface a Settings page needs. Keep brightness policy and saved values with the power service.
- 2026-12-24T02:39Z Accepted by the coordinator, D237's second step included, and in the joint tree (d2bd2d65c) unchanged; its tests pass there.
- 2026-12-24T02:39Z blocked: The power service (T601) is not on main yet. Once it is: try the switch's value and a change against the real service, and share the result with T498 and T372.
- 2026-12-24T05:05Z The reader and the stand-in are on main in 057d1b9e4. Left: the real service (T601) and a page of Settings.
- 2026-12-24T05:47Z The power service (T601) is on main since 1291708fd. The switch is tried against the real one in T1262's check: its value read, a change set and read back. After that the reader goes to T498 and T372.
- 2026-12-24T05:47Z unblocked
