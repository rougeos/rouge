---
id: T1152
title: Files — Check what Show App Data can list for installed and removed apps
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:28Z
parent: T771
---

## Goal

D525 lets a person see their own data, settings and state after a warning. Check which facts Files can already obtain from the platform for installed apps and apps removed with their data kept. Compare T756, T770 and T807 with the current Files reader.

Review the existing code and replay generated records only. Keep the visual review in T771 separate. Leave the administrator option to T1115.

## Done when

- [ ] Give a worked example for an installed app, a built-in app with no data and a removed app with retained data. Identify which facts and saved folders exist, what must remain hidden and where Files has to wait.
- [ ] Compare cancellation, a changed selection and a reinstall while waiting. Identify any missing information or shared operation needed for a read-only view and copying out. Do not change or read any real app data.

## Log

- 2026-12-24T01:27Z started
- 2026-12-24T01:27Z Comparing the account inventory and retained data with the existing reader, using generated records only. The host had no idle CPU at the last reading. This review needs no build.
- 2026-12-24T01:28Z Main has the T756 folders, but Files lists launchable rows from apps.names. T807 List adds facts for installed Flatpaks only. Neither reports retained data or the lifetime of a saved record.
  - The image launcher keeps settings and state in session locations. They cannot be shown as one app’s folders.
