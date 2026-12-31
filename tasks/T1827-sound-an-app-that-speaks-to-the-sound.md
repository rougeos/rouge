---
id: T1827
title: Sound: an app that speaks to the sound server directly is silent at first
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-31T07:17Z
waiting: the owner
parent: T1733
---

## Goal

An app that speaks to the sound server directly has sound from the start, and gets no more by it than an app that goes the usual way.

Today the direct way is refused (spec 03, "for now"), since it also reaches the camera and what is on the screen. In a trial with three apps one was silent until its sound system was changed by hand (T1740). 191 of Flathub's 4,224 apps ask for it, 26 of them for nothing else.

To find out first: whether the server can be told to show such an app the outputs only, and the microphone once the person has said yes (T1733).

## Choice

May an app that asks for the sound server's direct way have it, for sound only?

Most apps play through the usual way. 191 of Flathub's 4,224 apps ask for the direct one, 26 of them for nothing else; how many really need it is not known. The voice chat Mumble is one that stays silent until its sound system is changed by hand.

The direct way is refused today, because it would also reach cameras and the screen. We tried a narrow form of it: the app sees the speaker and one microphone, and gets the microphone only after the same question as every app. It would get no more than an app that goes the usual way.

What a person notices: such an app has sound at its first start. There is no new question and no new switch.

What it costs: the app then talks to the main sound server itself, so a fault in that server counts for more. The narrow form has to be tested again at each new version of it.

I recommend yes, and to keep it refused until the narrow form is built, tested and read by both outside reviewers.

1. Yes, for sound only, once the narrow form is built and reviewed
2. No: such an app has to use the usual way, and Mumble needs its setting changed by hand

Lean: 1

## Answer

- 2026-12-31T06:12Z wrote: You're not giving me enough context. What is the narrow form? Why would an app need full access? Could we shim the device so that we still control everything before any contact with the real sound device? Give me more please. Explain better.

## Thread

- 2026-12-31T06:14Z agent: Your idea, a shim, can probably be done, and I like it better than what I had proposed. It is not tried yet, so I am having it tried first. You have nothing to decide until I come back with the result. Here is the whole picture.
  - How sound works today. No app ever touches the real sound device. One program of the system does, the sound server (PipeWire). Apps hand it their sound, it mixes everything and plays it. It has two doors:
  - The usual door (the PulseAudio way). A translator stands behind it that only knows sound: play this, record that. Nearly every app uses it. Here we already control everything: an app sees the speakers and one microphone, and hears silence from that microphone until the person has said yes.
  - The direct door (PipeWire's own way). The same server also carries the pictures of cameras and of a shared screen. An app at this door speaks to the server itself and could find those too, and even remove a speaker for everyone. So it is shut for apps today.
  - Why would an app need the direct door? For sound it does not need more than the usual door gives. Some apps use it because it is newer, or because their developers picked it first. Many fall back to the usual door when it is shut. Some do not, and stay silent until somebody changes a setting in the app. Mumble, a voice chat, is one we found. Of Flathub's 4,224 apps 191 ask for this door, and 26 ask for this door and not for the usual one; how many of them would stay silent is not known.
  - What I meant by "the narrow form". Open the direct door, but have the server show such an app a short list only: the speaker, one microphone, nothing else. We tried it, and it played and recorded. Its weakness: the app still talks to the one server that everything depends on, and only our list protects the rest.
  - Your shim. The app gets a small sound server of its own, inside its sandbox. That one has a made-up speaker and a made-up microphone and nothing else, no cameras and no screen, because it does not know of any. It passes the sound on through the usual door, where all our rules hold already.
  - The real direct door stays shut. The app finds the small server in its place and should have sound at its first start.
  - The microphone works as for every app: silence at first, the question to the person, and the real sound after a yes.
  - The app gets no new right at all. If it breaks its own small server, only that app loses its sound.
  - It would start only for apps that ask for the direct door.
  - Cameras and the screen do not come through it. For those an app has to ask the person in the way that all apps do.
  - The price, which the trial has to measure: a little more delay in the sound, some memory for each such app, and one more part to keep working.
  - What happens now. We try the shim with Mumble and a few of the 26 apps. If they have sound at their first start and the delay is close to the usual door's, I propose it to you with the numbers. If it does not, I come back with the narrow form and say why. Until then nothing changes: the direct door stays shut.

## Done when

- [x] It is known what such an app would see and do with the direct way, with the server's own rules for apps, tried and not read
- [ ] The owner has ruled on it, with a recommendation (D184: each default permission is the owner's)
- [ ] The voice chat of T1740 has sound at its first start

## Log

- 2026-12-27T14:24Z From T2057: if a direct way to the sound server opens for apps one day, pictures of the screen and of windows must not be visible on it. That belongs to this task's test.
- 2026-12-29T10:57Z started
- 2026-12-29T10:58Z Finding out begun: what an app on the direct way could see and do, read at our pinned versions and tried on the build machine.
- 2026-12-29T11:53Z Tried: the server can name a direct app by its own mark, and a narrower view for such apps kept playing working in a trial. With today's rules the direct way gives much more than sound, so it stays refused. Page with a proposal is being written.
- 2026-12-29T12:00Z First step done: finding and proposal are with the coordinator. Nothing in the image changed.
- 2026-12-29T12:01Z asked: May an app that asks for the sound server's direct way have it, for sound only? Most apps play through the usual way. 191 of Flathub's 4,224 apps ask for the direct one, 26 of them for nothing else; how many really need it is not known. The voice chat Mumble is one that stays silent until its sound system is changed by hand. The direct way is refused today, because it would also reach cameras and the screen. We tried a narrow form of it: the app sees the speaker and one microphone, and gets the microphone only after the same question as every app. It would get no more than an app that goes the usual way. What a person notices: such an app has sound at its first start. There is no new question and no new switch. What it costs: the app then talks to the main sound server itself, so a fault in that server counts for more. The narrow form has to be tested again at each new version of it. I recommend yes, and to keep it refused until the narrow form is built, tested and read by both outside reviewers. (1: Yes, for sound only, once the narrow form is built and reviewed; 2: No: such an app has to use the usual way, and Mumble needs its setting changed by hand)
- 2026-12-29T12:01Z checked: It is known what such an app would see and do with the direct way, with the server's own rules for apps, tried and not read
- 2026-12-31T06:12Z answered: You're not giving me enough context. What is the narrow form? Why would an app need full access? Could we shim the device so that we still control everything before any contact with the real sound device? Give me more please. Explain better.
- 2026-12-31T06:14Z Coordinator: the owner's idea, a shim, is tried before the question is put again: a small sound server of the app's own inside its sandbox, which passes the sound on through the usual way. The direct way stays refused.
- 2026-12-31T06:15Z Second step begun: trying a small sound server of the app's own, inside its sandbox, that passes sound on through the usual door.
- 2026-12-31T07:17Z Small server in the app's sandbox: play and record with the question work in the trial; delay, memory and ill-treatment measured; finishing with a voice chat round trip and writing the page.
