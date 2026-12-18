---
id: T144
title: File index service for the quick launcher's file search (D174)
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T06:45Z
---

## Goal

A service of the base system that indexes the files of a signed-in user so that the quick launcher (D174) finds a file on disk at once. Design first: what is indexed (names only at first, or contents too), where the index lives inside the user's encrypted folder so that it is never readable while the user is signed out, how changes are followed without scanning (and what a scan costs in battery and disk when one is needed), what is left out (other users, system files, caches, app-private data, network shares such as SMB), how apps' sandboxing applies to results, and the query interface the desktop calls with its speed target.

## Done when

- [ ] A design with measurements of the candidates on a large folder (time to first index, cost of following changes, query time), put to the owner where it is a product choice (Q168)
- [ ] The index service in the image, per user, inside the user's folder, with tests
- [ ] A query interface the desktop's launcher uses, meeting the agreed speed

## Log

- 2026-12-18T05:18Z The owner, the same day: "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up." Speed is the first constraint of the design (D174): targets with numbers, measured in every build, and a source that cannot answer within the target is not added to the list
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
- 2026-12-18T05:46Z started
- 2026-12-18T05:59Z Prototypes under build/file-index (untracked): Rust tool with a home-folder generator, a getdents walker, a btrfs tree-search catch-up, fanotify and inotify probes, five name-index candidates and an IPC round-trip bench. Test bed in the OS build machine: a LUKS2 image (4096-byte sectors) holding btrfs with user, apps and config subvolumes, mounted as spec 26 does
- 2026-12-18T06:26Z Measured on 1.08M entries (84k folders) in a LUKS2+btrfs image, loaded shared build machine: full walk as the user, names only, cold 1.0-1.1 s on 8 threads, 2.2-3.2 s on one (587 MB of metadata read), warm 0.22-0.31 s. btrfs tree search since generation N+1 (root only) followed by re-reading only the changed folders gave a table identical to a fresh walk after 10,000 mixed changes (creates, deletes, renames, a folder rename): cold 1.0-2.0 s and 300 MB for 10,000 scattered changes, 0.28 s for 1,000, 0.07 s for 100, under 1 ms for none
- 2026-12-18T06:26Z fanotify: a filesystem mark needs root and must go through the top-level mount (EXDEV through the user subvolume, EPERM unprivileged; mount marks refuse name events), confirming spec 09. 10,000 changes gave about 17,000 events, no overflow; a listener that opens each folder from its handle, stats the name and appends a journal record used 0.10-0.20 s of CPU per 10,000 changes. Events of other subvolumes (apps) arrive too and are dropped by the subvolume id in the handle. relatime makes folder reads change inode transids: the catch-up filters by ctime, and noatime on the user folder is proposed
- 2026-12-18T06:45Z Name index candidates on 1.08M entries (quiet machine, 9 threads): plain parallel scan of the 23 MB lowercased name buffer p50 0.6-2.2 ms, p99 1.2-2.9 ms for 1-, 3- and 8-character queries (all matches scored, top 50 kept); trigram postings (0.5 s build, 26 MB as delta varints) p50 0.02-0.26 ms, p99 0.8-1.2 ms for 3+ characters; SQLite FTS5 trigram 5.9 s build, 115 MB, 117 ms for 1-2 characters; tantivy 3-gram 2.2 s, 37 MB, p99 10 ms for 3 characters; fuzzy (nucleo) over all names 11-14 ms p50, 22-30 ms p99. At 5M entries (table replicated): trigram p99 5-6 ms, scan 3+ chars p99 5-7 ms, 1 char 10-15 ms. Query round trip: Unix seqpacket socket about 1 us, D-Bus through the broker 236 us p50 and 350-440 us p99. inotify: 89,448 watches, about 10 MB unreclaimable kernel memory (113 B each) plus the pinned folder inodes
