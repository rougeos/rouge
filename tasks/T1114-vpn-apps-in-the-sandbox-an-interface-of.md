---
id: T1114
title: VPN apps in the sandbox: an interface of the system, as on iOS and Android
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-29T18:52Z
blocked: Waits for the four answers of D466 on the interface's draft; what it needed of the network is on main
---

## Goal

Tailscale and other VPNs work on Rouge as sandboxed apps, and nothing of theirs is installed outside the sandbox (D412).

The owner, 2026-12-23: "For the vision: VPNs like tailscale and others will need to work as flatpaks with some sort of special interface, like VPNs on iOS. Is there anything like that in the linux world? We need a solution since we don't want programs installed outside the sandbox outside of ours."

Linux has no such interface for sandboxed apps today. Android's is the nearest model: the app says which tunnel it wants, the system asks the person, makes it, and hands the app one file to read and write its packets.

It starts after the network software is chosen (T197, Q400) and the network service stands (T898), since the tunnel, its routes and its name servers are made there.

## Choice

VPN apps: four smaller choices, now that the main one is made.

You decided on 28 December: a VPN is an ordinary app, such as a Tailscale Flatpak. While it is on, your whole session goes through it, other apps included, and nobody else's. We are designing exactly that. An earlier limit is gone from the plan: that your VPN would also have answered name lookups for another person who is signed in.

One thing to know: Tailscale's own Linux program cannot be used unchanged, because it insists on changing the computer's network itself. Its open Android code can. We would write a small package from it and keep it up to date.

Four choices are left. None of them holds up the start.

a) Who may offer a VPN?
A VPN app can see where all your internet traffic goes. Example: a free VPN from a maker nobody knows.
Recommended: any app that says it is one. When it is first opened, the dialog has a line "Make a VPN: all your internet traffic can go through this app", which is off until you turn it on. The other way: only apps we have checked.

b) One VPN at a time, or several?
Example: Tailscale for your own computers and your company's VPN at the same time. An iPhone allows one.
Recommended: one for each person at first. Several can come later without starting over.

c) What happens when a VPN app crashes and does not come back?
Example: you are on a train and the app dies.
Recommended: your traffic waits 30 seconds, then you are online without the VPN and a notice says so. Whoever turned on the switch "No internet without this VPN" stays offline instead.

d) May other devices on your VPN reach this computer?
Example: opening a terminal here from your phone through Tailscale.
Recommended: not until you turn on a switch for that VPN, and then only your own programs, never another person's.

1. All four as recommended
2. I answer point by point

Lean: 1

## Answer

- 2026-12-28T10:45Z wrote: Tailscale doesn't necessarily route the whole traffic through their network, but yeah everything goes through them. A. Yes, any app that says its one. B. One at a time for now. C. We can try restart it, but yeah after that: notice. We'll have a VPN page in settings that will give an option to never fallback. Also that same settings page will let the user pick a VPN app, like on iOS. D. Yes.

## Done when

- [x] A short design accepted by the coordinator: how an app declares and asks, who makes the tunnel, routes and name servers, how the app's own traffic stays out of its tunnel, several signed-in people, always on, and blocking what is outside
- [x] The owner's answers to Q401's choices are recorded
- [ ] Tailscale tried on the test image through the interface, with no right beyond it, and measured for speed
- [ ] An app that did not get the person's yes gets no tunnel, and the person can end one from the menu bar

## Log

