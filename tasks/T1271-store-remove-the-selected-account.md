---
id: T1271
title: Store — Remove the selected account installation and keep app data
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:12Z
parent: T851
---

## Goal

Apply the existing Store removal rule to T516 and Kit T1254. Only the account program and its installed branches are candidates. Files has a separate data choice in T771. Store keeps data.

Use a controlled recipient and generated rows only. No real Remove, no new data operation, no screen or preview changes. Reuse the request handling from T1264 where appropriate.

## Done when

- [ ] Bind the action to the shown app, source, page and full set of installation IDs. Recheck an account app with a system copy, unreadable image inventory, stable and beta branches, changed or ambiguous installations and a new visit. Refuse a stale press and an image-only row.
- [ ] Send the exact set once. Exercise Changed, an open app, a lost reply, a completed job with no change or source, and replacement by the image copy. Reconcile locally and ask again on changed evidence. Never infer erasure or send another request by itself.

## Log

- 2026-12-24T06:10Z started
- 2026-12-24T06:12Z Review of T1268 found that a Cancel request confirmed never sent also hid the action for the rest of the download. As part of sharing the request owner, allow a fresh press only for that case while the same job is still cancellable.
  - Check the old callback remains retired. Never resend on its own or treat a lost answer as an unsent request.
- 2026-12-24T06:12Z On 06d2a5e6b the Store already has one request owner. I will share it between Install and Remove under useStoreActions and keep Cancel specific to Install.
  - Kit installationsOf rejects missing or repeated IDs, including duplicate List rows. A known account set can be checked separately from an unreadable image. The service takes only the app ID and that set.
