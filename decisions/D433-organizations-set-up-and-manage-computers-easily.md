---
id: D433
title: Setting up and managing the computers of a company or a school is very easy
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D458]
refines: []
specs:
  - specs/00-vision.md
  - specs/40-organizations.md
---

# D433: Computers of a company or a school

Setting up and managing computers for a company or a school is a goal of Rouge, and it is meant to be very easy: an install stick that already belongs to the organization, features that can be locked, and a person who is signed in to their websites once they have signed in to the computer.

**Status:** decided on 2026-12-27 by the owner, as a goal of the vision. Not designed, not scheduled. The research is task T1898.

## The decision, in the owner's words

> Part of the vision: super easy enterprise/school provisioning and management. Things like creating USB keys for install that are pre-linked to an org. Locking down some features. Preconfiguring SSO/passkeys at the system level so that the user is already authenticated in all websites, etc. Let's do some research on what people find lacking in Microsoft/Apple solutions today, and zero in on that.

And later the same day, on who it is for first:

> I actually think for organizations, and particularly schools or orgs with less technical people: with an almost 0 phishing risk (thanks to making it impossible to run malware, and system-level passkey provisioning), it could be a big draw. Anything that would be a good fit for ChromeOS too, but here with actual native apps, great offline experience, gaming support.

## Options and reasons

The owner stated a goal. The way there is chosen after the research: what people lack in the systems of today comes first, and a few of those gaps are what Rouge aims at.

## What is open

- Which gaps to aim at first (T1898).
- Whether Rouge runs a management service of its own, works with the existing ones, or both.
- What an organization may see and change on a computer, and what always stays the person's.
- How a stick that belongs to an organization is protected when it is lost.

## What already leans this way

The coordinator's observations: the system is a signed image that nobody can change on the computer ([D178](D178-nothing-from-outside-the-signed-image.md)), nothing runs outside the sandbox but the system's own programs ([D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)), and the install stick already carries a person's answers to the new computer. D178 also stands in the way: today nothing from outside the signed image may set up a computer, so what an organization's stick brings needs a decision of its own.

## Links

- [00-vision.md](../specs/00-vision.md)
- [40-organizations.md](../specs/40-organizations.md), the research and a proposal
- [D411](D411-networkmanager-now-our-own-later.md), where the owner names networks set up by an organization
