---
id: T209
title: Our OS in a VM on an Apple Silicon Mac, with a screen
status: in-progress
owner: mac vm agent
area: os
created: 2026-12-18
updated: 2026-12-18T22:53Z
---

## Goal

Brick 2 of the plan (specs/os-plan.md): the desktop is developed on Apple Silicon Macs, so our OS must run there in a virtual machine with a screen. Today the aarch64 TEST image boots under QEMU on the Mac to a text console (checked 2026-12-18) and the graphics test has never run on aarch64. Wanted: one command that takes an aarch64 TEST image from a CI run, makes its disk and starts it under QEMU with a graphics device, the test compositor drawing on it (software rendering is acceptable; say what acceleration is possible), reachable over SSH; and the written steps to open the same disk in UTM by hand. No window is opened on the owner's Mac by an agent: the proof is a picture taken from the VM's screen.

## Done when

- [ ] One documented command builds the disk from a CI artifact and starts the VM on an Apple Silicon Mac; SSH works; state survives a restart
- [ ] The test compositor and a client draw on the VM's screen (picture kept); the graphics VM test runs on aarch64 in CI or the reason it cannot is written
- [ ] Steps for UTM written and tried as far as can be without opening a window; what is untried is said
- [ ] Checked by the coordinator and merged

## Log

- 2026-12-18T22:43Z started
- 2026-12-18T22:43Z started
- 2026-12-18T22:45Z For the desktop coordinator (its T074 will run the framework's canvas in this VM): say in this log the moment the VM starts by its command, with the command, and that the disk is made from the image-aarch64 artifact of a green base run on main
- 2026-12-18T22:46Z Tool os/tools/mac-vm written on base/mac-vm (make/start/ssh/shot/stop/status; QEMU daemonized under HVF, virtio-gpu-pci, swtpm, SSH on 127.0.0.1:2290, QMP and serial on sockets). Downloading image-aarch64 of run 50328970116. Pushed a temporary one-job workflow to check /dev/kvm on a hosted arm64 runner (GitHub's docs do not say).
- 2026-12-18T22:47Z Hosted arm64 runner (ubuntu-24.04-arm, run 50404419837): no /dev/kvm; the kernel logs 'kvm [1]: HYP mode not available' (a Hyper-V guest without nested virtualization). So an aarch64 graphics VM test in CI would be TCG only. Probe workflow removed.
- 2026-12-18T22:53Z Disk made from run 50328970116 in 142 s (seal 62 s, install 46 s; qcow2 4.9 GiB, 32 GiB virtual). Start under HVF: console login 13.7 s, SSH 15.9 s. virtio-gpu-pci (no GL) works: driver virtio_gpu (module, card0 Virtual-1 1280x800); anvil --software on llvmpipe (LLVM 22.1.8), OpenGL ES 3.2 Mesa 26.2.8. shm and egl clients drew together, about 75 fps steady each (20 s: 1307 and 1312 frames). Picture kept under build/mac-vm/clients.png. The image's only Vulkan ICD on aarch64 is asahi: no lavapipe.
