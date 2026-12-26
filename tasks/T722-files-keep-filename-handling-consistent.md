---
id: T722
title: Files — Keep filename handling consistent across restore and file operations
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:34Z
parent: T718
---

## Goal

Keep typed names distinct from internal keys for Linux byte names. Use the same validation wherever a given kind of input appears. Restore should never silently open another file when a name cannot be represented.

Start from T718’s comparison of restore, create, rename, Save and opening once. Preserve the existing format and valid selections. Coordinate with the changes on T706, T713 and T715.

## Done when

- [x] Reproduce the differing treatment of an unpaired surrogate and check valid pairs, separators, dot names, NUL, literal escapes and byte keys.
- [x] Use a shared rule in the affected entry points. An invalid value must not silently become a different selection or a file operation. Preserve readable existing window records.
- [x] Review against the completed Files branches and land after hosted checks on both architectures.

## Log

- 2026-12-23T10:26Z started
- 2026-12-23T10:27Z Reproduced with temporary SQLite and both an unmatched high and low surrogate at 687418719. FolderCache rejects the name and create/rename refuse it. FilesWindows accepts the selection unchanged as JSON. A plain path returns as bad� after writing bad plus either half, which aliases a different real filename.
  - Reject invalid values at save and restore before conversion, retaining unreadable rows unchanged. An already converted path is indistinguishable from a valid literal replacement character. Any attempt to infer which records to modify would risk losing a valid name.
- 2026-12-23T10:28Z The new restore case failed before the change on windows.create. It now passes, including exact byte keys and literal escapes, dot names, valid pairs, literal U+FFFD, combining characters, separators and NUL. Repeating the original probe refuses all four saves.
- 2026-12-23T10:28Z checked: Reproduce the differing treatment of an unpaired surrogate and check valid pairs, separators, dot names, NUL, literal escapes and byte keys.
- 2026-12-23T10:29Z Signed branch kit/t722-files-names at 0fe4eefa7 from 687418719. Files typecheck and whitespace checks passed. macOS passed 41 checks with ten Linux-only skips, including refusal of malformed stored JSON followed by a successful open of a different key. Preparing a separate combined check for the pending branches.
- 2026-12-23T10:29Z checked: Use a shared rule in the affected entry points. An invalid value must not silently become a different selection or a file operation. Preserve readable existing window records.
- 2026-12-23T10:30Z The scratch integration used T706 and T707 at def540fd8, T715 and T716 at 8b601d791 and T713 at d29cae876. The shared rules preserve T716 nameKey. Two overlapping imports and T707’s exported isTextName need resolution. Save imports its text rule from byteNames. Open Once should validate each parent and final key with isNameKey.
  - Typechecking the mixed main and candidate Kit packages failed on native declarations. An isolated package tree combining the two declaration sets from 8e415b32e and 49c6d908e typechecks for Files. No Kit branch or shared checkout changed.
- 2026-12-23T10:31Z Reviewed 0fe4eefa7 and the combined changes prepared against the pending readers, dialogs and one-time opener. The stored-key check still accepts canonical byte keys and real replacement characters. A malformed window cannot cause a write to a different filename. The failure case leaves the old row intact and opens a separate valid window.
  - The staged Files branches have overlapping imports. Integrate and check those together once the upstream changes have passed.
- 2026-12-23T10:31Z With all packages aligned in the scratch copy, Files typechecked and the combined controller suite passed 77 checks, with 15 Linux-only skips on macOS. Sent patch and head in #4919 for review. No hosted checks yet.
- 2026-12-23T10:33Z blocked: Reviewed the shared validation fix. Integration awaits the pending Files reader, dialog, folder and opener changes. Check the combined imports and run on both Linux architectures before landing.
- 2026-12-23T11:07Z unblocked: Resuming on the combined reader, dialogs, folder destinations, selection and move branch. Keeping the opener and thumbnail adaptations separate until those changes settle.
- 2026-12-23T11:08Z Signed local merge ea98aa3fe matches the clean merge tree for def540fd8, bd1be0440 and 8b601d791. No Kit changes. Reproduced both unmatched halves in SQLite on that merge. The path came back with U+FFFD and the selection still held the invalid value.
  - The regression failed on the original create. With the shared typed-name and key rules, all four invalid saves were refused. Save As now takes the same typed rule directly from byteNames. Staged Kit at 8ec34cacb, which includes dd484193a, separately for types and tests.
