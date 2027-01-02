---
id: D443
title: The first dialog asks for everything an app declares, the microphone and the camera included, and warns when nobody has confirmed who publishes the app
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D450, D269, D586, D587]
refines: [D143, D196]
specs:
  - specs/03-app-model.md
  - specs/os-plan.md
---

# D443: What an app's first dialog asks

The first time an app starts, one dialog asks for everything the app's package declares, the microphone and the camera included. It warns when nobody has confirmed who publishes the app. An app that asks for nothing opens without a dialog.

**Status:** decided on 2026-12-27 by the owner, answering task T1733. Built, and switched on in the development image since 2026-12-28.

## The question

[D143](D143-one-permission-dialog-at-first-launch.md) set the form: one dialog, at an app's first start, with a switch for each permission. Four points were open when it came to building it.

One of them came from how Flatpak packages are made. A package says that its app wants files, a location or notifications. It has no word for recording sound: it asks for "sound", which is playing and recording together. For the camera it can only ask for every device of the computer. Of the 200 most used apps on Flathub, 128 ask for sound, many of them games that never record.

## The decision

The owner's answer, whole:

> "a. I don't understand your question. My initial flow was clear: first dialog asks for everything declared in the flatpak manifest that the app requests. That includes mic cam. If not allowed then, they can ask once for that specific permission later on. b. Yes, when nobody confirmed who published. Our own registry flatport will sign apps. c. Yes for recommendation. d. No."

So:

- **a) Everything declared is asked in the first dialog,** the microphone and the camera with the rest. A permission that was not allowed there may be asked for once more, alone, when the app needs it.
- **b) The dialog warns when nobody has confirmed who publishes the app.** Apps from our own registry are signed by it, and count as confirmed. On Flathub, about 1 in 4 of the most used apps has no confirmed publisher.
- **c) The switches start on when the publisher is confirmed, and off when not.** The microphone, the camera and the location always start off.
- **d) An app that asks for nothing shows no dialog,** unless there is a risk to tell.

## How a) is carried out

This part is the coordinator's, made to fit the owner's rule to what packages say today.

- A package can say it in words of ours, beside the reason that [D204](D204-an-app-may-give-a-reason-for-each-permission.md) allows: "microphone", with why. In our own registry, an app that records or films has to say so.
- For apps from elsewhere whose package does not say it, the system carries a list of the well-known ones that record or film. They ask in the first dialog too.
- An app that is in neither gets no microphone and no camera. It may ask once, when it first wants one.

## Options considered

- **For the microphone and the camera:** only when the app first wants them (the coordinator's advice, not taken); or in the first dialog of every app that could record, which would put a microphone switch in front of most games.
- **For the warning:** also when an app has both the person's files and the internet. That is more than half of the most used apps, and a warning seen that often is not read.
- **For the switches:** all off, or all on but the three sensitive ones.
- **For an app with nothing to ask:** the dialog all the same, so that a person always sees where an app comes from.

## Why

- a) is the owner's flow from the start: the person is interrupted once, and sees everything at that moment.
- b), c) and d) are the coordinator's advice, taken as given.

## What it costs

- A list of apps to keep up to date, until packages say themselves that they record or film.
- An app that neither says it nor is on the list still asks at the moment of use, which the one dialog was meant to avoid.

## Links

- [03-app-model.md](../specs/03-app-model.md), section 5.1; tasks T1733 (the service) and T1734 (the dialog).
