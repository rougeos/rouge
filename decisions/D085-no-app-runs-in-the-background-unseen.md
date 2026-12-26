---
id: D85
title: No app runs in the background without the user being shown
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D173, D225]
specs:
  - specs/15-desktop-guarantees.md
---

# D85: No app runs in the background without the user being shown

An app that is running with no window on screen always has an indicator the user can see, and nothing starts at login without being visible to the user. A user is never surprised by what is running.

**Status:** decided on 2026-12-17 by the owner, as a guiding principle of the desktop's user experience. What the indicator is and what counts as running in the background are open (Q200). Refined the same day (below): it is a principle of the operating system, held by the OS coordinator.

## Context

The owner gave this as one of the guiding principles of the desktop, the same day as the guarantee that the way back to the desktop always works (D84). On other desktops an app can keep running after its last window closes, or add itself to what starts at login, and the user finds out only by looking in a system monitor or a settings page.

## Options considered

- **Leave it to apps,** with a settings page that lists login items. What other desktops do.
- **The desktop always shows it** (chosen): an indicator for anything running without a window, held by the desktop and not by the app's goodwill.

## Why this option

The owner, 2026-12-17: "Apps cannot run fully in the background without some indicator to the user. That will most likely be a status bar icon at the very least. A user can never be surprised of 'oh there were 10 apps starting at login and running in the background'."

## Costs and consequences accepted

- The desktop, not the app, decides that the indicator is shown: an app cannot opt out of it.
- The system has to know which processes belong to which app, including helpers an app starts. Apps run in containers (the app model, `specs/03-app-model.md`), which is what makes that knowable.
- Something that starts at login is as visible as something left running: the principle covers both.

## Refinement, 2026-12-17: a principle of the operating system, with the OS coordinator

The coordinator of the desktop recorded this among the desktop's guarantees, with a task in the app framework's area. The owner, the same day, first of [D88](D088-in-use-messages-name-the-responsible-app.md) ("I meant this more as an OS principle than a kit principle") and then of the guiding principles together: "Actually yeah, all of these are meant more for the OS coordinator."

So the principle, its open question and its design belong to the OS coordinator (task T114), who decides where it sits in the OS specs. The desktop's coordinator keeps what is built in the compositor, the shell and the app framework (task T108), following that design.

## Refinement, 2026-12-17: our own system apps are exempt

The desktop's coordinator had noted that the Files app's folder cache ([D91](D091-opening-a-folder-is-instant.md)) needs something running with no window open, and that this rule would bear on it. The owner: "The "nothing runs unseen" rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE."

So the rule is about apps the user installed or that came from others, which could surprise them; the system's own apps are part of the desktop and may run without a window and without an indicator. Which programs count as "our own system apps" (the first-party apps shipped in the image, or a narrower list) is for the OS coordinator's design to state.

## Open

Q200: what counts as running in the background (an app with no window, a helper, an agent, a development environment), what the indicator is ("most likely ... a status bar icon at the very least") and where it sits, and what the user can do from it.

## Links

- [specs/15-desktop-guarantees.md](../specs/15-desktop-guarantees.md): the desktop's guarantees to the user.
- [D80](D080-a-global-menu-bar-and-a-dock.md): the menu bar, where a status icon would sit.
- Task T108.