- 2026-12-23T11:09Z Signed local change 961ae7d65 on kit/t722-files-integration, immediately after ea98aa3fe. Five paths in Files. The typed-name rule and byte-key validation live in byteNames, shared with folderCache, dialogRequest and windowState. Added the SQLite regression in windowState.test.mjs. No schema or data conversion.
  - Typecheck, whitespace and full macOS Files suite passed with staged Kit 8ec34cacb including T726 and T690. 67 passes, 21 skips. The clean merge with 2b8d7ef98 produced tree 741f59da9. Its typecheck and full macOS suite passed with the staged T102 and T726 packages. 86 passes, 23 skips. Their Kit docs overlap was outside the package trial. No Kit changes on this branch.
  - Staged the T711 import resolution and T713 key validation separately in the scratch folder. The original branches remain unchanged. No push or hosted run.
- 2026-12-23T11:09Z blocked: Signed 961ae7d65 is ready on the combined Files base. Waiting on the related Files landings and hosted checks on both Linux architectures. The staged Mac suites passed.
- 2026-12-23T11:14Z unblocked: Running a focused arm64 Linux check with real SQLite, generated names and the combined Files tree. No workflow or native build.
- 2026-12-23T11:15Z Submitted one arm64 Linux run under the shared lock at 11:15:18 UTC with a 650s bound. Using the 741f59da9 combined Files tree, a fresh on-disk SQLite database in the sandbox and generated Home names. Includes seven distinct names, six invalid attempts, preserving a malformed stored row, and the focused window state tests.
- 2026-12-23T11:16Z Linux arm64 started at 11:16:13 UTC after 55s in the shared queue. One second elapsed. The isolated SQLite trial closed and reopened the database with all seven generated names exact. A literal replacement character, a literal escape, a raw invalid byte, composed and decomposed accents, a dotfile and a valid pair all resolve separately. Six invalid create or save attempts were refused, and the unreadable row remained untouched.
  - The window suite passed 21 of 22. Only the rename requiring Kit’s native module was skipped. The exact production Files tree can be reproduced by applying the two-path T727 delta and then 961ae7d65 to b809c65b1. Checked that sequence in a separate copy.
- 2026-12-23T11:16Z blocked: Local SQLite verification passed. Awaiting the T727 landing and hosted checks on both Linux architectures.
- 2026-12-23T11:17Z Reviewed the five changed files and generated SQLite results. A non-UTF-8 name, an actual replacement character and the literal escape stay distinct. Invalid saves leave both valid and unreadable rows intact. The arm64 run passed 21 checks, skipping native rename.
- 2026-12-23T11:18Z Prepared local kit/t722-files-move-names at 8c4ef6ee417293cd997c67bb2364296cc5d9879d with T727 and main. The Files tree matches the reviewed 961ae7d65. Checking whether this can share a hosted run with T727.
- 2026-12-23T11:28Z Pushed 8c4ef6ee4 to kit/t722-files-move-names with no separate workflow. The Files tree is identical to 961ae7d65 and merges with Kit T726 at 1d50f40bd and Preview T738. Kit has the choice of including it with T727 or on the following run.
- 2026-12-23T11:37Z Joint run 51322407810 started at 11:35 UTC on 953067770. Confirmed that Files matches 8c4ef6ee4 including T727, and Preview matches abb3474af. Kit lands T726 and T757 first. Check the individual Linux jobs by 12:21 UTC.
- 2026-12-23T11:46Z Open Once now validates all parent components and the leaf with isNameKey in a separate local integration for T713 at d8d9c5083. Exact nested bytes and literal escape names reached the controlled host independently. All 23 malformed paths were refused before handoff. The shared workflow branches remain unchanged.
- 2026-12-23T12:15Z The arm64 job on 953067770 passed all 88 Files cases. The x86_64 build was in progress at 12:13 UTC.
- 2026-12-23T12:21Z At 12:20 UTC x86_64 had built successfully. Six jobs were running. Asked Kit once for the handoff on 51322407810 and the dependencies at the planned check.
- 2026-12-23T12:28Z Read both Linux unit jobs of 51322407810. Each passed 88 Files and 13 Preview cases. Two x86_64 behaviour jobs were still running at 12:27 UTC.
- 2026-12-23T12:30Z Read all jobs of 51322407810 on 953067770. All 19 executed jobs passed, seven skipped. On both Linux architectures Files passed 88 cases and Preview passed 13. Kit dependencies must land first.
- 2026-12-23T12:34Z checked: Review against the completed Files branches and land after hosted checks on both architectures.
- 2026-12-23T12:34Z done

## Result

Landed in d3a1ecfb6. Files now checks exact file names before conversion in saved state, dialogs and file operations. Both Linux runs passed with literal escape names, raw byte keys and invalid input.
