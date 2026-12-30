---
id: T2729
title: Apps service: Software learns why there is no list of apps yet, and what it may not be told
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T05:39Z
parent: T516
---

## Goal

Software may install apps from image 32 on (T516). The service that does it now says two things more, which our framework does not pass on yet.

- While there is no list of apps: whether it is being fetched, or why it could not be. Software says that to the person.
- Whether a person has already answered an app's questions is not told to Software. That must read as "not known".

The words for the person are Apps' (T508).

## Done when

- [ ] The state of a source says whether its catalog is being fetched, or why it could not be (offline, failed, a connection that may cost money), and says nothing when the service is older
- [ ] What the service does not tell Software about a person's answers reads as not known, never as a no
- [ ] The refusals of a call that Software may not make each read as what they are

## Log

- 2026-12-30T05:35Z started
- 2026-12-30T05:39Z Built and pushed b7c3830df on kit/t-apps-service-32: a source says whether its list of apps is being fetched, or why it is not there (catalogueFetch). What Software is not told about a person's answers already read as not known, and the refusals already read as what they are; a test now holds the first. Package tests 572 ok, 53 skipped; Software's tests 269 ok; type check clean. Kit run 52688362504 started.
