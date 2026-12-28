---
id: D458
title: For organizations, Rouge aims at four things first, on computers that the organization owns and manages whole
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D459]
refines: [D433, D113]
specs:
  - specs/40-organizations.md
---

# D458: What Rouge does first for companies and schools

Setting up and managing an organization's computers aims at four things:

1. **Ready in minutes,** from an install stick that names the organization and holds no secret. A person's sign-in, or an administrator's yes, lets the computer in.
2. **One readable page of rules** that apply in seconds, with a true report for each computer.
3. **A page that shows the person** what the organization can see and do. It can never read files or browsing.
4. **One sign-in:** with the work account on the computer, and the websites know the person.

And what the first version is, and is not:

- **The computers belong to the organization and are managed whole.** A person's own computer, with a part of it for work, is not planned for now.
- **The management is a small service of our own,** which an organization can also host itself. Existing tools come later.
- **Small companies first,** the ones that sign in with Google, Microsoft or Okta. Schools after them.
- **No security programs of other makers** that an organization demands on every computer. They cannot run on the system.
- **The organization can open a work account's encrypted folder,** for example when someone leaves, and the screen says so. Never a personal account's.
- **An organization's computer may contact it before anyone signs in.** No other computer may.

**Status:** decided on 2026-12-28 by the owner, answering task T1898. Not designed in detail, not scheduled, nothing built.

## Context

[D433](D433-organizations-set-up-and-manage-computers-easily.md) made this a goal and asked for research on what people lack today. The research found, most often: changes that take hours and nobody can see what applied; a first setup that hangs; sign-in that half works; used computers that still belong to a former organization; and mistrust of what an employer sees. Linux has no ready-made solution. It is in [specs/40-organizations.md](../specs/40-organizations.md), with its sources and its limits.

## The owner's answer

> option 1: The four aims and all five as recommended; Just to be clear: for now we're not thinking of BYOD scenarios. This is for a fully managed machine. We could also imagine cases where the full user folders are synced with cloud services depending on how it's configured.

## Options considered

- **Who runs the management:** our own service first (chosen), existing tools first, or both at once.
- **Who first:** small companies (chosen), or schools, which need web filters and compete with cheap Chromebooks. The owner had named schools and organizations with less technical people as a good fit; they come after.
- **Required security programs:** not at first (chosen), or let them run as part of the system, by agreement with each maker.
- **The encrypted folder:** a work account's only (chosen), nobody's, or every account's.
- **Before a sign-in:** contact on the organization's computers (chosen), or none, as on every other computer ([D113](D113-before-sign-in.md)). A stolen computer could then not be locked or wiped from afar.

## Why

The four aims answer what people complain about most. The reasons for the five choices are the ones given with the recommendation. The owner added the limit to fully managed computers without giving a reason.

## What it costs

- Large companies that demand a security program on every computer, or a proof to Microsoft that a computer follows its rules, will not take Rouge at first.
- A management service has to be written, run and kept safe.
- An install stick that names an organization needs an exception to [D178](D178-nothing-from-outside-the-signed-image.md), by which nothing from outside the signed image sets up a computer. The proposal reads one file as plain data and shows the person whose computer it will be. That exception is decided with the design.

## Open

- **Folders synced with a cloud service.** The owner imagines it for some organizations. Files that are synced to a service of the organization can be read there, whatever the computer itself allows. So the page of the third aim has to say so when that is switched on.
- Whether such a computer has room for a personal account at all, as a rule that the organization sets.

## Links

- [specs/40-organizations.md](../specs/40-organizations.md)
- [D433](D433-organizations-set-up-and-manage-computers-easily.md), the goal; [D113](D113-before-sign-in.md), what may run before a sign-in; [D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md), why other makers' security programs cannot run
