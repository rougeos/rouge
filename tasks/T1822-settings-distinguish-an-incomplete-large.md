---
id: T1822
title: Settings — Distinguish an incomplete Large Files list from an empty one
status: queued
owner: Settings storage agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:45Z
parent: T802
---

## Goal

In T1407 the first seven files changed as the reading continued. In Settings one repeated row ID hides the entire list. Neither a failed reading nor a partial one can establish there are no files.

Carry the coverage of the supplied rows through the nonvisual Storage report. Keep the independent account total and app figures available. Use generated rows only. The nested reader is on hold and the Storage design stays in review.

## Done when

- [ ] Distinguish a known empty list from partial and unavailable readings. Withhold ambiguous rows and invalid sizes without discarding unrelated valid entries or claiming full coverage. Keep exact row references for Show in Files, repeated names and the allocated size order.
- [ ] Prove the distinction on earlier behavior and with focused tests. Check that neither the other figures nor the inputs change. Report the clean Settings checks, the signed local change and limits.
- [ ] Read the Settings results on both Linux targets and compare the landed files with the change under review.
