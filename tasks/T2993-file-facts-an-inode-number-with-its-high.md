---
id: T2993
title: File facts: an inode number with its high bit set does not match Node's reading of the same file
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T07:52Z
parent: T103
---

## Goal

Let an app compare what openRegularFile said of a file with Node's own reading, as its notes tell it to.

Kit gives ino without a sign. Node's stat with bigint gives it with one. For a number with the high bit set the two differ, so the same file looks replaced.

Found in Preview on image 37: about half of the documents given through the document portal were refused as changed, since the portal's numbers use that bit half of the time. Preview now reads both with Node (acb2354515 on kit/t103-image37). Files compares the two in readOpenAccess and where it makes thumbnails; its folders have small numbers, so nothing is seen there.

## Done when

- [x] FileFacts from openRegularFile equal Node's bigint stat of the same file, also for an inode number above 2^63, in ino and dev.
- [x] Quick Look's picture reader and other users in kit are checked for the same comparison.

## Log

- 2027-01-01T04:29Z assigned: t-file-facts
- 2027-01-01T04:29Z started
- 2027-01-01T04:41Z Tried on Node 26.15.1 with a FUSE folder (inode numbers from 2^63 up): fstat and stat with bigint give them negative. Red: the new Rust test (hosted run gh-53089054355) and openRegularFile of the old module against fstat.
- 2027-01-01T04:48Z Fixed on kit/file-facts at 8ecf51ada0: facts dev and ino are signed, as Node's.
  - Green on arm64 (gh-53089839505) and x86_64 (gh-53089849144): Rust open tests, @rouge-kit/fs 94 of 94, also with TZ=UTC; type check and notices.
  - The rebuilt module on the FUSE folder agrees with fstat and stat for numbers from 2^63 up (arm64).
  - Not run: a whole kit workflow; the document portal itself.
- 2027-01-01T04:48Z checked: FileFacts from openRegularFile equal Node's bigint stat of the same file, also for an inode number above 2^63, in ino and dev.
- 2027-01-01T04:48Z checked: Quick Look's picture reader and other users in kit are checked for the same comparison.
- 2027-01-01T04:48Z Coordinator: read and joined into the small build after the 89th (kit/joint-89b). Not tried: a document from the real portal; Apps' Preview on the next image shows it.
- 2027-01-01T04:48Z assigned: kit-coordinator
- 2027-01-01T07:52Z done

## Result

On main in the small build after the 89th (58d9383cfd), green on both processors. The facts of openRegularFile have the same signed numbers as Node's stat. Not tried: a document from the real portal; Preview on the image shows it.
