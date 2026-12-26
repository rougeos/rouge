---
id: T738
title: Preview — Read only the document handed to the viewer
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:34Z
parent: T710
---

## Goal

Give the T710 controller a real, read-only source for the path handed to the viewer. Use Kit’s regular-file operation where supported and ask Kit or OS about any gap in reading an already granted document. A page change must not silently substitute another document under the same name.

Keep the source independent of the window count, initial size, installation and general grant policy. Use only generated files in an isolated trial. No changes to a launch route or a sandbox.

## Done when

- [x] Check the exact granted name, regular files, an unavailable or changed document and cancellation. Do not enumerate siblings, edit the document, or request access to a broader folder.
- [x] Use generated inputs with T710 to check two documents, a page change and closing while a read is pending. Count open handles and verify every handoff and release.
- [x] Identify what can be checked with the actual Kit operation and what requires the T701 image trial. Review the source before integration and land only verified code.

## Log

- 2026-12-23T10:59Z started: Checking whether Kit can read and pin the exact document handed to Preview, including portal and byte names, using only generated inputs. No launch or grant changes.
- 2026-12-23T11:00Z The T690 operation accepts an open parent directory and one exact name as text or bytes. Kit launch currently hands apps an array of strings. T701 confirmed a selected path in a per-document portal directory. It did not test whether Preview may open that parent as a directory without any broader grant.
  - Asked Kit and OS to confirm that boundary and how launch treats non-text names. Keeping the proof isolated. No fallback access or permission changes.
- 2026-12-23T11:01Z Kit confirmed the single-file operation is supported. Open only the supplied parent with O_DIRECTORY, O_NOFOLLOW and O_RDONLY, hand Kit the exact final name, and close both handles on every refused or abandoned attempt. The bus rejects invalid UTF-8 as NotText, and command-line starts reject names that might contain lossy replacements.
  - No matching native T690 host exists locally. Kit’s JavaScript operation can be checked against a controlled host and generated descriptors. Whether the per-document portal directory and pinned file can be opened through this operation still needs the T701 image trial.
- 2026-12-23T11:04Z The isolated T690 and T710 check opens two generated documents with identical names under separate per-document parents. A page change on the original works. Replacing the first by a same-sized file stopped page three before the picture reader. The other document kept its own page and late close released its handle and picture once.
  - Ten checks passed through Kit’s JavaScript wrapper and the generated stand-in. Adding overlap and cancelled-first coverage before copying anything to the work branch.
- 2026-12-23T11:04Z Twelve macOS checks passed against Kit T690’s JavaScript interface with generated file handles. The cancelled first open returned before the next and could not set the document version. An overlapping older open finishing last could not replace the version handed to the reader. All eleven file handles across the two cases closed once.
  - Added a native-only check for the matching Kit module. It was skipped explicitly. The task still needs the actual portal image and a native host before reporting those parts as verified.
- 2026-12-23T11:05Z Local signed commit e79e97a6b on kit/t738-preview-source from 092de9429. T710 is unchanged. The app and lockfile each add only the existing Kit fs dependency. Offline npm output matched after preserving the repository ordering.
  - Typecheck and 12 macOS checks passed against detached Kit dd484193a. One native-only test skipped. The source reopens just the chosen name for each page and compares its device, inode, size, modification and change times with the first active handoff. It stores no grant or open descriptor.
- 2026-12-23T11:05Z checked: Use generated inputs with T710 to check two documents, a page change and closing while a read is pending. Count open handles and verify every handoff and release.
- 2026-12-23T11:06Z A separate generated handle audit covered missing, nonregular, denied, directory close failure, ordinary handoff and cancellation after native open. Six parents and three file handles were closed exactly once. The host verified the requested directory flags and exact final name on each call.
  - The signed Preview files match the isolated copy. A single focused Linux arm64 run is queued under the shared lock. It uses the same controlled host, with a native-only case skipped if the operation is absent.
- 2026-12-23T11:07Z Reviewed e79e97a6b with Kit’s actual openRegularFile contract. The first accepted handoff fixes the document version. Both the parent and file have a close path on cancellation or failure. The controlled macOS run passed 12 cases. The native test requires T690, and the portal directory still needs a real image test with OS.
- 2026-12-23T11:07Z The local Linux arm64 check is queued after two minutes under the shared lock, with a deadline of 11:10:21 UTC. The macOS proof and signed commit are available for integration when T690 lands.
- 2026-12-23T11:08Z Linux arm64 started at 11:08:11 UTC after 140 seconds in the shared queue. Twelve checks passed in 690 ms. Only the native T690 case skipped. No new build.
  - OS separately verified on the lab image that a sandbox without any folder grants can open the per-document parent with the requested flags. Direct openat on its one forwarded file returned a regular file with stable device and inode across a second open, including an accented name with a space. Creation time is unavailable and is not used.
  - Preview never lists the parent or goes looking for other document IDs. The lab trial used direct openat. The native T690 pin then reopen through proc still needs its own check inside Preview’s package.
- 2026-12-23T11:08Z checked: Check the exact granted name, regular files, an unavailable or changed document and cancellation. Do not enumerate siblings, edit the document, or request access to a broader folder.
- 2026-12-23T11:08Z blocked: Local source reviewed. Waiting on T690 for the native check and Preview’s package for the portal handoff.
- 2026-12-23T11:13Z Kit T690 and Preview T710 have landed. Their combined tree at 810fae12e takes the signed patch without conflicts. The isolated checkout on T690 passed typecheck and 12 controlled tests.
  - The existing Mac modules do not match the new Kit inputs. Checking the workflow module once through the standard reuse tool. No local build.
- 2026-12-23T11:13Z The combined tree 5ba774035 merges the local patch into 810fae12e unchanged. Typecheck and all 13 Preview tests passed on macOS, no skips. The native test opened the generated accented name and rejected a same-name replacement and a directory.
  - The standard module reuse tool verified the Mac artifact from 21331ffa1, run 51317206958. No local build. The Linux portal handoff through the native pin remains a package check for T701.
- 2026-12-23T11:16Z Submitted kit/t738-preview-main at abb3474af0aec53dfbc747842b8315e354d27cb3 for the next shared workflow with T726 and T727. Verified 13 macOS passes and zero skips using Kit T690. The package launch with an actual document grant is separate in T701.
- 2026-12-23T11:19Z blocked: The real Kit T690 check passed locally. Submitted abb3474af for the next joint workflow. Awaiting both Linux results. The actual Flatpak handoff remains with T701.
- 2026-12-23T11:37Z Joint run 51322407810 started at 11:35 UTC on 953067770. Confirmed that Files matches 8c4ef6ee4 including T727, and Preview matches abb3474af. Kit lands T726 and T757 first. Check the individual Linux jobs by 12:21 UTC.
- 2026-12-23T12:15Z The arm64 job on 953067770 passed all 13 Preview cases. The second architecture is still running.
- 2026-12-23T12:30Z Read all jobs of 51322407810 on 953067770. All 19 executed jobs passed, seven skipped. On both Linux architectures Files passed 88 cases and Preview passed 13. Kit dependencies must land first.
- 2026-12-23T12:34Z checked: Identify what can be checked with the actual Kit operation and what requires the T701 image trial. Review the source before integration and land only verified code.
- 2026-12-23T12:34Z done

## Result

Landed in 68cdcbc2f. All 13 Preview checks passed on both architectures, including the actual Kit reader, changed documents and pending requests at close.

The installed Flatpak handoff still needs T701.
