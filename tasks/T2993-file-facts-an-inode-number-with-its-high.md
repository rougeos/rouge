---
id: T2993
title: File facts: an inode number with its high bit set does not match Node's reading of the same file
status: in-progress
owner: t-file-facts
area: kit
created: 2027-01-01
updated: 2027-01-01T04:29Z
parent: T103
---

## Goal

Let an app compare what openRegularFile said of a file with Node's own reading, as its notes tell it to.

Kit gives ino without a sign. Node's stat with bigint gives it with one. For a number with the high bit set the two differ, so the same file looks replaced.

Found in Preview on image 37: about half of the documents given through the document portal were refused as changed, since the portal's numbers use that bit half of the time. Preview now reads both with Node (acb2354515 on kit/t103-image37). Files compares the two in readOpenAccess and where it makes thumbnails; its folders have small numbers, so nothing is seen there.

## Done when

- [ ] FileFacts from openRegularFile equal Node's bigint stat of the same file, also for an inode number above 2^63, in ino and dev.
- [ ] Quick Look's picture reader and other users in kit are checked for the same comparison.

## Log

- 2027-01-01T04:29Z assigned: t-file-facts
- 2027-01-01T04:29Z started
