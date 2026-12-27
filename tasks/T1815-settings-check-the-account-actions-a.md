---
id: T1815
title: Settings — Check the account actions a person and an administrator need
status: done
owner: Settings accounts agent
area: apps
created: 2026-12-26
updated: 2026-12-27T04:22Z
parent: T498
---

## Goal

OS T1813 needs agreement on the account actions that Settings can request. Compare the existing Settings proposal and decisions with the account service proposal in spec 26 section 18.4. Keep local people separate from online accounts and first setup.

Review the workflow on paper before OS builds the interface. Use public project material only. No account requests, credentials, implementation or design changes.

## Done when

- [x] Map who may change a name, language, keyboard or password, add or remove an account, or change the separate app data preference. Distinguish what the owner decided, what OS proposes and what is still open.
- [x] Follow a change made in another window, a removed account and an uncertain reply. Specify the minimum information Settings needs to avoid reporting an unconfirmed change or applying it to another person.
- [x] Give the coordinator a short set of concrete requests for OS and Kit with source references. Distinguish missing service capabilities from choices for the owner.

## Log

- 2026-12-26T22:32Z started
- 2026-12-26T22:34Z Found two distinctions for the service brief. D112, D128 and D131 preserve self-removal with the last-administrator exception. D534 lets an administrator change the app data switch for any account. T1607 calls for a system administrator prompt when an ordinary person enables it for themselves.
- 2026-12-26T22:34Z checked: Map who may change a name, language, keyboard or password, add or remove an account, or change the separate app data preference. Distinguish what the owner decided, what OS proposes and what is still open.
- 2026-12-26T22:36Z A fresh listing alone cannot prove removal. The current record reader leaves unreadable accounts out, a new account starts at generation 1, and an ID can be reused after restart.
  - Ask for a stable account reference plus the reviewed revision, checked on change. A password error can follow commit and a created account can predate delivery of its recovery key. Read current facts again without repeating a change or claiming an unconfirmed result.
- 2026-12-26T22:36Z checked: Follow a change made in another window, a removed account and an uncertain reply. Specify the minimum information Settings needs to avoid reporting an unconfirmed change or applying it to another person.
- 2026-12-26T22:36Z checked: Give the coordinator a short set of concrete requests for OS and Kit with source references. Distinguish missing service capabilities from choices for the owner.
- 2026-12-26T22:36Z Sent Apps a paper brief for OS and Kit with the action map, three example changes and the unresolved questions about computer-wide defaults and recovery. No account access or implementation. Left open for coordinator review.
- 2026-12-26T22:38Z I compared the brief with D112, D128, D131, D534, T1607 and the service code on d860acb4d. A login and numeric ID may return, and a new record starts at generation 1. The list leaves unreadable records out.
  - Sent OS and Kit the scope corrections and requested a reference valid for one account lifetime, a reviewed revision, complete or incomplete coverage, current authority and distinct confirmed, refused and uncertain results. No calls ran.
- 2026-12-26T22:38Z done
- 2026-12-27T04:16Z I compared the proposed interface at f94b48f11 with the Settings brief and the two-window cases in T1826. The list and first-stage edits fit. I asked OS to name the signal that lets an administrator see Add once it is available, with an example. The administrator flag alone is already true at stage one. No live accounts or requests.
- 2026-12-27T04:18Z OS added the missing signal in 64fc64dd5 on its work branch. I read the change and checked all 58 example lines. Only the stage four example gives add, on the viewing administrator’s own row. Apps confirmed this resolves the question. Kit still needs to review the interface.
- 2026-12-27T04:22Z The agreed interface and 58 examples landed in 7dd901c45. OS is building the first stage. Settings still depends on Kit T1830 for the actual reader.

## Result

Sent the Settings requirements for OS T1813 and Kit. Account removal, ordinary edits and the app data switch have different rules. Keep self-removal except for the last administrator. A stale confirmation must never apply to a recreated account.

This was a review of the proposal. OS and Kit still need to agree on the interface and verify it with Settings.
