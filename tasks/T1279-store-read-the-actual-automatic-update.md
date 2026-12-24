---
id: T1279
title: Store — Read the actual automatic update setting on the Updates page
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:26Z
parent: T851
---

## Goal

The current T508 preview assumes automatic updates are on. Settings T852 can turn them off and T516 may report the setting is unreadable. The Store reader in T1261 ignores any change that leaves the jobs alone.

Supply the confirmed setting for the Updates page from the same Store Watch that provides jobs. Settings remains the writer. Keep this to the controller and generated tests. Leave the preview and registered design unchanged.

## Done when

- [ ] Mount two Store readers with the action owner. A settings-only change must reach them even if the list of jobs stays the same. Use a single Store subscription. Exercise on, off, missing and unknown, a heartbeat, and disconnect and reconnect.
- [ ] Keep all action and cancellation guards on the current job list. No setting change should issue a request to install, update, remove or cancel, use the network or change Settings. Record the meaning of unavailable automatic updates for T508.

## Log

- 2026-12-24T06:24Z started
- 2026-12-24T06:26Z The T1261 reader drops the setting before comparing replies. Kit’s existing AppJobs contains both the jobs and the setting. I’ll keep that full reading so all readers and the action owner can check the same current object. T508 and the Settings writer remain untouched.
