---
id: T722
title: Files — Keep filename handling consistent across restore and file operations
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:31Z
parent: T718
---

## Goal

Keep typed names distinct from internal keys for Linux byte names. Use the same validation wherever a given kind of input appears. Restore should never silently open another file when a name cannot be represented.

Start from T718’s comparison of restore, create, rename, Save and opening once. Preserve the existing format and valid selections. Coordinate with the changes on T706, T713 and T715.

## Done when

- [x] Reproduce the differing treatment of an unpaired surrogate and check valid pairs, separators, dot names, NUL, literal escapes and byte keys.
- [x] Use a shared rule in the affected entry points. An invalid value must not silently become a different selection or a file operation. Preserve readable existing window records.
- [ ] Review against the completed Files branches and land after hosted checks on both architectures.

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
