---
id: T2333
title: Apps: finding a TV, a speaker or a printer at home, through a small relay
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T14:39Z
parent: T2143
---

## Goal

With a network of their own for each person's apps (T2143, D454), an app no longer finds devices at home by itself: its question goes out and the answer does not come back.

A small relay of ours brings it back for casting to a TV, speakers and printers. Programs that look for each other in ways of their own, LocalSend and some games among them, are added by name.

It lets through what the apps ask and what devices answer. It passes on nothing that this computer says itself. It has to be there before any app is offered to people.

## Done when

- [ ] On an image, a sandboxed app finds a made-up TV, speaker and printer on the home network
- [ ] What the relay does not pass on is checked, with a check that is seen to fail
- [ ] Read by both outside reviewers

## Log

- 2026-12-28T14:38Z What an app finds at home, measured for T2143 with a made-up home network on a build machine. The ways that these programs use were tried, not the programs themselves.
  - Casting to a TV, and finding speakers: works today. With a network of their own for the apps it does not, until this relay is there.
  - Finding a printer or a scanner from inside an app: the same.
  - Sending files to a phone nearby with LocalSend: the same.
  - A game on the home network that shows up in the list by itself, Steam finding another computer, Syncthing finding its other devices: the same.
  - What goes on working: a device whose address the person types in.
  - So the relay has three things to carry: the app's question out, the device's answer back, and what devices announce by themselves in.
  - A phone that joins a game hosted in an app works today too, and will not until the person allows it. That is T2334, not this relay.
- 2026-12-28T14:39Z started
