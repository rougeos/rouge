---
id: T076
title: Login banner names the upstream platform, not Rouge
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T12:29Z
---

## Goal

The text console's login banner says 'Freedesktop Platform 26.08': the image's /etc/issue is the one freedesktop-sdk ships. The OS's own identity file is already right (NAME=Rouge, ID=rouge).

Found by the Nvidia image's boot test and confirmed on the lab desktop on 2026-12-17.

Ship our own banner from one of our elements (no patch to freedesktop-sdk), and let the boot tests check the name at the prompt.

## Done when

- [x] The login banner names Rouge and its version in every image
- [x] A boot test checks it

## Log

- 2026-12-18T09:10Z started
- 2026-12-18T09:16Z Read: fdsdk's components/os-release.bst installs /etc/issue ('Freedesktop Platform 26.08 \n \l');
  - /etc is rebuilt from the image's /etc at each boot. util-linux 2.42.4's agetty reads /etc/issue, else /run/issue, else /usr/lib/issue (UAPI config order), and \S prints os-release's PRETTY_NAME.
  - Change on base/startup: the image step (os/include/oci-image.yml, beside os-release) removes fdsdk's /etc/issue and /etc/issue.net and writes /usr/lib/issue = '\S \n \l'.
  - Checks: S1 (TEST image) and P0 (product) now fail unless every banner line above a login prompt matches 'Rouge <version> ... tty*' and none says Freedesktop Platform;
  - the check was run against base run 50254138052's serial log (fails, as it should) and against the same log with the name replaced (passes).
- 2026-12-18T09:48Z Pushed with T096's round: base run 50269697812 builds the images with the banner; S1 and P0 check it.
- 2026-12-18T10:33Z Base run 50269697812: P0 failed on the new check, as it should have:
  - the product's banner was 'Rouge 0.1 (development)' then 'Kernel 7.3.8 on an x86_64 (ttyS0)'. /usr/lib/issue was in the sealed image (composefs dump),
  - but with /etc/issue removed, systemd's tmpfiles rule 'C! /etc/issue' (etc.conf) copies /usr/share/factory/etc/issue into /etc at each boot, and agetty reads /etc first.
  - Fixed on the branch (not pushed yet, so as not to cancel the run): the image step writes our '\S \n \l' to /etc/issue itself and removes only /etc/issue.net.
- 2026-12-18T11:32Z Base run 50278627176 (8963d1a6): every job passed. P0 (product image): banner 'Rouge 0.1 (development) rouge ttyS0';
  - S1 (TEST image, four boots): 'Rouge 0.1 (TEST, autologin on the serial and virtual consoles) rouge ttyS0'; no 'Freedesktop Platform' anywhere on the serial consoles.
  - The rouge-nvidia image shares the image step (PN passed; its banner is not checked). Ready for review on base/startup; not marked done.
- 2026-12-18T11:32Z checked: The login banner names Rouge and its version in every image
- 2026-12-18T11:32Z checked: A boot test checks it
- 2026-12-18T11:33Z Merged into main with T096 (da630779): /etc/issue is written by the image step from the OS's own identity (agetty's \S), issue.net removed;
  - boot tests S1 and P0 check the name at the prompt (P0 shows 'Rouge 0.1 (development) rouge ttyS0'). Run 50278627176 green
- 2026-12-18T11:33Z checked: The login banner names Rouge and its version in every image
- 2026-12-18T11:33Z checked: A boot test checks it
- 2026-12-18T12:29Z On the lab machine's screen the console reads 'Rouge 0.1 (TEST, autologin on the serial and virtual consoles) rouge tty1' (picture read by the coordinator); main's run 50286615787 green
- 2026-12-18T12:29Z done
