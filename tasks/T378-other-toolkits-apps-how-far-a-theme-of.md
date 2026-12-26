---
id: T378
title: Other toolkits' apps: how far a theme of ours can bring GTK and Qt toward our look
status: done
owner: toolkit look agent
area: kit
created: 2026-12-22
updated: 2026-12-23T14:50Z
preview: page The pictures
---

## Goal

The owner, 2026-12-21:

"Think to check: to what extend we can pass a custom theme to GTK apps so that they match our design a little more (font size, colors)."

A study, with pictures: how far the look of other toolkits' apps (GTK 4 with and without libadwaita, GTK 3, and Qt in short) can be brought toward ours from outside the app, on our desktop and inside Flatpak's sandbox.

What it must answer:

- what each toolkit takes from the system today: the font and its size, light or dark, the accent color, the cursor, the icon theme, the scale of text, and through which channel (the settings portal, files in the account, the environment)
- what a theme of ours can change beyond that (colors, radii, control sizes, the header bar), how much each toolkit allows, and what its developers say about it
- what breaks: apps that ship their own styles, updates of the toolkit, the sandbox
- what it costs to keep up

## Choice

How far should apps built on other toolkits be made to look like ours?

You asked (2026-12-21): "to what extend we can pass a custom theme to GTK apps so that they match our design a little more (font size, colors)."

What the study found, with pictures (Open Preview):

- Settings reach almost every app: our font and size, light or dark, the window buttons on the left in our order. They go through one channel (the settings portal), Flatpak apps included.
- Our colors reach libadwaita apps exactly, through a 45-line stylesheet made from our tokens. COSMIC and KDE ship the same thing. libadwaita's developers call it unsupported.
- Without that stylesheet, libadwaita rounds our accent to one of its own nine: its yellow in light, its orange in dark.
- Our shapes (corner radii, control heights, our three lights) cannot be kept: each release of three projects can break them.
- Qt apps take our font and colors from one file that Qt reads itself.

