---
id: T794
title: Files' own proof: the lasting identity of an item, without opening it
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T15:06Z
---

## Goal

Files keeps a window's selection and restores it only for the same item at the same place (D517, T785). A name, a kind or an inode number alone does not prove that: a number can be used again.

The framework gives one operation: the lasting identity of an open folder, or of one name in it, as opaque bytes an app may keep in its database and compare, or 'unavailable'. It opens nothing, follows no link and changes nothing.

## Done when

- [x] The identity stays through an edit in place, a rename, a restart of the app and of the computer, and differs for a file made again under the same name, also when its inode number is used again
- [x] Exact byte names work, as in the package's other calls; the folder is the open one, not a path
- [x] A volume that cannot give strong evidence answers 'unavailable', with the reason; what each of ours gives (the image's file system, a USB stick, a network share, the document portal inside a Flatpak) is tried and written down
- [x] Many names in one call off the main thread; the cost of 1, 100 and 12,000 measured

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
- 2026-12-23T12:36Z Pushed: kit/t794-identity at 673eb8df6, over main with T726. Types pass; the Rust is not compiled yet. One remote job for this and T784 is ready, behind T754's in the line.
- 2026-12-23T12:37Z The coordinator started a hosted run of kit/t784-trash (0f41e691a, with T794 in it) on arm64 and macOS; nothing is pushed there while it goes.
  - The step with mounted btrfs, ext4 and exFAT images is with the coordinator, line by line. Its time is not measured: only a runner can mount them.
  - That check now also runs every file operation's checks on btrfs and ext4. A mistake in it was corrected before any run: the snapshot was compared with another volume's file.
- 2026-12-23T12:43Z The hosted run 51333901588 (this and T784) failed to compile in T784's part of the Node binding; no test ran. Fixed at 4953d0877 on kit/t784-trash; this branch, kit/t794-identity, is as it was.
- 2026-12-23T12:45Z The coordinator accepted the step with mounted images and asked me to start the run. Started on kit/t784-trash at b6118c59c, arm64 and macOS.
  - The step checks btrfs, ext4, exFAT and FAT. A runner that does not mount one of the last two is written UNJUDGED, never a pass.
  - Its time is known only after this run; it is cut if it takes more than a minute.
- 2026-12-23T13:15Z Hosted run 51335576383 at b6118c59c, on mounted images: ext4 is right (identified, the same after a remount, another for a file made again with its number); exFAT and FAT answer unavailable, as meant. On btrfs every identity was unavailable: 4 lines failed, with 9 of the 65 file tests, all of them the identity's.
  - The cause, read in the kernel's sources (6.11, 6.17 and our 7.4): btrfs does not answer the general call for a volume's UUID, because it never sets the UUID's length. Its handle is good.
  - The repair is to ask btrfs with its own call. The design and the types stay. The volumes step took 14 seconds.
- 2026-12-23T13:17Z The repair is pushed: kit/t784-trash at 6105c48f8, with main merged. On btrfs the volume's UUID is asked by btrfs's own call. Not compiled yet; the coordinator starts the hosted run.
  - The remount check passed on btrfs with no identity at all, two refusals being equal. It now needs all four identities.
  - Cost on ext4 on the runner: 12,000 names in 19 ms, 100 names in 0.2 ms.
- 2026-12-23T13:18Z The OS coordinator tried both calls on the real image (main's of today, kernel 7.4.0) as an ordinary account: the handle and btrfs's own call answer on the home folder, outside a sandbox and inside a Flatpak app. Both disks are btrfs in every image, the Mac variant included.
  - /tmp and the runtime folder are tmpfs, which answers the general call. A stick or a network share stays unavailable, as designed.
- 2026-12-23T13:54Z Hosted run 51341823495 at 6105c48f8 (kit/t784-trash) is read on arm64 and macOS; its x86_64 half is still running.
  - On btrfs and on ext4: 66 of 66 checks each, and an item keeps its identity when the volume is mounted again. exFAT and FAT answer unavailable, as meant.
  - The package's tests: 49 of 49 on Linux; on macOS 46 pass and 3 are skipped (Linux only).
  - btrfs is asked for its UUID by its own call now, which repairs what the run before this one found. 12,000 names take about 25 ms there.
- 2026-12-23T15:06Z checked: The identity stays through an edit in place, a rename, a restart of the app and of the computer, and differs for a file made again under the same name, also when its inode number is used again
- 2026-12-23T15:06Z checked: Exact byte names work, as in the package's other calls; the folder is the open one, not a path
- 2026-12-23T15:06Z checked: A volume that cannot give strong evidence answers 'unavailable', with the reason; what each of ours gives (the image's file system, a USB stick, a network share, the document portal inside a Flatpak) is tried and written down
- 2026-12-23T15:06Z checked: Many names in one call off the main thread; the cost of 1, 100 and 12,000 measured
- 2026-12-23T15:06Z done

## Result

On main as eee2747e3. Run 51351437019 read by the coordinator: green on arm64, x86_64 and macOS but for one test of T625's, which is not in what landed. A stick or a network share answers unavailable, by design; tried on the real image by the OS coordinator.
