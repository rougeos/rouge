---
id: T2081
title: Accounts: an adapter gets only what it needs when it runs
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-29T06:30Z
parent: T1868
priority: high
---

## Goal

Owner, 2026-12-27, answering T1868 on mail, calendars, contacts and online accounts: "Yes. Online accounts will be owned by the system, which will provide only the necessary info to adapter when they run. Check [the reference app’s] plugin architecture for inspiration."

So this is decided: the system owns the online accounts. An adapter, the program that speaks with Google, Apple or a mail server, does not hold an account. It is given what it needs for the work at hand.

To be found out: what exactly it is given, how, and when that ends. The reference app has plugins that work under such limits; its way is read first, for ideas.

Spec 19 has the accounts, sources and adapters as a proposal (Q209, T405). Contacts and calendars, which several apps need, are kept by a service of the person; it has no design yet.

## Choice

Should we start a fresh adapter process for each operation, such as syncing one page of mail?
Either way, the system keeps the account and gives each attempt a fresh channel. Starting fresh clears memory between calls. I’d measure launch time and peak memory on ten pages before adding reuse.

1. Start fresh each time and measure the cost first.
2. Keep a process warm for one app and source until idle. It may retain data between calls.

Lean: 1

## Answer

- 2026-12-29T06:27Z option 2: Keep a process warm for one app and source until idle. It may retain data between calls.; More than that: some adapters might need to keep permanent connections (mail, file updates, calendar updates, etc), so we might need to keep them running in the background the whole time.

## Done when

- [x] A page says what an adapter is given when it runs, for how long, and what it can never see: no password, no other account, no other app's data
- [x] It says what was taken from the reference app's plugins, what was changed and why, without its names or paths
- [x] Record the answer about starting a fresh adapter process for each operation. Keep spec 19 and the adapter proposal consistent and separate settled access limits from open choices.

## Log

- 2026-12-27T14:01Z The public quotation uses [the reference app’s] for the app name, as in D260. The original answer is in T1868.
- 2026-12-27T14:01Z started: Read the reference app’s plugin architecture before proposing the lifetime and limits of a single adapter operation. D260 settles account ownership. The interface remains open.
- 2026-12-27T14:03Z Read the reference plugin interface and the code that runs it. The host owns storage and supplies access to one connection at a time.
  - For D260, narrow that further to one operation. Keep authentication in the system so the adapter can never retain a reusable credential.
- 2026-12-27T14:04Z A saved method in the reference app keeps the lifetime of its original call. Closing that call also blocks a reply still waiting for delivery.
  - Only requests that pass through those checks get this protection. Apply both checks in the system, including after reconnect.
- 2026-12-27T14:05Z Finished the source review and shared the findings with the coordinator. No services or tests ran.
  - For Work message 42, limit the request to the flag change. If access ends after dispatch, Mail must check what happened remotely before retrying on a verified source.
- 2026-12-27T14:07Z Checked the separate display and connection interfaces, the reread before updating a connection and the checks on both success and error. I propose one fresh channel per attempt. Its lifetime is separate from the lifetime of the local edit and of the worker process.
- 2026-12-27T14:08Z Wrote specs/adapter-access.md and updated spec 19. The proposal limits Work 42 to one flag change, checks permission on dispatch and delivery and keeps late replies out of the writer after reconnect.
  - The reference review informed the design. No runtime was built. The 31 local links checked in the proposal, spec and related index entries resolve.
- 2026-12-27T14:08Z checked: A page says what an adapter is given when it runs, for how long, and what it can never see: no password, no other account, no other app's data
- 2026-12-27T14:08Z checked: It says what was taken from the reference app's plugins, what was changed and why, without its names or paths
- 2026-12-27T14:08Z checked: Spec 19 says the same, with what is decided apart from what is proposed
- 2026-12-27T14:08Z asked: Should we start a fresh adapter process for each operation, such as syncing one page of mail? Either way, the system keeps the account and gives each attempt a fresh channel. Starting fresh clears memory between calls. I’d measure launch time and peak memory on ten pages before adding reuse. (1: Start fresh each time and measure the cost first.; 2: Keep a process warm for one app and source until idle. It may retain data between calls.)
- 2026-12-28T02:44Z unchecked: Spec 19 says the same, with what is decided apart from what is proposed
- 2026-12-28T02:44Z reworded item 3 of 'Done when'; it was: Spec 19 says the same, with what is decided apart from what is proposed
- 2026-12-29T05:42Z priority: high
- 2026-12-29T06:27Z answered: option 2 (Keep a process warm for one app and source until idle. It may retain data between calls.); More than that: some adapters might need to keep permanent connections (mail, file updates, calendar updates, etc), so we might need to keep them running in the background the whole time.
- 2026-12-29T06:27Z The owner chose option 2. Reuse a process for one app and source until idle. Some adapters may need to stay connected for background updates.
  - I will record the process lifetime separately from the access granted for each attempt and mark the remaining background policy questions as open.
- 2026-12-29T06:29Z Drafted D564, updated spec 19 and the access proposal, and moved the remaining background questions to Q547. The proposed trial reuses a process across ten pages while checking that each channel expires.
  - The board lists no task blocked on T2081.
- 2026-12-29T06:30Z The decision index passed for all 418 records. Checked 50 local references, the owner’s exact quotation, both specs, the task board and whitespace. No runtime was changed or tested.
- 2026-12-29T06:30Z checked: Record the answer about starting a fresh adapter process for each operation. Keep spec 19 and the adapter proposal consistent and separate settled access limits from open choices.
- 2026-12-29T06:30Z D564 and the updated specifications landed on main in f8b8e667a5. Q547 tracks background connections and idle policy.
- 2026-12-29T06:30Z done

## Result

An adapter process can serve the same app and source until idle. Each attempt gets a fresh channel. D564 records the choice and spec 19 separates it from the proposed access checks.

Mail, files and calendars may need continuous updates. Q547 covers when a listener stays active and how the person can control it. This task delivered the design only.
