---
id: T2088
title: Video translator: H.264 in full
status: done
owner: t2088-h264
area: os
created: 2026-12-27
updated: 2026-12-28T01:45Z
parent: T2078
---

## Goal

The video translator (T2078, D444) gets its second format: H.264 in full, from what a player sends through VA-API to what the kernel's stateless decoder wants.

It is one file beside HEVC's, written against the shared trait in `os/video-translator/src/formats/mod.rs`. It covers Constrained Baseline, Main and High, and High 10 and High 4:2:2 where the decoder offers them.

Interlaced films are refused for now, because the decoder's driver does not take them.

The owner on 2026-12-27: "Let's have agents start work now to implement the component. If it's a lot of work, better start early. And goal should be full HEVC + Full H264."

## Done when

- [x] The format is written against the trait, with no unsafe code of its own, and its tests from bytes made by hand pass
- [x] The fuzz target runs a minute without a fault
- [x] Every public H.264 conformance film passes against the kernel's virtual decoder or is refused, with the reason beside it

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
- 2026-12-27T15:54Z checked: The format is written against the trait, with no unsafe code of its own, and its tests from bytes made by hand pass
- 2026-12-27T15:54Z checked: The fuzz target runs a minute without a fault
- 2026-12-27T15:54Z Format and fuzz target are proven on 0eb36440b: 30 tests of the crate pass, clippy and rustfmt clean, fuzz/run h264 60 made 9 million runs without a fault.
  - The third item stays open: H.264 has not been on the virtual decoder yet (waiting for word that its test is steady), and the conformance films need the recorder. The list (242 films, fetched by checksum) and the fetch script are in tests/conformance.
  - Open for the comparison: the order of the scaling lists, how libva's slice lists and the PFRAME/BFRAME flags read against GStreamer's.
