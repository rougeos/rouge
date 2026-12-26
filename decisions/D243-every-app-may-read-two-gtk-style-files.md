---
id: D243
title: Every sandboxed app may read the account's two GTK style files, and only read them
status: decided
date: 2026-12-24
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D184, D235]
specs:
  - specs/03-app-model.md
  - desktop/docs/proposals/gtk-three-quarters.md
---

# D243: Every sandboxed app may read the account's two GTK style files

Every sandboxed app may read two small files of the account's settings, `gtk-4.0/gtk.css` and `gtk-3.0/gtk.css`, and cannot change them. The desktop writes a font size into them for GTK apps, and later our colors.

With it, the owner confirmed the look of D235 after seeing it: GTK 4 and GTK 3 apps are both shown at three quarters of their size.

**Status:** decided on 2026-12-24 by the owner, on task T761. The permission is on `main` (T1188). The scale itself is built and switched off until it has been seen once in an image.

## Context

D235 shows GTK apps at three quarters of their size, so that their controls come close to ours, and raises their font by the same measure so that text keeps the system's size. The font has to reach those apps some way.

Under D184 an app starts with no permission, and the owner rules on each one that every app gets.

GTK reads a style sheet of the person's, one file for each of its versions. An app in a sandbox does not see it.

## What was considered

1. **Every app may read the two files.** Chosen.
2. The font through the setting that the system's portal gives to every app, which needs no permission. Tried: the tabs of Firefox and Chromium become too large, since those browsers read the setting too and are not scaled.
3. Read access to the two folders and not to the two files, as another desktop does. Left out before the question was put: `gtk-3.0` also holds `bookmarks`, the places a person saved in the file dialog.
4. For the look: GTK 4 apps at three quarters, and GTK 3 apps left sharp and about a third too large.

## Decision and reasons

The owner chose "Yes to both, GTK 3 included": the look and the files. No reason was given beyond the choice.

This part is what the coordinator put to the owner, with pictures of each kind of app before and after:

- The files say nothing about the person. They hold a font size, and later our colors.
- An app cannot write to them.

## What it costs

- An app can learn those settings from the files, and that it runs on this system.
- What a person writes into one of these files by hand, every app can read as well.
- GTK 3 draws at whole scales only, so its apps get softer, more visibly on an ordinary display.
- The text of Firefox's own menus becomes too large, until Firefox is given a setting of its own. The owner was told so with the question.
- A third file is not covered. A style sheet that one of the two names with `@import` does not reach a sandboxed app.

## Open

- The colors of D223, which will use the same two files and are off at first.
- What an office or a drawing app built on GTK looks like with its page scaled too. None has been tried.

## Links

- Tasks T761 (the scale and the font), T1188 (the permission in the base), T482 (the colors).
- [How the text is raised, and what is written](../desktop/portal/docs/gtk-style.md), [the study with its measurements](../desktop/docs/proposals/gtk-three-quarters.md), [the base's permission list](../os/docs/flatpak-ceiling.md).
- [D184](D184-app-permissions-start-from-block-everything.md), [D223](D223-other-toolkits-apps-take-our-settings-and-colors.md), [D235](D235-gtk-apps-at-three-quarters.md).
