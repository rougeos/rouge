---
id: T3126
title: Settings: names of Wi-Fi networks are shown as in setup
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T21:59Z
parent: T3120
---

## Goal

Setup shows a network without a readable name as “Unnamed network” and shortens a very long one. Wi-Fi in Settings does neither: its row can be empty or very wide.

Found by the reading of the apps (T3120). Settings is to take the same function for names that come from outside, in all four places of its Wi-Fi page: the connected network, the one being joined, the list and the question for the password.

It touches the same file as T2757 and is done together with it.

## Done when

- [ ] Settings and setup show the same name for the same network, tested with an empty, a very long and an ordinary name
- [ ] Seen on an installed image
