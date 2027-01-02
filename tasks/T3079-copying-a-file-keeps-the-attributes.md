---
id: T3079
title: Copying a file keeps the attributes attached to it
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T21:48Z
---

## Goal

Files copies a file with its content, its times and its mode. Extended attributes are dropped, for example where a download came from. This is a known gap in the framework's copy (`kit/packages/fs/README.md`), not a decision.

It matters most for a move between two volumes: that is a copy, and the first file goes away afterwards. What was attached to it is then gone for good.

Found by Apps while building Copy and Paste in Files (T3072).

## Done when

- [x] A copied file and folder keep what people and apps attached to them (the user attributes); what the target's file system cannot hold is said, not dropped in silence
- [x] Which attributes are never carried over (security, trusted, system) is written down with the reason, and whether access lists are kept
- [x] A file with holes takes no more room as a copy than it did, or the reason why not is written down
- [x] Checks on both processors that are red before, with a move between two volumes too

## Log

- 2027-01-01T17:06Z From Apps: Files does not move between two volumes today. It says so and starts no copy, so no original is removed and nothing is lost for good. The attributes are missing on copies alone. The move between disks (D548) waits for this task
- 2027-01-01T17:54Z started
- 2027-01-01T17:54Z Given to an agent on kit/t3079-copy-attributes, for desktop 94. First it is settled which attributes are carried over and what happens to access lists
- 2027-01-01T17:56Z Read the copy code: no way of copying on Linux carries extended attributes (read and write, and shared data, alike); on macOS the clone keeps them and the written copy does not. Started a trial of what cp, the shared copy and each file system keep (run 53176656734)
- 2027-01-01T17:57Z Trial run 53176656734 (btrfs, ext4, tmpfs, FAT): our kind of copy brings no attribute, the shared one too; cp -a and mv keep the user attributes and access lists; FAT takes none; ext4 refuses a value of 16000 bytes and btrfs one of 65536 bytes with 'no space'; a value cannot be set after the file is made read only. Proposal for names, access lists and the answer sent to the coordinator; going on with the user attributes
- 2027-01-01T17:57Z Settled: a copy keeps what people and apps attached (user attributes) and the access list. Rights of the system's own kind are never carried over. Where the target cannot hold them, the copy is made, is never more open than the first file, and the answer says what was not kept. Folders get a call of their own
- 2027-01-01T18:08Z On kit/t3079-copy-attributes (8186562734): the copy's permissions come from the access list; attributes (user.*) and the access list come with a file, a new copyAttributes does the same for a folder, the answer has notKept; a file with holes takes no more room as a copy
  - Not carried: security.*, trusted.*, system.* other than the access lists, and the document portal's names. Access lists are kept, by the coordinator's word
  - Checks, each condition broken on purpose, and the package's checks running on both processors
- 2027-01-01T18:28Z A copy whose group is another than the first file's gives the group and others what both had; where an access list cannot be set the copy is the owner's alone. Each condition broken on purpose was red on arm64 (run 53178143171), though one test of names was wrong there; run again on both processors with it mended. Package checks 95 of 95 with the built module (run 53178155987)
- 2027-01-01T18:48Z The file operations' checks pass on macOS, 95 of 95 (run 53181748548): there the written copy does not keep holes, and the docs say so. A full kit run of the branch is going (53181394630), with the breaking on purpose on both processors
- 2027-01-01T19:02Z The first full kit run (53181394630) found three reds of this branch: Files' stand-in answers had no notKept, the interface lists were not written again, and a file with holes sent to exFAT was filled in one uncounted step. All three mended (2feab32284): holes are kept only where the destination keeps them. New full run 53184729103
- 2027-01-01T19:48Z Full kit run 53185566776 of d0a2fed535: every arm64 job passed (fs-volumes 24 of 24, with btrfs, ext4, FAT, exFAT and a volume without attributes); the x86_64 jobs are running
- 2027-01-01T20:04Z checked: A copied file and folder keep what people and apps attached to them (the user attributes); what the target's file system cannot hold is said, not dropped in silence
- 2027-01-01T20:04Z checked: Which attributes are never carried over (security, trusted, system) is written down with the reason, and whether access lists are kept
- 2027-01-01T20:04Z checked: A file with holes takes no more room as a copy than it did, or the reason why not is written down
- 2027-01-01T20:04Z Read by the coordinator at d0a2fed535, every line, and joined into desktop 94. The whole run on x86_64 is still going; the one on arm64 is green
- 2027-01-01T20:29Z checked: A copied file and folder keep what people and apps attached to them (the user attributes); what the target's file system cannot hold is said, not dropped in silence
- 2027-01-01T20:29Z checked: Which attributes are never carried over (security, trusted, system) is written down with the reason, and whether access lists are kept
- 2027-01-01T20:29Z checked: A file with holes takes no more room as a copy than it did, or the reason why not is written down
- 2027-01-01T20:29Z checked: Checks on both processors that are red before, with a move between two volumes too
- 2027-01-01T20:29Z Ready for review: kit/t3079-copy-attributes at d0a2fed535. Full kit run 53185566776 green, every job on both processors, no failure; the file operations' checks also pass on macOS (run 53184733785)
  - Each condition was broken on purpose and seen red, on both processors (runs 53181388838, 53181391564, 53184722441, 53185532310). A move between two volumes does not exist yet: checked as a copy to another volume whose first file is then removed
  - On macOS a written copy does not keep holes; the docs say so
  - Apps: Files' folder copy should call copyAttributes and set no folder mode itself, and read notKept
- 2027-01-01T20:30Z The whole run on both processors and on macOS is read by the coordinator: no red. The three rules that go beyond the brief are accepted, as each makes a copy stricter and none more open. Lands with desktop 94
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5), green on both processors. Open until it has been seen on image 44
