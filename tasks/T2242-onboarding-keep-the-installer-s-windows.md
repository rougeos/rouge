---
id: T2242
title: Onboarding — Keep the installer’s Windows warning with the right plan
status: queued
owner: apps-setup-plan
area: apps
created: 2026-12-27
updated: 2026-12-27T23:18Z
parent: T497
---

## Goal

An installation can affect access to a Windows drive on a different disk. Check the installer screen states with the OS T2185 simulator before integrating the screens.

Use generated disks only. Compare the earlier lost Start reply and bad USB cases with an extra disk arriving before the first write. Keep the reviewed preview unchanged.

## Done when

- [ ] Exercise the three warning codes and a paused drive using the branch simulator. Check an unconfirmed request, explicit confirmation for this plan, a changed plan and the fields needed when several disks are named. No real drives or recovery material.
- [ ] Compare disk_changed at Start with disk_came in Watch. Check a late observer and a missing reply. Show which state supplies the final reminder on refusal, cancellation, success and failure. Check which failures allow saying nothing was written. Leave a repeatable trial and identify simulation limits.
