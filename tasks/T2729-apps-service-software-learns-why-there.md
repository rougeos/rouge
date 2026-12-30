---
id: T2729
title: Apps service: Software learns why there is no list of apps yet, and what it may not be told
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T07:06Z
parent: T516
---

## Goal

Software may install apps from image 32 on (T516). The service that does it now says two things more, which our framework does not pass on yet.

- While there is no list of apps: whether it is being fetched, or why it could not be. Software says that to the person.
- Whether a person has already answered an app's questions is not told to Software. That must read as "not known".

The words for the person are Apps' (T508).

## Done when

- [x] The state of a source says whether its catalog is being fetched, or why it could not be (offline, failed, a connection that may cost money), and says nothing when the service is older
- [x] What the service does not tell Software about a person's answers reads as not known, never as a no
- [x] The refusals of a call that Software may not make each read as what they are

## Log

- 2026-12-30T05:35Z started
- 2026-12-30T05:39Z Built and pushed b7c3830df on kit/t-apps-service-32: a source says whether its list of apps is being fetched, or why it is not there (catalogueFetch). What Software is not told about a person's answers already read as not known, and the refusals already read as what they are; a test now holds the first. Package tests 572 ok, 53 skipped; Software's tests 269 ok; type check clean. Kit run 52688362504 started.
- 2026-12-30T07:05Z Kit run 52692185175 on 665b171e4 is green on both processor types, read job by job: no FAIL lines; the unjudged and known lines are of checks this work does not touch.
  - The first run (52688362504) had one red job: Settings' check did not yet expect the word reached (T2719). The fix already on kit/joint-79 was taken.
  - Ready for the coordinator to read and land.
- 2026-12-30T07:05Z checked: The state of a source says whether its catalog is being fetched, or why it could not be (offline, failed, a connection that may cost money), and says nothing when the service is older
- 2026-12-30T07:05Z checked: What the service does not tell Software about a person's answers reads as not known, never as a no
- 2026-12-30T07:05Z checked: The refusals of a call that Software may not make each read as what they are
- 2026-12-30T07:06Z Read by the coordinator and on main as 04c02b6261, alone, so that image 32's Software can use it. Its full run 52692185175 is green on both processors.
  - When the base's image 32 branch lands, the copy of its interface file goes (kit/packages/system/test/apps-next.varlink).
- 2026-12-30T07:06Z done
- 2026-12-30T07:06Z Correction: the commit on main is 801ca31cba (04c02b6261, named before, was refused as main had moved; the content is the same).