- 2026-12-27T17:36Z started
- 2026-12-27T17:36Z Started with the page: who makes the tunnel, how an app asks, its own traffic, what cannot be had, the cost, and the questions for the owner. Nothing is built before the owner's answer.
- 2026-12-27T17:57Z Tried on the build machine, between network namespaces, with an app that has no right at all:
  - It gets one file over a socket and carries the traffic of its own person only. Two people can each have a tunnel, also with the same addresses in it.
  - Its own traffic stays outside by a mark on its control group, with nothing for the app to do.
  - An unchanged WireGuard program (Cloudflare's, in Rust) ran in a sandbox through a shim of a few lines. The one in Go needs one line changed.
  - Speed: 4.3 Gbit/s with the file handed over, 4.1 when root makes the tunnel as usual, 3.1 for the kernel's own.
- 2026-12-27T18:04Z The page and a draft of the interface are written and with the coordinator. Four questions for the owner are in the page; nothing is built.
  - Correction to the entry before: the WireGuard program in Go stops because it sets the packet size itself. An app made of its library works; a changed copy of the program was not tried.
  - Correction on speed: the difference between the file handed over and the usual way is smaller than the spread of the runs.
  - Also tried: blocking everything outside the tunnel needs a filter by person, not only routes.
  - Also tried: coming in from the tunnel can be closed, or opened to one person's programs only.
- 2026-12-27T18:05Z asked: VPN apps such as Tailscale will run in the sandbox like every other app (your decision of 23 December). The design is written and tried in small; nothing is built. Four things are yours to decide. How it works: the app says which tunnel it wants (addresses, routes, name servers). A small service of ours makes the tunnel and hands the app one file, through which it reads and writes the traffic. The app gets no right over the network itself, and the tunnel carries only the traffic of the person who started it. Android does it this way. Speed in the trial was the same as a VPN run with full rights. What you should know first: Tailscale's own Linux program cannot be used unchanged, because it insists on changing the computer's network itself. Its open Android code can. We would write a small package from it and keep it up to date. a) Who may offer a VPN? A VPN app can see where all your internet traffic goes. Example: a free VPN from a maker nobody knows. Recommended: any app that says it is one. The dialog at its first start has a line "Make a VPN: all your internet traffic can go through this app", which is off until you turn it on. The other way: only apps we have checked. b) One VPN at a time, or several? Example: Tailscale for your own computers and your company's VPN at the same time. Phones allow one. Recommended: one for each person at first. The interface leaves room for several later. Two people signed in at once can each have their own from the start. c) What happens when a VPN app crashes and does not come back? Example: you are on a train and the app dies. Recommended: your traffic waits 30 seconds, then you are online without the VPN and a notice says so. Whoever turned on the switch "No internet without this VPN" stays offline instead. d) May other devices on your VPN reach this computer? Example: opening a terminal here from your phone through Tailscale. Recommended: not until you turn on a switch for that VPN, and then only your own programs, never another person's. One limit of the first version: the computer has one place that looks up internet names. If your VPN answers all names, it also answers them for another person who is signed in. Settings would say so. (1: All four as recommended; 2: I answer point by point)
- 2026-12-27T18:05Z checked: A short design accepted by the coordinator: how an app declares and asks, who makes the tunnel, routes and name servers, how the app's own traffic stays out of its tunnel, several signed-in people, always on, and blocking what is outside
- 2026-12-27T18:05Z The design is read and accepted by the coordinator. The four choices of Q401 are with the owner; point (f), a proposal to Flatpak, waits until Tailscale runs here.
- 2026-12-28T08:28Z reworded: VPN apps: four smaller choices, now that the main one is made. You decided on 28 December: a VPN is an ordinary app, such as a Tailscale Flatpak. While it is on, your whole session goes through it, other apps included, and nobody else's. We are designing exactly that. An earlier limit is gone from the plan: that your VPN would also have answered name lookups for another person who is signed in. One thing to know: Tailscale's own Linux program cannot be used unchanged, because it insists on changing the computer's network itself. Its open Android code can. We would write a small package from it and keep it up to date. Four choices are left. None of them holds up the start. a) Who may offer a VPN? A VPN app can see where all your internet traffic goes. Example: a free VPN from a maker nobody knows. Recommended: any app that says it is one. When it is first opened, the dialog has a line "Make a VPN: all your internet traffic can go through this app", which is off until you turn it on. The other way: only apps we have checked. b) One VPN at a time, or several? Example: Tailscale for your own computers and your company's VPN at the same time. An iPhone allows one. Recommended: one for each person at first. Several can come later without starting over. c) What happens when a VPN app crashes and does not come back? Example: you are on a train and the app dies. Recommended: your traffic waits 30 seconds, then you are online without the VPN and a notice says so. Whoever turned on the switch "No internet without this VPN" stays offline instead. d) May other devices on your VPN reach this computer? Example: opening a terminal here from your phone through Tailscale. Recommended: not until you turn on a switch for that VPN, and then only your own programs, never another person's. (1: All four as recommended; 2: I answer point by point)
- 2026-12-28T08:28Z The owner decided on 2026-12-28 what a VPN carries: the whole session of its person, other apps included, and nobody else's (D455). The question is worded again with the four choices that are left. Name lookups are kept apart by person as well; how is designed first, with the network of each person's apps (T2143).
- 2026-12-28T08:42Z The design of names by person changes one point of this page: a tunnel's name servers never go to the computer's resolver. A small forwarder for each person asks them instead. The service that makes the tunnels is built after T2143's network.
- 2026-12-28T10:04Z priority: high
- 2026-12-28T10:45Z answered: Tailscale doesn't necessarily route the whole traffic through their network, but yeah everything goes through them. A. Yes, any app that says its one. B. One at a time for now. C. We can try restart it, but yeah after that: notice. We'll have a VPN page in settings that will give an option to never fallback. Also that same settings page will let the user pick a VPN app, like on iOS. D. Yes.
- 2026-12-28T11:04Z priority: cleared
- 2026-12-28T11:11Z The owner answered the four points on 2026-12-28 (D466): any app may offer a VPN, one at a time, after a crash a notice, or never without it by a choice in Settings, and a page in Settings to pick the app. The draft interface still needs: a call to pick the VPN app, the switch for "No internet without this VPN", devices in the VPN closed at first, and name lookups per person (D455).
- 2026-12-28T11:11Z checked: The owner's answers to Q401's choices are recorded
- 2026-12-28T12:51Z The service waits for each person's apps having a network of their own (T2143), whose repairs are written and not yet tried on an image. The interface's draft still needs the four answers of D466.
- 2026-12-28T14:31Z blocked: Waits for each person's apps having a network of their own (T2143). Before that, only the interface's draft can go on: it still needs the four answers of D466.
- 2026-12-29T18:21Z blocked: The network per person (T2143) is on main. Waits for the four answers of D466 on the interface's draft
- 2026-12-29T18:52Z blocked: Waits for the four answers of D466 on the interface's draft; what it needed of the network is on main
