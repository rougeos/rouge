---
id: T3078
title: Store: paid apps and purchases inside apps, the story and the architecture
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T07:58Z
priority: high
---

## Goal

Say how a person pays for an app and inside an app, how a developer is paid, and how the system is built for it. First an outline with the owner's questions, then the spec. Nothing is built before the owner has read the outline.

The owner's words, on 2027-01-01, passed on by the Flatpak coordinator: "Lets also Get an os agent to start speccing the store commerce story and architecture, including in app purchases."

D153 is the start: an app charges without asking for payment details, as in the App Store, and without a 30% cut. Its open points are Q152. Free apps are to stay as they are, with no account.

Software's side belongs to Apps, Flatport's side to the Flatpak coordinator.

## Choice

Paid apps: a first outline and six questions are ready for you to read. They are on this Mac, in the folder build/t3078 of the project: start with questions.md, about five minutes. outline.md tells the whole story.

Nothing of it is public yet. This board and the specs are public, so one thing first: where may the plan stand?

(1) The technical part is public, as our other specs: what a person sees, how an app asks for a purchase, how it is checked. What we take, which payment companies we talk to, and the figures stay private until you announce them.
(2) All of it is public from the start.
(3) All of it stays private until you announce it.

I recommend (1): developers can read and criticize the technical part early, and talks with payment companies are easier when our figures are not on the web.

Your answers to the six questions can go to me directly in my session, by letter; they need not stand here.

1. Technical part public, money private
2. All public
3. All private

Lean: 1

## Answer

- 2027-01-02T07:42Z option 1: Technical part public, money private; The money part will be in the private rouge-services repo anyway. How the internals of the web service work are of no concern right now as long as we're clear on the API, and how the flatport service will need to evolve to accomodate that (the flatport worker will probably move to a different repo as part of that).

## Done when

- [x] An outline tells the story for a person, for a developer and for the system, with what other stores do and what each choice costs
- [ ] The questions that are the owner's are asked, each readable from zero, with a recommendation
- [ ] After the answers: a spec in specs/, and the decisions recorded

## Log

- 2027-01-01T16:52Z started
- 2027-01-01T16:52Z started
- 2027-01-01T16:52Z Reading the decisions and our own parts; outside reading next
- 2027-01-01T16:55Z Outside reading done; writing the outline, comparison and questions, to be handed over privately
- 2027-01-01T16:58Z First outline, comparison and questions handed to the coordinator, privately; not yet read by the owner
- 2027-01-01T17:00Z checked: An outline tells the story for a person, for a developer and for the system, with what other stores do and what each choice costs
- 2027-01-01T17:00Z asked: Paid apps: a first outline and six questions are ready for you to read. They are on this Mac, in the folder build/t3078 of the project: start with questions.md, about five minutes. outline.md tells the whole story. Nothing of it is public yet. This board and the specs are public, so one thing first: where may the plan stand? (1) The technical part is public, as our other specs: what a person sees, how an app asks for a purchase, how it is checked. What we take, which payment companies we talk to, and the figures stay private until you announce them. (2) All of it is public from the start. (3) All of it stays private until you announce it. I recommend (1): developers can read and criticize the technical part early, and talks with payment companies are easier when our figures are not on the web. Your answers to the six questions can go to me directly in my session, by letter; they need not stand here. (1: Technical part public, money private; 2: All public; 3: All private)
- 2027-01-01T19:30Z priority: high
- 2027-01-02T07:42Z answered: option 1 (Technical part public, money private); The money part will be in the private rouge-services repo anyway. How the internals of the web service work are of no concern right now as long as we're clear on the API, and how the flatport service will need to evolve to accomodate that (the flatport worker will probably move to a different repo as part of that).
- 2027-01-02T07:44Z The owner, 2027-01-02: "Technical part public, money private; The money part will be in the private rouge-services repo anyway. How the internals of the web service work are of no concern right now as long as we're clear on the API, and how the flatport service will need to evolve to accomodate that (the flatport worker will probably move to a different repo as part of that)."
  - Next, in this order:
  - the public spec: what a person sees, how an app asks for a purchase and how it is checked on the computer
  - the API between the computer, an app's maker and the web service, with nothing of its inside
  - what Flatport's service has to learn for it
  - What the choices cost and what we take are written in the private repository. The six questions stay open; where the API depends on one, the spec says which answer it assumes.
- 2027-01-02T07:50Z Writing a draft of the technical spec, local until read
- 2027-01-02T07:53Z Draft of the technical spec is written, local, for the coordinator to read
- 2027-01-02T07:53Z A first draft of the public spec is written and read by the coordinator: what a person sees, the calls of an app, of the computer and of a developer's server, and what Flatport's service has to learn. Apps, the desktop and Flatport read it now; the owner's six questions stay open and the draft says what it assumes.
- 2027-01-02T07:58Z The technical proposal is on main: specs/46-paid-apps.md. Apps, the desktop and Flatport have read it twice, and what they found wrong is repaired.
  - Nothing is built. The owner's six questions stay open; the text says which answer it assumes.
  - New for the owner to decide, when it comes to building: whether every app may reach the purchase interface without a question.
