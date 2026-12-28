---
id: T2299
title: Apps: the microphone stays shut until the person says yes to that app
status: in-progress
owner: t1733-answers
area: os
created: 2026-12-28
updated: 2026-12-28T07:00Z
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
- 2026-12-28T05:57Z Apps wants to know the first image whose Access gives microphone and camera in `asks`, to try an app that records beside one that only plays.
- 2026-12-28T05:58Z The trial has begun, on the build machine (Fedora 44, PipeWire 1.6.12, WirePlumber 0.5.19, an unchanged Flatpak 1.18.6), in a runtime folder of its own, with made-up microphones that give a tone.
  - Read so far in PipeWire 1.6.11 and WirePlumber 0.5.19:
  - The sound server writes the app's id from its sandbox on each connection, and WirePlumber can hide a device from one connection; PipeWire then refuses the link.
  - Hiding the microphones alone is not enough: an app that asks for the usual source is then given what the speakers play. So the rule has to refuse that too.
  - An app that lists the microphones first and finds none may never try to record, so nothing would ask the person. That is what the trial with real apps has to show.
- 2026-12-28T06:40Z Seen so far, with real apps from the store and made-up microphones.
  - What holds: without a yes no tone of a microphone, of the speakers or of another program reaches an app, by the usual source, by name or by the speakers' monitor. Playing goes on. A yes gives sound after 20 to 50 ms and a no takes it within about 60 ms, without a restart of the app.
  - What does not hold: "the app sees no microphone" while there is no answer yet. A page in Chromium then says "no microphone found" without ever trying to record, so nothing can ask the person. The GNOME recorder shows a running recording and writes an empty file, also after the yes.
  - What works: one stand-in called "Microphone" that gives silence until the answer. Chromium, Firefox and the recorder then go on by themselves with the yes.
  - Still to look at: Mumble, Audacity and a video call app while waiting, the reading of the answers, and a package with our section on another Linux.
- 2026-12-28T07:00Z Settled with Kit for the section's texts, and written into D450:
  - Languages are spelled `pt_BR`, `zh_CN`; the line with no language is English.
  - A reason is one line of at most 120 characters. One that is longer is passed over, never cut.
