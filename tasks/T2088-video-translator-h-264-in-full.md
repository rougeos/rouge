---
id: T2088
title: Video translator: H.264 in full
status: in-progress
owner: t2088-h264
area: os
created: 2026-12-27
updated: 2026-12-27T15:26Z
parent: T2078
---

## Goal

The video translator (T2078, D444) gets its second format: H.264 in full, from what a player sends through VA-API to what the kernel's stateless decoder wants.

It is one file beside HEVC's, written against the shared trait in `os/video-translator/src/formats/mod.rs`. It covers Constrained Baseline, Main and High, and High 10 and High 4:2:2 where the decoder offers them.

Interlaced films are refused for now, because the decoder's driver does not take them.

The owner on 2026-12-27: "Let's have agents start work now to implement the component. If it's a lot of work, better start early. And goal should be full HEVC + Full H264."

## Done when

- [ ] The format is written against the trait, with no unsafe code of its own, and its tests from bytes made by hand pass
- [ ] The fuzz target runs a minute without a fault
- [ ] Every public H.264 conformance film passes against the kernel's virtual decoder or is refused, with the reason beside it

## Log

- 2026-12-27T14:27Z assigned: t2088-h264
- 2026-12-27T14:28Z started
- 2026-12-27T14:38Z Merged the parent's 870b04e17. Sources used: the kernel's documentation and UAPI headers, libva 2.22.0's va.h, H.264 (06/2026) from the ITU; no other library's source. The format is written (start returns a plain sequence too); building and testing next. A build waited on the shared light lock.
- 2026-12-27T15:08Z Committed and pushed the format: 20 unit tests pass (15 planted faults each caught), clippy and rustfmt clean, the fuzz target ran 61 s (10 million runs) without a fault and found a planted one. Next: the list of conformance films; they are downloading.
- 2026-12-27T15:26Z Pushed. The parent's driver is merged in. New since the first push:
  - H.264 is in the list of formats; zeros after a slice are left off; every listed picture is asked for. 26 tests pass.
  - High 4:2:2 comes after the first try on a Mac (the pinned libva 2.24.1 has a profile for it).
  - High 10 is offered only once the common part reads the decoder's profile menu (asked of T2078's author, coming).
  - Not yet on the virtual decoder: its test takes no format argument yet, and this Mac's Linux machine has no visl. Films for the conformance list are downloading.
