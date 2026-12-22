---
id: T229
title: Sealing as it is today, written down for a second backend
status: done
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T01:26Z
---

## Goal

One page that says how sealing works in our images today, written for whoever adds a second backend (the Mac project's secure enclave first): what is sealed, to what, who opens it and when, and where a backend would plug in

## Done when

- [x] os/docs/sealing.md states, from the code and not from memory, each secret the system seals (the machine area's key, what the account service keeps there, anything else),
  - what it is bound to, which unit or program seals and unseals it and at which point of start-up, and what happens when the TPM is absent, refuses, or has changed
- [x] It names the seam: the smallest interface a second backend must implement, with what today's code would have to change to call it, as a proposal marked open
- [x] Read by the coordinator against the code, merged, and sent to the Mac project's coordinator

## Log

- 2026-12-19T01:22Z started
- 2026-12-19T01:22Z started
- 2026-12-19T01:23Z Read: machine-area script and unit, initrd machine-id module, tpm2-hwdb module, presets and tpm2-setup drop-in, seal-image, kargs.d, accounts units and store.rs, dev image script, crash logs, specs 04 3.6/8.4, 21 2.7/3/6.6/6.10/7.3, 23 2.1, 26 2/3/4/18, T216 and T218 logs.
  - Finding: our only TPM users are two shell scripts (tpm2_createprimary + tpm2_hmac, no policy); no secret of ours is sealed; the UKI carries no signed PCR policy.
- 2026-12-19T01:25Z Pushed e779e5a3 on base/sealing-doc: os/docs/sealing.md (secrets and bindings, start-up order, failure cases, dependents, TPM callers, an open proposal for the seam: probe/derive/describe/clear, derive not seal) and a pointer in os/README.md.
  - Spec/code disagreements and unknowns listed in the report.
- 2026-12-19T01:25Z checked:
  - os/docs/sealing.md states,
  - from the code and not from memory,
  - each secret the system seals (the machine area's key, what the account service keeps there, anything else),
  - what it is bound to,
  - which unit or program seals and unseals it and at which point of start-up,
  - and what happens when the TPM is absent,
  - refuses,
  - or has changed
- 2026-12-19T01:25Z checked: It names the seam: the smallest interface a second backend must implement, with what today's code would have to change to call it, as a proposal marked open
- 2026-12-19T01:26Z Coordinator: read the page whole and checked its main claims against the scripts and units it cites (the two TPM calls and their labels, the area's open with slot 0 and no token, the account service's requirement, the sealing step passing no PCR key): they hold.
  - Merged to main with pointers from spec 04 sections 3.6 and 8.4. The places where specs and code disagree are T230.
  - Sent to the Mac project's coordinator
- 2026-12-19T01:26Z checked: Read by the coordinator against the code, merged, and sent to the Mac project's coordinator
- 2026-12-19T01:26Z done
