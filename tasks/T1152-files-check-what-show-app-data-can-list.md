---
id: T1152
title: Files — Check what Show App Data can list for installed and removed apps
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:32Z
parent: T771
---

## Goal

D525 lets a person see their own data, settings and state after a warning. Check which facts Files can already obtain from the platform for installed apps and apps removed with their data kept. Compare T756, T770 and T807 with the current Files reader.

Review the existing code and replay generated records only. Keep the visual review in T771 separate. Leave the administrator option to T1115.

## Done when

- [x] Give a worked example for an installed app, a built-in app with no data and a removed app with retained data. Identify which facts and saved folders exist, what must remain hidden and where Files has to wait.
- [x] Compare cancellation, a changed selection and a reinstall while waiting. Identify any missing information or shared operation needed for a read-only view and copying out. Do not change or read any real app data.

## Log

- 2026-12-24T01:27Z started
- 2026-12-24T01:27Z Comparing the account inventory and retained data with the existing reader, using generated records only. The host had no idle CPU at the last reading. This review needs no build.
- 2026-12-24T01:28Z Main has the T756 folders, but Files lists launchable rows from apps.names. T807 List adds facts for installed Flatpaks only. Neither reports retained data or the lifetime of a saved record.
  - The image launcher keeps settings and state in session locations. They cannot be shown as one app’s folders.
- 2026-12-24T01:30Z Replayed the documented Maps example through both Kit readers and the Files row projection with inert hooks. The 12 MiB is program size. Installed with files and installed without files gave the same rows.
  - Reader, a generated built-in, appeared before first launch and had no saved roots. Removed Maps looked exactly like erased Maps. An image-only first answer can also omit an installed Maps.
  - After the warning, restrict Flatpaks to validated data, config and .local/state roots. Keep installation and permission records, caches, temporary and sandbox files and session settings out.
- 2026-12-24T01:30Z checked: Give a worked example for an installed app, a built-in app with no data and a removed app with retained data. Identify which facts and saved folders exist, what must remain hidden and where Files has to wait.
- 2026-12-24T01:30Z Cancel before reading. Discard stale answers after a selection change, including a return to the same app. The current readers cannot distinguish a same-build reinstall.
  - T770 needs an authoritative association to retained data, original source, saved name and icon if known, and a way to check the record is still current. Directory names and T807’s starting copy are insufficient.
  - Files can reuse Kit’s single regular file copy with original identity and pinned folders. Keep the read-only source separate from Home and Open and Save. The guards are illustrative. Only generated records were used.
- 2026-12-24T01:30Z checked: Compare cancellation, a changed selection and a reinstall while waiting. Identify any missing information or shared operation needed for a read-only view and copying out. Do not change or read any real app data.
- 2026-12-24T01:31Z Replayed the generated examples with the current Kit and Files readers. Output matched exactly. The consent and record checks were examples, not implemented platform behavior. T770 already plans three states, original source, name, icon and an installation identifier. Asked OS to expose their current association for the confirmed read and later copy.
- 2026-12-24T01:31Z done
- 2026-12-24T01:32Z OS recorded the needed facts in T770. It plans a per-app check, a saved icon, and separate yes, no and unknown values for data. Do not add migration for test layouts. The installed and retained record service still needs implementation.

## Result

The existing readers cannot distinguish retained data from erased data. Reinstalling the same build can leave the readings unchanged. Files needs T770’s saved record and a way to recheck it before showing or copying data. OS has the findings.

Only generated records were used. No real data was read. T771 remains a sample.
