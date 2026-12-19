---
id: T229
title: Sealing as it is today, written down for a second backend
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T01:22Z
---

## Goal

One page that says how sealing works in our images today, written for whoever adds a second backend (the Mac project's secure enclave first): what is sealed, to what, who opens it and when, and where a backend would plug in

## Done when

- [ ] os/docs/sealing.md states, from the code and not from memory, each secret the system seals (the machine area's key, what the account service keeps there, anything else), what it is bound to, which unit or program seals and unseals it and at which point of start-up, and what happens when the TPM is absent, refuses, or has changed
- [ ] It names the seam: the smallest interface a second backend must implement, with what today's code would have to change to call it, as a proposal marked open
- [ ] Read by the coordinator against the code, merged, and sent to the Mac project's coordinator

## Log

- 2026-12-19T01:22Z started
- 2026-12-19T01:22Z started
