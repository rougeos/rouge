---
id: T2161
title: Networks: the window for a network's sign-in page
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T18:28Z
parent: T751
---

## Goal

A hotel's or an airport's network often wants a page filled in before it lets anything through. The page opens in a window of the desktop's own, never in the person's browser.

The owner on T607: "Yes, like macOS".

The base notices such a network and says so in the network service's file (T751). The desktop's part is the window and the menu's words: "Connected" where the base does not know whether the internet is there, never "Online".

It waits for the web view in a program of its own (T2054) and for the Wi-Fi menu's round (T1897).

## Done when

- [ ] The window opens by itself once for each join, and is closed when the network no longer asks for a sign-in
- [ ] It shows the network's name and the page's address outside the page's reach, and does not look like a dialog of the system
- [ ] It keeps nothing, knows no saved sign-ins, and never goes full screen
- [ ] Its way out is only the base's own, seen with a network of the test's own
- [ ] The look is settled with the owner in a design round
