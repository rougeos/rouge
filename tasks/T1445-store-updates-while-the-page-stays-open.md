---
id: T1445
title: Store updates while the page stays open
status: done
owner: Store inventory agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:40Z
parent: T851
---

## Goal

Find the earliest supported way for a Store page to notice that an older process has exited. Use the two installed trials from T1443 and the current Kit and OS interfaces.

## Done when

- [x] Identify which existing notifications reach the Store, what each means and whether a local reread is sufficient.
- [x] Try exit before and after a return, a second launch and a failed read with generated records. Report a small fix or the missing platform signal.

## Log

- 2026-12-24T12:35Z started
- 2026-12-24T12:36Z The app service Watch repeats jobs and the update preference. The running commits and restart state come from List. Kit’s apps.runs names service-manager starts, without a commit or ordering against List. apps.running samples once a second and aggregates multiple copies.
  - Comparing the current main and T1375 Store controllers with both recorded trials, including a late exit and a failed local read.
- 2026-12-24T12:38Z Six identical job frames after exit caused no Store read. A fresh local read cleared restart with one List and one Access. A generated unit departure after List had caught up did the same. An early or unobserved departure left the stale result intact.
  - A failed read withheld the page and marked the saved inventory stale. A deliberate local retry recovered. Adding the newly landed main at 6f1f9640f and a comparison with the updated build starting separately.
- 2026-12-24T12:38Z checked: Identify which existing notifications reach the Store, what each means and whether a local reread is sufficient.
- 2026-12-24T12:39Z All 102 cases matched across three runs. The main Store now rereads once on return if restart was indicated. An exit after returning still changes no job and triggers no reading.
  - If a second launch follows a separate exit, checking only until restart clears misses the new start. Reading both transitions costs two List and two Access calls. A delayed earlier read can be superseded without letting the old reply publish.
  - For an automatic guarantee the signed Store needs a notification after List reflects the changed open builds. Desktop unit hints are unavailable inside a sandbox. No timers or production change proposed.
  - Replay and limits are in build/t1445/README.md. Both installed records supplied the service data. Event ordering, failures, focus and desktop units were modeled.
- 2026-12-24T12:39Z checked: Try exit before and after a return, a second launch and a failed read with generated records. Report a small fix or the missing platform signal.
- 2026-12-24T12:40Z I matched all 102 generated records using the landed Store controller. An exit before return was visible. An exit afterwards could leave the page unchanged even after six deliveries of the last Watch result. OS T1448 requests an ordered cue to reread.
- 2026-12-24T12:40Z done

## Result

A local read updates the page when the current inventory is available. A job snapshot, a window focus change or a process count alone cannot promise that update. The automatic refresh of an open page needs a supported change notification. No polling added.
