---
id: D432
title: An app is linked to a dev environment only by the person, and each environment runs a server for our own terminal
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D435, D457]
refines: [D420, D409, D152]
specs:
  - specs/37-containers.md
---

# D432: Linking is the person's act, and a terminal that knows every environment

No app is linked to a dev environment by itself. The person is offered the link where it makes sense: when such an app is installed, or when it first tries to run a command outside its sandbox. Each environment runs a server by default, and our own terminal app shows all of an account's environments without any setup. Dev mode is turned on for one account at a time.

**Status:** decided on 2026-12-27 by the owner, answering task T826 point by point. Not built. Whether the server can speak the Rex protocol is open.

## Context

D420 settled that dev environments appear with dev mode, and that a linked app's host commands run inside the environment. Three points were left before building: what a linked app's own icon opens, what to do about Rex, and whether dev mode belongs to an account or to the computer.

Rex is a terminal made of a server that keeps sessions and of apps that connect to it. D420 meant each environment to offer a server that speaks its protocol. The coordinator had answered that Rex's own server may not be shipped by us, and had advised a terminal of our own that keeps nothing running once its window is closed.

## The owner's answer

On linking:

> We could maybe categorized such apps in the store so that we offer an env linking dialog on install? I'm not sure I want to automatically link, that wouldn't help users understand what's happening. We could also display a dialog the first time an app tries to run a host command without being linked.

On Rex:

> Isn't the protocol itself open? We don't need to use any of their actual code, I was wondering if the protocol itself would be open so that by default we could have a server running in each env, and our own terminal app, only installed when dev mode is enabled, would automatically have all the environments populated (+ option to add remote environments). That would also make it possible for the official Rex app on other platforms to connect to our environments if the user also has the tailscale container installed (we have another track for VPN support).

On whether dev mode is for one account or for the whole computer:

> For one account.

## The options

1. For the link: made by itself, or offered to the person (chosen), at install, at the first host command, or both.
2. For the terminal: a window that opens shells and keeps nothing (the recommendation), or a server in each environment that our terminal connects to (chosen).
3. For dev mode: one account (chosen, as recommended), or the whole computer.

## Why

For the link, the owner's reason: linking by itself would not help people understand what is happening. For the server: the terminal then has every environment in it from the start, can add remote ones, and other devices could connect too. No reason was given for the third.

## What follows, as the coordinator reads it

These are readings and not the owner's words.

- **What the app's own icon opens** was not answered as such. Since every link is now the person's own act, the icon opens the app in the environment the person linked first. It is shown again with the pictures.
- **The dialog at the first host command** needs the request to reach our service while there is no link. The service then refuses the command, or holds it until the person has answered; it never runs it outside an environment.
- **Which apps are offered a link at install** is read from what the app says about itself: it is filed under Development, or it asks to run host commands.
- **The terminal app comes with dev mode**, and is not on an account that has not turned it on.

## Open: does the server speak Rex's protocol?

Read on Rex's public pages on 2026-12-26 and 2026-12-27; this is not a lawyer's reading.

- What its makers publish as open are conventions between a program and the terminal it runs in. The [control interface](https://www.superlogical.com/rex/docs/automate/server-api.md) of the server is documented too.
- For the connection between an app and a server, no description was found of the first exchange or of the live stream of a terminal's screen. A server of ours that the official apps accept cannot be written from what is published.
- Its [terms](https://superlogical.com/terms) do not allow using the software or its makers' confidential information to develop something that competes with it.

So the server and the terminal are first built with a small protocol of our own, kept apart from the rest so that a second one can be added. A person can install Rex's own server in an environment, as on any Linux. Speaking its protocol ourselves waits for its makers' word, and asking them is the owner's to do (Q150).

## What it costs

- A server that keeps sessions is one more program of ours to write and to keep safe, where the recommendation had none.
- Until its makers answer, the official Rex apps reach an environment only where the person has installed Rex's server in it.

## Links

- [specs/37-containers.md](../specs/37-containers.md)
- [D420](D420-dev-mode-and-host-commands.md), dev mode and host commands; [D409](D409-apps-and-dev-environments.md), how an app is linked; [D152](D152-built-in-multiplexing-terminal.md) and [D502](D502-terminal-and-development-images.md), the terminal; [D412](D412-vpn-apps-in-the-sandbox.md) is the other track the answer names, for VPNs.
