---
id: T1278
title: Files — Repeat the Orca folder check with both Kit row count changes
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:34Z
parent: T1105
---

## Goal

T1224 heard three rows on each visit even though the accessible table held one or five. Kit T1226 has two changes ready on its work branch at d2cf24f35. Replay the same Files navigation with both changes present and confirm the count reported by the reader.

Prepare a bounded hosted Linux check in an isolated session with generated files. No app or renderer source change in the repository, no external user data, audio output, real devices or owner desktop. Use only the framework build needed for the exercise.

## Done when

- [x] Identify the exact Kit tree and patch inputs. Keep the earlier failure detectable. Bound dependencies, build, reader, navigation and cleanup. Check the command before submitting it.
- [x] Compare the Files transcript, row counts, selected names and action results with T1224. Record silence and any missing result. Send Kit the outcome, distinguishing rapid changes from ordinary navigation. Keep installed and physical output checks separate.

## Log

- 2026-12-24T06:19Z started
- 2026-12-24T06:20Z Confirmed the identical Files tree at 02425fd8d8 and d2cf24f35. The latter holds two proposed patches. Preparing the bounded public command to verify both checksums, apply both to a private renderer checkout at 44833b145 and compile only the required Kit host and input helper. No hosted submission here.
- 2026-12-24T06:22Z Prepared the bounded hosted command with a dedicated KIT_ADDON and vinput even without prebuilt binaries. It checks both patched crate paths in Cargo artifacts and the loaded module in the Files process.
  - The local parser check passes. It rejects T1224 gh-51511646459 on both wrong row counts, any silent count for the one-row or five-row folder, and an old count followed by a correct one. Silent Back is reported separately. AttributesChanged is among the monitored signals. No live run or local native work.
- 2026-12-24T06:22Z checked: Identify the exact Kit tree and patch inputs. Keep the earlier failure detectable. Bound dependencies, build, reader, navigation and cleanup. Check the command before submitting it.
- 2026-12-24T06:24Z Coordinator replayed the parser controls and started hosted arm64 trial gh-51526187293 at d2cf24f35.
  - The command builds with both proposed patches and checks the loaded module. No installed desktop result yet.
- 2026-12-24T06:24Z blocked: Waiting for the bounded generated Files and Orca trial gh-51526187293. Check by 06:52 UTC.
- 2026-12-24T06:24Z Added an offline comparison against all ten recorded stages, selected names, row attributes and both Open replies. It rejects the original three-row transcript and accepts corrected synthetic words over the same recorded table observations. The live command and hosted outcome are separate.
- 2026-12-24T06:26Z unblocked
- 2026-12-24T06:26Z The first hosted trial stopped after 13 seconds before the build. Both proposal checksums matched. The second source check matched no lines. Checking the exact patched text before retrying.
- 2026-12-24T06:27Z The source check I used for gh-51526187293 omitted the closing parenthesis of is_some_and. Corrected the literal and added an offline check against added lines in both exact source files. All controls passed. Started gh-51526638784 at the same revision.
- 2026-12-24T06:27Z blocked: Waiting for hosted Files trial gh-51526638784. Check by 06:55 UTC.
- 2026-12-24T06:33Z unblocked
- 2026-12-24T06:33Z gh-51526638784 on arm64 used both patches, confirmed both Cargo sources and the loaded module. Both accessible Open actions succeeded. When going from three rows to one, Open was silent. Selecting Marker then announced one row correctly. Both returns said three and restored the right folder.
  - Going from three to five still announced three on entry. All five rows reported the right positions and size. Echo was selected and announced. The same table received a count change and regained focus during Open. The steps were seconds apart. Sent the transcript to Kit, including the failed assertion.
- 2026-12-24T06:34Z checked: Compare the Files transcript, row counts, selected names and action results with T1224. Record silence and any missing result. Send Kit the outcome, distinguishing rapid changes from ordinary navigation. Keep installed and physical output checks separate.
- 2026-12-24T06:34Z done

## Result

Both Open actions and both restored selections agreed with the original trial. With both patches, Orca announced one row for Study once Marker was selected. Change still sounded like three rows although the table and all its rows reported five. The reader check failed.

The trial on arm64 used a generated session and Orca text. Kit T1226 has the evidence. No claim about a real device, rapid changes or the installed image.
