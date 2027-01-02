---
id: T2912
title: An app that waits for devices at home: the person is asked once
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-02T11:14Z
parent: T2334
---

## Goal

The first time an app waits for other devices in the home network, the person is asked whether it may, as for the microphone: one question, off at the start, closing it is a no, and after that only Settings changes it.

Today the system asks about one thing alone only for the microphone. Being reached from home has its word and its effect since image 30, but nobody asks, so a person cannot say yes.

The moment: the app listens on every address (the idea of the owner, 2026-12-28; tried with 17 common apps, three of which would ask), or it announces itself to the network (T2909).

The question on the screen is T2910, with Kit.

## Done when

- [ ] An app that begins to wait for other devices is asked about once, and one that listens on its own computer alone never
- [ ] A yes counts at once, without starting the app again; a no or a closed question is not asked again
- [ ] A desktop that does not know the word leaves it unanswered, and nothing hangs

## Log

- 2027-01-02T11:14Z Decided on T2909 (D587): the package says what it needs and the first dialog asks; the question by itself comes after a no, or for an app that said nothing, when it first needs it.
