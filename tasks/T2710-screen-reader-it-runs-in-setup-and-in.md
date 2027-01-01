---
id: T2710
title: Screen reader: it runs in setup and in the installer
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T10:13Z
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
- 2026-12-30T07:06Z Desktop runs all green on 8c693ac8a6; kit's arm64 jobs green (one menu check failed once and passed again). Kit's x86_64 half is running.
- 2026-12-30T07:31Z Kit run 52693452665 read job by job: green but one menu check (app-menus.slow) on x86_64, also seen by T2357 on the 79th build. Desktop run 52693452670 all green. Branch head 8c693ac8a6, ready for the coordinator. Not tried: a real image (the list is in kit/docs/installer-by-ear.md).
- 2026-12-30T07:31Z Handed in at 8c693ac8a6. Next: the coordinator's reading and the two outside readings, then a build. The laptop's list goes first.
- 2026-12-30T07:32Z Kit's two questions for the base are answered from the sources: the voice is asked for first and the reader second, without waiting between them. To check on the image with Build 82: no settings of the reader's unit outside /usr on the installer stick or in setup, a reader's key works, and the first words are heard.
- 2026-12-30T07:32Z Back with its author for one repair: in setup and on the stick the voice and the reader must be started in a sure order, the voice first, or the reader could come up without a voice. Found by asking the base's coordinator.
- 2026-12-30T09:13Z Taking over (a second agent). The voice-first order in setup is committed (4695492e97). Read against the base's branch: a person's session and the installer's stick do not have the same fault. The check still has to be seen red with the old way put back; it is run on the two pieces joined.
- 2026-12-30T09:17Z Joined with T2709 on kit/reader-82. Targeted checks on both processors and the old way put back are running.
- 2026-12-30T09:53Z Full kit and desktop run started on kit/reader-82 at 57d414396d (desktop 52725090478, kit 52725094936).
- 2026-12-30T10:48Z Full runs on kit/reader-82 passed on both processors (kit 52725094936; desktop 52725090478 after one rerun of one job). The voice-first order in setup is seen red with the old way put back. Waits for the coordinator's reading, then the outside readings. Nothing tried on a real image.
- 2026-12-30T11:04Z A round of changes to the reader after the readings, on kit/reader-82 at 9d8bc63aa9. Hosted checks on arm64 are running; no full run (the coordinator starts it with Build 82).
- 2026-12-30T13:52Z The round of changes is on kit/reader-82 at ea402944d3: unit tests, clippy and the reader's steps pass on arm64 (gh-52740978486). Not run on x86_64 and no full run since; the coordinator starts it with Build 82.
- 2026-12-30T19:20Z Joined into the branch of the desktop's 82nd build (41f3ef31ac).
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
- 2026-12-31T10:13Z One check of the screen reader's keys failed once in the 85th build. The cause was the check: it counted what the voice had said without waiting for the last words. It now waits. With the voice 0.4 seconds late the new check passes and the old one fails, on both processors. In the 86th build.
