---
id: T3080
title: File operations: what Files had to go around when it copies a folder
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T17:05Z
---

## Goal

Copying a folder in Files (T3072) works, but needs four things that the framework does not offer. Files goes around them today. None blocks it.

- `setTimes(folder, atimeNs, mtimeNs)`: today Node's own calls, good to about a microsecond.
- `openFolder(parent, name, { noFollow: true })`: today a link that stays inside is followed, and Files compares identities.
- `copyWithoutReplacing` with the new file's identity in its answer: today asked right after, with a short gap.
- `readEntries(folder)`, `readLink(folder, name)`, `makeLink(folder, name, text)`: today through a path in `/proc`.

## Done when

- [ ] Times of an open folder or a link are set to the nanosecond
- [ ] openFolder can refuse every link, also one that stays inside
- [ ] copyWithoutReplacing answers with the new file's identity
- [ ] An open folder's entries are read, and a link in it is read and made, without a path through /proc
- [ ] Files uses them, and what it did around them is gone
