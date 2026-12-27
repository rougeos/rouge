---
id: T1951
title: Accounts — Prepare the Google provider for verification
status: queued
owner: apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T04:32Z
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
