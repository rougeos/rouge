---
id: T1777
title: Store — Keep the reviewed source through the end of an installation
status: in-progress
owner: Store jobs agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:30Z
parent: T1766
---

## Goal

T1768 checked the source when a person pressed Install. OS T1773 confirms that the service installs the exact build, but a source can change while the job runs. Updates then follow its name.

Trace the Store’s handling of that job through a new List in two windows. Establish when the source differs, when it is unchanged and when the Store cannot yet tell. Preserve the service’s actual result. Use generated replies and keep T508 unchanged.

## Done when

- [ ] Check a changed source with the same build before and after Done, an unchanged source, a lost or late List and an unrelated source changing. Count all writes. Do not repeat Install or remove an app automatically.
- [ ] Reproduce any gap in the existing controllers. Provide a small private correction and a repeatable check. Record where a future installed check and the T1600 service change are required.

## Log

- 2026-12-26T20:30Z started
