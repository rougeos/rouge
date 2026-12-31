---
id: T1898
title: Organizations: what people lack in today's ways to set up and manage computers
status: done
owner: t-org-research
area: os
created: 2026-12-27
updated: 2026-12-28T09:05Z
---

## Goal

What companies and schools find lacking in the ways Microsoft, Apple and Google set up and manage computers, and which few of these gaps Rouge should aim at.

The owner, 2026-12-27: "Part of the vision: super easy enterprise/school provisioning and management. Things like creating USB keys for install that are pre-linked to an org. Locking down some features. Preconfiguring SSO/passkeys at the system level so that the user is already authenticated in all websites, etc. Let's do some research on what people find lacking in Microsoft/Apple solutions today, and zero in on that."

## Choice

Companies and schools: what we aim at first, and five choices that are yours.

What people complain about most, in Microsoft's and Apple's tools: changes that take hours and nobody can see what applied; a first setup that hangs; sign-in that half works; used computers that still belong to a former company; mistrust of what the employer sees. Linux has no ready-made solution at all.

The proposal aims at four things.
- A computer ready in minutes from an install stick that names the organization and holds no secret. A person's sign-in, or an administrator's yes, lets the computer in. A lost stick is harmless.
- One readable page of rules that apply in seconds, with a true report for each computer.
- A page that shows the person what the organization can see and do. It can never read files or browsing.
- One sign-in: with the work account on the computer, and the websites know the person.

The choices, each with what I recommend:
a) Who runs the management? A small service of our own that an organization can also host itself. Existing tools later.
b) Who first? Small companies that sign in with Google, Microsoft or Okta. Schools after them: they need web filters and compete with cheap Chromebooks.
c) Security programs that a company demands on every computer: not in the first version. They cannot run on our system today, so some large companies will say no to us for now.
d) May the organization open a person's encrypted folder, for example when someone leaves? Only for a work account, and the screen says so. Never for a personal account.
e) May such a computer contact its organization before anyone signs in? Yes, on these computers only. A stolen computer could not be wiped otherwise.

1. The four aims and all five as recommended
2. I answer point by point

Lean: 1

## Answer

- 2026-12-28T09:04Z option 1: The four aims and all five as recommended; Just to be clear: for now we're not thinking of BYOD scenarios. This is for a fully managed machine. We could also imagine cases where the full user folders are synced with cloud services depending on how it's configured.

## Done when

- [x] What administrators and people complain about, by theme, each with its sources and how often it was seen
- [x] How sign-in that carries over to websites works on Windows, macOS and ChromeOS, and what a Linux system could offer
- [x] The three to five gaps worth aiming at, each with what it asks of our base, and what we already have for it
- [x] The choices that are the owner's, few and each with a recommendation

## Log

- 2026-12-27T01:44Z started
- 2026-12-27T01:44Z Read vision, state, account, installer design; starting web research on complaints and sign-in methods
- 2026-12-27T01:46Z Web research mostly done (complaints, install sticks, sign-in methods); now checking our specs
- 2026-12-27T01:48Z Page and sources written; four gaps and five owner questions; reporting to the coordinator
- 2026-12-27T01:56Z Draft public spec 40 written from both searches, for the coordinator to review; one weak quote on the page replaced
- 2026-12-27T01:57Z asked: Companies and schools: what we aim at first, and five choices that are yours. What people complain about most, in Microsoft's and Apple's tools: changes that take hours and nobody can see what applied; a first setup that hangs; sign-in that half works; used computers that still belong to a former company; mistrust of what the employer sees. Linux has no ready-made solution at all. The proposal aims at four things. - A computer ready in minutes from an install stick that names the organization and holds no secret. A person's sign-in, or an administrator's yes, lets the computer in. A lost stick is harmless. - One readable page of rules that apply in seconds, with a true report for each computer. - A page that shows the person what the organization can see and do. It can never read files or browsing. - One sign-in: with the work account on the computer, and the websites know the person. The choices, each with what I recommend: a) Who runs the management? A small service of our own that an organization can also host itself. Existing tools later. b) Who first? Small companies that sign in with Google, Microsoft or Okta. Schools after them: they need web filters and compete with cheap Chromebooks. c) Security programs that a company demands on every computer: not in the first version. They cannot run on our system today, so some large companies will say no to us for now. d) May the organization open a person's encrypted folder, for example when someone leaves? Only for a work account, and the screen says so. Never for a personal account. e) May such a computer contact its organization before anyone signs in? Yes, on these computers only. A stolen computer could not be wiped otherwise. (1: The four aims and all five as recommended; 2: I answer point by point)
- 2026-12-27T01:59Z For the design, from Apps:
  - The setup must be told whether joining an organization is required, waiting or complete, and who signs in first. An online first sign-in is a way of its own, with its restart and its recovery key; the ordinary way without a network stays.
  - Settings needs the rules in force, for each account and for the computer, who set each, and what may be changed.
  - A family's yes never overrides an organization's lock. The setup never writes an old choice over a newer rule.
- 2026-12-27T03:09Z Kit has read spec 40 for the desktop's part. For the text, once the owner has answered:
  - A setting that a rule holds looks the same everywhere: shown, not changeable, with who holds it.
  - The compositor reads no rules itself. A service tells it the few words it acts on.
  - Signing in through a web page needs a browser engine before anybody has signed in. Kit would start with a code on our screen that is entered on a phone, which needs no engine; the page inside the setup later, and never on the lock screen.
  - A rule may shorten the time until the screen locks, never lengthen it.
  - With screen captures off, a window looks like one that keeps itself out: gray, with the reason (T1139).
- 2026-12-27T04:23Z The owner's words on who this is for first, from their answer in T1665, are in spec 40 and D433: schools and organizations with less technical people, where ChromeOS would fit too, with native apps, good work offline and games. The five choices of this task stay open.
- 2026-12-28T09:04Z answered: option 1 (The four aims and all five as recommended); Just to be clear: for now we're not thinking of BYOD scenarios. This is for a fully managed machine. We could also imagine cases where the full user folders are synced with cloud services depending on how it's configured.
- 2026-12-28T09:05Z checked: What administrators and people complain about, by theme, each with its sources and how often it was seen
- 2026-12-28T09:05Z checked: How sign-in that carries over to websites works on Windows, macOS and ChromeOS, and what a Linux system could offer
- 2026-12-28T09:05Z checked: The three to five gaps worth aiming at, each with what it asks of our base, and what we already have for it
- 2026-12-28T09:05Z checked: The choices that are the owner's, few and each with a recommendation
- 2026-12-28T09:05Z done

## Result

The research is in specs/40-organizations.md, and the owner chose on 2026-12-28: four aims and what the first version is (D458).
  - The computers belong to the organization and are managed whole. A person's own computer with a part for work is not planned for now.
  - The design of the first version is T2338. It comes after a first release of the system.
