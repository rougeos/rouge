---
id: T2031
title: Files — Browse external disks and eject them safely
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T11:43Z
parent: T117
---

## Goal

The owner, 27 December 2026

“For the files app: correctly manage external disks.”

Let a person find a connected disk, open the right volume, use their files and know when it is safe to unplug. Keep Home available if the disk disappears. Never send an old operation to a different disk with the same name.

Start with a focused design round and the interface with the system. Check the installed app on disposable volumes before calling this ready.

## Done when

- [ ] Agree with OS and Kit how Files learns about permitted disks and volumes, requests access and ejects a device. Respect the existing limits on opening paths from other apps.
- [ ] Review the sidebar and the connected, read-only, busy, removed and ejected states with the owner. Distinguish multiple volumes and disks with the same name.
- [ ] Browse and use the same authorized volume from Files and the native chooser. Check write refusal, saved state, recent folders, previews, open documents and cancellation during removal.
- [ ] Exercise a busy disk, interrupted copy, surprise unplug and reconnect with disposable media. A failed move keeps the original. A successful eject requires confirmation for the entire disk.
- [ ] Verify both architectures and inspect the installed result on main.

## Log

- 2026-12-27T11:41Z started: The current Files browser starts from Home. T322 checks that asking for the disk service finds a USB disk. That leaves the access granted to Files and the eject result to establish.
- 2026-12-27T11:42Z T2032 is the first design round. T2033 checks what happens to old work when a disk returns.
  - OS T2034 and Kit T2035 cover the disk service, the authorized volume and the desktop handoff. The current refusal of arbitrary folder requests outside Home stays in place (D504). T1931 already asks about dragging between disks.
- 2026-12-27T11:43Z OS confirmed on-demand disk detection and will try the service with disposable media. Kit plans a shared disk interface for Files and the chooser. The desktop owns the explanation of a busy disk.
  - A sandboxed editor needs access only to the selected document. T2036 asks when to mount an unlocked volume. T2032 and T2033 can proceed under either choice.
- 2026-12-27T11:43Z The existing file identity check excludes FAT and exFAT. Even a disk copied block for block can have its predecessor’s file identities. Asked OS and Kit to check an open directory and document handoff on removable media, including a renewed mount on the same device.
