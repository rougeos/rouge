---
id: T2722
title: Dev environments: the installed Terminal reaches its sessions
status: in-progress
owner: t-terminal-socket
area: os
created: 2026-12-30
updated: 2026-12-30T04:23Z
parent: T2354
---

## Goal

Our Terminal is a sandboxed app like the others. The service that keeps terminal sessions answers only programs outside a sandbox today, so an installed Terminal could not reach it.

It gets that one socket, by the same proof of the caller that Software has. It is on the way to working on an M1 laptop with this system.

## Done when

- [ ] Terminal, installed as a sandboxed app signed by our source, lists environments, opens a session, attaches, resizes and detaches
- [ ] Any other sandboxed app, and one that only has Terminal's name, does not get the socket
- [ ] Apps have the interface and a stand-in to try against

## Log

- 2026-12-30T04:21Z started
- 2026-12-30T04:23Z Began. Reading how Software is let in; the Terminal gets the sessions socket the same way.
