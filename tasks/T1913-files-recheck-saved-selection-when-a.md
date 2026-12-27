---
id: T1913
title: Files — Recheck saved selection when a restored folder returns
status: done
owner: Files restore agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:34Z
parent: T1906
---

## Goal

T1906 found that a failed first listing permanently skips the saved identity check. Resume that check when the same visit first becomes readable, using D517’s original evidence. Keep the unavailable location saved and reuse existing retry notifications.

Retire pending work on navigation, search, a later selection or Close. Never revive an earlier selection by name after an identity mismatch. Keep the change inside existing Files logic. Leave the approved T866 design and its separate dependency on T951 alone.

## Done when

- [x] The original item can recover its highlight after a temporary failure. No replacement is selected, no timed polling is added and a late reply cannot override a newer action.
- [x] Review the paired T1906 replay and regression checks. Record remaining native checks for both Linux targets.

## Log

- 2026-12-27T02:20Z started: Reviewing the saved selection and listing callbacks in an isolated copy. Memory pressure was 2, so local replays wait for level 1.
- 2026-12-27T02:21Z The cache’s regular subscribe can start another read on a failed listing. A passive listener can use the retry already running for this visit. Only the initial restore needs it. New selections still use the existing immediate capture.
- 2026-12-27T02:22Z The production patch under build/t1913 applies cleanly to copies of eb14b58d04 and 8c9a5d3af. It drops the listener on cancellation or before the first successful listing reaches the existing identity check. The proof must still match the original row.
- 2026-12-27T02:23Z The T1906 recorder recovered the original after EACCES and ENOENT in about 1.9 seconds with one identity lookup. A same-name replacement stayed hidden. The saved path, order and proof held throughout.
  - Two controllers sharing one folder both recovered. Search, selection, navigation and Close each canceled before the listing and during delayed identity replies. The shared cache kept its other readers and released all listeners after disposal. A new choice during failure remained unproven.
- 2026-12-27T02:23Z checked: The original item can recover its highlight after a temporary failure. No replacement is selected, no timed polling is added and a late reply cannot override a newer action.
- 2026-12-27T02:25Z My independent replay on the original code saw no highlight when the folder returned. The first candidate restored it in 1.93 seconds after either a missing folder or denied access, with one identity read. Replacing just the file or the whole folder kept it clear. Home and Open still worked after an error.
  - The agent also found a race during a slow desktop Open. Hold for that correction and a repeat check.
- 2026-12-27T02:26Z Found an additional race by holding a newer desktop Open during the folder’s return. Confirming the old highlight could look like local navigation and refuse the Open. Separating that notification from real changes to the visit and checking both Open and Show.
- 2026-12-27T02:28Z The revised patch keeps the visit revision stable while a saved highlight appears. The recorder now accepts a delayed Open and a delayed Show into Project. T1914 covered eight outcomes twice, including rejected Open retaining the recovered choice.
  - One extra forced refresh with Mac watches failed to observe the highlight. Following the fixture in launches.test.mjs for controlled overlaps, I am separating delayed watch events from this ordering check. The ordinary T1906 runs keep their watches.
- 2026-12-27T02:29Z Reviewed the T1906 baseline and candidate results and T1914’s test.patch and held.log. All eight revised launch cases and the three earlier Open cancellation cases passed. The first listener patch alone refused both held requests too early. The revised production.patch is 9d2760a0.
  - Shared Linux checks on arm64 and x86_64 remain, including an installed desktop restore, real identity support, a returning folder and replacement of parent or child. The local host and identities were simulated. The extra controlled replay paused again at pressure 2.
- 2026-12-27T02:29Z checked: Review the paired T1906 replay and regression checks. Record remaining native checks for both Linux targets.
- 2026-12-27T02:30Z Six controlled recorder cases passed on revision 9d2760a0. Open and Show each continued when the saved highlight returned. A subsequent local visit or search superseded either request. These cases use a registered watch stub. When watcher registration itself fails, Show replied noAnswer on both the original and revised code.
  - Application to T1891’s tree is verified. The first iteration passed the combined automatic timer replay. Pressure rose again before the revised combined run. See build/t1913/README.md for commands and limits.
- 2026-12-27T02:31Z Pressure returned to 1. The final patch over 8c9a5d3af passed the shared listener and automatic retry checks. The ENOENT and EACCES originals were selected after 1923 and 1928 ms. The replacement stayed clear after one lookup. Evidence is in build/t1913/combined-final.log. Ready for coordinator review.
- 2026-12-27T02:31Z I reviewed the revision and signed db9d5668b on kit/t1913-restore-selection. The recorder confirmed the original after ENOENT and EACCES in 1.93 seconds. Replacing either the folder or just the file kept it clear. Home and desktop Open worked. The test host supplies the identity answers.
  - With the T1891 change, the automatic return and same-name replacement replay agreed. Types, 88 launch cases and 15 thumbnail queue cases passed locally. A separate Show with no watch is unconfirmed on both revisions.
- 2026-12-27T02:31Z blocked: Waiting for Kit’s combined Linux checks on arm64 and x86_64 and review of the changes on main.
- 2026-12-27T02:41Z Kit reviewed db9d5668b and included it with T1914 and the T1891 and T1892 thumbnail changes for combined run 36. The two Linux results remain pending.
- 2026-12-27T02:48Z Kit included 73ef4acd7 in 1ec1f6959 for combined run 36. Framework run 52045782160 and desktop run 52045794668 cover that revision.
- 2026-12-27T03:19Z In combined run 36, Kit 52045782160 passed on arm64 and x86_64, including unit, picture and all six behaviour jobs on each. The source tree at a453c12090 is identical to 1ec1f6959.
  - After 37 minutes, desktop 52045794668 still reported three of four arm64 parts. Asked Kit once for its status.
- 2026-12-27T03:19Z blocked: Waiting for Kit to land the combined changes, then a comparison of the Files changes on main.
- 2026-12-27T03:20Z Kit confirmed that the desktop run is making progress. The fourth arm64 part is repeating a check of window movement at the edge of the screen. Kit will compare the result before landing.
- 2026-12-27T03:34Z unblocked: The change landed in 8ab8296fc.
- 2026-12-27T03:34Z Verified combined run 36 at a453c12090. The Files directory on main at 2446c6049 matches exactly (26a792674). Desktop 52045794668 passed all four parts on both architectures.
  - I read the Files results in both unit logs from 52045782160. Each passed 726 of 727 with zero failures. Only the case for a missing helper was skipped. The held thumbnail retry and all eight saved selection cases ran on each target.
- 2026-12-27T03:34Z done

## Result

When a temporarily unavailable folder returns, Files recovers the saved selection only for the original item. A replacement or a newer action takes precedence.
Landed in 8ab8296fc.
