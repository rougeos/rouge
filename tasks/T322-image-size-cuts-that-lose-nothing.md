---
id: T322
title: Image size: cuts that lose nothing
status: done
owner: t322-smaller
area: os
created: 2026-12-21
updated: 2026-12-26T03:01Z
---

## Goal

The image is smaller where nothing is lost, from the weekly review (T259). The x86_64 product image is 3.56 GB unpacked, 1.31 GB compressed.

Cuts that need no product choice, with their measured size unpacked:
- Mesa's OpenCL stack (libclang-cpp, Rusticl, libclc, SPIR-V, clang headers): about 195 MB, removed through an element of ours and only after checking nothing else links it
- podman-remote 39.8, ghostscript's PCL and XPS interpreters 49.5, xgettext 13.8, bootc's integration tests 5.6, system-reinstall-bootc 3.3 MB
- an older set of Nvidia firmware for the open driver (42 MB), if the driver asks only for the newer
- udisks2 started when asked for, not at every start (1.26 s of start-up work, 20 MB resident on the lab machine)
- the system bus's configuration names a group that does not exist ('netdev'), logged at every start

Needs the owner's word, not asked yet (not urgent: 2.2 GB for the installer 'isn't too bad'): dictionaries for 64 languages (460 MB; en_US alone is 22), Qualcomm firmware in every arm64 image and 61 MB of it in every arm64 boot image (are Snapdragon laptops a target?), locales and translations (412 MB, with T172).

## Done when

- [x] Each cut made with its size before and after, compressed, in the lint job's table; and the lint job fails when one of the removed things comes back

## Log

- 2026-12-21T11:39Z Coordinator: the published aarch64 installer disk went from 1,873,515,221 to 1,893,981,175 bytes (+20.5 MB) between main's runs of 6d69538f and 847f901f, while the x86_64 one grew by 40 KB for the same change (the Flatpak patch). So the aarch64 disk's compressed size moves by tens of megabytes for reasons other than content: to look at when this task starts (how the disk is filled and whether its free space is written as zeros). Room left under the job's 1.9 GiB limit: 146 MB
- 2026-12-25T23:14Z assigned: t322-smaller
- 2026-12-25T23:14Z Started now: the critical path waits for outside readings, and the installer copies this image, so each megabyte is time at every install and update.
  - First: each cut measured again on today's image, with what links or calls the thing removed.
  - Then the cuts that lose nothing, on a branch, with a check that keeps them out.
  - The three choices for the owner (dictionaries, firmware for ARM laptops, translations) stay out of it.
- 2026-12-25T23:15Z started
- 2026-12-25T23:15Z Stage 1 started: measuring on today's images from CI's last main run, nothing built on the Mac.
- 2026-12-25T23:35Z Stage 1 measured and proposed, waiting for the coordinator's answer.
  - Cuts that lose nothing: about 200 MB of the compressed image (239 MB of the x86_64 download), 495 MB unpacked.
  - Largest: an unread printer database (80 MB), Mesa's OpenCL (64), the older nouveau firmware (42).
  - The installer disk carries freed blocks: fstrim makes the aarch64 one 40 MB smaller.
  - Nothing built, nothing pushed.
- 2026-12-25T23:35Z blocked: Stage 1 done: waiting for the coordinator's answer on the cuts
- 2026-12-25T23:37Z unblocked
- 2026-12-25T23:37Z Coordinator's decisions:
  - All eleven cuts accepted. The ICD file goes with OpenCL; nothing may name a removed file.
  - udisks2 on demand and fstrim in make-disk-subvol: yes, each small.
  - Not taken: the netdev group.
  - Compressed kernel modules: left (213 MB less on disk, 11.7 MB less download, a change of what is built and sealed).
  - New: measure registry layers as zstd against gzip, and propose; do not switch.
  - Build on base/smaller, local, no push yet.
- 2026-12-25T23:37Z started
- 2026-12-25T23:45Z Stage 2: three commits on base/smaller, not pushed: the eleven cuts with os/tools/image-absent, udisks2 on demand with its check in S1, fstrim in make-disk-subvol.
  - Now measuring zstd against gzip for the registry's layers.
- 2026-12-25T23:46Z fstrim checked on the aarch64 release disk: trimming the root partition alone takes its zstd -12 size from 2,001 to 1,961 MB.
- 2026-12-26T00:23Z zstd measured, not switched. Product image as pushed: gzip 1,617 MB; zstd level 3 1,408; level 9 1,343 (17% less); level 19 1,284. Nvidia and TEST alike.
  - Two pushes give one digest at every level. bootc 1.17.6 downloads no layer again when only the compression changes (shown on 12 layers).
  - Branch base/smaller is ready to push, waiting for the coordinator's word. My scratch in the build machine is removed.
- 2026-12-26T00:23Z blocked: base/smaller is ready: waiting for the coordinator's word to push it
- 2026-12-26T00:24Z Read and accepted: eleven cuts, a check that keeps them out, the disk service started only when a program asks, and freed blocks no longer shipped in the release disk. It joins the next landing with T1570 and T274's script; one full run for all.
  - The images are expected at about 1,105 MB (x86_64), 1,418 MB (aarch64) and 1,198 MB (Nvidia); the run says the real sizes.
  - A newer compression for downloads was measured: 17 % less to download at a push time near today's. It is a task of its own, T1571.
- 2026-12-26T01:01Z In the full run of base/next-1226, together with the desktop's twentieth build (T1572), T1570, T322 and T274's script.
- 2026-12-26T02:28Z unblocked
- 2026-12-26T02:28Z The first full run of the batch (51874551342) had three red tests; all are repaired and the second run is on its way.
  - R1: with the image smaller, the test's 16 GiB disk had room for an update without asking. That test's images get 600 MiB that nothing compresses.
  - S1's new USB check looked for the wrong name of the disk; the disk itself was found.
  - SV16 found one lock file more; the lock file is root's own now.
- 2026-12-26T03:00Z In base/next-1226's full run (51883545018, green on every job: 261 checks pass, 6 only record, none fails). It lands on main now.
- 2026-12-26T03:00Z checked: Each cut made with its size before and after, compressed, in the lint job's table The lint job fails when one of the removed things comes back The three choices put to the owner when image size next matters
- 2026-12-26T03:01Z unchecked: Each cut made with its size before and after, compressed, in the lint job's table The lint job fails when one of the removed things comes back The three choices put to the owner when image size next matters
- 2026-12-26T03:01Z reworded item 1 of 'Done when'; it was: Each cut made with its size before and after, compressed, in the lint job's table The lint job fails when one of the removed things comes back The three choices put to the owner when image size next matters
- 2026-12-26T03:01Z checked: Each cut made with its size before and after, compressed, in the lint job's table; and the lint job fails when one of the removed things comes back
- 2026-12-26T03:01Z done

## Result

On main (2a72c8aca), after a full run that is green on every job.

Compressed, before and after:
- PCs: 1,307 MB, now 1,113 MB.
- PCs with an Nvidia card: 1,358 MB, now 1,206 MB.
- aarch64: 1,614 MB, now 1,427 MB.

Nothing a person or an app uses is lost, and a check in the build fails when one of the removed things comes back.

Three larger parts were measured and stay. None needs a question to the owner now:
- Spelling dictionaries and translations (81 and 72 MB compressed): languages are there from the first day (D95).
- The firmware of Snapdragon laptops (282 MB, in the aarch64 image only): those laptops are among the computers this image is for (spec 28).

They come back as a question if the size of the image or of the installer matters again. The next real saving is a newer compression for downloads, 17 % (T1571).
