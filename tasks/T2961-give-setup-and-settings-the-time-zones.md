---
id: T2961
title: Give setup and Settings the time zones this computer offers
status: queued
owner: t2961-time-zones
area: kit
created: 2026-12-31
updated: 2026-12-31T12:55Z
parent: T497
---

## Goal

Setup and Settings need the list of time zones the computer accepts. Kit already reads and writes one selection through computer.timeZone (T1780). The preview used the language runtime’s list and sample cities. That list can differ from the system’s.

Use the system list described in os/docs/computer-answers.md (ListTimezones). On a new computer UTC can mean no choice yet. Offer Etc/UTC for an explicit choice. Apps will match the offline cities from T2948 to the available zones.

## Done when

- [ ] Apps can ask for the available time zone identifiers before and after sign-in. It can distinguish an unavailable service from a list.
- [ ] Check an explicit Etc/UTC choice and a missing service. Give Apps the names of the interface and the test double.

## Log

- 2026-12-31T12:55Z assigned: t2961-time-zones
- 2026-12-31T12:55Z Taken for build 87. The runtime's own list is no substitute: on the Mac it has 418 zones, none named Etc/UTC, and Asia/Calcutta where the system says Asia/Kolkata.
