---
id: T1827
title: Sound: an app that speaks to the sound server directly is silent at first
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-29T12:01Z
blocked: waiting for the owner's answer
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