- 2026-12-27T15:57Z Merged the translator's head; added tests/formats/h264, the h264 comparison entry and h264 in the workflow's matrix (fb98145aa). The push also started an image build on base/video-h264 (base.yml takes os/**, and both commits went in one push): cancelled it; further code pushes go alone with [skip ci].
- 2026-12-27T16:10Z Run 52134639211: all H.264 films but the conformance one pass on x86_64 and arm64, whole and by slice, controls the same as GStreamer's. BASQP1_Sony_C (20 slices a picture) plays whole but stops slice by slice: queue.rs queues the picture's buffer only after all of a picture's requests, and has 8 requests, so the ninth waits for one that cannot be done. This is in the common part (T2078); reported to the coordinator.
- 2026-12-27T16:11Z README now has one line a point of what is and is not shown (scaling lists, final lists, weights, PFRAME/BFRAME, sizes without added bytes: a film each; long-term numbers and start codes: open). The sizes line rests on the slice-by-slice comparison of BASQP1_Sony_C, which waits for the queue's repair. Removed the 4 GB of downloaded films (conformance/h264.sh fetches them again).
- 2026-12-27T16:34Z Run 52137748892 on base/video-h264 is green (check, with the fuzz targets and libva's layout against 2.24.1; virtual decoder, HEVC and H.264, x86_64 and arm64): generated films and the conformance film BASQP1_Sony_C play whole and slice by slice and mean the same as GStreamer's controls; an interlaced film reaches the decoder not at all. Not done, so the third item stays open: the other conformance films have not been played (they need their own frame counts or a recorder).
- 2026-12-27T16:36Z Read the judged review list for H.264 and told the common part's author which points are common and which h264.rs takes on. Waiting for the commit with part A before the review points are repaired.
- 2026-12-27T16:50Z Merged part A (699b3ffc8) and repaired the review points on H.264's side, each with a test: 43 tests of the crate, clippy and rustfmt clean, fuzz/run h264 60 without a fault. One run on base/video-h264 is under way.
- 2026-12-27T17:37Z Part B merged; H.264 has its own small film for the fuzz target, and its kernel structures are held to the headers. 8-bit H.264 is right on the laptop, 10-bit is not yet: High 10 is not offered.
  - A cause on our side was found and repaired: for 10 bits the player states the picture's starting quantizers in another way than the stream does. Not yet tried on the laptop.
- 2026-12-27T17:49Z 10-bit starting quantizers: the only player found that decodes it this way adds to the stream's numbers, and ours takes that off. GStreamer's VA decoder does not take High 10. All runs up to the last code change are green; High 10 waits for the laptop.
- 2026-12-27T17:51Z blocked: Waiting for T2078's conformance fetch and run scripts, which their author will name a commit for, to play the public H.264 films.
- 2026-12-27T17:59Z unblocked
- 2026-12-27T18:03Z The conformance scripts are merged and H.264's public films are in the workflow (run 52149353062). H.264's films are some 4 GB, so they are fetched each time and not put in the shared Actions cache.
- 2026-12-27T19:31Z H.264's first pass over the 242 public films: 98 play, the rest are refused with their reason; what differed was libva not carrying a number, and no fault of ours was found. A push now plays 112 films; the whole list runs by hand. Waiting for the run that checks this (52160191918).
- 2026-12-27T19:47Z All runs green at 5f73cd7ea: 98 public H.264 films pass whole and slice by slice, the others are refused with their reason.
- 2026-12-27T19:47Z checked: Every public H.264 conformance film passes against the kernel's virtual decoder or is refused, with the reason beside it
- 2026-12-27T19:47Z Item 3: in run 52155886785 every one of the 242 films either played or was refused; in run 52160191918 the 98 that play passed whole and slice by slice, and each refused film has its reason in the list.
- 2026-12-27T19:53Z Looked at a refused interlaced film with mpv in the virtual decoder's job (run 52162069226, both architectures): mpv tries three pictures with hardware decoding, then goes on with its own decoder and gives out all 50 frames. Nothing reaches the kernel. Written in the README and held by the test. Not tried: drawing on a screen with the decoder's pictures, VLC. The outside readers for the H.264 half and the common part are not started.
- 2026-12-27T20:14Z 10-bit H.264 was right on the laptop, our own film and the public ones. It can be offered now.
- 2026-12-27T20:19Z Head cc2f8f8b7, run 52164903758 green (all seven jobs; HEVC conformance 131 pass, 15 refused, 1 fails as listed; RAP_B_Bossen_2 passed this time).
  - A film on which GStreamer ends by a signal is no longer held against it and says so; more than three fail the run; any other GStreamer error fails; nothing is played twice.
  - GStreamer 1.24.2 crashed on RAP_B_Bossen_2 in both attempts of run 52162770503 (7 passes, 2 crashes over all runs, as counted by the author of T2078). Where it crashes was not looked at: those runs kept no trace. A crash's trace is kept now.
- 2026-12-27T20:21Z The last run is green: all public films of both formats give the result that the list says. If the reference player itself crashes on a film, that film is named and counted, and nothing is played twice. mpv plays an interlaced film with its own decoder, as it should. Left: 10-bit H.264 is offered, one outside reading of the H.264 half, then the landing.
- 2026-12-27T20:21Z blocked: 10-bit H.264 is switched on together with T2078's look at six films; then one outside reading and the landing.
- 2026-12-27T21:19Z Both outside readers have read the H.264 half: one list of seven points for it, with those of T2078.
- 2026-12-27T21:27Z Outside readings, the H.264 points: repaired on base/video-h264 (680f9f5b2), not pushed yet. 67 library tests, clippy and a 60 s fuzz run are clean.
  - The run is one push of the joined head, waiting for the other half of the repairs on base/video-translator.
- 2026-12-27T21:44Z The coordinator has read all the repairs of both halves (bd0530349 to e333043fd) and accepts them. Left: the full run on e333043fd, then the landing with a joint branch.
- 2026-12-27T21:56Z Outside readings taken into both halves. Joined head e333043fd, run 52175935876 green, all seven jobs.
  - HEVC conformance 131 pass, 15 refused, 1 fails as listed; H.264 98 pass, 14 refused; nothing other than the lists say.
  - A film that goes on smaller in the same surfaces is taken by the virtual decoder.
  - GStreamer crashed again on RAP_B_Bossen_2, three pictures after the film's second change of size; the film was not held against it, as ruled.
- 2026-12-27T21:59Z In the fifteenth joint branch with T2078 (e333043fd). Every public film ends as its list says: 98 play, 14 are refused in the run of a push. 10-bit H.264 was right on the M1 in the third trial.
- 2026-12-28T01:45Z done

## Result

On main with the fifteenth joint branch, in the source and in no image. What is left for a film on a Mac is T2078's.
