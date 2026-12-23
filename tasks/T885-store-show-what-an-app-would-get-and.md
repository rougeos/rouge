---
id: T885
title: Store — Show what an app would get and what the installed copy can use
status: in-progress
owner: t885-store-access
area: apps
created: 2026-12-23
updated: 2026-12-23T15:26Z
parent: T508
---

## Goal

Keep the access of the offered build separate from the current installation, even during an update. Use the shared Kit reader from T817 for the OS T807 replies.

Make unavailable information clear. An app can have access from the system or the account even when none of its own requests are granted. Leave design feedback with T508.

## Done when

- [ ] Exercise the T782 examples and the fourth case where the app requests only a right the image already grants. Preserve unknown kinds and conditions, partial access, a known empty answer and unavailable rules.
- [ ] Check the source and commit when changing apps or receiving an update. Exercise delayed replies and keep unrelated details visible when permissions are unavailable. Verify with T817 on both Linux targets.

## Log

- 2026-12-23T15:24Z started: Comparing T817 and the OS draft with the existing Store trial. Generated replies only, separate from the preview.
- 2026-12-23T15:26Z T817 at eb1e3f5ec supplies the typed Look and Access methods. The shared reader preserves asked rights, partial grants, conditions and the reason for unavailable rules. The T508 trial predates these fields.
  - Using that Kit revision only under build. The proposed Store workspace and its link applied to the separate T880 lock in a scratch copy.
