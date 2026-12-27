---
id: T2081
title: Accounts: an adapter gets only what it needs when it runs
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T14:01Z
parent: T1868
---

## Goal

Owner, 2026-12-27, answering T1868 on mail, calendars, contacts and online accounts: "Yes. Online accounts will be owned by the system, which will provide only the necessary info to adapter when they run. Check [the reference app’s] plugin architecture for inspiration."

So this is decided: the system owns the online accounts. An adapter, the program that speaks with Google, Apple or a mail server, does not hold an account. It is given what it needs for the work at hand.

To be found out: what exactly it is given, how, and when that ends. The reference app has plugins that work under such limits; its way is read first, for ideas.

Spec 19 has the accounts, sources and adapters as a proposal (Q209, T405). Contacts and calendars, which several apps need, are kept by a service of the person; it has no design yet.

## Done when

- [ ] A page says what an adapter is given when it runs, for how long, and what it can never see: no password, no other account, no other app's data
- [ ] It says what was taken from the reference app's plugins, what was changed and why, without its names or paths
- [ ] Spec 19 says the same, with what is decided apart from what is proposed

## Log

- 2026-12-27T14:01Z The public quotation uses [the reference app’s] for the app name, as in D260. The original answer is in T1868.
- 2026-12-27T14:01Z started: Read the reference app’s plugin architecture before proposing the lifetime and limits of a single adapter operation. D260 settles account ownership. The interface remains open.
