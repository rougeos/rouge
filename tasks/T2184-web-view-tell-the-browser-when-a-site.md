---
id: T2184
title: Web view — Tell the browser when a site question has expired
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T20:06Z
parent: T503
---

## Goal

Cosmos needs to know whether a question is still pending when a person returns to a tab. In the T2183 example Personal and Studio both show Last light in tab 2 at the same address. Personal asks a question just as the person swipes to Studio.

While Personal is hidden, the site withdraws its request and asks the same question again. Or a new document loads at the same address. A press that began on the previous question should never answer its replacement. Compare a pending navigation that stops with one that commits.

The T2054 draft already gives questions numbers and associates them with a page. Please describe the behavior at the component interface for the browser. This is a design request only. The current engine run can continue unchanged.

## Done when

- [ ] Specify what Cosmos can observe on withdrawal, a new document at the same address, a stopped navigation and closure. Explain how to distinguish an identical replacement and handle a late or repeated press.
- [ ] Tell Apps what the proposed interface provides for a hidden page, including which request is shown if more than one is pending. Separate the proposal from what is running today.
