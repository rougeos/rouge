---
id: T2871
title: Apps' calls for development environments: make, change, and follow the first download
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:51Z
parent: T2867
---

## Goal

Terminal shows the first download of an environment, and Settings can make, change and remove environments, through the framework's own calls.

The base system's side is T2867: turning on development mode makes the first environment, whose image is downloaded at its first use, about 400 MB. Until it is there, opening a session is answered with "preparing".

What an app needs of `@rouge-kit/system`:
- the state of that download on each environment, with its progress and the reason when it failed
- "preparing" as an outcome that an app shows as progress, not as a fault
- the calls that make and change an environment, for Settings (T2726)

## Done when

- [x] An app's environment says its setup: waiting, fetching with how far, ready, or failed with the reason
- [x] A session on an environment whose image is missing gives an outcome of its own (preparing), not an error, and starts the download
- [x] Create, Rename, SetFolders, Stop, Remove and Fetch can be called, and a refused folder names its path
- [x] The stand-in for tests answers all of it, and apps can use it in their own tests
- [x] Checked on both processors; the README, a change note, and Apps told

## Log

- 2026-12-31T05:48Z assigned: t2871-environment-calls
- 2026-12-31T05:48Z t2871-environment-calls: reading the interface (674a6b645f) and the service that answers it (c33f9bcfd1).
- 2026-12-31T05:51Z t2871-environment-calls: types and stand-in pushed to kit/t2871-environment-calls (a55c15238c) and sent to Apps with sample calls; tests, README and change note next.
- 2026-12-31T06:12Z t2871-environment-calls: done on kit/t2871-environment-calls, head 1322b7e6d5.
  - The package's tests (678 pass, 1 skipped) and kit's type check pass on arm64 (gh-52912218304) and x86_64 (gh-52912690927). Apps told the names and the last change.
  - Not tried: a real service on an image. Ready for the coordinator.
- 2026-12-31T06:12Z checked: An app's environment says its setup: waiting, fetching with how far, ready, or failed with the reason
- 2026-12-31T06:12Z checked: A session on an environment whose image is missing gives an outcome of its own (preparing), not an error, and starts the download
- 2026-12-31T06:12Z checked: Create, Rename, SetFolders, Stop, Remove and Fetch can be called, and a refused folder names its path
- 2026-12-31T06:12Z checked: The stand-in for tests answers all of it, and apps can use it in their own tests
- 2026-12-31T06:12Z checked: Checked on both processors; the README, a change note, and Apps told
- 2026-12-31T06:13Z assigned: kit-coordinator
- 2026-12-31T06:13Z Read by the coordinator and accepted for the 85th build at 1322b7e6d5. What the base's service still needs went to its coordinator.
- 2026-12-31T06:15Z Joined into the 85th build. The base's side repairs the endless "preparing"; the words of the interface stay. A size that comes as null is read as not known, as it asks.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
- 2026-12-31T10:51Z done

## Result

On main with the 85th desktop build. Apps can make, change and follow development environments.
