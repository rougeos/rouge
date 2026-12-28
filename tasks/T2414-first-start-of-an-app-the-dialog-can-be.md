---
id: T2414
title: First start of an app: the dialog can be answered with a screen reader
status: in-progress
owner: t2414-reader-press
area: kit
created: 2026-12-28
updated: 2026-12-28T15:43Z
parent: T1733
---

## Goal

When an app starts for the first time, one dialog says what it asks for, and the person allows it or not (T1734). A press on it counts only when our compositor saw it begin: the pointer or a key.

A person who uses a screen reader or another aid presses through that aid. Such a press never passes the compositor, so today it does not count, and that person could not open any app from the store.

What has to be found is a way that counts such a press and still lets no program answer in the person's place. A plan of one page first, with what the base has to give; then the build, and both outside readings before it lands.

It holds up an image for people, not tonight's development image.

## Done when

- [ ] With the screen reader on, a person hears the dialog, changes a switch, and opens or does not open the app
- [ ] A program that is not the person's aid cannot answer the dialog, shown by a check that is red with the rule taken out
- [ ] The base's coordinator has agreed to what the image needs for it

## Log

- 2026-12-28T15:40Z assigned: t2414-reader-press
- 2026-12-28T15:41Z started
- 2026-12-28T15:42Z Taken over from T2379: a person with a screen reader or a switch answers with no pointer and no keyboard of their own; an app's own press cannot answer, shown by a check; tried with a real screen reader on an image.
- 2026-12-28T15:43Z Reading for the plan: the question's rules, how a key reaches a program, and what the image has for a screen reader.
