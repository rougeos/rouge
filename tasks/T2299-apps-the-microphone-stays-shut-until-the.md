---
id: T2299
title: Apps: the microphone stays shut until the person says yes to that app
status: in-progress
owner: t1733-answers
area: os
created: 2026-12-28
updated: 2026-12-28T05:54Z
parent: T1733
---

## Goal

An app hears nothing from a microphone until the person has said yes to that app, and playing sound never needs a question.

How a package says that it records is decided (D450). This is what keeps the microphone shut.

The rule goes where the system already connects each app's sound to a device: the sound server's own connecting part (WirePlumber), which is made to hold such rules. The sound server itself is not patched. The rule knows the app from its sandbox, never from what the app says about itself, and reads the person's answer from the service that keeps them (T1733).

A package stays an ordinary Flatpak: it records in the usual way and calls nothing of ours.

First a trial, since two things are only read and not tried: what well-known apps do while their recording waits for an answer, and how the rule learns that an app wants to record.

## Done when

- [ ] Without a yes, an app sees no microphone, gets no sound from one, and cannot record what other apps play; playing goes on as before. Shown by an image test that is red without the rule.
- [ ] A yes counts at once, without a restart of the app, and so does taking it back. An answer that cannot be read is a no.
- [ ] Tried with four apps that record (a browser, a recorder, a voice chat, a video call): what each does while it waits, after a no and after a yes.
- [ ] A package with our section installs, starts and records with an unchanged Flatpak on another Linux.
- [ ] The menu bar's sign can read from the same place which app records now (T110, Kit). Its form is agreed with Kit.
- [ ] Read by both outside readers before it merges.

## Log

- 2026-12-28T05:54Z started
