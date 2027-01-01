---
id: T2663
title: Setup: the desktop does not wait for a service manager that is silent
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T23:08Z
---

## Goal

The OS team saw setup's desktop wait 5 seconds for the person's service manager before it is ready, where that manager does not answer: 7.7 s in all, and 3.7 s for the sign-in screen. On a new computer this is the first thing a person sees.

## Done when

- [x] It is known whether an ordinary first start waits like this, or only one with a fault
- [ ] Setup's desktop is ready without that wait, while what it starts still finds the screen
- [ ] A person's own session still tells the manager before it says that it is ready

## Log

- 2026-12-29T23:08Z The OS team: only where their test had stopped the service manager on purpose. An ordinary start of setup does not wait. So it is a safety for a rare fault, not urgent; to give the word beside the ready sign in setup is enough.
- 2026-12-29T23:08Z checked: It is known whether an ordinary first start waits like this, or only one with a fault
