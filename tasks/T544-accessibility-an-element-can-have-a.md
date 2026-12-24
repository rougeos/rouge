---
id: T544
title: Accessibility: an element can have a description beside its name
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-22
updated: 2026-12-23T19:34Z
---

## Goal

Found while fixing the Reports section's checks (T447): what a developer writes has no way to give an element an accessible description, a longer text a screen reader offers after the name. The renderer has one; our interface does not pass it through.

So an element is either named by all of its texts (and the renderer stops a name taken from content at 400 bytes, on a character boundary), or given a short label, with the rest left to be found by reading on.

Wanted: a description beside the label in the interface, named for what it is and not for the renderer or a web attribute's spelling if ours differ, passed to both platforms' assistive interfaces; and a line in the component style's accessibility part on when a name is the title alone.

The library has no empty-state control today: the apps draw their own. Whether it should have one, with this split built in, is part of the question.

## Done when

- [x] A description in the interface (TSX and Rust), reaching the assistive tree on Linux and macOS, with a check on each
- [x] The docs say when to label with the title alone and when to describe; the 400-byte stop on a name taken from content is written down
- [x] A decision on an empty-state control in the library, with the apps coordinator

## Log

- 2026-12-23T17:28Z started: Reading first: how a name travels to the assistive interfaces today, what the renderer offers for a description, and which empty states the apps draw.
- 2026-12-23T17:31Z Built: e7bcfe746 on kit/t544-description, from main. Not proved yet; a hosted job is on the Linux half (gh-51395234365, about 15 minutes).
  - In TSX it is `aria-description`, next to `aria-label`, and the core's props have `description`. The web's spelling is kept here because the name beside it has it.
  - On Linux it is the object's description, on macOS its help. That is where the renderer puts it.
  - One check reads both from outside the app, as a screen reader does. The macOS half needs the workflow's macOS job, and says UNJUDGED if that machine does not let it read other apps.
  - The Tasks app's two empty states use it: named by the title, described by the sentence.
  - The style guide has a part on names and descriptions, with the 400-byte stop.
  - "In Rust": nothing of the Rust interface that takes such props exists yet, so there it is the core's field only.
  - The empty-state control: I asked the apps coordinator which apps draw one and what they share. In this repository 11 files draw their own today, most of them prototypes.
- 2026-12-23T17:43Z First Linux run (gh-51395234365, e7bcfe746): the description reaches the inspect interface and AT-SPI, and is read as it changes. Without the change those three checks fail. The Tasks app's 118 checks and assistive's 5 pass.
  - The check of the 400-byte stop failed, and it was my sentence that was wrong. The stop holds for a status, an alert, a heading, a tab, an option, a switch, an item, a row and a cell. A button, a link, a check box, a radio button and a plain menu item are named by all of their texts.
  - The docs and the check say that now (210ac2184; the check reads a status and a button, the other roles are from the renderer's source). A second Linux run is going (gh-51397243291, on b71c0e169). macOS has not run yet.
- 2026-12-23T17:43Z The empty-state control: agreed with the apps coordinator that the library should have one (agentcom, 2026-12-23). The owner had said yes to it already, with the controls of D201; it is in T282, which is queued.
  - What it is: for a whole pane, a title and one sentence, an optional icon and at most one action. It is named by its title and described by its sentence. One line inside a list or a table stays `emptyText`.
  - Why one control: Notes and App Store (on their branches) and Tasks each draw it, with different sizes and gaps.
  - Asked for by the apps coordinator: a busy state, or loading kept apart from it, since App Store has an animated loader in the same place; an action with its own name, reached with the keyboard; no text read twice; Notes' smallest width and long translations.
  - Its look is a design round with the owner before any app is changed. I propose it to the kit coordinator as a task of its own under T282. Nothing of it is built here.
- 2026-12-23T17:43Z checked: A decision on an empty-state control in the library, with the apps coordinator
- 2026-12-23T17:48Z Second Linux run (gh-51397243291, b71c0e169): the status is cut at 399 bytes, as the docs now say. The three description checks pass three times, assistive's 5 pass.
  - The button's half of the same check still failed. The check looked for the word "button", and Linux gives a button's role as the number 43. Mended in the check; a third run is going, on that only.
- 2026-12-23T17:54Z Linux is proved (gh-51398814339, 75c712675, arm64): the four checks of the part pass three times. A long status is named by 399 bytes of its text, a long button by all 601.
  - Ready for a joint tree. macOS and x86_64 have not run. The macOS check is a step of the workflow's macOS job, and says UNJUDGED if that machine does not let it read other apps.
- 2026-12-23T17:54Z checked: The docs say when to label with the title alone and when to describe; the 400-byte stop on a name taken from content is written down
- 2026-12-23T19:34Z checked: A description in the interface (TSX and Rust), reaching the assistive tree on Linux and macOS, with a check on each
- 2026-12-23T19:34Z done

## Result

On main in 328cbc054. The description is read from outside the app on Linux (AT-SPI) and on macOS (the system's accessibility interface); kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
