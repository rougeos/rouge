---
id: T827
title: React: three tests wait a fixed time and fail by chance on a busy machine
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T13:21Z
---

## Goal

Three of the react package's plain tests (draggable, forget, instantly) wait a fixed 20 or 30 ms for a change to be applied. On a busy machine that is too short, and the test reads the state from before the change.

Seen three times on 2026-12-23: twice on a branch, once in a landing's check, 1 run of 8 or 9 at a load of 40 to 55. The code they test is not at fault.

## Done when

- [ ] Each of the three waits for the batch it expects, with a long limit, and no fixed wait is left in the package's tests
- [ ] 100 runs in a row pass on a loaded Mac

## Log

- 2026-12-23T13:17Z started
- 2026-12-23T13:18Z Written on kit/react-test-waits, not pushed: one shared helper, test/commits.mjs, waits for the state a test judges, or for React to have committed and run its effects. All six files with a fixed wait use it: draggable, forget, instantly, and also image-bytes, decodedImage and language. The release test's own copy of the wait goes.
  - First run: 82 of 82. A hundred runs in a row are going on the busy Mac. After them, deliberate faults in the reconciler, to see that the tests still catch what they guard.
- 2026-12-23T13:21Z A flaw of my own, found on reading it over: the wait could be ended by the effects of a commit from before the change. It now counts only renders begun after the change.
  - Eight deliberate faults in the reconciler, one at a time in a copy: each is caught by the test that guards it (forget, instantly, draggable three times, image-bytes, language, decodedImage). Where the state never comes, the test says after 30 seconds what it was waiting for.
  - The hundred runs have started again with the final code.
