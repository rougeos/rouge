---
id: T794
title: Files' own proof: the lasting identity of an item, without opening it
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T12:26Z
---

## Goal

Files keeps a window's selection and restores it only for the same item at the same place (D517, T785). A name, a kind or an inode number alone does not prove that: a number can be used again.

The framework gives one operation: the lasting identity of an open folder, or of one name in it, as opaque bytes an app may keep in its database and compare, or 'unavailable'. It opens nothing, follows no link and changes nothing.

## Done when

- [ ] The identity stays through an edit in place, a rename, a restart of the app and of the computer, and differs for a file made again under the same name, also when its inode number is used again
- [ ] Exact byte names work, as in the package's other calls; the folder is the open one, not a path
- [ ] A volume that cannot give strong evidence answers 'unavailable', with the reason; what each of ours gives (the image's file system, a USB stick, a network share, the document portal inside a Flatpak) is tried and written down
- [ ] Many names in one call off the main thread; the cost of 1, 100 and 12,000 measured

## Log

- 2026-12-23T12:14Z started
- 2026-12-23T12:14Z Read T785, D517, T723, T724 and the package's three calls. Looking first at what the kernel and macOS give an ordinary process for one name in an open folder, from their public documents and sources; the design goes to the coordinator before any code.
- 2026-12-23T12:16Z The design is with the coordinator, agreed in shape with the Files restoration side: identifyEntries in @rouge-kit/fs, a folder and a list of names, one answer each.
  - Linux: the kernel's file handle (the number and its generation) with the volume's UUID, on btrfs, ext4, xfs and tmpfs; every other file system answers unavailable. Read in the kernel's sources, not tried yet.
  - macOS: the 64-bit number and the volume's UUID on APFS, tried on generated files: kept through an edit, a rename and a change of permissions; 3,000 files made and removed never had a number again.
  - To be tried by others or on the hosted runner: a restart, a USB stick, a share, the portal.
- 2026-12-23T12:18Z The coordinator accepted the design (a message between agents), with three points: without the call for the volume's UUID the answer is unavailable; the README says that on tmpfs an identity ends with the mount, and what an app sees after a snapshot is restored. A hosted step that mounts btrfs, ext4 and exFAT images is allowed in an existing job, under a minute; its lines and time go to the coordinator first. Writing starts over T726's head and is committed once T726 is on main.
- 2026-12-23T12:23Z Written over T726's head, not committed nor compiled yet: the operation in the core with 11 checks, the Node binding, the package's identifyEntries with 8 tests, the README, and a small program that prints a folder's identities, for the remount and the lab. Types pass. It waits for T726 on main.
- 2026-12-23T12:26Z Files (T785) asks for the commit to bind to. Told it and the apps' coordinator: not ready, the types as they stand, and that the commit comes once T726 is on main and the build machine has compiled and run it. A script for the hosted check on mounted images (btrfs, ext4, exFAT) is written, not run and not in the workflow.
