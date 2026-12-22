---
id: T511
title: Compositor: activation tokens, so that focus goes only where the person asked
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T13:46Z
---

## Goal

Our compositor gives the keyboard to every new window when it opens, and has no activation protocol. So any program can take the keyboard and the clipboard by opening a window, and a launch cannot bring a running app's window forward with the person's consent.

The app-lifetime design (T486, kit/docs/proposals/app-lifetime.md, section 5) needs the activation protocol: a token minted by the compositor for the client that has the person's input, used once, a few seconds old at most, void when the person gives input elsewhere.

What a window does when it opens without a valid token is the owner's (T486's question, point 4): built behind a switch until answered, today's rule staying the default.

A new thing a client can learn or cause through the compositor: both outside readers before it merges.

## Done when

- [ ] The compositor implements the activation protocol with the token rules (issued for a recent key or button press of the client that has the keyboard, single use, short life, void on later input elsewhere); the launcher's and the dock's launches carry a token
- [ ] A window that opens without a valid token: the owner's rule, behind a switch until answered; popups and dialogs of the focused client unchanged
- [ ] Checks in the compositor's parts for each token rule and for a token that must be refused; read by both outside readers; on main
