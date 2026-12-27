---
id: T2035
title: Kit — Connect Files to authorized external volumes and system eject
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T11:42Z
blocked: the interface of the base's half (T2034)
parent: T2031
---

## Goal

Files currently starts with Home. For T2031, agree with OS how the desktop can watch external devices, open an authorized volume as a separate root and request a whole-device eject. Keep existing refusals for arbitrary folder requests outside Home (D504).

For example, open the second volume of a USB disk in Files and choose a document in the native dialog. Another app still holds it when Eject is pressed. T111 owns the system explanation. After disconnect, a disk using the same label or mount location must not inherit the previous request.

## Done when

- [ ] Agree with OS and Apps how to get a current volume root and changed state, including access, loss and an eject reply. Keep disk paths and holder identity out of ordinary app requests.
- [ ] Demonstrate a read, a chooser handoff, a busy refusal with a system message, successful eject and a late reply across a reconnect with disposable volumes.

## Log

- 2026-12-27T11:42Z assigned: kit-coordinator
- 2026-12-27T11:42Z Sent to the base's and the apps' coordinators: what the framework needs.
  - A small service of ours in front of the disk service, in the form of the accounts' and the network's: a state file for each person, a socket for calls, and one file of examples that both sides' tests read.
  - Each device and volume has an id that is new at every attachment, and a volume's root has a path that is new too, so that nothing kept from an earlier disk can reach the next one.
  - Eject is done only when the whole device may be pulled out. A refusal says that the disk is in use, not by whom; the desktop names the holder in its own message (D173, T111).
  - Then the framework's part: a family with a stand-in, so that Files can be built before an image has the service.
- 2026-12-27T11:42Z blocked: the interface of the base's half (T2034)
