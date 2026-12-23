---
id: T398
title: Settings pages owned by system components, accounts as the first example
status: done
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T13:32Z
---

## Goal

Propose how a system component can supply settings without making every feature part of one large app. Trace an online account, mail and calendar sync, nearby sharing and clipboard sharing through the UI, background services and hardware support.

This is a proposal for Q208. The owner has not decided the architecture.

## Choice

How much freedom should a separately updated provider have inside Settings for the first prototype?

I recommend a sandboxed process that describes standard rows and handles events. Settings draws them with Kit. The provider can add controls and change behavior between OS releases. A new kind of control still needs Kit support.

A provider that draws its own pixels could use any layout. We would have to build the bridge for frames, focus, input and accessibility first. The comparison is in specs/18-settings.md.

1. Try native Kit rows with a separately updated test Flatpak
2. Try a fully custom embedded view first
3. Keep provider pages in the OS image for now

Lean: 1

## Answer

- 2026-12-22T13:20Z option 1: Try native Kit rows with a separately updated test Flatpak; I wonder if we should invent a new protocol, or just use react with the same architecture as kit where it's a different thread anyway, here it would just be a different process. Let me know what the investigation finds.

## Done when

- [x] Compare models for page ownership and state, including relevant precedents.
- [x] Walk through opt-in, permissions, unavailable hardware, disabling a service and removing an account.
- [x] Put a recommendation and the consequential open choices to the owner.

## Log

- 2026-12-22T03:41Z started: Reviewing the Settings design and the service boundaries in parallel. The account example determines which choices belong together.
- 2026-12-22T03:42Z Reviewed the Settings prototype with Kit and the service model with OS. Settings should own a single map and search index. Feature teams can supply page code at image build time.
  - The OS team confirmed that secret storage for online accounts and session policy for sync still need decisions. The prototype expects searchable controls without starting their services.
- 2026-12-22T03:42Z Compared KDE configuration modules, Apple settings bundles and GNOME Online Accounts. The proposal combines component ownership, static search and independent feature state.
- 2026-12-22T03:42Z checked: Compare models for page ownership and state, including relevant precedents.
- 2026-12-22T03:43Z The owner, 2026-12-21
  - “Is there any way something like the "apple compat system" could be delivered as a flatpak, and the settings app can run a process from that flatpak within its UI? That way even components like that can get updated separately from the main OS.”
  - Extending the proposal to cover independently updated providers and an out-of-process page.
- 2026-12-22T03:46Z T403 found existing guest coverage for launching a separate Flatpak command and updating the package. The round trip from a Settings control still needs a proof.
  - Propose that a provider supplies live controls and handles their events. Kit draws them. A separate worker can continue after the page closes. The OS and desktop mediate credentials, radio and clipboard access.
- 2026-12-22T03:48Z Reviewed the updated proposal with OS and Kit. OS needs to check the installed copy against the image list and signed source. Kit needs a small versioned vocabulary of controls and immediate feedback during an asynchronous change.
  - The account example covers separate Mail and Calendar grants, desktop mediation for nearby sharing and clipboard access, and local revocation on removal even when offline.
- 2026-12-22T03:48Z checked: Walk through opt-in, permissions, unavailable hardware, disabling a service and removing an account.
- 2026-12-22T03:49Z Published the proposal in specs/18-settings.md at 00b0482a after review with Kit and OS. The first experiment uses a signed test provider, fake data and no optional permissions.
  - Update the provider while Settings stays open. Check that new controls appear on reopening and that stale replies, crashes or removal cannot affect the rest of Settings.
- 2026-12-22T03:49Z asked: How much freedom should a separately updated provider have inside Settings for the first prototype? I recommend a sandboxed process that describes standard rows and handles events. Settings draws them with Kit. The provider can add controls and change behavior between OS releases. A new kind of control still needs Kit support. A provider that draws its own pixels could use any layout. We would have to build the bridge for frames, focus, input and accessibility first. The comparison is in specs/18-settings.md. (1: Try native Kit rows with a separately updated test Flatpak; 2: Try a fully custom embedded view first; 3: Keep provider pages in the OS image for now)
- 2026-12-22T03:49Z checked: Put a recommendation and the consequential open choices to the owner.
- 2026-12-22T13:20Z answered: option 1 (Try native Kit rows with a separately updated test Flatpak); I wonder if we should invent a new protocol, or just use react with the same architecture as kit where it's a different thread anyway, here it would just be a different process. Let me know what the investigation finds.
- 2026-12-22T13:21Z The owner selected a separately updated test Flatpak with native rows. Investigate reusing Kit’s React renderer and batching across processes before proposing any new protocol.
- 2026-12-22T13:32Z The owner chose native rows for the trial. Spec 18 and the renderer comparison are on main in eff878b8. The separate prototype continues in T489.
- 2026-12-22T13:32Z done

## Result

The owner chose native Kit rows from a separately delivered provider. Spec 18 describes the React option and the account service boundaries (eff878b8).

The trial is T489. The wider scope of centralized preferences is still open.
