---
id: T209
title: Our OS in a VM on an Apple Silicon Mac, with a screen
status: done
owner: mac vm agent
area: os
created: 2026-12-18
updated: 2026-12-19T00:11Z
---

## Goal

Brick 2 of the plan (specs/os-plan.md): the desktop is developed on Apple Silicon Macs, so our OS must run there in a virtual machine with a screen.

Today the aarch64 TEST image boots under QEMU on the Mac to a text console (checked 2026-12-18) and the graphics test has never run on aarch64.

Wanted:
- one command that takes an aarch64 TEST image from a CI run, makes its disk and starts it under QEMU with a graphics device, the test compositor drawing on it (software rendering is acceptable; say what acceleration is possible), reachable over SSH;
- and the written steps to open the same disk in UTM by hand.

No window is opened on the owner's Mac by an agent: the proof is a picture taken from the VM's screen.

## Done when

- [x] One documented command builds the disk from a CI artifact and starts the VM on an Apple Silicon Mac; SSH works; state survives a restart
- [x] The test compositor and a client draw on the VM's screen (picture kept); the graphics VM test runs on aarch64 in CI or the reason it cannot is written
- [x] Steps for UTM written and tried as far as can be without opening a window; what is untried is said
- [x] Checked by the coordinator and merged

## Log

- 2026-12-18T22:43Z started
- 2026-12-18T22:43Z started
- 2026-12-18T22:45Z For the desktop coordinator (its T074 will run the framework's canvas in this VM): say in this log the moment the VM starts by its command, with the command, and that the disk is made from the image-aarch64 artifact of a green base run on main
- 2026-12-18T22:46Z Tool os/tools/mac-vm written on base/mac-vm (make/start/ssh/shot/stop/status; QEMU daemonized under HVF, virtio-gpu-pci, swtpm, SSH on 127.0.0.1:2290, QMP and serial on sockets).
  - Downloading image-aarch64 of run 50328970116. Pushed a temporary one-job workflow to check /dev/kvm on a hosted arm64 runner (GitHub's docs do not say).
- 2026-12-18T22:47Z Hosted arm64 runner (ubuntu-24.04-arm, run 50404419837): no /dev/kvm; the kernel logs 'kvm [1]: HYP mode not available' (a Hyper-V guest without nested virtualization).
  - So an aarch64 graphics VM test in CI would be TCG only. Probe workflow removed.
- 2026-12-18T22:53Z Disk made from run 50328970116 in 142 s (seal 62 s, install 46 s; qcow2 4.9 GiB, 32 GiB virtual).
  - Start under HVF: console login 13.7 s, SSH 15.9 s. virtio-gpu-pci (no GL) works: driver virtio_gpu (module, card0 Virtual-1 1280x800);
  - anvil --software on llvmpipe (LLVM 22.1.8), OpenGL ES 3.2 Mesa 26.2.8. shm and egl clients drew together, about 75 fps steady each (20 s: 1307 and 1312 frames).
  - Picture kept under build/mac-vm/clients.png. The image's only Vulkan ICD on aarch64 is asahi: no lavapipe.
- 2026-12-18T23:07Z Committed on base/mac-vm (3769254d, [skip ci]): os/tools/mac-vm (make, start [--window], ssh, shot, stop, status, test-graphics) and os/docs/mac-vm.md.
  - State survives stop/start: the machine area (sealed to the saved software TPM) opened again after restart, marker file intact (/home is tmpfs in the TEST image). integrity.py G1 and G2 run unchanged on aarch64 under HVF with 'mac-vm test-graphics': both PASS in 2 min 35 s, twice;
  - clients and kmscube at 72 to 75 fps. Correction to an earlier line: the image has lavapipe (lvp_icd) on aarch64; the earlier listing was cut short.
  - Accel: Homebrew QEMU has no virtio-gpu-gl-pci; UTM 5.0.9's bundled QEMU has virtio-gpu-gl-pci and Venus; the image has virgl (virtio_gpu_dri.so) but no Venus ICD.
  - UTM installed, not launched; UTM steps written, not tried. VM stopped; disk left at build/mac-vm/disk.qcow2.
- 2026-12-18T23:07Z checked: One documented command builds the disk from a CI artifact and starts the VM on an Apple Silicon Mac; SSH works; state survives a restart
- 2026-12-18T23:07Z checked: The test compositor and a client draw on the VM's screen (picture kept); the graphics VM test runs on aarch64 in CI or the reason it cannot is written
- 2026-12-18T23:08Z Checked by the coordinator from the branch: start gave a console login after 13.1 s and SSH after 15.2 s; the system was 'running' with no failed unit, 370 MB in use of 4 GiB;
  - the test compositor with two clients drew on the VM's screen (picture read: two windows on anvil's background); stop left no QEMU process.
  - The tool keeps everything under build/mac-vm and opens SSH on the loopback address only.
  - Not tried by anyone: --window (agents open no window on the owner's Mac) and the UTM steps, so that item stays open for the owner or the desktop team to try. Merged to main
- 2026-12-18T23:08Z checked: Steps for UTM written and tried as far as can be without opening a window; what is untried is said
- 2026-12-18T23:08Z checked: Checked by the coordinator and merged
- 2026-12-18T23:08Z done
- 2026-12-19T00:11Z For this tool, from T216 (the dev image), on branch base/dev-image:
  - os/tools/mac-vm make now writes the SSH public key (build/mac-vm/ssh/id_ed25519.pub, plus --key FILE.pub) to the disk's ESP as loader/credentials/rouge.dev.authorized_keys.cred, and start no longer types on the serial console:
  - it waits for SSH (checked on aarch64 under HVF: SSH 29.5 s after start) and types only as a fallback for an image without the door.
  - The host key is recorded in build/mac-vm/known_hosts and checked.
  - QEMU-only alternative, no disk step: -smbios type=11,value=io.systemd.credential.binary:ssh.authorized_keys.root=BASE64-OF-THE-PUBLIC-KEY-LINE.
  - Keep the swtpm folder with the disk: the host key and the test account live in the machine area.
  - VZ (no SMBIOS, no fw_cfg): the ESP file is the way; qemu-img convert -O raw build/mac-vm/disk.qcow2 disk.raw. Details in os/docs/dev-image.md.
