---
id: D148
title: "Autofill: one-time codes from the messaging app, an API for third-party password managers, and our own password manager"
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D148: Autofill and passwords

Three goals that share one mechanism, filling a field on the user's behalf:

1. One-time sign-in codes (2FA) that arrive in the messaging app are offered for autofill.
2. An autofill API lets third-party password managers fill fields system-wide.
3. Rouge has its own password manager.

**Status:** decided on 2026-12-15 by the owner, as goals. Not designed or built ([Q147](../specs/open-questions.md)).

## The decision, in the owner's words

Among six goals given together:

> "To add to the overall goals: a systemwide emoji picker that works in all text fields. Also, 2fa code autofill from the messaging app. Also: autofill API for 3rd party password managers. Also: our own password manager. Also: cloud services for apps to sync data (like iCloud sync). Also: a self-hosted server for people who want the cloud services without going through us."

This record covers the second, third and fourth.

## Options considered, and why

The owner stated this as a goal and gave no reason with it. No options were compared.

## What it costs, and what is not known

The orchestrator's observations.

- **"The messaging app" is not defined yet.** Nothing in the plan so far says which app receives messages: an app of ours, a link to the user's phone, or third-party apps. Codes sent by SMS reach a computer only through a phone. To ask the owner (Q147).
- **Desktop Linux has no autofill framework.** Password managers fill browsers through extensions and other apps hardly at all. A system-wide API means the OS must know what a field is for (user name, password, one-time code) in every toolkit: ours, GTK, Qt, Chromium. This is new work at the level of the compositor, the toolkits and the browser, and partly depends on apps declaring their fields.
- **Our own password manager would be the first user of that API,** on the same terms as third parties. If ours used a private path, third parties would be second-class.
- **Where secrets live.** The state model keeps secrets in the user's encrypted folder. A password manager, passkeys, and sync between machines (D149) raise the bar: the design has to say what is encrypted with what, and what an app or an agent can ever read. Agents get no access to config by default (D23); filling a password for an agent is a separate question.
- **Autofill is a way to steal secrets if done carelessly.** The API has to tie a stored credential to the app or site it belongs to, and filling must be the user's act.

## Relation to other decisions

- D143 and D144: an app's identity and source, which autofill has to rely on.
- D149: syncing passwords between machines would use the cloud services.
- D23: what agents can reach.

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md). Open: [Q147](../specs/open-questions.md).
