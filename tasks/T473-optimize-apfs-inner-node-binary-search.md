---
id: T473
title: Optimize APFS inner-node binary search and bound peak RSS in rouge-apple-fwextract (N2, N6)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-23T16:27Z
---

## Goal

Follow up on two non-blocking DoS worst-case items accepted during T462 outside review: (N2) avoid linear unpacking of all keys in APFS B-tree inner nodes, and (N6) tighten peak memory footprint under the service's 128M MemoryMax limit on adversarial images.

## Done when

- [x] Use binary search over B-tree TOC entries in apfs.py without linearly unpacking every inner-node key
- [x] Bound peak RSS comfortably below 128M across adversarial compressed/cached APFS images and add regression tests

## Log

- 2026-12-23T12:54Z started
- 2026-12-23T12:54Z Implemented N2 (O(log N) binary search over internal B-tree TOC entries) and N6 (bounded peak RSS) at 0dcdeb63877cecde4cabaa4f14d165b84cbd36e7 on branch mac/t602-fwextract-isp (SSH-signed, unpushed):
  - Replaced linear inner-node separator unpacking in iter_obj_records() and _iter_fext_extents() with bisect_left binary search over TOC entries.
  - Tightened DEFAULT_MAX_BLOCK_CACHE_BYTES from 16 MiB to 4 MiB with FIFO eviction, pre-allocated exact bytearray(usize) and freed rsrc before bytes(out) in decompress_decmpfs(), and freed camera daemon buffer immediately after scan.
  - Verified 63/63 fwextract unit tests PASS (including inner-node entry-call sublinear regression test, cache eviction test, and 4 MiB zlib-rsrc tracemalloc peak < 24 MiB test).
  - Verified live on bare-metal M1: full Wi-Fi+BT+ISP+Touch ID dry-run extracted 37 files in 628.52 ms with 45.62 MiB peak RSS (nearly 3x under 128M MemoryMax).
- 2026-12-23T14:51Z OS coordinator: read. The search and the smaller cache are right as written.
  - One test is asked: the new search gives the same results as the old walk over random trees, the first and last keys included.
- 2026-12-23T15:04Z Completed os-coordinator (#6471) hardening and randomized B-tree tests at unpushed commit 59b8963682bb0ad1743ff6e79d8ce0f76d80c09f on mac/t602-fwextract-isp:
  - Per-subsystem fault isolation across wifi, bluetooth, touchid, and isp with shared EXTRACTABLE_SUBSYSTEMS and exit codes (0=ok, 2=partial with SuccessExitStatus=2 so wireless-load still runs, 1=total failure).
  - Added byte-for-byte isolation tests for all 4 subsystems failing individually, total-failure cleanup test, explicit inner-node binary-search boundary tests (first, last, before-first, between, beyond), and 300-random-trees equivalence test against linear walk.
  - Verified 68/68 unit tests PASS (python3 -IB -W error) and live M1 dry-run clean; handed unpushed commit 59b896368 to os-coordinator for combined outside reading.
- 2026-12-23T15:31Z Finished fwextract split-unit and hardening update (local branch mac/t602-fwextract-isp, 91e6c4244, unpushed):
  - Split camera tuning extraction into rouge-apple-fwextract-isp.service (runs after wireless load with MemoryMax=128M, MemorySwapMax=0, own manifest-isp.json) while rouge-apple-fwextract.service runs core subsystems (--exclude isp, MemorySwapMax=0)
  - Added per-subsystem fault isolation, per-subsystem budgets, SIGTERM cleanup handling, APFS leaf-order validation, and 74/74 offline tests PASS
  - Measured live on bare-metal M1 as UID 852 under full sandbox: core (--exclude isp) 479 ms, 33.8 MiB peak (0B swap), 29 files; camera (--only isp) 499 ms, 38.1 MiB peak (0B swap), 8 files, all 29 core files byte-identical
  - Sent local commit 91e6c4244 to os-coordinator for diff review before rebasing onto main and running warm CI
- 2026-12-23T16:02Z Rebased mac/t602-fwextract-isp onto origin/main (all 6 commits SSH-signed, HEAD 21b4fa959 pinning fwextract.bst to 9e751c5e4), pushed once, and started warm variant=apple CI run 51376326551.
- 2026-12-23T16:24Z Warm variant=apple CI run 51376326551 on mac/t602-fwextract-isp (21b4fa959) completed GREEN in 21m 16s:
  - variants/apple/fwextract.bst built and passed all 75 tests in 5 s
  - variant-check apple: pass (196891 generic / 196995 variant files)
  - service-check users: pass; kernel-check: 0 missing; bootc container lint: pass
  - Seal with throwaway TEST keys: 3,077 signed modules + initramfs-check PASS (860 modules, 11/11 required)
  - Handed to os-coordinator for merge onto main.
- 2026-12-23T16:27Z checked: Use binary search over B-tree TOC entries in apfs.py without linearly unpacking every inner-node key
- 2026-12-23T16:27Z checked: Bound peak RSS comfortably below 128M across adversarial compressed/cached APFS images and add regression tests
- 2026-12-23T16:27Z done

## Result

Merged on main at 44c96245e (warm variant=apple CI run 51376326551 GREEN in 21m 16s, 75/75 tests PASS, live M1 peak RSS 33.8 MiB core / 38.1 MiB ISP under MemoryMax=128M, MemorySwapMax=0).
