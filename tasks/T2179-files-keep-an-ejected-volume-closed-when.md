---
id: T2179
title: Files — Keep an ejected volume closed when its neighbor stays busy
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T19:54Z
parent: T2031
---

## Goal

The new T2034 examples include a two-volume drive that ejects only partly, and a successful eject where power stays on. Check what Files should still show and which folders can accept requests, using the examples at d37dda6d6.

Compare the current T2032 sample with the behavior in a private, nonvisual trial based on T2033. Describe the smallest public information Files needs from Kit in T2035. Kit owns the system reader. Do not add one to Files or change the owner’s preview.

## Done when

- [x] Trace the closing of one volume before the other returns busy. Keep the closed volume unavailable, retire old selections and reject late answers. Show how Files gets a current opening for the remaining volume.
- [x] Contrast a completed eject with power still on, a busy or failed eject, and a disconnect. Check the surviving drive in the matching-name examples and report any mismatch without proposing a new design.

## Log

- 2026-12-27T19:48Z started
- 2026-12-27T19:49Z The busy example has one closed volume and one open volume. Only the current state lists the remaining opening and access. The busy reply alone gives no folder. The powered reader stays listed with a closed volume after a successful eject.
- 2026-12-27T19:50Z The preview correctly ties each timer to one request and keeps Disk 2’s number. Its busy sample keeps the device ready behind the system message. Every child shares the device status. There is no independent open or closed state on a volume. I will keep this a source comparison and run the generated cases only against the earlier private model.
- 2026-12-27T19:51Z Five private checks passed. Both old visits stopped during closing, Home remained usable and four delayed answers were rejected. Only the second volume recovered through a fresh visit with the same opening. The first stayed unavailable.
  - A simulated read-only change blocked Save. A different opening required a new choice. In a negative control, returning both prior openings on a busy reply wrongly made the closed one usable. Root verification here is a stand-in for Kit.
- 2026-12-27T19:51Z checked: Trace the closing of one volume before the other returns busy. Keep the closed volume unavailable, retire old selections and reject late answers. Show how Files gets a current opening for the remaining volume.
- 2026-12-27T19:52Z The 14 checks distinguish done with either power result, failed, gone and disappearance. After done with power on the system still lists a reader with closed media. Both the earlier model and the preview remove the device on success. The model also reduces failed to an unconfirmed answer.
  - The matching-name pair keeps Disk 2 and its volume numbered 2. Both system examples have its volume closed. In a separate generated variant with Disk 2 open, its pending read survived eject of Disk 1.
- 2026-12-27T19:52Z All 16 cases passed including two final controls. A busy service refusal has no eject number and gives no evidence of a held volume. A late success did not mark a newly opened volume safe to remove.
  - Kit T2035 needs current per-volume state, opening, access and a checked root, plus the eject number and result independent of the connected list. The examples contain this information. No additional system field identified.
  - Replay with python3 -I -B -S build/t2179/replay.py. Generated data and simulated visits only. The preview was read as source and left unchanged. No disk, service or installed app was tested. Ready for review.
- 2026-12-27T19:52Z checked: Contrast a completed eject with power still on, a busy or failed eject, and a disconnect. Check the surviving drive in the matching-name examples and report any mismatch without proposing a new design.
- 2026-12-27T19:54Z I replayed the 16 cases. The log matched exactly. The remaining open volume used a fresh visit after busy. Four late replies were rejected. The still-powered reader remained present with its media closed.
  - The comparison identified a missing per-volume state in T2032. It did not change the preview or call the live service.
- 2026-12-27T19:54Z done

## Result

A busy eject can leave only part of a disk open. Read the current state and get a fresh checked root for any surviving volume. Never restore every pre-eject folder from the busy answer.

A successful eject can leave a powered reader listed with closed media. It is safe to remove only for the matching completed request. The trial used OS examples and generated visits. Physical ejection, the Kit service and the running UI still need checks.
