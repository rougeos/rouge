---
id: T2710
title: Screen reader: it runs in setup and in the installer
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:18Z
parent: T2603
---

## Goal

The screen reader itself runs in the first setup of a computer and in the installer on the stick, turned on by its two keys (the owner on T2603, 2026-12-30).

These are forms with lists and fields, and nobody's data is on them yet. The base has to be able to start the reader there; on the stick there is no service manager of a person.

## Done when

- [ ] It is agreed with the base how the reader starts and ends in setup and on the stick, with what rights
- [ ] Every page of setup and of the installer can be gone through by ear alone, with the names and states right, checked page by page
- [ ] The password in setup is never spoken

## Log

- 2026-12-30T03:36Z blocked: Waits for the base's answer how the reader is started in setup and on the installer's stick.
- 2026-12-30T03:37Z unblocked
- 2026-12-30T03:37Z started
- 2026-12-30T03:37Z Agreed with the base on 2026-12-30:
  - First setup starts and stops the reader as a person's session does.
  - On the stick a socket named by ROUGE_READER_SOCKET stands for it: connected, the reader and the accessibility bus run; closed, they end.
  - The base's halves are T2711 and T2712, for image 32.
- 2026-12-30T03:56Z Keys start the reader in setup (its unit) and on the stick (ROUGE_READER_SOCKET); the compositor no longer waits for a late manager there. Pushed to kit/t2710-reader-setup; hosted checks and a walk of the installer with the real Orca are running.
  - There is no program of the first setup yet (T497 is a design under review): only the installer can be walked.
- 2026-12-30T04:54Z Reading why the reader says nothing: a trial with its own log and a small GTK program beside ours is running.
- 2026-12-30T04:54Z Reading why the reader says nothing: a trial that keeps the reader's own log, with a small GTK program beside ours, is running.
- 2026-12-30T05:08Z Found why the walk heard nothing: the reader does speak (the GTK program beside ours showed the same silence). The walk itself was wrong: it kept only the first line of the reader's log, and the log was read while still in a buffer. Walking all pages again.
- 2026-12-30T05:21Z The reader speaks on every page walked. The walk showed one gap: disks that cannot be chosen, and the line that says the list changed, were never said. Repaired; being heard again.
- 2026-12-30T05:38Z Every installer page is now heard, on arm64 and x86_64; the table is in kit/docs/installer-by-ear.md. The password check is real now and seen red on a plain field. The disks that cannot be chosen are now said. The desktop and kit runs are going.
- 2026-12-30T06:04Z Gone through the base's ten points: the stick's reader is now known by the system manager's unit in its own slice, and in setup and on the stick the computer says that the reader is starting, not that it is on. New words for a translator. Checks running.
- 2026-12-30T06:18Z The base's ten points are done on the branch. The walk still hears every page. Desktop and kit runs are going.
