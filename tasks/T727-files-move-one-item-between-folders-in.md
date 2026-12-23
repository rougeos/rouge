---
id: T727
title: Files — Move one item between folders in Home without overwriting
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:34Z
parent: T726
---

## Goal

Use Kit’s T726 operation for a single move between two open folders in Home. Start with generated data and the agreed interface while Kit prepares the implementation. This is a file operation only. Leave the interaction, Trash, cross-volume copies and access policy separate.

A move should update both visible folders and invalidate cached subfolders. Preserve all entries on conflict. Never follow a folder link to reach a different destination.

## Done when

- [x] Move a file and a folder with exact names between two generated directories. Show both listings update without a watcher event and any affected subfolders are rechecked.
- [x] Check a missing destination, a competing name, a folder moved into itself and a refusal across volumes. Keep all existing data. No replacement or copy-and-delete fallback.
- [x] Check the actual Kit call with generated Linux fixtures and land on passing checks on both architectures. Do not wire it to real user actions.

## Log

- 2026-12-23T10:32Z started
- 2026-12-23T10:33Z Starting from def540fd8 with the pending listing reader. Kit #4916 gives two entries with directory handles and exact names. Files will preserve the existing key at the destination, return MoveResult and invalidate both affected listings and subtrees on success. No destination preflight, copy or UI.
- 2026-12-23T10:35Z The isolated Files tree typechecks with the actual staged Kit T726 declarations on dd484193a. The controlled call matches Entry and MoveResult in #4916. The Linux cache check was submitted under the shared lock at 10:34 UTC. It checks both parent handles, raw bytes and the unchanged source on refusals.
- 2026-12-23T10:36Z Files typecheck and macOS checks passed against staged Kit T726. 60 ran and 17 Linux checks were skipped. Linux checks for a real move and a late conflict require a matching native module. Only the controlled operation is in the current local run.
- 2026-12-23T10:37Z Signed bd1be0440 on kit/t727-files-move for review from def540fd8. Two files only. Merge-tree clean against T711. The 10:34:46 UTC Linux controlled run is still queued. Real Linux assertions cover exact byte and literal names, a nonempty directory, self-move and late conflict when Kit T726 is available.
- 2026-12-23T10:37Z Read bd1be0440. The two open parent handles go to Kit with the same exact entry name. A successful move refreshes the source, destination and cached subfolders. Checked clean merges with 485a8794c and 8b601d791. Requested joint verification with Kit T726. Linux checks against the actual native module remain pending.
- 2026-12-23T10:37Z The one controlled run has been queued for three minutes. No duplicate. Checking again by 10:45 UTC while preparing the paired T728 timing instrumentation.
- 2026-12-23T10:38Z Kit accepted this change for T726’s hosted checks. After local Linux verification, update the work branch with main containing T706 and T707 and send Kit that revision. Do not start a separate workflow.
- 2026-12-23T10:38Z The combined tree of bd1be0440 and Kit 8ec34cacb retains each side’s exact sources. Reviewed the published call and return types. Kit is compiling and testing T726 separately on arm64, x86_64 and macOS first. T727 joins the following joint workflow after those checks and the T706 and T707 landing.
- 2026-12-23T10:40Z The locked arm64 Linux run started at 10:40:12 UTC after 326s and took 7.94s. All 28 applicable checks passed. Five native cases were skipped. The four controlled move cases confirmed byte identity, unchanged source on a competing name or otherVolume, refusal of missing, redirected and changed folders, intoItself handling and re-reading both sides including cached descendants. No replacement or copy fallback.
  - The actual move and competing-item checks need the joint Kit host. The staged Kit sources exactly match the exported and native declarations at 8ec34cacb. The merge-tree of bd1be0440 with Kit is clean.
- 2026-12-23T10:40Z checked: Check a missing destination, a competing name, a folder moved into itself and a refusal across volumes. Keep all existing data. No replacement or copy-and-delete fallback.
- 2026-12-23T10:40Z blocked: Waiting for the T706/T707 landing and the T726 native host for actual move checks on both Linux architectures. Local controlled checks are complete at bd1be0440.
- 2026-12-23T11:12Z unblocked: T706 and T707 landed in c2bef5e17. Updating the local signed Files-only branch for the joint T726 verification.
- 2026-12-23T11:13Z Signed local merge 5b83cf05b from bd1be0440 and main 5de9519ad, including T706 and T707. Files matches the reviewed branch exactly. Against main only folderCache.ts and its test differ, with the same patch ID. Whitespace and staged 8ec34cacb typecheck passed.
  - The current T726 candidate c39977155 overlaps main in Kit files only, including T690. Coordinating that merge with Kit before the hosted workflow. No push here.
- 2026-12-23T11:13Z blocked: Handed signed 5b83cf05b to the coordinator, awaiting joint T726 verification with the real Linux call. Its latest TypeScript declarations match 8ec34cacb with only a comment change.
- 2026-12-23T11:14Z Pushed kit/t727-files-move at 5b83cf05bb483507743b8117e34787991dca89fe over main. Two Files paths only. The patch matches the local review. Kit has the head for the next shared check with T726.
- 2026-12-23T11:19Z blocked: The reviewed branch 5b83cf05b is with Kit. Waiting for the updated T726 native move and both Linux workflow results.
- 2026-12-23T11:28Z Kit supplied 1d50f40bd for T726. Confirmed the previous conflict in Kit is resolved. The new handling of a file disappearing during open will be checked in the upcoming workflow.
- 2026-12-23T11:37Z Joint run 51322407810 started at 11:35 UTC on 953067770. Confirmed that Files matches 8c4ef6ee4 including T727, and Preview matches abb3474af. Kit lands T726 and T757 first. Check the individual Linux jobs by 12:21 UTC.
- 2026-12-23T12:30Z Read all jobs of 51322407810 on 953067770. All 19 executed jobs passed, seven skipped. On both Linux architectures Files passed 88 cases and Preview passed 13. Kit dependencies must land first.
- 2026-12-23T12:34Z checked: Move a file and a folder with exact names between two generated directories. Show both listings update without a watcher event and any affected subfolders are rechecked.
- 2026-12-23T12:34Z checked: Check the actual Kit call with generated Linux fixtures and land on passing checks on both architectures. Do not wire it to real user actions.
- 2026-12-23T12:34Z done

## Result

Landed in d3a1ecfb6 after T726. Checked generated Linux moves of a file and a folder, refusal on conflict and refresh of both listings without watcher events on both architectures.

This is the operation under the UI. Cross-volume transfers and the T797 presentation remain separate.
