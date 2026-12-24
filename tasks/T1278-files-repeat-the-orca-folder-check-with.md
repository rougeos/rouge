---
id: T1278
title: Files — Repeat the Orca folder check with both Kit row count changes
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:20Z
parent: T1105
---

## Goal

T1224 heard three rows on each visit even though the accessible table held one or five. Kit T1226 has two changes ready on its work branch at d2cf24f35. Replay the same Files navigation with both changes present and confirm the count reported by the reader.

Prepare a bounded hosted Linux check in an isolated session with generated files. No app or renderer source change in the repository, no external user data, audio output, real devices or owner desktop. Use only the framework build needed for the exercise.

## Done when

- [ ] Identify the exact Kit tree and patch inputs. Keep the earlier failure detectable. Bound dependencies, build, reader, navigation and cleanup. Check the command before submitting it.
- [ ] Compare the Files transcript, row counts, selected names and action results with T1224. Record silence and any missing result. Send Kit the outcome, distinguishing rapid changes from ordinary navigation. Keep installed and physical output checks separate.

## Log

- 2026-12-24T06:19Z started
- 2026-12-24T06:20Z Confirmed the identical Files tree at 02425fd8d8 and d2cf24f35. The latter holds two proposed patches. Preparing the bounded public command to verify both checksums, apply both to a private renderer checkout at 44833b145 and compile only the required Kit host and input helper. No hosted submission here.
