---
id: T1942
title: Picture helper: a page of a large PDF without reading the whole file
status: in-progress
owner: t1942-pdf-pages
area: os
created: 2026-12-27
updated: 2026-12-27T15:55Z
---

## Goal

Quick Look shows every page of a PDF (D547). With large scans each page takes long, because the helper gives the decoder the file as a stream, and the decoder then reads all of it, twice for each page.

Measured on hosted machines without the sandbox, the last page of a 500 MB scan (T102):

- as a stream, as now: 0.7 s on arm64, 1.5 s on x86_64, and 529 MB of memory
- opened by a name: about 0.1 s on both, and 29 MB of memory

Opened by a name it hardly depends on the file's size.

The helper's page says on purpose that the file has no name inside the sandbox. Whether a fixed name, read only, is as safe is for this task to judge. A sealed memory file cannot be mounted there and would keep the stream.

It is not urgent: scans up to the helper's limit work today, slowly.

## Done when

- [ ] It is decided whether the decoder may open the PDF by a name of its own inside the sandbox, and the helper's page says why
- [ ] A page of a 500 MB scan comes in about the time of a page of a 10 MB one, measured on an image with the sandbox on, on both processor types
- [ ] A reading that is canceled leaves no process behind, seen on an image

## Log

- 2026-12-27T03:43Z Judged by the coordinator: yes, the decoder may open the PDF by a name, under four conditions.
  - The name is fixed and the same for every file. The file's own name and folder are never told.
  - The helper mounts the file it already holds open, read only, not a path. So a file that is changed for another one meanwhile is never read.
  - The sandbox stays without /proc, as today: there the mount's origin could be read.
  - A sealed memory file cannot be mounted, so it keeps the stream. So does the way inside another Flatpak app, which has no mounts of its own.
  - What does not change: the decoder reads the same bytes, has nothing else, and can write nowhere.
  - A file that gets shorter while it is read ends the decoder, not the helper. To be shown in the test.
  - It improves a piece that works, so it comes after the pieces that others wait for.
- 2026-12-27T03:55Z Kit asks for one thing more in the same change (2026-12-27): the sizes of all pages at the start, so that Quick Look gives a wide page among tall ones its own room.
  - Agreed: a request of its own, since the ordinary answer is one line of 1,024 bytes at most. The helper keeps only the last 64 KiB of what the page counter prints; for this request that limit has to go up, or the line with the number of pages is lost.
  - The sizes come from the file, so the caller checks them as it does a page's.
- 2026-12-27T15:13Z assigned: t1942-pdf-pages
- 2026-12-27T15:13Z started
- 2026-12-27T15:13Z Branch base/pdf-pages made from main. Read the helper, its page and G11. First: the words of the request for all page sizes.
- 2026-12-27T15:14Z Words of the page-sizes request written and sent to the OS coordinator: a request of its own (--sizes), one line then 8 bytes a page, at most 10,000 pages.
- 2026-12-27T15:32Z Built on the branch (not pushed yet): an ordinary PDF mounted as /document from the open file, the stream kept for the rest and on a failed mount; --sizes with its checks; new parts of the guest test. Unit tests wait for the build machine's light slot, which other agents hold.
- 2026-12-27T15:55Z Committed and pushed base/pdf-pages with the play group and the aarch64 image named. Before the push: unit tests pass; the new guest parts tried outside the image on arm64 (all pass with the change, the name, sizes, time and memory checks fail on main's code): a 500 MB scan's last page 0.26 s and 9 MiB against 0.98 s and 520 MiB before.
