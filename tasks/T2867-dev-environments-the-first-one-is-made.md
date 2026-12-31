---
id: T2867
title: Dev environments: the first one is made for the person, and Settings can make others
status: in-progress
owner: t-first-environment
area: os
created: 2026-12-31
updated: 2026-12-31T05:24Z
parent: T2353
---

## Goal

A person makes a development environment without a command line: turning on development mode makes a first one, with the folder Projects, and Settings can make, rename, change, stop and remove others. Spec 43, sections 1 and 5, says so; it is not built.

Today an environment is made only with the command rouge-env, from a program outside every sandbox. The interface has the calls for Terminal and for links, and none for this. No app offers the switch of development mode either, though the account service has it (T2352).

Without it a person who opens Terminal on the M1 laptop finds nothing to open. It is on the way to working there.

## Done when

- [ ] The interface has Create, Rename, SetFolders, Stop and Remove, for Settings and for the person's own programs outside a sandbox; every other app is refused, Terminal too
- [ ] Turning on development mode makes the first environment, once: turned off and on again, or removed by the person, it does not come back by itself
- [ ] What a person sees with no network, a full disk or a slow download of the image is a state that the interface names
- [ ] Settings and Terminal have the calls and a stand-in to try against
- [ ] Shown on an image: development mode on, a first environment, a session in it, on x86_64 and arm64

## Log

- 2026-12-31T05:15Z started
- 2026-12-31T05:15Z Reading the helper and how Settings runs; the interface comes first.
- 2026-12-31T05:17Z Coordinator: Apps builds the switch of development mode in Settings now (T2868). The page that makes and changes environments follows it.
- 2026-12-31T05:17Z The interface is written and passes varlinkctl validate-idl (local commit 674a6b645f); building it next.
- 2026-12-31T05:24Z Built: the calls, the first environment (made at the switch, with a mark), the download at first use. Unit tests and clippy pass; trying the environments test with real containers.
