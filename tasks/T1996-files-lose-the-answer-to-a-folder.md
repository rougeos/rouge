---
id: T1996
title: Files — Lose the answer to a folder creation during Stop
status: done
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:32Z
parent: T1992
---

## Goal

A walk can finish its callbacks without knowing whether a folder appeared. Compare failed creation, a successful creation whose answer is lost, and an existing destination on a private temporary tree.

Check the evidence before and after reopening. Use only generated records and keep product behavior unchanged.

## Done when

- [x] Show which outcomes can be distinguished. Check that no automatic retry, deletion or declared success follows a missing answer. Keep the earlier completed files.
- [x] Repeat the comparison and identify any assumption the file results alone cannot establish.

## Log

- 2026-12-27T07:29Z started: Comparing a saved creation reply with a lost reply and real name collisions on a generated tree. Checking prior successes and the folder evidence separately across process restarts.
- 2026-12-27T07:30Z Kit distinguishes created, exists, failed and unproven. An unproven response means a directory was made but the current name may belong to another item. I will compare replies at the same final parent and child identities and withhold selected replies from the trial reader.
- 2026-12-27T07:31Z All eight private records reopened with one earlier Kit file copy confirmed. The file-only query said stopped in every case. It could not say whether the later folder had been created.
  - The Node fixture produced ENOENT, a successful mkdir and EEXIST at the same key. Withholding any reply or refusing the success write left the same recovery evidence, including the same opaque current identities. All four remained unknown.
  - A saved success matched only while both identities still agreed. Moving the original aside and introducing a replacement preserved the saved facts and disabled the match. Neither read retried creation, touched the files or added a request.
- 2026-12-27T07:31Z checked: Show which outcomes can be distinguished. Check that no automatic retry, deletion or declared success follows a missing answer. Keep the earlier completed files.
- 2026-12-27T07:32Z I read the experiment and repeated the eight record variants through reopening, moving the folder away and putting another one in its place. All observations matched. The same intent and the same items on disk supported four histories without an answer. The reader did not change them.
  - A saved positive answer identified the original folder on reopening. Once that folder moved, neither absence nor a replacement erased what had happened. The trial used Node for folder creation and supplied the unproven case separately.
- 2026-12-27T07:32Z checked: Repeat the comparison and identify any assumption the file results alone cannot establish.
- 2026-12-27T07:32Z done

## Result

The earlier copy stayed confirmed. A missing folder answer cannot establish who made a directory. A traversal acknowledgment and the finished files cannot fill in that answer. The private reader left it unknown, with no retries or deletions.
This was an experiment on a temporary tree. No product behavior changed.
