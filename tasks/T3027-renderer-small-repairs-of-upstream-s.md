---
id: T3027
title: Renderer: small repairs of upstream's, taken before the move
status: in-progress
owner: t3027-picks
area: kit
created: 2027-01-01
updated: 2027-01-01T10:31Z
parent: T385
---

## Goal

A few small repairs that the renderer's upstream has made are taken onto the version we ship, each alone, before the move to its newest version (T385). Between moves this is the rule (D215; the owner, 24 December).

Only those that touch code we run are taken. Nothing else of upstream's comes with them.

## Done when

- [ ] It is known which of them touch code that we run, each with the way it is reached
- [ ] Those are on our fork, each with its note in kit/patches/rune, and the pin names them
- [ ] Our whole kit and desktop runs are green with them on both processors

## Log

- 2027-01-01T10:25Z Upstream's small repairs are being judged: which of them we run. (t3027-picks)
- 2027-01-01T10:25Z started
- 2027-01-01T10:31Z The repairs to take are picked in a local clone. Now compiling our own crates with them and running our checks. (t3027-picks)
