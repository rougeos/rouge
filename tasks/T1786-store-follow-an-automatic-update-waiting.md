---
id: T1786
title: Store — Follow an automatic update waiting for the app to close
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:53Z
parent: T1338
---

## Goal

OS T1642 lets an open app wait without a job while someone uses the computer. A person can still ask for Update or Update All. The Store must distinguish what it knows from a guess about why no job is running.

Compare the Store controllers with generated List and Watch replies using the landed reader. Prepare the observations needed on the installed test image. Keep the design unchanged.

## Done when

- [ ] Use two readers. Check an available update with no job, one app updating while another is open, a manual request while waiting, and an automatic start after exit. Compare the result when an app opens during a download.
- [ ] Record which replies support an action, progress or restart advice. Count requests and check reconnect or late messages. Leave a repeatable comparison and the installed checks for OS. Use generated data only.

## Log

- 2026-12-26T20:52Z started
- 2026-12-26T20:53Z The OS releases a deferred update as an individual automatic Update, without a new UpdateAll group. A group already downloading can omit an open app. In that case an explicit UpdateAll starts a separate group. Checking how the Store tracks both paths.
