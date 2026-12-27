---
id: T1019
title: Files — Accept a launched folder by its exact bytes
status: done
owner: Files launches agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T118
---

## Goal

Kit T663 will hand a file or folder name that is not UTF-8 to an app without converting it to text. Prepare Files to accept exactly one folder in Home, using the same byte-preserving path as a folder hint in T954.

A path names the actual folder. Keep its display label separate. A real replacement character in a name is ordinary text.

## Done when

- [x] Exercise Files launch and navigation with a real Linux folder whose name is not text, a literal replacement character and a name that looks like an escape. Keep zero, multiple, outside, parent, link, missing and malformed requests refused.
- [x] Check delayed and canceled launches and the exact restored folder. Verify both Linux targets with Kit T663 before closing. Keep Preview presentation and the native launch encoding with their own tasks.

## Log

- 2026-12-23T20:16Z Kit accepted the path type in T663. The Kit branch changes the paths parameter in startFiles.tsx and Apps reviews that change. The Apps patch here covers FolderCache.prepareRequest and the launch checks. The existing folder hint already validates byte paths in Home.
- 2026-12-23T20:17Z started
- 2026-12-23T20:18Z prepareRequest currently refuses all bytes before prepareFolderHint. Reusing that Home and listing check, with a guard for a single text or Uint8Array value. The navigation probe applies onVisit, while the launch probe can exercise startup and reopening with a saved key.
- 2026-12-23T20:18Z Linux arm64 in a private network namespace with existing dependencies and shared locks passed scoped Files types and 125 checks without skips. The launch probe reopens the raw-byte folder by its SQLite window key. Navigation reached unique directory contents for the non-UTF-8 name, U+FFFD and the literal escape. Tightening the delayed request check to assert cancellation directly.
- 2026-12-23T20:19Z checked: Exercise Files launch and navigation with a real Linux folder whose name is not text, a literal replacement character and a name that looks like an escape. Keep zero, multiple, outside, parent, link, missing and malformed requests refused.
- 2026-12-23T20:19Z Final scoped Files type check and 125 of 125 Linux arm64 checks passed in folderCache, navigation, launches and windowState. A held, already resolved directory read is aborted by navigation to Photos. Its late delivery leaves history intact. The diff check is clean.
  - The controlled launch callback covers byte and text paths. T663 still owns native delivery and the startFiles parameter. Both Linux targets on the combined tree remain open. Four-file patch ddc27a05dadc sent for review, no commit.
- 2026-12-23T20:19Z blocked: Awaiting Apps review and T663 joint checks on both Linux architectures.
- 2026-12-23T20:19Z Reviewed the tests and implementation. Verified the signed commit against the approved diff and sent c8942f55f to the Kit T663 author for the combined tree.
- 2026-12-23T20:19Z blocked: Waiting for the T663 type change in startFiles.tsx, review of the combined tree and the two Linux checks.
- 2026-12-23T20:19Z Signed local commit c8942f55f9a7f27b152bf4e34761471ebcb2bb2e on kit/t1019-files-bytes after review. Verified the SSH signature against the configured public key, parent 642f02018 and identical four-file binary diff ddc27a05dadc. No push.
  - Waiting for Kit T663 to join native delivery and check the combined tree on both Linux targets.
- 2026-12-23T20:20Z blocked: Waiting for Kit T663 integration and joint verification on both Linux targets.
- 2026-12-23T20:22Z Kit confirmed that c8942f55f will go in with T663. This change depends on that branch for actual desktop delivery.
- 2026-12-23T20:49Z Checked kit/t663-names at 93401dd0a. The exact four-file patch from c8942f55f is in 136d0040a. The one-line change in startFiles accepts text or Buffer. The merged launch tests keep both the byte-name restore and T1015 resize cases.
  - Sent the review to Kit. The joint checks and landing remain open.
- 2026-12-23T20:54Z Compared b54c1edc3 with 93401dd0a and the combined 561377b63. The five launch files and four T1027 transfer files match their respective inputs. Kit reports the earlier x86_64 run passed 196 launch checks. The merged arm64 check and combined verification remain open.
- 2026-12-23T22:49Z Checked Kit T663 on main in e4faa8c72. Files receives the byte path. Preview’s existing source and the T910 trial accept strings and byte arrays. The arm64 unit log keeps a non-text parent and filename distinct from lookalikes. Installed Preview registration remains separate.
- 2026-12-23T23:18Z On main in e4faa8c72. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Check delayed and canceled launches and the exact restored folder. Verify both Linux targets with Kit T663 before closing. Keep Preview presentation and the native launch encoding with their own tasks.
- 2026-12-23T23:18Z done

## Result

Files accepts Kit’s Linux folder path as exact bytes and reopens the same folder even beside a literal lookalike. The checks covered delayed launches and shutdown.
