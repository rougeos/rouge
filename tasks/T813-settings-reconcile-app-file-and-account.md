---
id: T813
title: Settings — Reconcile app, file and account sizes before displaying storage totals
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:30Z
parent: T802
---

## Goal

Build the read-only accounting behind T802 independently of the design. Use OS T803 measurements and generated reports. Derive the account bar and ranked app and personal file totals from one consistent report.

Keep programs, shared runtimes, account data and cache savings distinct. A missing or contradictory reading must never become zero, free space or a claim that a person can reclaim it.

## Done when

- [ ] Check the complete, incomplete and combined examples with T802. Cover sparse files, repeated names, removed apps, shared runtimes, inconsistent and missing measurements, and a disk that reports assigned space as used.
- [ ] Document a small read-only boundary with T803 and verify the independent calculation on both architectures. Do not read anyone’s home folder or choose a privacy policy.
