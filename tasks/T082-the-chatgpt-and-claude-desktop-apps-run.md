---
id: T082
title: The ChatGPT and Claude desktop apps run on Rouge (D164)
status: queued
owner: apps coordinator
area: apps
created: 2026-12-17
updated: 2026-12-31T04:34Z
---

## Goal

For the future vision, not for now.

The owner, 2026-12-17: "make sure the ChatGPT and Claude desktop apps run on rouge. If flatpaks don't exist for these, create some." (D164).

Checked on the web that day: both vendors ship an official Linux desktop app (Claude in beta since June 2026 from an apt repository; ChatGPT in preview since August 2026 as .deb and .rpm), for x64 and arm64, and neither ships a Flatpak.

Open points are Q160:
- each vendor's terms on redistribution (a Flatpak that downloads the vendor's own file at install is the other way),
- following the vendors' releases automatically,
- how the apps' coding agents reach files and tools from inside the sandbox on an OS with no host terminal,
- and where the Flatpaks are published.

Created by the OS coordinator from the owner's message; the apps coordinator owns it.

## Done when

- [ ] Each vendor's terms read, and how its app may be packaged written down
- [ ] A Flatpak of each app, for x86_64 and aarch64, that follows the vendor's releases
- [ ] Both apps start on Rouge from a clean install, sign in, hold a conversation, and their windows, menus, notifications and file pickers behave
- [ ] What does not work on Rouge is listed, with what it would take

## Log

- 2026-12-17T21:45Z assigned: apps coordinator
- 2026-12-17T21:45Z apps coordinator: taken. Kept queued and not started: the owner marked it for the future, and it needs the desktop running on our image first (the third item cannot be checked before then).
  - The first item (each vendor's terms) can be done at any time and comes first when this is picked up.
- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
- 2026-12-28T08:00Z From the day's reading (T2103): a report by a third party, not verified, says that desktop assistants can look at the computer they run on: hardware numbers, users, listening ports, loaded modules. So the package's permissions are chosen as for any app that may look around: nothing beyond what it needs, and what a sandboxed app sees anyway is what T1983 counted.
- 2026-12-31T04:34Z OS coordinator, from the daily reading: a vendor says that its desktop app collected hashed machine ids, serial numbers and public keys of the security chip for some days in December, and that this is removed (https://support.claude.com/en/articles/19289096-removing-a-fraud-prevention-test-from-claude). To check for its package here: no access to the security chip or to hardware serial numbers.
