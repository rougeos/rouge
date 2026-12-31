---
id: T2168
title: Settings — Recheck notification answers after an app is replaced
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T19:03Z
parent: T1743
---

## Goal

Use the Kit reader from T2156 with the Settings trial from T2155. When Apps reports a change, check the installation again and retire the previous visit and its pending presses.

Use generated replies and private scratch. Keep T372 design and the installed change signal in T1744 separate.

## Done when

- [x] Replay a reinstall at the same build with delayed reads or a pending press. A stale answer must not appear for the replacement. A late reply must not cause a save for the new copy.
- [x] Try an empty list of requests, a missing list, a confirmed first start with requests and an unavailable answer using the real reader. State which cases still need the service or its signal. Supply the replay.

## Log

- 2026-12-27T18:57Z started
- 2026-12-27T18:57Z Kit exposes the first question and the declared words separately in Access. List supplies the branch installation. The answer reader has the account revision but no installation or live change signal.
  - Testing fresh visits on changed Apps snapshots and activation, including a delayed read and an earlier press.
- 2026-12-27T18:59Z Both Settings trials discarded delayed List, Access and Answers readings across a same-build replacement. A change already sent at revision 41 was refused after replacement or had been kept at 42 before replacement. Neither outcome issued a second save. The replacement remained unanswered at 43 or 44.
  - With no observed change, both trials still showed the older yes at 41 until activation. Activation withdrew the press before reading again.
- 2026-12-27T18:59Z checked: Replay a reinstall at the same build with delayed reads or a pending press. A stale answer must not appear for the replacement. A late reply must not cause a save for the new copy.
- 2026-12-27T19:00Z Another order exposed a gap. If the replacement precedes the change notice, pressing the old choice gets Changed. Reading only Answers again then offered a switch at revision 43 before checking if the new installation still had a first question.
  - Trying a new installation and Access check on Changed or a lost reply, without repeating the save.
- 2026-12-27T19:01Z The revised trial starts a fresh visit on Changed or a lost save reply. It checked the new installation, access and saved choice with no repeated write. Both runs gave the same 34 results with Kit 0edd3b7ce.
  - An explicit empty list means no requests. Unknown declarations or a missing first reading cannot promise a question. A pending first question with declared requests withheld a retained yes even when a fresh answer read still returned it.
  - The installed change notice and notification receiver still need T1744 and T1743 verification. The trial used test services and generated replies only.
- 2026-12-27T19:01Z checked: Try an empty list of requests, a missing list, a confirmed first start with requests and an unavailable answer using the real reader. State which cases still need the service or its signal. Supply the replay.
- 2026-12-27T19:01Z The replay and failure trace are with the coordinator for review.
- 2026-12-27T19:03Z I reviewed the observer and repeated both 34-case traces using the Kit reader. The replay matched byte for byte. A successful Read can still supply an answer that belongs to the previous installation.
  - After Changed or an uncertain save, retire the visit while checking installation, first start and answers again. The stale press sent one Save only.
- 2026-12-27T19:03Z done

## Result

With the new Kit reader, the trial withheld a retained notification answer from a replacement app. A refused or uncertain save reread the installation and access before offering another change.

Another window can still change a choice silently until activation. T1744 covers the missing notice. T1743 keeps the installed check.
