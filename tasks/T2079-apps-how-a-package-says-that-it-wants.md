---
id: T2079
title: Apps: how a package says that it wants the microphone
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-28T05:52Z
parent: T1733
priority: high
---

## Goal

An app can play sound without being able to listen, and a package can say that it wants the microphone.

Today Flatpak has one word for both, `pulseaudio`. A game that plays music may also record.

The owner, 2026-12-27, in T1733's thread: "How do you propose extending the flatpak format so that we can separate mic?", then: "Ok. Present me a new task with the choice of approach then."

What the first dialog asks is settled (D443). This is how the system learns that an app records, and what keeps the microphone shut.

## Choice

How should an app's package say that it wants the microphone? Flatpak has one word for sound, and it covers playing and recording together.

What keeps the microphone shut is the same in every choice below. The sound server sees which app is behind each sound. An app that records gets nothing until you said yes, whatever its package says. So the words in the package never protect you. They only decide what the first dialog can ask, and with which reason.

- **Our own words beside Flatpak's.** The package gets a small section of ours: "microphone: To record voice messages".
- Good: no change to Flatpak, the reason and its translations have a place, and the package still installs on every other Linux.
- Bad: only our system reads it. Flathub's check refuses extra sections today, so this is for apps in our own registry. Known apps from Flathub come from a list in our system.
- **A new word inside Flatpak's own list,** next to the one for sound.
- Good: it looks like every other permission.
- Bad: we change Flatpak and keep that change for good. Developers need our version of its tools to build a package. There is no place for a reason. If Flatpak picks another word later, we have two.
- **No word at all.** The list covers the known apps, and every other app is asked about when it first records.
- Good: nothing to invent, and it works for any app from anywhere.
- Bad: the first dialog does not show everything, which is what you asked for. Not even for the apps in our own registry.
- **Agree on a word with Flatpak's makers first.**
- Good: one word for all of Linux.
- Bad: they have talked about it since 2023 without a result. Until then it is the choice above.

I recommend the first. It does not close the last one: when Flatpak has a word, we read it too, and ours goes away over time.

I need to correct one thing I wrote in the other thread: I left out that Flathub refuses such a section.

1. Our own words beside Flatpak's (Recommended)
2. A new word inside Flatpak's own list, by a change of ours
3. No word: the list, and a question at the first recording
4. Agree on a word with Flatpak's makers first

Lean: 1

## Answer

- 2026-12-28T05:52Z option 1: Our own words beside Flatpak's (Recommended); We need packages to remain compatible with other linux installs, even the ones we make. How is it actually going to work for the permission? Are we going to patch the audio server so that it plugs into our permission system?

## Done when

- [ ] The owner has chosen how a package says it
- [ ] The choice is a decision record, and the app model's spec says it
- [ ] The apps' and the desktop's coordinators have the exact form

## Log

- 2026-12-27T13:54Z asked: How should an app's package say that it wants the microphone? Flatpak has one word for sound, and it covers playing and recording together. What keeps the microphone shut is the same in every choice below. The sound server sees which app is behind each sound. An app that records gets nothing until you said yes, whatever its package says. So the words in the package never protect you. They only decide what the first dialog can ask, and with which reason. - **Our own words beside Flatpak's.** The package gets a small section of ours: "microphone: To record voice messages". - Good: no change to Flatpak, the reason and its translations have a place, and the package still installs on every other Linux. - Bad: only our system reads it. Flathub's check refuses extra sections today, so this is for apps in our own registry. Known apps from Flathub come from a list in our system. - **A new word inside Flatpak's own list,** next to the one for sound. - Good: it looks like every other permission. - Bad: we change Flatpak and keep that change for good. Developers need our version of its tools to build a package. There is no place for a reason. If Flatpak picks another word later, we have two. - **No word at all.** The list covers the known apps, and every other app is asked about when it first records. - Good: nothing to invent, and it works for any app from anywhere. - Bad: the first dialog does not show everything, which is what you asked for. Not even for the apps in our own registry. - **Agree on a word with Flatpak's makers first.** - Good: one word for all of Linux. - Bad: they have talked about it since 2023 without a result. Until then it is the choice above. I recommend the first. It does not close the last one: when Flatpak has a word, we read it too, and ours goes away over time. I need to correct one thing I wrote in the other thread: I left out that Flathub refuses such a section. (1: Our own words beside Flatpak's (Recommended); 2: A new word inside Flatpak's own list, by a change of ours; 3: No word: the list, and a question at the first recording; 4: Agree on a word with Flatpak's makers first)
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:52Z answered: option 1 (Our own words beside Flatpak's (Recommended)); We need packages to remain compatible with other linux installs, even the ones we make. How is it actually going to work for the permission? Are we going to patch the audio server so that it plugs into our permission system?
