---
id: T3147
title: Compositor: a sandboxed app reads a drag at the drop, and is not given copied file types
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T03:45Z
parent: T3142
---

## Goal

A sandboxed app that takes a drag from another app reads it at the drop, and the drag is a copy. Until pasting files into a sandboxed app is built, the file types of another app's copy are not given to one; text is pasted as before.

## Done when

- [ ] A drag into a sandboxed app: reads are answered at the drop, or closed when it leaves or is cancelled
- [ ] Copied file types of another app are not given to a sandboxed app; text is, and copy and paste inside one app is as before
- [ ] Checks green on both processors

## Log

- 2027-01-01T23:51Z Built on kit/t3142-hold (c6cd13038d): src/held.rs, its unit tests, the step drop_reads, README and a changes entry. Whole desktop run with x86_64 started: 53218862577.
- 2027-01-02T00:11Z f9646c13f4: the first runs found an unused method (clippy) and a fault in the new step itself, both fixed. All other checks of the step passed on both processors. Whole run again: 53221082200.
- 2027-01-02T00:34Z Head 1a95403e9c, main merged. A read waits from the start of a drag and from a leave on, until the drag is over a window answered at once; a file type counts with any parameter.
  - Checked: unit tests, clippy and the drop_reads and sandboxed steps (software renderer) on arm64 in the build machine; earlier head f9646c13f4: desktop run 53221082200 green on both processors and the kit parts touched passed on arm64 (hosted).
  - Desktop run with x86_64: 53223616573, not yet read.
- 2027-01-02T00:45Z What its landing rests on: two outside readings, one of them without the security half, which that reader declined, and a full reading by OS. Points from them are being repaired, each with a test; OS reads the repaired head from the first commit it read to the last
- 2027-01-02T00:53Z started
- 2027-01-02T02:06Z Head 2275f90df0, main merged (dfb764dad2). A finish is passed on only after the drop; a drag that may only move is not offered to a held window; 64 reads held (held::HOLDS); a drop on a window that is gone is refused; drags.md says what a sandboxed program is given.
  - Checked: drop_reads and sandboxed steps (software renderer) on arm64 in the build machine, 0 failed.
  - Desktop run with x86_64: 53233591802, not yet read.
- 2027-01-02T02:07Z The points of both outside readings are repaired (2275f90df0), and read by the coordinator. The whole desktop run on both processors is going; the base system's coordinator reads everything next.
  - A window that gives a drag up after the drop leaves nothing held, and the source is told that it is cancelled
  - Not shown yet: a real Flatpak, GTK or Chromium app as the receiver; that needs both halves in one image
- 2027-01-02T02:10Z Read whole by the base system's coordinator and accepted, with nothing to change. Image 47's trial tries real receivers once: Flatpaks with GTK 4, GTK 3 and Qt, and a Chromium or Electron app on X11 and on Wayland
- 2027-01-02T02:19Z The whole desktop run on both processors is green: 31,050 checks, no failure (53233591802). In the branch for Desktop 97
- 2027-01-02T03:45Z On main with desktop 97 (6dded88ba7), for image 47. Left: seen on a real computer with that image
