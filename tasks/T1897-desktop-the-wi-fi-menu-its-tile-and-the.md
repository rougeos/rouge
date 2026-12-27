---
id: T1897
title: Desktop: the Wi-Fi menu, its tile and the data for Settings, over the base's network service
status: in-progress
owner: t1897-network
area: kit
created: 2026-12-27
updated: 2026-12-27T02:53Z
parent: T193
---

## Goal

A person sees which network they are on, joins another one and turns Wi-Fi off, from the menu bar, the Control Center and Settings.

The owner decided the ground for it on 2026-12-27 (T197): NetworkManager for now, hidden behind a service of our own, "to unblock", and a second track for a manager of our own later.

- So nothing of ours names NetworkManager. The desktop, Settings and the first setup speak only to the base's service (T898), and nothing above it changes when the managing part is replaced.
- The menu, the tile and the icon with its bars are drawn already (T193, T430, T203; `kit/design/status-items.md`). They show made-up networks today.

It begins when the base's interface is written down.

## Done when

- [ ] The names and the ends are agreed with the base's and the apps' coordinators before either side builds
- [ ] A family in the system package tells whether Wi-Fi is on, the network joined, the networks seen while a menu asks for them, and each end of a request; a made-up service stands in for tests
- [ ] The menu bar's Wi-Fi item and the Control Center's tile are real, with every state of the drawings, and are left out where the service is not there
- [ ] A network's password is typed into the field of T1825 and reaches no program's own code
- [ ] Settings and the first setup have what they need for their network pages, and the apps' coordinator says so
- [ ] Seen on both real machines: join, a wrong password, out of reach, off and on, a network that needs a sign-in page

## Log

- 2026-12-27T01:43Z What the pages need, from the apps' coordinator, sent to the base's as well:
  - Joined and on the internet are two facts, and so are a missing device and a missing service. Refused, unavailable and unknown stay apart.
  - Settings: saved networks also when they are out of range, each with an identifier that does not change and its own "join by itself"; a change by another window is seen; a join under way is kept apart from the connection there is.
  - Setup: joining or going on offline is offered in every case, the state is read again after a restart, and the connection stays for the first account.
- 2026-12-27T02:29Z assigned: t1897-network
- 2026-12-27T02:30Z started
- 2026-12-27T02:30Z Read the interface and the package. Branch kit/t1897-network from main. Plan of piece 1 sent to kit-coordinator; waiting for a yes before code.
- 2026-12-27T02:53Z Piece 1 written and pushed (f2a9b0bcf): network data in @rouge-kit/system, stand-in, 21 tests; 100 clean rounds on the Mac; 25 of 26 faults seen red there (the stale-watch one needs Linux). Hosted job gh-52047102898 runs it on Linux.
