---
id: T905
title: Kernel: fast USB storage everywhere, and wired network chips on aarch64
status: in-progress
owner: t905-kernel
area: os
created: 2026-12-23
updated: 2026-12-24T19:48Z
parent: T325
---

## Goal

USB drives use the fast protocol (UAS) on every image, and wired network works on aarch64 machines as it does on a PC.

Found on 2026-12-23 while reading the Mac kernel's options (T840): USB_UAS is off in all our kernels, so an external SSD goes through the old, slower protocol. On aarch64 the drivers of two common wired network chips (Broadcom tg3, Aquantia 10 Gb) are off too, which the PC image has.

A kernel option costs a full kernel build on each architecture, so this goes with the next kernel change and does not start one of its own. The Mac variant gets its own in T840.

## Done when

- [x] USB_UAS is on in the generic kernel on both architectures, and tg3 and Aquantia on aarch64
- [x] The kernel check names them, so that they cannot go missing again
- [ ] On the lab PC a USB drive is seen using the uas driver, or it is said that no such drive is there to try

## Log

- 2026-12-23T23:31Z Beside the next change of the generic kernel, or without it by one line of tmpfiles: huge pages for programs that ask only (madvise) in place of always. The desktop's apps read 3 to 7 MB less private memory each with it (T522, runs that are not strictly comparable). Before it changes: JavaScript's speed and a frame's time with both.
- 2026-12-24T07:36Z Goes in with this kernel change: CONFIG_SECURITY_YAMA with kernel.yama.ptrace_scope=1 (only a parent may attach to a running program). The lock screen's design asks for it (T1276). CONFIG_LSM names yama already.
  - A debugger that attaches to a running program is then refused in a development environment too; one that starts the program works. The Mac's kernel needs the same line.
- 2026-12-24T07:38Z started
- 2026-12-24T07:38Z assigned: t905-kernel
- 2026-12-24T07:45Z Pushed base/kernel-options for its one full run.
  - Before the push, the configure step of the kernel element was run without a compile (generic on both architectures, pages16k, apple). Against main, the only options that change are USB_UAS and SECURITY_YAMA everywhere, and TIGON3, AQTION and their vendor switch on aarch64. kernel-check finds no required option missing.
  - With it: only a parent may attach to a running program (sysctl file and integrity test AT1), and the lint jobs run kernel-check on each image.
  - Huge pages are not changed.
- 2026-12-24T09:25Z Its full run is still building: a changed kernel is compiled anew on both processors. Its agent waits for it; nothing to do meanwhile.
- 2026-12-24T09:43Z Run 51538798421: lint failed on the branch's own omission, the new element was in no cache list of os/tools/own-elements. Fixed and committed, held until the run ends; own-elements check passes here.
- 2026-12-24T10:16Z The full run (51538798421) is read as far as it has ended. Its second red job, integrity-product credentials, is not the kernel's: one start took 19.5 s against 18 because the test account was made in it, after a first start that was cut short.
  - The net of times now counts every start that makes the account as a first start (28 s). On main.
  - The starts are not slower with the new options: 11.5 s from the kernel's first line in the middle, on main as here.
- 2026-12-24T10:25Z Run 51538798421 ended: every test job green but two known reds (lint: the element was in no cache list, fixed; PT-credentials: a first start judged as a later one, fixed on main). AT1 passed.
  - Merged main and pushed with the lint word only, as the OS coordinator asked.
- 2026-12-24T18:08Z checked: USB_UAS is on in the generic kernel on both architectures, and tg3 and Aquantia on aarch64
- 2026-12-24T18:08Z checked: The kernel check names them, so that they cannot go missing again
- 2026-12-24T18:08Z Merged to main. Left: a USB drive that uses the fast driver on the test PC, or the word that none is there to try.
- 2026-12-24T19:48Z Its last item waits for main's run 51640776557, which builds the new kernel; its image is expected at about 20:00Z and its tests half an hour later.
