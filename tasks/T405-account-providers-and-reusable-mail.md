---
id: T405
title: Account providers and reusable mail protocol adapters (Q209)
status: done
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T13:32Z
---

## Goal

Record how Mail uses the adapters associated with each configured account. Separate the account package from reusable protocol support. Include Apple and Google.

The owner, 2026-12-21

“We’ll need a sort of adapter model, where we have OS bricks for differnet email protocols for example, and we can have the email app communicate with these other bricks depending on the configured accounts.”

The owner, 2026-12-21

“Google will be another such package.”

## Choice

How should reusable protocol components such as the mail adapters ship?

I recommend signed Flatpaks from our registry. A protocol fix would reach all providers that use it without an OS update. An OS service in the image would check which app can access each account.

Bundling a baseline in the image would also make the adapters available on a first offline start. Shipping only in the image would simplify deployment but tie fixes to OS releases. This choice is separate from how the Apple and Google packages draw their Settings pages.

1. Signed Flatpaks installed as needed
2. Signed Flatpaks with an offline copy in the image
3. Build the shared protocol components into the OS image

Lean: 1

## Answer

- 2026-12-22T13:28Z option 2: Signed Flatpaks with an offline copy in the image

## Done when

- [x] Record the scope of the owner’s direction and what remains open.
- [x] Trace two accounts, a local edit and background delivery through the proposed interfaces with OS and Kit.

## Log

- 2026-12-22T03:50Z started
- 2026-12-22T03:50Z Follow up on D92 and Q209 with Google and Apple as separate provider packages. Keep the page rendering choice in T398 independent.
- 2026-12-22T03:51Z OS and Kit both recommend keeping Mail as the sole writer of its database. Incoming batches go through the same transaction path as local edits. T406 proposes resolving a separate adapter for each operation where needed.
  - OS identified an open delivery choice for reusable protocol code. An OS service can check each grant independently of how the adapter is updated.
- 2026-12-22T03:51Z The owner, 2026-12-21
  - “Most of the core apps might need an adapter model: messages, mail, calendar, notes, music.”
  - The owner, 2026-12-21
  - “Even files for cloud storage.”
- 2026-12-22T03:51Z The owner, 2026-12-21
  - “Photos too.”
- 2026-12-22T03:52Z Recorded D500 as a refinement of D92. The owner named the Google and Apple packages and wants protocol components that Mail can reach per configured account.
  - T408 expands the proposal to seven apps. Per-library access matters for Notes and Photos. Files also needs to distinguish a cached directory listing from downloaded content and unsynced edits.
- 2026-12-22T03:52Z checked: Record the scope of the owner’s direction and what remains open.
- 2026-12-22T03:53Z The owner, 2026-12-21
  - “Down the road, we’ll also build adapters for our own service, that will interact with the system signed in account, without needing to add a new account. Just like Apple does for the Apple ID on macOS”
- 2026-12-22T03:54Z The owner, 2026-12-21
  - “As much as possible, we will also want to support multi-account for each provider.”
- 2026-12-22T03:54Z The worked example will use two accounts from one provider, a separate provider and the signed-in system account. Distinct source identities must also survive accounts with the same display name or overlapping item IDs.
- 2026-12-22T03:56Z D500 and specs/19-adapters.md landed on main at 509ee533. Reviewed with Kit and OS, checked the decision links and validated the board. No runtime implementation or provider compatibility tests.
  - The design traces two accounts with the same message ID through one offline edit. Mail commits pending work with the edit and applies results through the same writer. The background handoff still needs a proof.
- 2026-12-22T03:56Z checked: Trace two accounts, a local edit and background delivery through the proposed interfaces with OS and Kit.
- 2026-12-22T03:56Z asked: How should reusable protocol components such as the mail adapters ship? I recommend signed Flatpaks from our registry. A protocol fix would reach all providers that use it without an OS update. An OS service in the image would check which app can access each account. Bundling a baseline in the image would also make the adapters available on a first offline start. Shipping only in the image would simplify deployment but tie fixes to OS releases. This choice is separate from how the Apple and Google packages draw their Settings pages. (1: Signed Flatpaks installed as needed; 2: Signed Flatpaks with an offline copy in the image; 3: Build the shared protocol components into the OS image)
- 2026-12-22T13:28Z answered: option 2 (Signed Flatpaks with an offline copy in the image)
- 2026-12-22T13:29Z The owner selected signed Flatpaks with an offline copy in the image. Informed OS and Kit for T288 and T245. Keeping the Settings page experiment independent.
- 2026-12-22T13:32Z D503 resolves Q500 and refines D500 on main in eff878b8. The Apps plan and specs 17 and 19 now include offline copies.
- 2026-12-22T13:32Z done

## Result

The owner chose signed Flatpaks with an offline copy in the image. OS and Kit were notified. D503 and the adapter design are on main in eff878b8.

The protocol list, account access and worker interfaces remain open.
