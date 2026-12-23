---
id: T677
title: Now playing: the real artwork of what is playing
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T07:26Z
---

## Goal

The owner, 2026-12-23, on the now-playing round (T555): "It's not acceptable to have no artwork support. We will need this, even if it requires forking low level linux stuff. Check with the os coordinator if needed." And: "When there's actually no artwork (even after we support it), let's keep the color gradients we had before, generated from a hash of the song name or something."

The bar shows the picture of what is playing, whatever the player names: a file of its own, a web address, or a picture inside the message.

The bar itself never fetches or decodes anything. A small program finds and bounds the picture and hands it to the confined decoder that Quick Look and thumbnails use (T640).

## Done when

- [ ] A design accepted by the kit and OS coordinators, read by both outside readers
- [ ] The artwork of a sandboxed player and of a web address shown in the bar, the gradient when there is none; the turn from one song to the next judged by the owner in the canvas
- [ ] Checks: each kind of address, links and pipes, slow and endless answers, redirects to this machine, a header that lies about its size, no sandbox, no player's network
- [ ] Tried with a real player on the image; landed

## Log

- 2026-12-23T07:23Z The design is written: kit/docs/proposals/now-playing-artwork.md on kit/t677-artwork [skip ci], for the coordinators and then the outside readers. Settled in it since the plan:
  - One run of the program for one picture, started by a socket, so the service manager holds the time and the memory over the fetch and the decoder together.
  - A start limit for each player, and an address that gives nothing never removes a picture that is right.
  - https only and no local address in the first version, with the reason written as a known limit.
  - Also refused: an address on a network this machine is directly on, since a device at home can have a public IPv6 address.
  - Nothing is built.
- 2026-12-23T07:24Z OS coordinator: the design's unit is agreed, with one requirement: the process that talks to the web is separate and closes itself off from the person's files (Landlock) before it reads anything
  - I read on the lab PC which artwork addresses real players give
- 2026-12-23T07:26Z The design now holds the OS coordinator's requirements, and is ready for the outside readers.
  - The web part is a process of its own, closed in before it reads a byte from the network.
  - Found on the way: Landlock keeps a process off a socket named by its path only from its 9th version (the kernel's documentation), so alone it would leave the session's bus open to a hijacked web client. It also sets a system-call filter on itself, and the name is looked up outside it.