Not tried: apps inside a Flatpak sandbox (argued from Flatpak's source), Electron, Firefox.

The smaller questions follow the agent's leans unless you say otherwise in your answer:

- no third-party theme for GTK 3 and plain GTK 4 apps for now (it is LGPL)
- GTK's window buttons keep the toolkit's look
- Qt through that one file

The document: desktop/docs/proposals/other-toolkits-look.md

1. Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first
2. Settings, and our colors on by default
3. Settings only
4. Full themes, shapes included

Lean: 1

## Answer

- 2026-12-22T13:16Z option 1: Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first; Color is fine to propagate. The most important thing is not the exact look of controls, it's the scale. I want to make sure buttons and other components looks roughly the same size. Gnome by default looks gigantic compared to macOS.

## Done when

- [x] A written study in desktop/docs/proposals/, every claim marked with its source, with the options and a recommendation
- [x] Pictures of the same few real apps before and after, under our compositor, at scale 1 and 2, light and dark, from a build machine
- [x] The questions that are the owner's, each with options
- [x] What the base system would have to ship or set, said to its coordinator

## Log

- 2026-12-22T01:02Z Started: reading the design tokens, the portal specs and the remote machine docs; branch kit/t378-toolkit-look.
- 2026-12-22T01:04Z Base system's answer (os coordinator, read on main's image): no portal backend at all (nothing serves the Settings portal); GTK 3 and gsettings schemas in the image, no GTK 4, libadwaita, Qt or dconf (gsettings is in-memory only); no settings.ini, no toolkit variables, no kdeglobals; icons hicolor only; Inter not installed; one Flatpak global override (our file policy) under the D190 ceiling.
- 2026-12-22T01:13Z Read the sources: GTK 4 (main) takes its Wayland settings from the Settings portal only since 4.21/4.22 (no GSettings fallback; with a portal, its built-in defaults beat settings.ini); GTK 3 reads the portal only in a sandbox, else GSettings; libadwaita reads the portal first, maps any accent to the nearest of its nine (ours -> yellow #c88800).
  - Started the remote run 20261222-011257-0876: Fedora container, our compositor headless, a Settings backend of ours (Python) behind the portal frontend, apps: adwaita-1-demo, gnome-calculator, gtk4-widget-factory, gtk3-widget-factory, a PyQt6 and a PyQt5 window.
- 2026-12-22T01:28Z Pictures under way (run 20261222-012737-52ed): our compositor built in the container (20 s) and runs headless; no root there, so the packages (GTK 4.22, libadwaita 1.9, GTK 3.24, Qt 6.11, Qt 5.15, xdg-desktop-portal 1.22) are unpacked into a folder, not installed; a Settings backend of ours (about 80 lines of Python) behind the real portal frontend now answers.
  - Measured inside the libraries: GTK 4's own theme uses no CSS variable and almost no named color in its rules (so named colors cannot recolor plain GTK 4 apps); libadwaita's uses variables 749 times; adw-gtk3 reads libadwaita's named colors.
  - Flatpak cannot run in this container (bubblewrap refused: no user namespaces); the sandboxed case will be argued from Flatpak's source.
- 2026-12-22T01:38Z Pictures taken and read (74, scale 1 and 2, light and dark), on our own compositor, headless.
  - Settings through a portal of ours: Inter, the button order (close, minimize, zoom on the left) and dark reach libadwaita, GTK 4 and Qt 6 (Qt: dark only).
  - Accent: libadwaita rounds our light accent to its yellow #c88800 and our dark one (#d08700, hue 71) to its ORANGE #ed5b00.
  - A 60-line gtk.css of our tokens gives libadwaita exactly our colors (sampled: #ececec, #ffffff, #f0b100; dark #262626, #121212, #d08700); with the adw-gtk3 theme it reaches plain GTK 4 and GTK 3 too.
  - Qt: the built-in kde platform theme with a kdeglobals of our tokens gives Qt 6 and Qt 5 our font and colors; the portal platform theme gives Qt 6 dark only.
  - Precedence: with a portal on the bus GTK 4 ignores settings.ini; without one it reads it. GTK 3 on Wayland takes font and button layout from gsettings (schema defaults) over settings.ini, and has no dark without a theme named -dark.
- 2026-12-22T01:41Z Document finished and pushed: desktop/docs/proposals/other-toolkits-look.md on kit/t378-toolkit-look (commit d8bc1d2b, signed, Markdown only, no run).
  - Recommendation (the agent's): settings everywhere through a portal backend of ours, the light accent sent in both schemes, kdeglobals for Qt; our colors in libadwaita apps through a generated gtk.css behind a switch, off at first; no full themes.
  - Six questions for the owner are in its last section, each with a lean.
  - The base system's coordinator has been told what the image would need. Pictures stay outside the repository.
  - Ready for the kit coordinator's review.
- 2026-12-22T01:43Z preview: page The pictures
- 2026-12-22T01:43Z The study is on main (661626f1): desktop/docs/proposals/other-toolkits-look.md. The coordinator read it and looked at sixteen of its pictures; they are on a private page, opened from this task's Open Preview.
- 2026-12-22T01:43Z asked: How far should apps built on other toolkits be made to look like ours? You asked (2026-12-21): "to what extend we can pass a custom theme to GTK apps so that they match our design a little more (font size, colors)." What the study found, with pictures (Open Preview): - Settings reach almost every app: our font and size, light or dark, the window buttons on the left in our order. They go through one channel (the settings portal), Flatpak apps included. - Our colors reach libadwaita apps exactly, through a 45-line stylesheet made from our tokens. COSMIC and KDE ship the same thing. libadwaita's developers call it unsupported. - Without that stylesheet, libadwaita rounds our accent to one of its own nine: its yellow in light, its orange in dark. - Our shapes (corner radii, control heights, our three lights) cannot be kept: each release of three projects can break them. - Qt apps take our font and colors from one file that Qt reads itself. Not tried: apps inside a Flatpak sandbox (argued from Flatpak's source), Electron, Firefox. The smaller questions follow the agent's leans unless you say otherwise in your answer: - no third-party theme for GTK 3 and plain GTK 4 apps for now (it is LGPL) - GTK's window buttons keep the toolkit's look - Qt through that one file The document: desktop/docs/proposals/other-toolkits-look.md (1: Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first; 2: Settings, and our colors on by default; 3: Settings only; 4: Full themes, shapes included)
- 2026-12-22T13:16Z answered: option 1 (Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first); Color is fine to propagate. The most important thing is not the exact look of controls, it's the scale. I want to make sure buttons and other components looks roughly the same size. Gnome by default looks gigantic compared to macOS.
- 2026-12-22T13:17Z The owner answered, 2026-12-22T13:16Z: option 1, "Settings everywhere, plus our colors in libadwaita apps behind a switch, off at first", and added: "Color is fine to propagate. The most important thing is not the exact look of controls, it's the scale. I want to make sure buttons and other components looks roughly the same size. Gnome by default looks gigantic compared to macOS."
  - So the study's recommendation stands for look, and a new aim is set that the study did not chase: size. Its own finding was that control heights cannot be held by a stylesheet (libadwaita's buttons are 34 px high against our 24 pt, and its layouts assume them). The size question gets its own round (a new task), with every way of bringing sizes close measured, before anything is built.
- 2026-12-22T13:18Z checked: A written study in desktop/docs/proposals/, every claim marked with its source, with the options and a recommendation
- 2026-12-22T13:18Z checked: Pictures of the same few real apps before and after, under our compositor, at scale 1 and 2, light and dark, from a build machine
- 2026-12-22T13:18Z checked: The questions that are the owner's, each with options
- 2026-12-22T13:18Z Recorded as D223 on main, with the study's status line. The size study is T481 (the study's agent), the building is T482 (queued behind it). Item 4, what the base system would have to ship, is said to its coordinator now and becomes a task of area os with T482.
- 2026-12-22T14:58Z checked: What the base system would have to ship or set, said to its coordinator
- 2026-12-22T14:58Z done
- 2026-12-23T14:50Z Correction: 65 pictures (49 at scale 1, 16 at scale 2) and 73 logs, not 74 pictures. The pictures and the findings are unchanged.

## Result

The study is on main (desktop/docs/proposals/other-toolkits-look.md), with its pictures shown to the owner, and the owner's answer is recorded as D223: other toolkits' apps take our settings and colors.
What the base system would have to ship was said to its coordinator on 2026-12-22; it becomes a task of area os when the building starts (T482).
What follows is elsewhere: the size study (T481, landed, its question with the owner) and the building (T482, queued behind that answer).
