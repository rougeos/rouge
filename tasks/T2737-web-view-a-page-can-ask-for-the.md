---
id: T2737
title: Web view: a page can ask for the microphone
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:35Z
parent: T503
---

## Goal

A web page in Cosmos can ask for the microphone, for example for a call in the browser.

Today the page is refused at once and nobody is asked: the web view's engine has no handler for such a question, and the engine's own default is no. This was read in the code at the trial commit 8fd874e706 and in the engine's header, not tried on an image.

What is needed is the engine's permission handler, asking for each site. The engine's switch that allows recording for every page is not a way: it would give every page the microphone.

The base needs no change. It keeps the microphone shut for the app until the person says yes (T2299), and playing sound works without a question. The camera needs a look of its own.

## Done when

- [ ] A page that asks for the microphone brings a question that names the site, and nothing is recorded before the person's yes
- [ ] After the yes to the site, the system's own question for the app follows once (T2299), and the page then hears the microphone
- [ ] A no, or a question that is left, refuses the page alone; sound still plays
