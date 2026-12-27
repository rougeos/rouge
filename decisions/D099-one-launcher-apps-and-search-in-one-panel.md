---
id: D99
title: "One launcher: the app grid and the quick search in a single panel"
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D174]
specs:
  - specs/00-vision.md
---

# D99: One launcher: the app grid and the quick search in a single panel

The desktop has one launcher, not two: a panel that shows the installed apps as a grid and has the quick launcher's large search field at its top. The field has the keyboard as soon as the panel opens; typing replaces the grid with search results in the same panel. The owner took this form "as a starting point": it is the direction, and its details are expected to change.

**Status:** decided on 2026-12-18 by the owner, on a prototype in the canvas (task T219). Not built as a piece of the shell yet. It settles the form that D174 left open (part (a) of Q168).

## Context

D174 decided that the desktop has a quick launcher with very fast search, and left its form open between a panel over the screen, as Spotlight, and an overview, as GNOME. Separately the owner asked for an app launcher of the app-grid kind. Both were explored on 2026-12-18 as candidates over the desktop prototype in the canvas: four app grids (a full-screen grid, a panel over the dock, an overview with search and grid on one surface, a categorized list; task T204) and three quick launchers (a panel in the middle of the screen with a preview, a menu from the menu bar's end, a bar under the middle of the menu bar; task T143).

## Options considered

- **Two things:** an app grid and a separate quick launcher, each chosen from its candidates.
- **The overview kind:** search and the app grid as one full-screen surface, as GNOME.
- **One panel** (chosen): the app grid's panel over the dock, with the quick launcher's search in place of the panel's small text field.

## Why this option

The third form was the owner's own proposal after seeing the two sets of candidates: "Let's maybe try a combined app launcher + quick launcher. A little bit like the windows start menu. Essentially, Option B of the app grid launcher, always centered above the dock (or in the middle of the screen of opened from a keyboard shortcut, or if the dock in auto-hiding). But with the big search of the quick launcher instead of a small textbox. When opened, the search is selected so the user can just start typing." It was built as a further candidate, and the owner's verdict on it was: "Combined launcher looks good as a starting point." No other reason was given.

## What is decided, and what is not

Decided, from the owner's description and the prototype they accepted:

- One panel. With nothing typed it shows the apps as a grid in pages; with text it shows the search's results (apps first, then files, with calculations and conversions as rows), in place of the grid.
- The search field is the large one and has the keyboard when the panel opens.
- Its place: centered above the dock when opened from the dock; in the middle of the screen when opened by a key, or when the dock hides itself.
- The search keeps D174's and D175's rules: speed first, and the list on screen when a key is pressed is the list the key acts on.

Not decided (the prototype's present behavior is given in brackets, as a default and not as a decision):

- Whether an app is selected when the panel opens [nothing is, so Return on an empty field opens nothing].
- Whether recent or pinned apps lead when nothing is typed [no].
- Which key opens it.
- The panel's size on other screens [560 by 488 points, the same with the grid and with results, so that it does not change size while typing].
- Folders made by the user and arranging apps by hand [neither; the system's apps first, then alphabetical, with one group made by the system].

## Costs and consequences accepted

- A panel is smaller than a full-screen grid: with many apps it leans on pages and on typing (20 apps a page in the prototype).
- There is no separate, lighter quick launcher: the one key opens the panel with the grid behind the field.
- The earlier candidates stay in the canvas for reference until the launcher is built; they are not the direction.

## Links

- `kit/design/app-grid.md`, "The combined launcher", and `kit/design/launcher.md`: the research, the candidates and the combined form's details.
- [specs/00-vision.md](../specs/00-vision.md): the launcher among the desktop's needs.
- [D174](D174-quick-launcher-with-fast-search.md), which this refines, and [D175](D175-file-search-names-first.md).
- Tasks T219 (the combined candidate), T204 (the app grids), T143 (the quick launcher).
