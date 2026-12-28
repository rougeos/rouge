---
id: T1992
title: Files — Hold a folder walk callback across Stop
status: done
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:20Z
parent: T1989
---

## Goal

Check when traversal can safely acknowledge Stop. In T1989 the acknowledgment was simulated. Use a small temporary folder tree and a delayed callback to check the assumption.

Keep the experiment private. Do not change the shipped transfer engine, schema or interface.

## Done when

- [x] Try a callback that has yet to start work and a write already in flight. Check for late changes to the destination or new file requests after acknowledgment.
- [x] Repeat the test and distinguish evidence about the real files from assumptions about traversal and recovery.

## Log

- 2026-12-27T07:16Z started: Checking the current Files and Kit transfer boundaries before holding callbacks and measuring changes on a tiny generated tree.
- 2026-12-27T07:16Z Current Files selection refuses folder copies. Kit can cancel a regular copy, whose final answer still matters. Its folder creation API takes no signal and is unsupported on macOS. I will measure a small Node walk and clearly separate that stand-in from the existing file journal and regular copier.
- 2026-12-27T07:18Z First pass on the temporary tree found one extra directory and one extra request after premature acknowledgment. Closing only the private admission path prevented the request but still allowed the directory. Rechecking after the pause prevented both.
  - A staged Node write held after three bytes published eight bytes after an early acknowledgment. Waiting for it first eliminated that late destination change. Kit rejected folder creation on this Mac as documented. Its regular copier published an empty file whose held answer kept the stopped count open.
- 2026-12-27T07:19Z The explicit wait blocked acknowledgment with one folder creation or one staged write outstanding. After acknowledgment neither added a name or admitted a request.
  - A different case assigned the staged write to a file request before Stop. It published eight bytes after traversal acknowledged Stop with zero new requests. The read stayed unresolved until its answer, then counted two. The Node writer stands in for a file operation that can finish despite Stop.
  - The real Kit empty copy had already published before Stop. Holding only its final answer gave the same count transition without a late change to the destination.
- 2026-12-27T07:19Z checked: Try a callback that has yet to start work and a write already in flight. Check for late changes to the destination or new file requests after acknowledgment.
- 2026-12-27T07:20Z The eight measurements in build/t1992/complete.log matched the independent replay. Run bash build/t1992/replay. The notes distinguish the Kit copier, real temporary files and simulated traversal and publication.
  - A next case is a directory operation that finishes without proving which folder it created. Waiting for the callback alone would not establish its outcome.
- 2026-12-27T07:20Z I read the trial and repeated all eight cases. Every recorded transition matched. Closing admission alone allowed the extra folder to appear. Waiting for outstanding traversal operations prevented a late directory and a late publication by the walk.
  - An already admitted copy could publish after traversal ended. The missing file answer still prevented the transfer from being counted as stopped. An error during folder creation remains untested.
- 2026-12-27T07:20Z checked: Repeat the test and distinguish evidence about the real files from assumptions about traversal and recovery.
- 2026-12-27T07:20Z done

## Result

A traversal acknowledgment only covers the walk. Stop needs the walk to stop admitting work, check before changing a folder and wait for its outstanding changes. Each file it handed off still needs a saved answer.
The test used a temporary tree, a simulated walker and a real empty file copy. Folder copies are not enabled in Files.
