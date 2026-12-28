---
id: D151
title: Global, macOS-style menus for apps, by supporting the proposed desktop protocol early
status: refined
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D276]
refines: [D63]
specs:
  - specs/00-vision.md
  - specs/02-desktop-environment.md
---

# D151: Global menus for apps, by supporting the proposed protocol early

Rouge supports the proposed cross-desktop protocol for global, macOS-style app menus early, before the proposal is final, so that our built-in apps can have a global menu. Whether the global menu is the default is not decided; the owner leans towards a macOS-like layout by default, possibly with a choice between that and a Windows- or GNOME-like layout.

**Status:** decided on 2026-12-15 by the owner: support the proposal early, and built-in apps use it. Not decided: the default layout, and whether the user chooses ([Q149](../specs/open-questions.md)). Nothing is built.

## The decision, in the owner's words

> "there's a xdg desktop proposal to support global macos-style menus for apps. I'd like us to support the proposal early on even if not ready so that our builtin apps can have the global menus. I haven't decided yet if that will be the default or not. We might let the user pick between a more mac layout or windows/gnome layout. But by default I think we'll go more in a macos direction."

So:

1. **Decided:** the desktop implements the proposed protocol early, "even if not ready".
2. **Decided:** our built-in apps publish their menus through it.
3. **Not decided:** whether a global menu bar is the default.
4. **A possibility:** the user picks between a macOS-like layout and a Windows- or GNOME-like one.
5. **A leaning, not a decision:** "by default I think we'll go more in a macos direction."

## Context

D63 makes the classic macOS interface guidelines the reference for how the system behaves, and a menu bar at the top of the screen that belongs to the focused app is central to them. On Linux, apps have no common way to hand their menus to the desktop: KDE has its own mechanism, GNOME dropped the app menu, and each toolkit differs.

## Options considered

None compared. The owner named the proposal as the way to do it.

## Why

The owner's stated purpose: "so that our builtin apps can have the global menus."

## What it costs, and what is not known

The orchestrator's observations.

- **Which proposal is not yet pinned down.** The owner described it; the record does not name a document because the orchestrator has not identified it with certainty. Several efforts exist (a D-Bus menu interface with a registrar, used by KDE; proposals in the Wayland and XDG protocol repositories to link a window to the menus an app exports). To identify and cite before design (Q149).
- **Early support of an unfinished proposal means following it as it changes.** What we implement may differ from what is finally agreed, and apps written against our early version may need changes. The built-in apps are ours, so we can move them; third parties should not be encouraged to depend on it until it settles.
- **Third-party apps will mostly not have global menus** at first. GTK, Qt and Electron apps each need their toolkit to speak the protocol. A desktop where our apps use the top bar and others keep in-window menus is inconsistent; the shell has to handle an app with no exported menu gracefully.
- **If the layout is a user's choice, every built-in app has to work both ways:** menus in a global bar, or inside the window. That is a requirement on the app framework ([specs/13-app-framework.md](../specs/13-app-framework.md)): an app declares its commands once and the framework presents them either way.
- **Agents benefit.** A menu exported as structured data is a list of an app's commands that an agent can read and invoke without looking at pixels, which fits the agent-first desktop.

## Refinement, 2026-12-28: DBusMenu, not the proposed standard

Our apps send their menus by DBusMenu, as Qt apps do; the proposed standard may be taken up once it is final ([D276](D276-apps-menus-go-one-common-way.md)).

## Relation to other decisions

- D63: the behaviour reference this follows from.
- The app framework (spec 13) and the design language's component list, where "Menu bar and app menu" is already marked for later.

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md).
- Open: [Q149](../specs/open-questions.md).
