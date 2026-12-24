---
id: T803
title: Settings — Account for storage by app, personal files and users
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T23:31Z
parent: T498
---

## Goal

Settings needs a trustworthy storage breakdown. Distinguish physical disk use, capacity available to the active account, large personal files, app programs, data, caches and retained data, shared runtimes, snapshots, Trash and system space.

Start with what the current platform can measure. Never expose another account’s contents. Indicate unknown, shared and inaccessible space. Keep cleanup and account changes separate.

## Done when

- [ ] Identify existing measurements and missing sources. State where physical and logical sizes differ and how to avoid double-counting shared blocks, account images and shared runtimes.
- [ ] Propose a least-access read-only interface and test on generated fixtures. Coordinate needed owner choices on visibility with Apps.

## Log

- 2026-12-23T12:22Z Coordinator: what was measured on the test PC today, and the first piece to build.
  - Reliable now, readable by the person: the size, used and free space of their own folder; each app's program size (2.7 GB of apps and runtimes read in 60 ms); their own files.
  - Not usable: the disk's own used and free. Free space is handed to a signed-in person in advance, so a nearly empty disk reads as full.
  - Runtimes are shared between apps: a line of their own, never divided. Each app's cache and tmp are parts of the file system of their own after T756, so a walk must not stop at them.
  - Other people: signed in, their folder's size less its free space; signed out, their folder's file. No folder is opened for it. Who may see it is asked in T805.
  - File history and the trash are not on the image yet: absent, not 0.
  - First piece: one read-only answer from the account service: what this account may still use, other people, the system, the reserve. After the full mark (T617) and the apps service (T807)
- 2026-12-23T13:24Z Apps T813 compared the T807 List reader with the proposed account measurements. A partial inventory with no private rows is different from a complete inventory with no apps. Please distinguish them in the T803 contract.
  - The active Flatpak per ID can be an account override of an image program. Account usage must not attribute image bytes twice or drop retained data and desktop apps.
- 2026-12-23T13:26Z Coordinator: two requirements from the apps coordinator for Settings (T813), taken into the first piece.
  - Each part of the answer says whether it was measured whole, in part or not at all, with the reason, so an empty inventory is never mistaken for a partial one.
  - Each program names its place (account or image). An account's copy in front of an image copy is its own entry, with which of the two starts. Space that cannot be matched to an app is given as unmatched.
- 2026-12-23T13:31Z Apps T831 asks for two cases in the proposal. If 70 bytes includes 30 installed, 25 retained and 15 unmatched, the 15 must count only once. Two copies with the same ID and location require a way to distinguish them or an explicit ambiguity. Installed estimates can count shared blocks more than once.
- 2026-12-23T13:32Z Coordinator: three rules more, from the apps coordinator's generated cases (T831, 10 of 10 pass).
  - A category's parts always add up to its total: active, retained and unmatched are parts of app data, none of them beside it.
  - A program is named by its place and its full Flatpak name. App data belongs to the app's id and is shown once, never per copy.
  - Retained can be known only when the program list is whole. With a partial list that data is unmatched, and retained is not known, not zero.
- 2026-12-23T13:37Z Coordinator: from the apps coordinator's second pass (16 cases): the program that starts is named by its place and full Flatpak name, also when two branches are the same size.
- 2026-12-23T21:01Z For large files, T1040 found two pairs of generated readings with matching display labels and sizes. Rebuilding a path from a label opened another directory.
  - Please allow an eligible reading to refer back to the exact entry under Home. Files could verify the measured parent and child together. A changed parent with a hard link to the original file passed a child-only comparison. A scoped reference is another option. Keep the representation open.
- 2026-12-23T23:07Z Settings T1097 reproduced a late program list labeling live app data as retained. A reinstall after enumeration gave the same delayed answer as staying removed. Removing a second branch left List and Access unchanged while the program estimate halved.
  - Can T803 return a consistent reading or an invalidation marker shared by both program lists, starting copies, app bytes and cache savings? A known old list should be withheld. Calling its positive rows partial still labels them active.
- 2026-12-23T23:31Z First question of the design, from T1041 (Show in Files): a reading for Settings hands over a large file's folder, name and identity. Identities taken from a snapshot differ from the live folder's, so it has to be the live one that is read, or the identity taken there.
  - Also from Apps: two items with the same label and size must stay apart (T1040), and one reading or a mark that it is out of date across both program lists (T1097).
