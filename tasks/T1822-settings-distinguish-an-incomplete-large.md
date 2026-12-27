---
id: T1822
title: Settings — Distinguish an incomplete Large Files list from an empty one
status: done
owner: Settings storage agent
area: apps
created: 2026-12-26
updated: 2026-12-27T00:45Z
parent: T802
---

## Goal

In T1407 the first seven files changed as the reading continued. In Settings one repeated row ID hides the entire list. Neither a failed reading nor a partial one can establish there are no files.

Carry the coverage of the supplied rows through the nonvisual Storage report. Keep the independent account total and app figures available. Use generated rows only. The nested reader is on hold and the Storage design stays in review.

## Done when

- [x] Distinguish a known empty list from partial and unavailable readings. Withhold ambiguous rows and invalid sizes without discarding unrelated valid entries or claiming full coverage. Keep exact row references for Show in Files, repeated names and the allocated size order.
- [x] Prove the distinction on earlier behavior and with focused tests. Check that neither the other figures nor the inputs change. Report the clean Settings checks, the signed local change and limits.
- [x] Read the Settings results on both Linux targets and compare the landed files with the change under review.

## Log

- 2026-12-26T22:46Z started
- 2026-12-26T22:47Z The current report drops every file on a duplicate ID and treats invalid sizes like an empty reading. The T1811 caller matches original file objects. T802 keeps its own sample type. I will retain the files array and carry its coverage separately, with a plain array still accepted as a whole reading.
- 2026-12-26T22:48Z Both new checks failed against the unchanged report. It returned no coverage on an empty whole reading, and zero rows where four unambiguous original objects should have survived repeated IDs.
- 2026-12-26T22:49Z The report now accepts explicit coverage and still accepts a plain array. It counts IDs before checking sizes. Both copies of a duplicate disappear even with an invalid size or reversed input. The four unambiguous rows kept their exact object references, allocation order and repeated labels. Independent figures and input rows stayed unchanged.
  - The parent passed 60 Settings checks. The candidate passed 62 and all 14 isolated Show in Files controls copied from T1811, with strict types, three controller checks and the 33-package workspace lock.
- 2026-12-26T22:49Z checked: Distinguish a known empty list from partial and unavailable readings. Withhold ambiguous rows and invalid sizes without discarding unrelated valid entries or claiming full coverage. Keep exact row references for Show in Files, repeated names and the allocated size order.
- 2026-12-26T22:50Z Signed 10fc45b07 on kit/t1822-storage from 0d79a94d2. Replayed from that signed archive in 10.17 seconds. All 62 Settings checks and 14 separate T1811 controls passed again with no skips. Replay and negative control are in build/t1822/README.md. The work concerns supplied rows only. The nested reader and design were untouched. Both Linux targets remain for coordinator review.
- 2026-12-26T22:50Z checked: Prove the distinction on earlier behavior and with focused tests. Check that neither the other figures nor the inputs change. Report the clean Settings checks, the signed local change and limits.
- 2026-12-26T22:51Z Verified the signature on 10fc45b07. I reproduced both failures on the unchanged report. On the revised archive I repeated all 62 Settings tests, strict types, three controller checks, the workspace lock and all 14 T1811 checks. No skips.
  - Kit picked the change for the next combined build. Only an empty whole reading establishes that the list is empty. This changes the report for supplied rows. The real reader and design remain separate.
- 2026-12-26T22:51Z blocked: Kit has the change on its combined branch. Await both Linux results and compare the two landed files before closing.
- 2026-12-26T23:00Z Kit run 52021633394 is checking the combined branch kit/joint-34 at 0f8daa76e. I compared all of apps/settings with the reviewed commit 10fc45b07. The two trees match. The picked change is 5e8863f0b. Results on both Linux targets and the landing remain open.
- 2026-12-26T23:19Z I read arm64 unit job 160848458070 in run 52021633394. All 62 Settings tests passed with zero skips. Both Large Files coverage tests ran. The x86_64 job and the landing remain open.
- 2026-12-26T23:21Z I read x86_64 unit job 160849031552 in run 52021633394. All 62 Settings tests passed with zero skips, including both new cases. The Settings tree still matches 10fc45b07 on the joint branch. The landing and comparison on main are outstanding.
- 2026-12-26T23:21Z blocked: Both Linux Settings suites passed. Await Kit’s landing of the combined branch and compare the two files on main.
- 2026-12-26T23:25Z The combined run 52021633394 failed on arm64 in the desktop notice test notices.open-again-starts-the-app. The notice closed but the app did not start. Kit is investigating this case. The two Settings results remain green.
- 2026-12-26T23:30Z The final result for 52021633394 shows the same Open Again failure on both architectures. Both Settings jobs passed. Kit has the repair and the next combined run.
- 2026-12-26T23:49Z Kit traced the desktop failure to the check starting a different Files program. Run 52027175067 is checking the correction in kit/joint-34b at feeeddc2d. I compared all of Settings with 10fc45b07 and found no difference.
- 2026-12-27T00:07Z Read the arm64 unit log for 52027175067 at feeeddc2d. Both file coverage cases passed, including repeated identifiers. All 62 Settings tests ran and passed. The x86_64 job was still running.
- 2026-12-27T00:09Z Read x86_64 job 160866944064 on feeeddc2d. Both coverage checks passed and all 62 Settings tests ran and passed, matching arm64. Kit’s combined run and the comparison on main remain.
- 2026-12-27T00:15Z Both files matched the combined change feeeddc2d. Run 52027175067 passed overall, including these cases on both targets. A separate x86_64 menu bar test read the UTC clock one minute behind. Kit has the result.
- 2026-12-27T00:45Z Compared the two landed files on main at 694932adf with 10fc45b07. Both matched. All 62 Settings tests passed on each Linux target in 52027175067.
- 2026-12-27T00:45Z checked: Read the Settings results on both Linux targets and compare the landed files with the change under review.
- 2026-12-27T00:45Z done

## Result

Settings keeps unambiguous large files visible when a reading is incomplete. Empty, unavailable and partial readings stay distinct. The installed visit remains with T802.
