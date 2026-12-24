---
id: T1237
title: Files — Keep a folder transfer active through its last directory check
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T797
---

## Goal

T1236 found a gap after each child in which the queue had no unfinished work. A folder can also fail its last directory check after all the files arrived.

Give one request the lifetime of the whole operation. Start with the current queue and an internal producer in tests. Reuse the regular file behavior and existing work and Quit handling. Leave folder commands off and avoid choosing how to publish, clean up or recover a folder.

## Done when

- [ ] Exercise a paused walk between two children and after the last write. Verify the work signal and the window survive until a final success or failure. Keep speed and credited bytes accurate across short files and an explicit retry. No automatic retries.
- [ ] Keep the implementation as small as possible. Test ordinary files and moves too. Use the existing interfaces if they already express this, and show any gap before adding a new one.
- [ ] Review the signed change and read both Linux results before landing. Keep actual directory writes and Stop policy separate.

## Log

- 2026-12-24T05:03Z started
- 2026-12-24T05:05Z One promise can keep the existing work and Quit handling active through the last check. A refusal clears all meter samples, which correctly drops unpublished regular-file bytes but also loses earlier successful writes.
  - Testing the same queue with controlled child boundaries, then the smallest internal way to report cumulative writes independently of optional progress.
- 2026-12-24T05:06Z Tests alone on 3becc92a1 passed work retention and delayed Finish Then Quit. They reproduced two missing counts on Linux arm64. A full disk showed zero instead of 100 already committed bytes. A failed final check showed zero instead of 305 without a progress callback.
  - The proposed internal signal belongs on the attempt result, independent of polling. A retry starts with the last confirmed count and a fresh rate history.
