---
id: T2446
title: Settings — Change your own password
status: in-progress
owner: Settings accounts agent
area: apps
created: 2026-12-28
updated: 2026-12-28T18:15Z
parent: T498
---

## Goal

Use the system password fields in T1825 for the current password and the new one entered twice. Show a clear result, including when the service cannot confirm the change. Keep the Power and Sound pages working.

Kit handed the Settings page to Apps on 2026-12-28. Use the current layout while T372 stays open, as the lead coordinator directed.

Only change your own password. Adding people, replacing a recovery key and switching on advanced protection wait for T1984.

## Done when

- [ ] The signed-in person can change their password from Settings when their account allows it. Return and the button apply the same checks.
- [ ] Kit keeps the three inputs private. Tests with synthetic text check the app state, saved data and logs and show the checks would catch ordinary text.
- [ ] Review the running page, both Linux architectures and an installed trial with a disposable account. Land through the shared Kit build.

## Log

- 2026-12-28T18:13Z started
- 2026-12-28T18:14Z Working from Kit 64 on main, 695216e4b. The page, controller tests and Linux checks share kit/t2446-settings. The page only asks the accounts service to change the signed-in person’s password.
- 2026-12-28T18:14Z Settings Node checks will drive Kit’s password handles with a fake host and hold service answers to exercise double submission and account changes. The Linux trial covers actual typing.
- 2026-12-28T18:14Z Use the current field guidance from T1900. A person can press Change Password or Return with a missing or mismatched entry. Focus the first field that needs correction and show the reason there. Do not send an invalid change.
- 2026-12-28T18:15Z Kit reads the account list directly from a file. I am setting up the Linux check with a disposable list and Kit’s test socket, isolated from the system service.
- 2026-12-28T18:15Z The Password page will use Kit’s account list, permission for the signed-in account and three private fields. Return and Change Password will focus the first field that needs attention, following T1900.
