---
id: T2568
title: Governance (D477): draft CLA and CONTRIBUTING.md for relicensing rights before accepting external PRs
status: in-progress
owner: os coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T23:47Z
waiting: the owner
---

## Goal

Decision D477 (owner, 2026-12-29): "Let's also maybe add a CLA that would let us relicense later."

To keep the legal right to relicense Rouge-authored components later (for example, publishing individual first-party apps on cross-platform app stores whose terms conflict with `GPL-3.0-only`, or offering commercial OEM licenses), external pull requests will require a Contributor License Agreement granting relicensing rights.

- Draft a clean, standard Individual + Corporate CLA (based on a well-known template such as the Harmony Contributor Agreements / Apache-style inbound license with relicensing grant) and a concise `CONTRIBUTING.md`.
- Propose a lightweight GitHub PR check (e.g., CLA Assistant workflow) to enforce signing automatically on external PRs.
- Flag clearly that legal review and owner sign-off are required before accepting outside pull requests.

## Choice

The contributor agreement is drafted, one for a person and one for a company, with a short page for contributors. Nothing is published or set up, and no lawyer has read it. There is no hurry: no outside changes are taken until this is done.

It follows a known public template (Harmony 1.0). Contributors keep their copyright, and let the project use their work under any license, closed or commercial ones included. In return, the project also releases it under the license that applied on the day they sent it.

Three things only you can say:

(1) Is that wide form right? It is what your wish to relicense later needs. It is also the form that outside contributors object to most.

(2) Who holds the rights: you as a person, or a company? And in which country? A lawyer needs both first.

(3) May the drafts go into the public repository now, marked as drafts? My advice is to wait until a lawyer has read them.

The most important question for the lawyer: does the template's wording allow one app to be taken out and licensed on its own? Your reason for the agreement depends on it.

To check signatures I recommend signing by hand and a small check of our own, while there are few contributors. The usual free service would keep the contributors' data with another company, and its variant that runs on GitHub is no longer maintained.

The drafts are in build/worktrees/cla-draft (CONTRIBUTING.md and legal/), the list for the lawyer in build/t2568/notes.md.

## Answer

- 2026-12-30T23:36Z wrote: What does this mean? "In return, the project also releases it under the license that applied on the day they sent it." Rights: company is [name kept off the public board], incorporated in the US. Not yet into the repo. You can have them in rouge-coms if you want to commit them somewhere in the meantime.

## Thread

- 2026-12-30T23:47Z agent: It means: what someone sends stays free for everyone under the license of that day, here GPL-3.0. We may use it under other licenses too, commercial ones included, but we can not take the free version of their part back later. That is our promise in return for the wide rights they give us. It binds only their contribution, never our own code.
  - The company is noted for the lawyer. I took its name out of this task, because the board is public; it is kept in the local notes. The drafts stay out of the public repository; I put them into rouge-coms.

## Done when

- [x] Draft Individual and Corporate CLA (Harmony/Apache-style inbound license granting relicensing rights) and CONTRIBUTING.md ready for owner and legal review
- [ ] Owner approves legal-reviewed CLA text and GitHub PR CLA gate (for example CLA Assistant) is configured before external PRs are accepted

## Log

- 2026-12-29T08:51Z started
- 2026-12-29T08:52Z Drafts on local branch base/cla-draft, f9cc4e924e: legal/cla-individual.md, legal/cla-entity.md (from Harmony 1.0, CC BY 3.0) and CONTRIBUTING.md. Not in force, not read by a lawyer. Not pushed, no PR check set up; waits for coordinator, owner and legal review.
- 2026-12-29T08:52Z checked: Draft Individual and Corporate CLA (Harmony/Apache-style inbound license granting relicensing rights) and CONTRIBUTING.md ready for owner and legal review
- 2026-12-29T08:52Z asked: The contributor agreement is drafted, one for a person and one for a company, with a short page for contributors. Nothing is published or set up, and no lawyer has read it. There is no hurry: no outside changes are taken until this is done. It follows a known public template (Harmony 1.0). Contributors keep their copyright, and let the project use their work under any license, closed or commercial ones included. In return, the project also releases it under the license that applied on the day they sent it. Three things only you can say: (1) Is that wide form right? It is what your wish to relicense later needs. It is also the form that outside contributors object to most. (2) Who holds the rights: you as a person, or a company? And in which country? A lawyer needs both first. (3) May the drafts go into the public repository now, marked as drafts? My advice is to wait until a lawyer has read them. The most important question for the lawyer: does the template's wording allow one app to be taken out and licensed on its own? Your reason for the agreement depends on it. To check signatures I recommend signing by hand and a small check of our own, while there are few contributors. The usual free service would keep the contributors' data with another company, and its variant that runs on GitHub is no longer maintained. The drafts are in build/worktrees/cla-draft (CONTRIBUTING.md and legal/), the list for the lawyer in build/t2568/notes.md.
- 2026-12-30T23:36Z answered: What does this mean? "In return, the project also releases it under the license that applied on the day they sent it." Rights: company is [name kept off the public board], incorporated in the US. Not yet into the repo. You can have them in rouge-coms if you want to commit them somewhere in the meantime.
