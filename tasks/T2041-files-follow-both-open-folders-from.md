---
id: T2041
title: Files — Follow both open folders from selection to the copy and refresh
status: done
owner: apps-disk-producer
area: apps
created: 2026-12-27
updated: 2026-12-27T12:07Z
parent: T2031
---

## Goal

The queue in T2039 can keep a reference to each mount. The next handoff still resolves two relative paths. Try the actual selection and producer with two generated volumes that have the same folder keys and matching file identities.

Check which handles reach the operation and which view refreshes when a mount is lost between asynchronous steps. Work on an isolated copy with disposable data. Keep this independent of the visual review and of the pending Kit and OS services.

## Done when

- [x] Show where equal relative paths alias. Verify distinct source and destination handles at the operation, including removal during preparation or just before the call.
- [x] Check cleanup and late results after a copy commits, including replacement before refresh. Report the handoff needed from Kit, what a replay proves and what requires a real drive.

## Log

- 2026-12-27T12:04Z started: Following the selected source and destination through the current folder cache, queue, producer and refresh using generated openings.
- 2026-12-27T12:04Z The cache looks up both listings by one string. Two distinct listings at the same key first fail as stale. Reusing the same listing instead lets path equality reuse the source pin.
  - The producer asks one resolver for both keys, then refreshes by path. The trial will use generated mount objects, separate disposable directory handles and identical Kit proof bytes.
- 2026-12-27T12:06Z The current selection rejected two distinct listings at the empty relative key. Reusing the first listing produced two handles for A and refreshed A.
  - In the private copy, both selection and producer observed A then B. The copy stand-in checked the two real disposable directory handles by inode. Only B refreshed.
  - Losing an opening during selection or after either producer pin or the final proof started no copy.
- 2026-12-27T12:06Z checked: Show where equal relative paths alias. Verify distinct source and destination handles at the operation, including removal during preparation or just before the call.
- 2026-12-27T12:07Z The generated copy remained final when access was lost, Stop raced the reply, refresh failed or a close reported an error. The replacement received no refresh and Retry started no new attempt.
  - Review identified one additional risk. A state read can throw after publication. The private candidate now treats that as unverified and the added case passed.
  - All 15 cases closed every directory handle exactly once. Run python3 -B build/t2041/run.py. The ignored notes cover descriptor-based resolution, one queue and move reservation scope. Native copying and real removal still need tests.
- 2026-12-27T12:07Z checked: Check cleanup and late results after a copy commits, including replacement before refresh. Report the handoff needed from Kit, what a replay proves and what requires a real drive.
- 2026-12-27T12:07Z Reviewed the selection and producer changes. I reran all fifteen cases on two disposable directories with simulated Kit responses. Five losses of access before publication stopped the operation. A service error after publication left the copy final, with its location unverified.
  - The paired handles were distinct in the valid case. Every handle closed once. The trial has no mounted devices, actual file copy or shared session between caches.
- 2026-12-27T12:07Z done

## Result

Use the opening and relative path together through selection, copy and refresh. With two folders sharing a path, the private trial passed separate handles to the copy and only refreshed the destination. Removing its opening kept late results away from the replacement.

T2031 needs a single shared queue, a verified root from Kit and actual I/O on disposable volumes. Keep moves between volumes unavailable until D548 can be met.
