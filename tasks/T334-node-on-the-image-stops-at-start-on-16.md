---
id: T334
title: Node on the image stops at start on 16 KiB pages (Apple Silicon): V8's isolate set-up fails
status: done
owner: image agent
area: kit
created: 2026-12-21
updated: 2026-12-21T22:33Z
---

## Goal

Seen by the Mac coordinator on the first boot of the dev image on real Apple Silicon hardware (2026-12-21): the image's Node (our element, built from source) stops at start on a kernel with 16 KiB pages, inside V8's isolate set-up ('Check failed: 0 == ret'). The background piece crashed four times and was left stopped. With --jitless the same binary starts.

So nothing of the desktop written in TSX runs on a Mac, and on any arm64 machine with 16 KiB pages. It was never seen in our VMs, which use 4 KiB pages.

Node on the image starts and runs our pieces on arm64 kernels with 4 KiB and with 16 KiB pages, with the JIT on.

## Done when

- [ ] Reproduced without the Mac: the image's Node in a VM whose kernel has 16 KiB pages (the base system's 16 KiB variant), failing the same way
- [ ] The cause named: which build setting or V8 assumption (the code range, the page size V8 is built for, pointer compression, the sandbox), with the upstream reference
- [ ] Fixed in the element, pinned, with what it costs (build time, size, speed) stated
- [ ] A check in the image's tests that fails before: Node starts and runs a script with the JIT on under a 16 KiB kernel; and it still passes at 4 KiB
- [ ] The Mac coordinator has seen the background piece draw on the hardware

## Log

- 2026-12-21T10:50Z started
- 2026-12-21T10:51Z From the Mac coordinator, the failure as printed on the hardware: 'Fatal error in , line 0 / Check failed: 0 == ret.', under v8::Isolate::Initialize called from node::NewIsolate (the release build carries no file or line).
  - It fails while the executable memory for compiled code is set up.
  - --no-memory-protection-keys and --no-liftoff fail the same way; --jitless passes and the framework's native module then loads.
- 2026-12-21T10:51Z The OS coordinator's help: the 16 KiB variant's image runs in a VM on the Mac under Apple's hypervisor with a real 16 KiB page granule (os/docs/hardware-variant.md); a Node rebuild is about 40 minutes cold on each architecture, so the fix is pushed alone on its own branch; where a 16 KiB check runs in CI is open (the variant's job starts nothing, and a start under plain emulation must be timed first).
- 2026-12-21T10:53Z First reading, no build needed:
  - The failing check is V8's only CHECK_EQ(0, ret): OS::DiscardSystemPages in deps/v8/src/base/platform/platform-posix.cc, a madvise(MADV_DONTNEED) whose failure V8 treats as a caller's bug. So some caller discards a range the 16 KiB kernel refuses (most likely an address aligned to 4 KiB and not to 16 KiB).
  - V8's compile-time minimum page size is not it: base/build_config.h already sets kMinimumOSPageSize to 64 KiB for Linux on arm64. The commit page size is read at run time.
  - Callers of the discard: the code range at Isolate set-up (kRecommitOnly, skipped when jitless, which fits --jitless passing), the sweeper, the memory allocator's guard page, the sandbox's array buffers.
  - Reproduction under way: a VM disk from the pages16k variant's artifact (run 50482997250, on main at 9ff26148, whose Node element is the current one) in its own VM folder and port; and an LD_PRELOAD shim that prints each failing madvise or mprotect with its arguments and a backtrace (Node exports V8's symbols).
- 2026-12-21T11:04Z The first disk make failed after sealing (5 min), in make-disk-subvol: mknod /dev/loop1p1 'File exists', the partition node made again between its rm and its mknod (udev, most likely). Not this task's; noted for the OS side. Retried with the download kept.
- 2026-12-21T11:17Z Not reproduced under 16 KiB pages alone.
  - VM from the pages16k variant (run 50482997250, main at 9ff26148), under Apple's hypervisor: getconf PAGESIZE 16384, kernel 7.3.8-pages16k, 52-bit virtual addresses.
  - The same Node element (v26.15.0, sha256 65e9a7f2...): node -e, a loop the JIT compiles, a GC-heavy loop and a worker thread all run, exit 0; --jitless too.
  - So the madvise that fails on the hardware fails for something of the Apple kernel or machine, not for the page size. Candidates: the kernel's configuration (virtual address bits, memory sealing, protection overlays), or the session's limits (a seccomp filter or a memory lock in the unit).
  - The shim is proven in the VM: a madvise at an address aligned to 4 KiB and not 16 KiB prints EINVAL with its backtrace. Asked the Mac coordinator to run Node under it on the hardware, with the kernel's settings and whether plain node -e 1 as root fails too.
- 2026-12-21T11:18Z Cause found, and it is not Node, V8 or the page size (from the Mac coordinator, who ran Node on the hardware under the image agent's shim): every madvise call returned 'function not implemented', because the bring-up kernel they had booted was configured without the advise system calls (CONFIG_ADVISE_SYSCALLS off under CONFIG_EXPERT).
  - V8 asserts that a discard of its code range cannot fail, hence the abort; --jitless passed only because it never makes that range.
  - In a VM with our own 16 KiB kernel the same Node runs the JIT, GC and a worker.
  - No change to our Node element. The Mac coordinator turns the option on in its kernel's configuration; the OS coordinator was asked to add it to the required kernel options, so a slim variant kernel without it fails the kernel check.
  - Stays open until the Mac coordinator confirms Node starting on the hardware with the corrected kernel.
- 2026-12-21T11:18Z Cause named, from the Mac coordinator's run of Node under the shim on the hardware: the Mac kernel was built without the madvise system call.
  - Kernel 7.3.9-rouge-apple, page size 16384, the same Node (sha256 65e9a7f2...). Every madvise fails with errno 38, ENOSYS: madvise(0xffff7b000000, 0xffc0000, MADV_DONTNEED) is the one V8 checks. Plain node -e 1 as root fails the same way, so it is not a session limit.
  - The kernel's configuration for that bring-up had CONFIG_EXPERT=y and CONFIG_ADVISE_SYSCALLS not set. --jitless passes because that path makes no checked discard.
  - Not a fault of Node, V8 or the 16 KiB page size; no Node rebuild. The fix is the Mac kernel's (CONFIG_ADVISE_SYSCALLS=y in its fragment), the Mac coordinator's to make. The Mac coordinator suggests that the OS side add ADVISE_SYSCALLS to os/tools/kernel-required-options, so that kernel-check refuses any kernel without it: that is the check that fails before, and it is the OS coordinator's.
  - The 16 KiB VM is stopped; its folder (build/mac-vm-t334, 5.2 GiB) is kept until the coordinator says.
- 2026-12-21T11:18Z Stopped at the kit coordinator's word (no change to Node). Its VM folder (5.3 GiB), the extracted V8 source and the shim (74 MB) are removed; the build machine holds no image or disk of it.
- 2026-12-21T22:33Z done

## Result

Confirmed on real hardware by the Mac coordinator, 2026-12-21: on an M1 laptop with the 16 KiB kernel, Node 26.15.0 runs with its JIT and no jitless flag, and the framework's background piece starts on its first try and draws the full screen. Closed on that confirmation.
