---
id: T2333
title: Apps: finding a TV, a speaker or a printer at home, through a small relay
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T08:28Z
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
