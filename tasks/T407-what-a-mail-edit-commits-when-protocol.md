---
id: T407
title: What a Mail edit commits when protocol work runs elsewhere
status: done
owner: mail data agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:56Z
parent: T405
---

## Goal

Review Mail local storage, a click while offline, service boundaries and remote changes against D70 and the sandbox model.

## Done when

- [x] Report a proposal that preserves the next render guarantee and handles changes of account or adapter.

## Log

- 2026-12-22T03:50Z started
- 2026-12-22T03:51Z D70 requires a local click to commit and refresh the whole visible batch synchronously. Kit treats commits arriving from another process separately.
- 2026-12-22T03:51Z Reported a single Mail writer and an atomic offline edit with durable intent.
  - The proposed worker handoff preserves app storage isolation. Match replies to the original binding and operation before accepting them.
  - Background activation, service permissions and reliable handoff still need proof.
- 2026-12-22T03:51Z checked: Report a proposal that preserves the next render guarantee and handles changes of account or adapter.
- 2026-12-22T03:56Z done

## Result

Reviewed with Kit and OS. Spec 19 traces a local click, durable work, background handoff and a late reply. A runtime trial is still needed.
