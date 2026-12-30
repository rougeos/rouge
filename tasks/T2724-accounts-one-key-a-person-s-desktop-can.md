---
id: T2724
title: Accounts: one key a person's desktop can leave at shutdown and take back once
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T04:31Z
---

## Goal

After a restart, windows show a gray picture of themselves until their app is back (T2695). The owner wants these pictures deleted strictly and never seen by another app.

The desktop encrypts them into the person's own cache. The account service keeps the one key, from the shutdown to the next sign-in, and gives it out once. Without it the pictures are noise.

It is a wish of the desktop's coordinator. It is not on the way to the M1 laptop, so it waits behind that.

## Done when

- [ ] The person's compositor can hand over one key at shutdown and take it once at sign-in; taking it deletes it, also across a power cut
- [ ] Every other program, a session that is not in front and another person are refused
- [ ] The key goes with the account, and an old one is gone after the next start whether it was taken or not
