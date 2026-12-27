---
id: T217
title: A full-resolution picture of ours early in start-up, kept until the desktop draws
status: done
owner: os-coordinator
area: os
created: 2026-12-18
updated: 2026-12-26T19:03Z
---

## Goal

Not on the critical path (owner, 2026-12-18): 'it would be nice to have full resolution video earlier on than most PCs do. macOS on macs is able to display a full resolution Apple Logo very early in the boot process.

Let's investigate what we can do.'

What the lab desktop shows today (read 2026-12-18, Nvidia card, a 2560x1440 screen through the KVM):
- the firmware already hands the kernel a 2560x1440 framebuffer, which the kernel takes at 0.75 s (simpledrm), and the firmware's own logo table (BGRT) is present;
- our start-up then prints text on it;
- at 4.0 s Nvidia's driver takes the screen over with a mode set.

So on that machine the resolution is there from the firmware on; what is missing is a picture of ours put on it early and kept, without text and without a visible mode change, until the desktop's first frame.

An investigation first:
- what decides the resolution the firmware gives (the card's firmware driver, the boot loader's choice of mode, the screen),
- on which machines it is not the screen's own,
- what can be drawn and when (a picture inside the signed kernel image shown by the boot stub, the kernel keeping the firmware's picture, a splash program),
- how the hand-over to the graphics driver and then to the compositor can keep the picture (no mode set when the mode is already right),
- what Nvidia's driver allows,
- and what the same means on Apple Silicon (the Mac hardware project's ground).

## Choice

The early picture works on the test PC. Shall we build it?

Not urgent. The pictures of both starts are in build/t217/start-today-and-with-picture.png: today's start above, the start with a picture below. The white star is only a placeholder.

What you would see: the maker's logo, then our picture before the kernel starts, at the screen's full resolution, until the desktop appears. There is no text, unless something goes wrong.

It went better than the study said: the Nvidia driver leaves the picture alone. What remains is a short black moment as the desktop takes the screen. Kit can close it, by making the desktop's first frame the same picture.

Our part is small: one picture in the signed start file, one kernel option and three start options. It adds no start-up time and under 1 MB.

1. Yes, build it now with a plain placeholder; I give the picture when I have one
2. Yes, but only once there is a picture
3. Not now

Lean: 1

## Answer

- 2026-12-26T11:17Z option 1: Yes, build it now with a plain placeholder; I give the picture when I have one

## Done when

- [x] A report in specs: what decides early resolution, measured on the lab desktop and in a VM; the options ranked with what each costs; what cannot be had on a PC and why
- [x] The first experiment named and, if small, done: our own picture at the screen's resolution within the first second on the lab desktop
- [x] The owner has seen the report and said what to build

## Log

- 2026-12-18T22:50Z started
- 2026-12-18T22:51Z Read the chain: kernel args come from os/files/bootc/*.toml (kargs.d), the UKI is built in os/tools/seal-image by 'bootc container ukify -- <ukify args>', so a .splash would be one ukify argument there;
  - the initramfs omits drm and plymouth on purpose (dracut-rouge.conf).
- 2026-12-18T22:55Z Kernel 7.3.8 config (from the x86_64 product image of run 50328970116): FRAMEBUFFER_CONSOLE=y, FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER not set, SIMPLEDRM=y, FB_EFI=y, SYSFB_SIMPLEFB=y, ACPI_BGRT=y, LOGO not set, DRM_PANIC=y.
  - So fbcon takes the screen the moment simpledrm registers and clears whatever the firmware or a boot stub drew; deferred takeover is the first kernel option to change.
- 2026-12-18T23:00Z QEMU (OVMF, x86_64 under TCG, kernel 7.3.8 and systemd-stub 261.5 from run 50328970116, UKIs rebuilt unsigned with ukify, no initramfs): OVMF hands over 1280x800;
  - the stub draws a .splash BMP centred and unscaled, after clearing the firmware's picture; with our current kernel fbcon clears it to black at simpledrm's registration even with quiet;
  - with fbcon=map:9 (no console bound to the framebuffer) the splash stays untouched for 44 s; systemd-boot with timeout 0 and default console-mode keeps it too.
  - Pictures in build/early-picture/shots.
- 2026-12-18T23:02Z QEMU: OVMF gives the screen's size when the virtual card offers it through EDID (VGA xres=2560,yres=1440: handed over at 2560x1440), otherwise 1280x800;
  - systemd-boot console-mode max did not change it.
  - The stub's splash is drawn unscaled (same 400x400 picture is half as big at 2560x1440). nvidia-drm 620.85.02 source: with fbdev=1 it removes simpledrm (aperture) and sets up its own fbdev client, which does a mode set on a new buffer;
  - no option to keep the firmware picture found.
- 2026-12-18T23:05Z Report written to build/early-picture/report.md (gitignored, for the coordinator to place in specs), with the pictures in build/early-picture/shots.
  - First experiment named for the lab desktop: a .splash in the UKI (seal-image), the BMP installed by bootc-config.bst, and fbcon=map:9 vt.global_cursor_default=0 on a work branch's TEST image, one lab-disk dispatch;
  - then deferred takeover plus quiet for the product image. Nothing run on the lab and no CI started.
- 2026-12-18T23:06Z Agent's report read by the coordinator, with its screen dumps (the picture kept for 44 s with the console unbound; erased by the console's takeover otherwise). Placed as specs/35-early-picture.md.
  - Findings: the firmware already gives the screen's resolution (2560x1440 on the lab desktop);
  - a picture in the signed kernel image (.splash, drawn by the boot stub, measured into the TPM first) is on screen before the kernel starts and costs 0.2 to 0.5 MB and no time;
  - our kernel erases it at 0.75 s because the console's deferred takeover is off;
  - Nvidia's open driver at our version removes the firmware's framebuffer and sets a mode on a new black buffer when it loads (read in its source; no option to inherit), so on Nvidia the picture cannot be unbroken and the gap is closed by the compositor's first frame.
  - First experiment named: one lab-image build on a branch with the picture in the kernel image and the console unbound, a few minutes on the lab desktop, no kernel rebuild. Not verified on hardware
- 2026-12-18T23:06Z checked: A report in specs: what decides early resolution, measured on the lab desktop and in a VM; the options ranked with what each costs; what cannot be had on a PC and why
- 2026-12-18T23:06Z asked: The study of an early full-resolution picture is done (specs/35-early-picture.md). In short: the lab desktop's firmware already hands over 2560x1440;
  - a picture of ours inside the signed kernel image can be on screen before the kernel starts, at no cost in time; our own text console erases it at 0.75 s (one kernel option fixes that);
  - and Nvidia's driver blanks the screen when it loads at about 4 s, which no option avoids, so with Nvidia we get our picture, a short black gap, then the desktop.
  - The first experiment is one image build on a branch and a few minutes on the lab desktop, to see all of this on the real screen. What should happen next?
  - (1: Run the experiment after the session brick has had the lab desktop, then show me the pictures; 2: Run the experiment now; 3: Stop here for now: fold it into later work)
- 2026-12-21T02:34Z answered: option 1 (Run the experiment after the session brick has had the lab desktop, then show me the pictures)
- 2026-12-21T02:36Z Coordinator: the owner's answer read (run the experiment after the session brick has had the lab desktop, then show the pictures). The session brick has had it (plan row 1).
  - The experiment needs the lab desktop, which only the coordinator operates, in tests of a few minutes;
  - it is placed after the updater's power-cut fault (T270) and the merges in flight, and it is not on the critical path (the owner's words when asking for it)
- 2026-12-22T00:51Z assigned: coordinator
- 2026-12-22T00:51Z blocked: No agent is on it. The owner's answer stands (run the experiment on the lab desktop, then show the pictures); it is not a brick, so it waits for a free slot after the delivery and container work (specs/os-plan.md, later work)
- 2026-12-26T06:17Z unblocked
- 2026-12-26T06:17Z The experiment is done, on the test PC, in two starts photographed several times a second: one with a placeholder picture of ours in the start file and no text console on the screen, and the usual one after it.
  - It needed no image build: the test image's own kernel and start-up files, packed again with the picture, started once and removed. The PC is back on its usual start, with nothing left of the trial.
  - Our picture is there before the kernel starts, at the screen's own 2560x1440, and stays until the desktop takes the screen.
  - The Nvidia driver does not blank it. The study had concluded from the driver's source that it would; that part of specs/35-early-picture.md is corrected.
  - What is left is one short black moment as the desktop sets its mode. It is there today as well.
  - The pictures: build/t217/start-today-and-with-picture.png (local, not in the repository).
- 2026-12-26T06:17Z checked: The first experiment named and, if small, done: our own picture at the screen's resolution within the first second on the lab desktop
- 2026-12-26T06:17Z asked: The early picture works on the test PC. Shall we build it? Not urgent. The pictures of both starts are in build/t217/start-today-and-with-picture.png: today's start above, the start with a picture below. The white star is only a placeholder. What you would see: the maker's logo, then our picture before the kernel starts, at the screen's full resolution, until the desktop appears. There is no text, unless something goes wrong. It went better than the study said: the Nvidia driver leaves the picture alone. What remains is a short black moment as the desktop takes the screen. Kit can close it, by making the desktop's first frame the same picture. Our part is small: one picture in the signed start file, one kernel option and three start options. It adds no start-up time and under 1 MB. (1: Yes, build it now with a plain placeholder; I give the picture when I have one; 2: Yes, but only once there is a picture; 3: Not now)
- 2026-12-26T11:17Z answered: option 1 (Yes, build it now with a plain placeholder; I give the picture when I have one)
- 2026-12-26T11:19Z checked: The owner has seen the report and said what to build
- 2026-12-26T11:19Z assigned: t217-early-picture
- 2026-12-26T11:19Z The owner said yes: build it now with a plain placeholder. It is built in two steps by one agent.
  - First the kernel's option, alone, as every change of the kernel lands.
  - Then the picture in the signed start file, and the three start options in the product images.
  - The short black moment when the desktop takes the screen is the desktop's part.
- 2026-12-26T11:21Z Started: branch base/early-kernel (kernel option) and base/early-picture (picture and product options).
- 2026-12-26T11:23Z The kernel's own logo is turned off in the same change, for every kernel we build. The Mac's coordinator looks at the hand-over to the desktop on the laptop once an image has the change.
- 2026-12-26T11:27Z base/early-kernel is ready (deferred takeover and no kernel logo, both kernels); it is pushed when main's run has finished its image jobs.
  - base/early-picture is pushed with no run: placeholder picture in the signed start file, quiet product images, checks, and a VM screen test (P3).
  - Found: the product image's serial tests read kernel lines, which quiet hides, so those starts take a signed add-on with loglevel=7. On the product image the picture lasts until the login prompt on the first console.
- 2026-12-26T11:28Z Both changes are written and read by the coordinator.
  - The kernel's part is accepted. It is pushed when main's own image with the new ARM kernel is saved.
  - The picture's part: a placeholder, a white disc on black. Its check moves to a step of its own, since one step of the workflow would have become too long for GitHub.
  - On a product image of today the picture stays until the text login prompt, since there is no sign-in screen in it yet.
- 2026-12-26T12:00Z Pushed base/early-kernel (dcdf139a7). No push run started (its commits were already on the remote through base/early-picture), so the full run was started by hand on the same commit; the Mac variant alone is run 51943796104.
- 2026-12-26T13:34Z base/early-kernel at dcdf139a7: the full run 51944602717 and the variant run 51943796104 both passed. The built configurations show the deferred takeover on all three kernels; no logo of its own on any (the recipe fails the build otherwise).
- 2026-12-26T13:35Z The kernel's part lands on main alone: the screen keeps what the firmware put there until text is written, and the kernel draws no logo of its own. Its full run is green (51944602717), and the Mac variant's (51943796104).
  - Next: once main has saved the new kernel, the picture itself (base/early-picture) gets its full run.
- 2026-12-26T15:03Z Merged main into base/early-picture (d366e29a5) and pushed; full run 51965107679.
- 2026-12-26T15:52Z Full run 51965107679: one check red so far, G3's restart of the sound services. It has nothing to do with this branch: the cause is a limit of the service that hands out sound's priority, and has its own task (T1717). That job is run again on the same commit when the run has ended.
- 2026-12-26T15:54Z Run 51965107679 (base/early-picture, d366e29a5): P3 passed, the product image's screen showed exactly the picture until the login prompt; all product tests passed. One job failed: integrity graphics, G3's check that the sound threads are real time again after a restart of the sound servers (one of wireplumber's two was not). The picture at 1280x800 (from the run), 1920x1080 and 3840x2160 (composed) is in build/t217/. The start file grew by the picture's 231 KB.
- 2026-12-26T15:55Z Full run 51965107679: the picture's own test passes in the product image. It is on the screen without a break until the login prompt; the coordinator looked at the screens.
  - 41 jobs green; one red check, the restart of the sound services (T1717, not this branch). Its job is running again on the same commit.
  - It lands when that is green. Left after that: the start with the Nvidia driver, on the test PC.
- 2026-12-26T16:15Z The picture is on main (merge of base/early-picture, d366e29a5). Its full run 51965107679 is green with the repeated job: 273 results, 267 pass, 6 only record a figure.
  - A product image shows our picture from before the kernel until the first text; a test image keeps its text.
  - Left: one start of the product's kind on the test PC with the Nvidia driver. Kit's first frame is T1631.
- 2026-12-26T16:15Z assigned: os-coordinator
- 2026-12-26T17:55Z blocked: On main. Left is one start on the test PC with its Nvidia card, with the first image that has the picture (main's run 51980147880 is testing it now). The owner's own picture replaces the placeholder whenever there is one.
- 2026-12-26T19:00Z The start as a product image makes it, on the test PC with the Nvidia driver: maker's logo, our placeholder, a very short black, then the sign-in screen. No text in any picture. The trial's boot entry is removed again.
- 2026-12-26T19:03Z unblocked
- 2026-12-26T19:03Z done

## Result

A picture of ours stands from before the kernel until the first screen of the system, on both architectures, and on the test PC with its Nvidia card there is no text in between.
The picture is a placeholder until the owner gives one; the desktop's own first frame is T1631.
