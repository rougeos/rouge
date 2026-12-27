---
id: T2174
title: Files — Keep a Save draft when a USB drive closes
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:17Z
parent: T2031
---

## Goal

T2053 kept the chosen name on a missing folder. T2172 canceled the entire dialog on volume closing. Bring both behaviors together in one Files request server with Home and generated disk openings.

Keep the draft available for another writable destination. Retire the original Replace prompt, selection and held items. An unrelated caller must keep working. Use a private test copy.

## Done when

- [ ] Close a disk before confirmation and while a check is delayed. Retain the draft and require a new choice and Replace confirmation on return, even for the same disk name. Only the original caller can cancel its whole request.
- [ ] Keep a separate Home or second disk request working on the same server. Show all holds and late replies finish with the original visit. Identify any integration gap before the portal grant.

## Log

- 2026-12-27T19:17Z started
