---
id: T2421
title: External disks: read who else has a disk open
status: done
owner: t2421-disk-reader
area: kit
created: 2026-12-28
updated: 2026-12-29T04:43Z
parent: T2305
---

## Goal

Several people can soon have one external disk open together (T2305, section 7). The service then says for each disk who else has it open, who asked for an eject, and who still holds a volume.

Our reader (`kit/packages/system`: `disks.ts`, `disksState.ts` and its stand-in for tests) takes `used_by` as "not yours" today. With the new service that is wrong for somebody who has the disk open too.

The interface is a draft of the base's: commit ca5afe524, `os/services/disks/com.rougeos.Disks.varlink` and its examples. Without the word `shared_open` in the service's file nothing changes, so the reader can land at any time before the service.

What a person reads in Files about it is a piece of its own, with the apps' coordinator, after this.

## Done when

- [x] The reader gives apps who else has a disk open, who asked for an eject and who still holds a volume, and keeps today's meaning for a service that does not say shared_open
- [x] The stand-in service of the tests has every example of the service's own list, the eleven new ones too, and Files' tests can use it
- [x] On main before the service's change lands (2026-12-30 at the earliest), with its change note, and the apps' coordinator told

## Log

- 2026-12-28T15:39Z assigned: t2421-disk-reader
- 2026-12-28T15:39Z started
- 2026-12-28T15:46Z Reader, stand-in, tests, change note and README written and pushed (kit/t2421-disk-reader, 509a47a5d).
  - Plain tests pass on the Mac; hosted job gh-52329366324 runs the ones that need the native module, and Files' folder tests.
  - Last step after the base lands these words: copy its examples into disks-examples.jsonl and delete disks-next-examples.jsonl.
- 2026-12-28T15:55Z Ready for the coordinator's reading: kit/t2421-disk-reader, head 0bab5f6de.
  - Hosted job gh-52330092214: disk tests 63 pass, 0 fail, 1 skipped (the landed-words comparison); Files' folderCache.test 57 pass. Eight faults put back there, all caught; older-unnamed, names-printed and the examples comparison tried on the Mac.
  - kit.yml's paths now have os/services/disks/examples.jsonl.
  - Last step after the base lands these words: copy its examples into disks-examples.jsonl and delete disks-next-examples.jsonl.
- 2026-12-28T15:55Z checked: The reader gives apps who else has a disk open, who asked for an eject and who still holds a volume, and keeps today's meaning for a service that does not say shared_open
- 2026-12-28T15:55Z checked: The stand-in service of the tests has every example of the service's own list, the eleven new ones too, and Files' tests can use it
- 2026-12-28T16:00Z Coordinator's two changes are in, head c41d5fea4: a disk that is another's alone is never free to take out, and a NotEjected that is not understood rejects nothing.
  - Hosted job gh-52331131208: disk tests 64 pass, 0 fail, 1 skipped; Files 57 pass. Both faults caught.
- 2026-12-28T17:17Z checked: On main before the service's change lands (2026-12-30 at the earliest), with its change note, and the apps' coordinator told
- 2026-12-28T17:17Z done
- 2026-12-29T04:36Z The last step is ready on kit/t2421-own-examples: the disks' tests read the base's own examples, one copy instead of two. It goes on main right after the base's twenty-fourth joint branch.
- 2026-12-29T04:43Z The last step is green with the native module too: 68 tests of 68 (gh-52450032114).

## Result

On main with the 64th build (642944739), ahead of the service's change. An app can read who else has a disk open.
