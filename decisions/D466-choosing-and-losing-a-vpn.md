---
id: D466
title: Any app may offer a VPN, one is on at a time, and Settings has a page for it
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D412, D455]
specs:
  - specs/03-app-model.md
  - specs/04-state-model.md
---

# D466: Choosing a VPN, and what happens when it fails

Any app that says it is a VPN may be one, once the person has allowed it. Each person has one on at a time. If the app crashes and does not come back, the computer goes online without it and says so, unless the person has chosen in Settings never to do that. Settings has a page where a person picks their VPN app, as on an iPhone.

**Status:** decided on 2026-12-28 by the owner, in the answer to task T1114. Designed, not built.

## Context

A VPN on this system is an ordinary sandboxed app ([D412](D412-vpn-apps-in-the-sandbox.md)). While it is on, it carries the whole session of the person who turned it on, and nobody else's ([D455](D455-a-vpn-carries-one-persons-whole-session.md)). Four details were left.

## The owner's answer

> Tailscale doesn't necessarily route the whole traffic through their network, but yeah everything goes through them. A. Yes, any app that says its one. B. One at a time for now. C. We can try restart it, but yeah after that: notice. We'll have a VPN page in settings that will give an option to never fallback. Also that same settings page will let the user pick a VPN app, like on iOS. D. Yes.

## The options

| | Chosen | The other way |
| --- | --- | --- |
| **A. Who may offer one** | Any app that declares it. The dialog at its first start has a line for it, which is off until the person turns it on | Only apps that we have checked. It stops a bad free VPN, and shuts out a company whose VPN we have not checked |
| **B. How many** | One for each person, for now | Several at once, such as Tailscale beside a company's. More work, and possible later without changing the apps |
| **C. The app crashes** | It is started again. After that the computer is online without the VPN, and a notice says so | Offline until the person acts. This is now a choice in Settings |
| **D. Devices in the VPN that want to reach this computer** | Closed until the person turns on a switch for that VPN. Then they reach that person's own programs, never another person's | Open from the start |

All four are what was recommended. New from the owner is the page in Settings: a person picks the VPN app there, and the choice to stay offline sits beside it.

## Why

The owner gave no reasons beyond naming iOS as the model.

## Details that are the coordinator's

- D was answered with "Yes" alone. It is read as yes to the recommendation, closed until switched on. It is the careful reading, and turning it around later breaks nothing.
- While the app is being started again, for up to 30 seconds, the traffic waits and does not leave outside the VPN.
- The app says which addresses it carries. That can be everything, or, as Tailscale often does, only the person's own network. The rest then leaves in the usual way.
- When another VPN app connects, it becomes the one that is picked, and a notice names both. If the first is set to stay on, the second is refused.

## What it costs

- An app that nobody has checked can see where a person's traffic goes, once they allow it. The line in the dialog has to say that in plain words.
- Whoever leaves the setting as it is may be online without their VPN after a crash, with a notice as the only sign.

## Links

- [specs/03-app-model.md](../specs/03-app-model.md), [specs/04-state-model.md](../specs/04-state-model.md)
- Tasks T1114 (the interface and its service), T2143 (the network of each person's apps, which comes first), T498 (Settings)
