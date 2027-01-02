---
id: D587
title: Finding other devices and being found by them are two permissions, asked for together
status: decided
date: 2027-01-02
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D443, D454]
specs:
  - specs/03-app-model.md
---

# D587: Finding other devices and being found by them are two permissions, asked for together

An app needs the person's yes to deal with other devices on the same Wi-Fi or cable. The system knows two permissions: the app reaches out to devices, and devices reach the app. The dialog at the app's first start asks for what the app needs of the two in one line. After a no, the app may ask once more, by itself, when it needs it.

**Status:** decided on 2027-01-02 by the owner, on task T2909. Not built.

## The decision, in the owner's words

The owner chose the second of four options, one question for both together, and added:

> "I would like to keep the same system we've had for other permissions: Ask on first launch, and if denied ask one more time in a standalone dialog. I think we can have two separate permissions that the app requires, so that the OS can differentiate vs if they only need one, and then the first run dialog asks for both combined ("Can it listen and reach out on the network" or something). Also gives us more flexibility to separate into two in the future if needed."

## Context

An app deals with other devices in two ways. It goes to them: it plays a video on a TV, or prints. Or they come to it: a phone finds a music app and plays through it, or a friend joins a game.

Before this decision, every app with the internet could go to any device at home, and nobody was asked. Devices could come to no app, since the system refuses them until a yes ([D454](D454-each-persons-apps-share-a-network-of-their-own.md)) and nothing asked for that yes. The owner met the second case: a music app that should act as a speaker never showed up on the phone.

## Options considered

1. **Two questions, one for each way.** An app that only prints never has to let devices in, but an app that does both may ask twice. The coordinator's advice, not taken.
2. **One question for both, as Android does (chosen, with two permissions underneath).**
3. **A question only when the app goes to devices,** and a switch in Settings for the other way. Somebody whose app does not show up would have to know of the switch.
4. **A question only when devices come to the app.** The least to build, but an app could look at what is in the network without telling.

## Why

- It is the flow that the other permissions have ([D443](D443-what-the-first-dialog-asks.md)): the person is interrupted once and sees everything at that moment.
- Two permissions underneath let the system tell an app that needs one of them from an app that needs both, and let the question be split later.

## What follows

- A package says which of the two its app needs, as it does for the microphone. An app that says nothing gets neither, and is asked about when it first needs one.
- A yes holds for any device on the network and for every network, in a hotel too.
- A yes never lets somebody in from the internet.

These points are the coordinator's reading.

## What it costs, and what is accepted

- Something has to be built that can stop a single app from going to devices at home while the internet works. Apps of one person share one network, so this is the larger part of the work.
- A music app that wants to be found waits until both parts are there.
- Apps that go to devices at home today will have to be allowed first.

## Links

- [specs/03-app-model.md](../specs/03-app-model.md).
- [D454](D454-each-persons-apps-share-a-network-of-their-own.md), the network that a person's apps share.
- [D443](D443-what-the-first-dialog-asks.md), what the first dialog asks.
