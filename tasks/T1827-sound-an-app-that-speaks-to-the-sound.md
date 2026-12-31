---
id: T1827
title: Sound: an app that speaks to the sound server directly is silent at first
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-31T08:00Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T1733
---

## Goal

An app that speaks to the sound server directly has sound from the start, and gets no more by it than an app that goes the usual way.

Today the direct way is refused (spec 03, "for now"), since it also reaches the camera and what is on the screen. In a trial with three apps one was silent until its sound system was changed by hand (T1740). 191 of Flathub's 4,224 apps ask for it, 26 of them for nothing else.

To find out first: whether the server can be told to show such an app the outputs only, and the microphone once the person has said yes (T1733).

## Choice

Should we build your idea, a small sound server inside the app, so that apps like Mumble are no longer silent?

The problem. Some apps from Flathub make no sound here until somebody changes a setting inside them. Mumble, a voice chat, is one. Nobody would guess why.

Why they are silent. No app touches the speakers itself. A program of the system, the sound server, takes the sound of all apps, mixes it and plays it. It has two doors.
- The usual door knows only sound. Nearly every app uses it, and there we control everything: an app hears silence from the microphone until you have said yes.
- The second door is newer. Behind it are also the pictures of cameras and of a shared screen, so it is shut for every app.

Who is affected. Of 4,224 apps on Flathub, 191 ask for the second door. 26 of them ask for no other, so they have no sound at all today. The rest may use the usual door too; most should switch to it by themselves, but some, like Mumble, do not. How many do not is not known.

Your idea, tried. Such an app gets a small sound server of its own, inside the closed space that it runs in. It has a stand-in speaker and a stand-in microphone, and passes the sound on through the usual door, where our rules hold. The second door stays shut.

What the trial showed, on a build machine without real speakers:
- Mumble plays and records. The question about the microphone comes as for every app, and nothing is recorded before a yes.
- An app that broke its small server on purpose silenced only itself.
- The sound comes 10 to 20 thousandths of a second later than by the usual door. In a voice chat nobody should notice; a musician playing along live might.
- Each such app takes about 20 MB more memory while it runs. Other apps pay nothing.

What you decide. You rule on what apps get by default. The 26 apps would get what every app with sound has already: playing without a question, and the microphone only after your yes. No app gets anything that others do not have.

Why not another way.
- Opening the second door for sound only: we tried that too, and it works. But the app then talks to the one sound server that everything depends on, and a mistake in our rule could show it more than sound.
- Asking the makers of these apps to change them: slow, app by app, and new ones keep coming.

What stays unsolved. Music tools that wire apps together, sound effects for the whole computer, and music keyboards (MIDI) still do not work.

The price is more code of our own to look after, and a test with each new version of the sound server. On macOS and Windows an app does not run into this: whichever way it plays, it is heard, and the microphone asks.

I recommend yes. Before it reaches your computer, two independent reviewers read it for security holes, and it is tried on the test PC and the M1 with real speakers. If it fails there, these apps stay silent as today and nothing else changes.

1. Yes, build it, with the review and the trial on real computers first
2. No, these apps stay silent until their own setting is changed; the 26 stay without sound

Lean: 1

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
- 2026-12-31T07:59Z Trial of a small sound server inside the app's sandbox is done: a voice chat plays and records through it with the usual microphone question; about 10 to 20 ms more delay and 17 to 25 MB per such app. Page with a proposal is with the coordinator; nothing in the image changed.
- 2026-12-31T08:00Z asked: Should we build your idea, a small sound server inside the app, so that apps like Mumble are no longer silent? The problem. Some apps from Flathub make no sound here until somebody changes a setting inside them. Mumble, a voice chat, is one. Nobody would guess why. Why they are silent. No app touches the speakers itself. A program of the system, the sound server, takes the sound of all apps, mixes it and plays it. It has two doors. - The usual door knows only sound. Nearly every app uses it, and there we control everything: an app hears silence from the microphone until you have said yes. - The second door is newer. Behind it are also the pictures of cameras and of a shared screen, so it is shut for every app. Who is affected. Of 4,224 apps on Flathub, 191 ask for the second door. 26 of them ask for no other, so they have no sound at all today. The rest may use the usual door too; most should switch to it by themselves, but some, like Mumble, do not. How many do not is not known. Your idea, tried. Such an app gets a small sound server of its own, inside the closed space that it runs in. It has a stand-in speaker and a stand-in microphone, and passes the sound on through the usual door, where our rules hold. The second door stays shut. What the trial showed, on a build machine without real speakers: - Mumble plays and records. The question about the microphone comes as for every app, and nothing is recorded before a yes. - An app that broke its small server on purpose silenced only itself. - The sound comes 10 to 20 thousandths of a second later than by the usual door. In a voice chat nobody should notice; a musician playing along live might. - Each such app takes about 20 MB more memory while it runs. Other apps pay nothing. What you decide. You rule on what apps get by default. The 26 apps would get what every app with sound has already: playing without a question, and the microphone only after your yes. No app gets anything that others do not have. Why not another way. - Opening the second door for sound only: we tried that too, and it works. But the app then talks to the one sound server that everything depends on, and a mistake in our rule could show it more than sound. - Asking the makers of these apps to change them: slow, app by app, and new ones keep coming. What stays unsolved. Music tools that wire apps together, sound effects for the whole computer, and music keyboards (MIDI) still do not work. The price is more code of our own to look after, and a test with each new version of the sound server. On macOS and Windows an app does not run into this: whichever way it plays, it is heard, and the microphone asks. I recommend yes. Before it reaches your computer, two independent reviewers read it for security holes, and it is tried on the test PC and the M1 with real speakers. If it fails there, these apps stay silent as today and nothing else changes. (1: Yes, build it, with the review and the trial on real computers first; 2: No, these apps stay silent until their own setting is changed; the 26 stay without sound)
