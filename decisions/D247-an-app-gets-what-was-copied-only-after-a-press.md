---
id: D247
title: An app gets what was copied only right after a press in it
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D435]
refines: [D184]
specs:
  - specs/02-desktop-environment.md
---

# D247: An app gets what was copied only right after a press in it

The desktop hands an app the contents of the clipboard only within five seconds of a key or a click in that app. The click that brings a window to the front counts as one. At any other time the app gets nothing.

**Status:** decided on 2026-12-26 by the owner, on task T781, after a first answer on 2026-12-23. On `main` since the same day. The owner looks at it again once it is on an image.

## Context

On Linux an app whose window is in front may read what was copied whenever it likes, pasted or not, and nobody is told. That holds for a password copied a moment ago as well. When this was explained, the owner asked: "Is that always how paste works? Is there no standard paste API in linux so that the app doesn't have to know what's in it before a paste is initiated?"

There is none. But the desktop sees both the person's presses and the app's request. So it can tie the one to the other by itself, and no app has to change.

Twenty-six apps of other makers were tried first, among them browsers, office programs, editors, terminals and remote desktops. Twenty-two of them ask for the contents only when the person pastes, nearly always within 0.05 seconds. Seventeen were run again under the rule, and every paste by the keys worked.

## What was considered

The first question was whether to do it at all. The owner chose yes, after measuring with real apps. The second was what counts as a press:

1. **Every press, with the click that brings a window to the front.** Chosen.
2. Of the clicks that bring a window to the front, only a right click.
3. Not the click that brings a window to the front.
4. Leave the clipboard as it is.

## Decision and reasons

The owner chose the first, as recommended, and added: "But also: let's do another round of review later on with the actual system implemented to make sure some apps don't suffer from it."

This is what the coordinator put to the owner with the question:

- Leaving that click out costs real pastes. An office program's Paste button, clicked while its window was behind, answered with an error; other apps showed Paste as not available.
- It would protect little, because a person nearly always presses again in that window within seconds.
- Five seconds, because an app on a very busy computer can take that long to ask after a real paste.

## What it costs

- An app that looks at the clipboard as it comes to the front gets it when a click brought it there. It gets nothing when the keyboard or the dock did.
- Typing in an app counts too, so an app can read what was copied while the person types in it.
- An app that watches the clipboard for something to act on, such as a program that offers to fetch a copied link, notices it only after a press in it.
- On a computer so busy that an app asks later than five seconds after the paste, that paste gives nothing. The next one works.

## What it does not cover

- What is dragged from one window to another.
- The tools in a dev environment (T1031), and a clipboard history of our own (T743).

## Links

- [D184](D184-app-permissions-start-from-block-everything.md): an app starts with no permission
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md)
