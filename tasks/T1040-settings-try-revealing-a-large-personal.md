---
id: T1040
title: Settings — Try revealing a large personal file in Files
status: done
owner: Settings storage agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:02Z
parent: T802
---

## Goal

Find out what Settings can safely do when a person chooses Show in Files in Storage. A name on screen can refer to several different files, and an old measurement can outlive the file.

Use generated personal files and the current readers. Report what a real folder request can prove and what still needs support from the system or Kit. Keep the design review in T802.

## Done when

- [x] Follow a generated reading through the Storage calculation and check what the existing Files launch and selection paths actually accept. Distinguish opening the folder from selecting the right entry.
- [x] Exercise duplicate names, a changed or missing entry, a refused folder and two requests in succession. Include filenames that do not round trip through display text. Check existing work in the open Files window on refusal.
- [x] Record the results, the limits of the trial and any missing interfaces. Use only generated data, with no new access or persistent changes to either app.

## Log

- 2026-12-23T20:57Z started
- 2026-12-23T20:58Z Compared main 6d23b567f and joint-e0 561377b63 with T663 b54c1edc3, which merges that joint tree and accepts byte paths. The storage reading has a row ID, folder and name labels and sizes. It declares no exact entry identity. Checking native proof and queued launches on generated data.
- 2026-12-23T21:00Z T663 pilot with ten measured files passed. Two pairs have identical visible fields except ID. Rebuilding a path from the displayed folder opened a sibling. Delivering the exact bytes through the candidate reached the right folder but selected nothing. Separate proof from native identifyEntries confirmed seven unchanged entries and withheld a missing file, a same-size replacement and the same hard-linked file in a replaced parent.
- 2026-12-23T21:00Z checked: Follow a generated reading through the Storage calculation and check what the existing Files launch and selection paths actually accept. Distinguish opening the folder from selecting the right entry.
- 2026-12-23T21:00Z checked: Exercise duplicate names, a changed or missing entry, a refused folder and two requests in succession. Include filenames that do not round trip through display text. Check existing work in the open Files window on refusal.
- 2026-12-23T21:00Z All three snapshots passed on Linux arm64. Six refused requests and a same-folder open preserved the window key, SQLite row including selection proof, search and navigation flags. Two accepted launches visited in order, and a refusal after acceptance left that visit intact. Opening the changed file’s parent succeeded with nothing selected. An edit in place preserved identity despite the changed size.
  - The caller answers and bus delivery were controlled. Real Kit JavaScript, Files startup and cache, native identities and SQLite were used with generated data. Main and joint-e0 reject a byte folder at the Files boundary. T663 carries it, still without an entry selection.
- 2026-12-23T21:01Z Need an exact Home-relative byte target and comparable parent and child evidence bound to the T803 reading, or a scoped reference resolving to them. A Kit reveal request needs the Files outcome. Ordinary Open cannot confirm a selection.
  - Files can compare its current listing before a single guarded visit. Same-folder visits need explicit selection and handling of filters. No installed launch, atomic commit or scrolling claim. Replay and limits ready for Apps review.
- 2026-12-23T21:01Z checked: Record the results, the limits of the trial and any missing interfaces. Use only generated data, with no new access or persistent changes to either app.
- 2026-12-23T21:01Z blocked: Waiting for Apps review of the offline trial and coordination of the missing interfaces.
- 2026-12-23T21:02Z done

## Result

I reviewed the three Linux arm64 runs. Using the display label opened a different directory. Exact bytes worked for the parent on T663. A folder launch still says nothing about selecting the item.

With separate evidence from the original reading, Files confirmed seven originals and withheld a missing file, a replacement and a hard link in a replaced parent. Six refusals left the existing window intact. Delivery and caller responses were controlled.

OS T803, Kit T1041 and Apps T1042 cover the remaining work. This trial changed no installed behavior.
