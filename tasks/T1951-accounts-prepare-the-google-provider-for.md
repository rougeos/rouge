---
id: T1951
title: Accounts — Prepare the Google provider for verification
status: queued
owner: apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T04:33Z
parent: T405
---

## Goal

Connect the Google provider in D500 and spec 19 to the verification work for the public site. Coordinate the Settings page with T398 and the first Mail reader with T500.

Branding proposed a first release in which sign-in and the provider’s data stay on the device, with no project server handling them. Check the proposed boundary and the applicable review requirements before claiming any exemption. Revisit both before adding a relay or cloud sync.

This is a preparation task. Keep live data, client settings, recordings and submissions out of the public repository.

## Done when

- [ ] List the features and minimum permissions for the first release. Map the data flow for each, including any background delivery, backups and support logs. Check the current verification and assessment requirements with the owner.
- [ ] Agree which worker needs each account grant. Request OS support for per-user online account storage once that boundary is known. D418 covers individual app secrets and leaves online accounts separate.
- [ ] Bring any proposed sharing with outside models to the owner for review against provider terms before a demonstration. Keep D437 permissions and provider restrictions separate.
- [ ] Coordinate the home page, privacy disclosures and terms with Branding after Q79. Prepare a consent and usage demonstration with a test account when the provider works. Leave external submission to the owner.

## Log

- 2026-12-27T04:33Z Owner, 26 December 2026, as relayed by Branding
  - “Ok. I think we'll try to go for the free one first by arguing that it's 100% local calls. We might do account cloud sync later, but that gives us time to get CASA in the meantime. Communicate with the os/apps/kit agents to see who will be responsible for the adapters, and make sure they have context. Let's also make sure we start the validation on the earlier side, as soon as we can provide what they expect, so that we don't get caught having to delay the launch waiting on Google.”
- 2026-12-27T04:33Z Apps confirmed responsibility with Branding, Kit and OS. Branding links the site work to Q79. Verify the scope of the first release before relying on a device-only assessment exemption. No live provider or submission yet.
