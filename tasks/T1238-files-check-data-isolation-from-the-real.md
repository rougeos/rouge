---
id: T1238
title: Files — Check data isolation from the real installed and trial launchers
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:07Z
parent: T891
---

## Goal

T891 verified generated packages and private launch fixtures. Trace the Files entry and data on the development image and through Kit’s account trial ID.

Check what can run now from the existing ingredients. Record any missing packaging step under OS T245. Preserve existing window state. Work with disposable data only.

## Done when

- [ ] Check both generated launch environments with the available OS and Kit launchers on Linux. Verify the same Home and separate databases. Include a missing or wrong data folder and a second start. Distinguish generated environments from real installed apps.
- [ ] Launch both installed IDs on the development image and compare state before and after opening, closing and reopening. Name the image and architectures checked and any remaining limits.

## Log

- 2026-12-24T05:03Z started
- 2026-12-24T05:04Z T245's repository builds the framework and com.rougeos.TestSample only. The Files element uses a separate pin. Checking the two launcher scripts in Linux with generated folders and the actual Kit trial packaging path.
- 2026-12-24T05:07Z First Linux arm64 start passed in a disposable namespace. The image shell script provisioned data, cache and tmp. The actual Kit CLI ran the Files worker. After a generated activation, the recording host saw the synthetic Home marker and a completed session end.
  - The generated account trial declares needs=1.0, matching both bundle headers and the launcher range 1.0–1.0. Checking repeat starts and negative cases.
