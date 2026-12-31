---
id: D491
title: "Links into apps: a scheme asks the first time, a verified domain never asks"
status: decided
date: 2026-12-31
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D473]
specs:
  - specs/13-app-framework.md
---

# D491: Links into apps: a scheme asks the first time, a verified domain never asks

An app can be opened by two kinds of link. A **scheme**, such as `mailto:`, is declared in the app's manifest, and several apps may declare the same one: the computer asks the first time, also when only one app has it, as long as the person has no default app for it. A **universal link** is a web address of a domain that belongs to one app: it opens in that app with no question, once the ownership of the domain has been verified.

**Status:** decided on 2026-12-31 by the owner. The question for schemes is built. The format of universal links is not decided (task T2932), and nothing of them is built.

## Context

[D473](D473-a-browser-may-lead-back-into-an-app.md) lets a web page open an app by the app's own link, and has the computer ask the first time for each app. It was open whether the question could be left out for an app from a store, when it is the only one that fits. A link at the end of a sign-in can carry a secret, and the store does not check that a scheme belongs to the app that declares it. Nor could it: nobody owns a scheme.

## Options

1. **Ask once for each app, until the store checks its links (chosen, and made more exact).** One more press at the first sign-in of each app.
2. **Trust the store as it is.** No question where only one app fits, but an app could take the sign-in link of a service that it has nothing to do with.

The owner chose the first, and separated the two kinds of link: schemes are for standards such as `mailto`, where several apps are right; what belongs to one app is a domain, whose ownership can be verified as Apple and Google do it.

## What it costs

- A person is asked once for a scheme even where there is nothing to choose.
- A maker who wants no question needs a website and a file on it.
- The store has to check domains when an app is published and after that.

## Open

- The exact format of universal links, and who checks them when (T2932).

## Links

- [13-app-framework.md](../specs/13-app-framework.md). Tasks T2658, T2596 and T2932.
