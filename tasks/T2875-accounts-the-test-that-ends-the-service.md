---
id: T2875
title: Accounts: the test that ends the service during a shrink finds no shrink to end
status: in-progress
owner: t178-test
area: os
created: 2026-12-31
updated: 2026-12-31T07:28Z
parent: T178
---

## Goal

The image test S-C-died ends the account service while it makes a person's folder smaller, and checks that nothing in the folder is lost. It is there because a crash at that moment must never cost anybody a file.

It judged nothing in two runs on image 34, nor in one on an earlier image. Each time it reports 'no try ended the service while a shrink ran'. The folder has the same size before and after, so perhaps no shrink begins at all.

This task finds out why, and makes the test catch the moment again. If the cause is in the service and not in the test, that is reported first.

## Done when

- [x] The cause is known, shown by a measurement and not guessed
- [ ] The test ends the service during a real shrink, in five runs of five on a hosted machine
- [ ] It turns red when the protection is taken out

## Log

- 2026-12-31T06:50Z started
- 2026-12-31T06:54Z Trial started on a hosted runner (gh-52919279634, image of run 52900441777): the test now records the folder, the partition and the service's own lines while it waits for a shrink.
- 2026-12-31T07:02Z The first measuring run stopped before the test (a wrong part name in my script); started again.
- 2026-12-31T07:28Z Measured: the shrink the test waits for is never started. The account service decides not to ask for it, so the cause is in the service and not only in the test. Reported to the coordinator; nothing changed.
- 2026-12-31T07:28Z checked: The cause is known, shown by a measurement and not guessed
