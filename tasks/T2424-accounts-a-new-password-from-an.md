---
id: T2424
title: Accounts: a new password from an administrator, and advanced protection, for the apps
status: done
owner: t2424-accounts-reset
area: kit
created: 2026-12-28
updated: 2026-12-28T21:36Z
parent: T2341
---

## Goal

An administrator can soon give a person a new password when they forgot theirs. A person can end that with advanced protection, which gives them a new recovery key (T2341).

This is the framework's half: the accounts file's new fields, the new calls and their refusals, for Settings and for the first steps after signing in. The interface has settled on the base's branch.

The sentence that the sign-in screen says after a wrong password, when a new one was set meanwhile, comes with that screen's program (T2398), once this is on main. Settings' pages are the apps' coordinator's.

## Done when

- [x] The accounts reader gives an app every new field, and a service without them reads as today; every example of the service's stage 6 is in the tests
- [x] The calls for a new password, for advanced protection on and off, and their refusals are typed, with a stand-in for the apps' tests
- [x] What does not fit is told to the base's coordinator before the evening of 2026-12-29
- [x] On main before the service's change (2026-12-30 at the earliest), with its change note, and the apps' coordinator told

## Log

- 2026-12-28T15:45Z started
- 2026-12-28T16:04Z Reader, calls, refusals, stand-in, change note and the native list's three calls are on kit/t2424-accounts-reset. Package tests 510 (462 pass, 48 skipped, 0 fail), types pass, 22 faults each seen red; the Rust list test runs as a hosted job next.
- 2026-12-28T16:10Z Hosted gh-52333201509: kit-core password_calls 10 passed on main's service files and on the base's; three faults red (ResetPassword's new password unlisted; Protect under another name; the base naming a password otherwise). From gh-52332659764: nothing named as ahead, and ResetPassword not listed, both red. Waiting for the outside readings and the coordinator's reading.
- 2026-12-28T16:10Z checked: The accounts reader gives an app every new field, and a service without them reads as today; every example of the service's stage 6 is in the tests
- 2026-12-28T16:10Z checked: The calls for a new password, for advanced protection on and off, and their refusals are typed, with a stand-in for the apps' tests
- 2026-12-28T16:10Z Kit coordinator: both outside readings received, judged; one round of repairs, then the 65th build.
- 2026-12-28T16:16Z The five points from the coordinator's judgment of the outside readings are repaired at b8eed17ea: package 513 tests (465 pass, 48 skipped, 0 fail), types pass, six faults each seen red. The head is with the coordinator. The base's stage 4 landing tonight edits the same reader, so whichever lands second meets a small conflict.
- 2026-12-28T16:16Z Kit coordinator: the round is read and accepted (b8eed17ea); for the 65th build, after the base's change to the accounts' file is on main.
- 2026-12-28T17:56Z Nothing left for me to do here: the work is on kit/t2424-65 and waits to land with the joint tree. I am on T1984 meanwhile.
- 2026-12-28T18:01Z own_password is read as ownPassword, and the stand-in gives it. It is on kit/t2424-own-password, from the 65th's joint tree, for the 66th. Local Node system tests: 484 pass, 55 skipped, 0 failed.
- 2026-12-28T19:41Z The readers are in the 65th build (kit/joint-65), whose final runs are on. Nothing else to do here until it is on main; its author works on T1984 meanwhile.
- 2026-12-28T19:56Z checked: On main before the service's change (2026-12-30 at the earliest), with its change note, and the apps' coordinator told
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). The readers for an administrator's part in a lost password and for advanced protection. Left: what does not fit, told to the base before its change.
- 2026-12-28T21:36Z What did not fit was told to the base's coordinator by message.
- 2026-12-28T21:36Z checked: What does not fit is told to the base's coordinator before the evening of 2026-12-29
- 2026-12-28T21:36Z done

## Result

An app can read whether a new password from an administrator and advanced protection are there, and can ask for them, with every refusal named. On main since the 65th build. Settings shows it once the base's change is in, on 2026-12-30 at the earliest.
