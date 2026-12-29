---
id: T234
title: Nvidia: the device nodes a user's session needs are missing at start
status: done
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-29T03:30Z
---

## Goal

A signed-in user's compositor starts on Nvidia hardware with nothing done by hand: Nvidia's device nodes exist with the right access before a session starts

## Done when

- [x] The Nvidia image creates /dev/nvidiactl, /dev/nvidia0, /dev/nvidia-modeset and the uvm nodes when the driver loads (a udev rule or a unit of ours, the way distributions do it, with the access a session's user needs and no more), from our own files and with Nvidia's files unmodified
- [x] Checked by the coordinator on the lab desktop from main: after a fresh start, rouge-session start dev brings anvil up on the Nvidia card as the user, and clients draw

## Log

- 2026-12-19T02:25Z started
- 2026-12-19T02:25Z started
- 2026-12-19T02:29Z Read: no element installs nvidia-modprobe (nvidia/userspace.bst ships only nvidia-smi and libnvidia-ml from Nvidia's tools), so nothing in the image can make the nodes for a user.
  - How the modules load today: nothing at boot by list (no modules-load.d, nothing in the initramfs, no kernel argument);
  - udev loads nvidia by the card's PCI alias when it handles the boot devices, and modprobe's 'softdep nvidia post: nvidia_drm nvidia_uvm' (50-rouge-nvidia.conf) loads nvidia_drm (which pulls nvidia_modeset) and nvidia_uvm right after it.
  - The test image's driver switch (nouveau/none) writes 'install nvidia* /bin/false' in /run/modprobe.d before udev starts, so no Nvidia module loads then.
- 2026-12-19T02:29Z Mechanism chosen: a udev rule of ours (60-rouge-nvidia.rules) on the add event of the modules nvidia, nvidia_modeset, nvidia_uvm, on a card's bind to nvidia and on the add of its DRM nodes,
  - running a short program of ours (/usr/libexec/rouge/nvidia-device-nodes) that makes the nodes from /proc/devices and /proc/driver/nvidia the way nvidia-modprobe does (same numbers, owner, mode, NVreg_DeviceFile* settings honoured).
  - Checked locally: udevadm verify (systemd 259) passes;
  - a test with a fake /proc (os/tests/nvidia-device-nodes.sh, 8 checks incl. a uvm major change and 8 runs at once) passes as root in the build machine.
- 2026-12-19T02:30Z Commit 056f0e7c on base/nvidia-nodes (rule, program, settings.bst installs them, lint checks in base.yml, the fake-/proc test). Base run 50431993322 started.
  - Access kept at the driver's default, root:root 0666 (NVreg_DeviceFile* honoured): udev's uaccess ACLs only apply to nodes udev knows, and these are not udev devices, so a seat-based choice is not available this way;
  - a group was not shown to work for the compositor, a Flatpak app and a container. Known width.
- 2026-12-19T03:39Z Run 50431993322: images, integrity (graphics included), accounts and updates all green;
  - lint failed at the new test: podman leaves CAP_MKNOD out by default, so mknod was refused in the container (the rule and program were present and udevadm verify passed in the image).
  - Reproduced in the build machine with our aarch64 TEST image: fails by default, all 8 checks pass with --cap-add=MKNOD. Fix pushed; the run's last job (aarch64 image) is cancelled by the push.
- 2026-12-19T05:29Z Run 50438872845 at 1e6d0e28: every x86_64 job green, lint included (in rouge-nvidia and rouge-test: rule and program present, udevadm verify passes, the 8 fake-/proc checks pass in the image itself; absent from rouge).
  - Integrity (graphics included), accounts and updates green. Not ended: the aarch64 image job, in its Build step for 1h45m at 05:29Z.
  - The previous run's aarch64 job was just as long (still building after 70 min).
  - This change touches no aarch64 element (nvidia/ is x86_64 only), so the wait is not this change's; recorded as a bottleneck for the coordinator. Stopped waiting; the work is done and handed over.
  - The real proof is the lab check (commands in the report).
- 2026-12-19T05:31Z Coordinator: read the rule, the program and the lint change.
  - Tried on the lab desktop before the merge, with the branch's rule and program loaded from a temporary place (no restart): /proc/devices there names nvidia, nvidiactl, nvidia-modeset (195) and nvidia-uvm (234), as the program expects;
  - each of the three events (module add, PCI bind, DRM node add) made the five nodes with the driver's default access;
  - rouge-session start dev then brought anvil up as uid 1000 on the card (GL Renderer NVIDIA GeForce RTX 5080, EGL hardware acceleration enabled), and the test client drew 60 frames a second with EGL and with Vulkan.
  - Stopped the session and removed the temporary files and nodes.
  - Run 50438872845: every x86_64 job green, lint included; its arm64 image job was still building (T228) and this change adds nothing to an arm64 image, so merged without waiting for it.
  - Still to see, from main's image after a fresh start: the nodes present with nothing done by hand
- 2026-12-19T07:52Z Coordinator, on the lab desktop from main (run 50457118931, image a5799213), after a fresh start with nothing done by hand: the five nodes are there (nvidiactl 195:255, nvidia0 195:0, nvidia-modeset 195:254, nvidia-uvm and nvidia-uvm-tools on major 234), made at start-up by the rule;
  - no udev program failure, no failed unit, start-up 15.8 s in all (3.9 s userspace). rouge-session start dev: the test compositor as uid 1000 with hardware EGL on the card;
  - the EGL client 60.4 fps, the Vulkan client 60.5 fps; session stopped. Not tried: a reload of the driver, sleep and wake.
  - The update itself was the first real use of the corrected lab tool (T235): 43 s from command to answer, the host key kept, nothing typed
- 2026-12-19T07:52Z checked: The Nvidia image creates /dev/nvidiactl, /dev/nvidia0, /dev/nvidia-modeset and the uvm nodes when the driver loads (a udev rule or a unit of ours, the way distributions do it, with the access a session's user needs and no more), from our own files and with Nvidia's files unmodified
- 2026-12-19T07:52Z checked: Checked by the coordinator on the lab desktop from main: after a fresh start, rouge-session start dev brings anvil up on the Nvidia card as the user, and clients draw
- 2026-12-19T07:52Z done
- 2026-12-29T03:30Z From the old OS plan (T2527): the device nodes are open to every local user, Nvidia's default. Narrowing that is a later piece of the security foundations.
