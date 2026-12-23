---
id: T824
title: Test jobs: a slow package server is given up on
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T12:51Z
---

## Goal

A test job does not lose an hour to a slow package server.

On 2026-12-23 one test job of run 51321122960 took 61 minutes, where the same kind of job takes about 23. 39 of them were the download of the test tools (92 packages) from Ubuntu's server, which sent to that one runner at some 25 KB a second. The other jobs of the run were not touched.

The landing of three finished tasks waited about 40 minutes for it. Nothing in the job limits such a download today: apt only gives up when a server sends nothing at all.

## Done when

- [ ] How often it happens is counted from the runs of the last two weeks, one call a list
- [ ] A download that is too slow is started again within a few minutes, from another server if there is one; tried with a server slowed on purpose
