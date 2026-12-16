---
id: D153
title: Payment services for apps, without a 30% cut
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

# D153: Payment services for apps

Rouge offers apps a payment service, so that an app can charge its users without asking them for payment details, as the App Store does, and without Rouge taking 30%.

**Status:** decided on 2026-12-15 by the owner, as a goal on the roadmap. Not designed, not scheduled ([Q152](../specs/open-questions.md)).

## The decision, in the owner's words

> "goals to add to the roadmap. Number one, payment services for applications so that they can easily charge without requiring payment information, just like Apple does in the App Store, but without taking 30%. And the other one is localization across many languages."

## Options considered, and why

The owner stated this as a goal and gave no reason beyond the comparison with Apple. No options were compared. Two readings by the orchestrator, to be confirmed:

- "Without requiring payment information" is read as: the user's payment method is kept once, with their Rouge account, and an app asks the system to charge; the app never sees or asks for card details.
- "Without taking 30%" says what the fee is not. What it is (nothing, the cost of processing, or a small share) is not stated.

## What it costs, and what is not known

The orchestrator's observations.

- **This is a business with legal duties, not only software.** Whoever sells to the user collects sales tax or VAT in each country, handles refunds, disputes and fraud, and must identify the developers it pays. Whether Rouge is the seller (as Apple is) or only passes payments through decides how much of that falls on us.
- **A floor on the fee.** Card processing costs a few percent whatever we charge; "no cut" still means someone pays it.
- **Card data should never touch our systems.** Using a payment processor's vault keeps us out of most of the card industry's security rules.
- **It needs an account and a cloud service** (D149), probably a closed one (D139). What the self-hosted server (D150) does about payments is open; it likely cannot offer them.
- **Flatpak has no payment interface.** The request to charge, subscriptions, purchases inside an app, and receipts an app can check are ours to define, and the dialog is the system's, so that an app cannot imitate it.
- **Not stated:** whether apps in our store must use this service, as Apple requires, or may use their own. "So that they can easily charge" reads as an offer, not an obligation.

## Relation to other decisions

- D139 (open-source OS; cloud services may be closed), D144 (the verified program), D149 and D150 (cloud services and the self-hosted server).

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md). Open: [Q152](../specs/open-questions.md).
