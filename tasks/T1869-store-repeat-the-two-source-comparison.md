---
id: T1869
title: Store — Repeat the two-source comparison with the installed catalog reader
status: done
owner: Store integration agent
area: apps
created: 2026-12-27
updated: 2026-12-27T04:45Z
parent: T1766
---

## Goal

OS T1765 landed in 29d4c7774. T1761 observed text and icons from a previous catalog after a source changed its address. Repeat the controlled two-source check with the service’s new supplier mark and the T1819 Store caller.

Prepare an offline probe for an isolated TEST account using the T1761 generated sources. Keep signed fixture data and service output private. Coordinate the image with Apps before any guest work. Never change a live account or install an app.

## Done when

- [x] Use the current Kit List and Watch reader and the Store’s actual decision about whether a listing is usable. Check an unknown or old origin, a matching origin, a changed address, a failed refresh, refresh with unchanged catalog content and a steady second source. Include a delayed reading across reconnect.
- [x] Confirm which text, icons, saved results and Install offers a person could use at each step. Count refresh attempts and check a second reader. Keep the offline results separate from the installed observations. Report the exact tested revisions, a bounded replay and any gaps.

## Log

- 2026-12-27T00:24Z started
- 2026-12-27T00:26Z Pinned d223e9213 and confirmed its Kit packages and OS service source match 29d4c7774. Preparing a two-source offline run with the T1761 generated text and icons.
  - The probe will allow List, Watch and Refresh on a private fixture. A separate controller replay will use generated Look answers to check offer eligibility without sending Install.
- 2026-12-27T00:27Z OS offered the next test PC slot on the new main image. I requested one short offline script for review, using generated sources and a disposable test account. No additional VM on the Mac while memory is tight.
- 2026-12-27T00:30Z The installed service accepts only sources named by the image. Adding a pair of test sources to a user account cannot exercise this path. OS offered its isolated T1765 image test instead. I requested one caller and expected output for that check.
- 2026-12-27T00:30Z The pinned Store and Kit reader ran against two generated sources, including the previous supplier after a change of address. I am checking the result with an earlier List held across reconnect.
  - The service reads the image source set only. OS confirms that a private pair in the test account cannot exercise this case on the existing desktop. I am checking the T1765 image fixture as the installed route.
- 2026-12-27T00:33Z Offline replay on d223e9213 passed both reconnect orders. An old List delivered before either new answer exposed neither row nor offer. Delivered after both, only the unaffected source remained. Saved and direct readers rejected the earlier selection in both intervals.
  - The unmodified Store reader also ran beside the three raw Kit TypeScript files that F14 uses. Eight private List calls passed, including missing and explicitly unknown origin and a rejected incomplete fixture. No installed run has been made.
- 2026-12-27T00:33Z checked: Use the current Kit List and Watch reader and the Store’s actual decision about whether a listing is usable. Check an unknown or old origin, a matching origin, a changed address, a failed refresh, refresh with unchanged catalog content and a steady second source. Include a delayed reading across reconnect.
- 2026-12-27T00:34Z I replayed the comparison with the combined Kit reader at 278296ed9. The two delayed List orders, legacy and unknown origins, and all eight single-call cases matched the reviewed records. I sent OS the one-file caller and expected results to repeat at five points in the F14 image test after T1819 lands.
- 2026-12-27T00:34Z Two final offline replays agreed. Both readers shared one repair attempt and one explicit retry. After an unchanged catalog was verified under a new source mark, direct search returned it. Saved search waited for that source’s new key. No Install was sent.
  - The F14 handoff uses one List per settled checkpoint with a generated candidate row. Actual answers after the address change, failed refresh, recovery and service restart remain for the isolated image test.
- 2026-12-27T00:36Z blocked: Waiting for the OS F14 image check with T1819. The offline replay and the caller for the five installed readings are ready. No live service or installed catalog has been tested in this comparison.
- 2026-12-27T01:35Z The Store at bdbc2b254 matches the tree used in the offline replay. OS T1894 includes the five readings in F14. Waiting for the installed results.
- 2026-12-27T01:35Z blocked: Waiting for F14 in OS T1894. Compare the installed responses with the generated inputs and the offline replay.
- 2026-12-27T04:21Z OS reported F14 passed, but the run named in the message is the one whose log records five failures before the repair. The next run covered the desktop checks. Asked for the run with all five installed Store readings. The offline replay remains separate.
- 2026-12-27T04:22Z unblocked
- 2026-12-27T04:22Z OS confirmed that only the other 73 checks passed in 52039673601. The reader files were copied too late for the five new checks. The repair at 981e96b7a is in run 52056170030. Reviewing what those five checks establish against the offline replay while OS gathers the installed evidence.
- 2026-12-27T04:23Z OS confirmed the first result was incomplete. Run 52056170030 repeats the affected part on desktop 35. OS owns the watch and will provide the five installed readings.
- 2026-12-27T04:23Z F14 at 981e96b7a uses the same caller as the offline comparison. Software’s listings file and all three Kit reader files match 278296ed9.
  - Each fresh List checks a generated candidate and its source mark. Expected after fetch, move, failure, refresh and restart are both, second only, second only, both and both.
  - The failure reading follows restoration of the moved address. Both remotes serve one repository. The five checks do not compare catalog bytes across readings.
  - The offline restart repeats the repaired answer. F14 requests a stop before reading again. It does not verify a changed process ID.
  - Text, icons, saved results, late replies, two readers sharing a repair and an eligible Install remain offline evidence. Awaiting the five installed results from OS.
- 2026-12-27T04:24Z blocked: OS is reading run 52056170030 for the five Software results. Check each with the two-source expectations. The separate offline comparison covers what can appear in searches and whether Install is offered.
- 2026-12-27T04:45Z unblocked: Read the five results in the accounts FP report from run 52056170030.
- 2026-12-27T04:45Z I read F14 in artifact 17955725986, run 52056170030 on image 52052325735, desktop 35 at 855735206. All 78 checks passed. The Store tree is identical at 278296ed9, a707523a2, bdbc2b254, the image revision and main.
  - The installed service returned two usable sources after fetch, only the second after a move and failed refresh, and both after refresh and the restart request. Look reported no catalog for the moved source. This used generated sources and a fresh List each time. OS owns the image test branch.
  - Offline, the stale source lost both icons, its text, saved result and Install offer. After a verified refresh with identical bytes, saved search waited for the replacement key. A new selection and a fresh Look restored the offer. Both readers shared one refresh attempt and one explicit retry.
  - The offline replay allows 12 seconds after acquiring its lock. Its delayed reply orders and unknown suppliers are separate from the five installed readings. Those five do not open Software, install an app, compare catalog bytes or prove a service process change.
- 2026-12-27T04:45Z checked: Confirm which text, icons, saved results and Install offers a person could use at each step. Count refresh attempts and check a second reader. Keep the offline results separate from the installed observations. Report the exact tested revisions, a bounded replay and any gaps.
- 2026-12-27T04:45Z done

## Result

The five installed catalog decisions matched the two-source replay. The second source stayed usable throughout. Offline checks cover text, both icon sizes, saved search, shared refresh and Install eligibility. The Store change is on main in a707523a2. OS tracks the image checks separately in T1894.
