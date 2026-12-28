---
id: T2310
title: App icons: a Settings icon that stands out in the dock
status: done
owner: t224-icons
area: kit
created: 2026-12-28
updated: 2026-12-28T14:28Z
parent: T224
preview: canvas kit/t1907-folder-icons: Settings icon: all side by side; Settings icon: 1 A darker edge; Settings icon: 2 One step deeper; Settings icon: 3 Two steps deeper; Settings icon: 4 Blue-gray; Settings icon: 5 Slate blue
---

## Goal

The Settings icon stands out from the dock's material over every wallpaper, in light and dark, and stays the icon it is.

The owner, 2026-12-28, in T780's thread: "Settings icon is the only one that lacks contrast a little, get the coordinator to have the icons agent to give me more options."

The owner, 2026-12-28, on the first round, which had drawn other signs and colors: "I didn't ask for a radical new design. Keep what we have today, just tweak the background and give me options."

What the round shows:

- today's drawing, with not one line of the gear changed, on several backgrounds: a step deeper, two steps deeper, slight tints, a thin edge;
- each over the six wallpapers, light and dark, beside its neighbors in the dock, and at 16, 40, 48, 64 and 96;
- the contrast of the tile against the dock's material, for today's icon and for each option.

## Choice

Which background should the Settings icon have?

It is today's icon with today's gear. Only the color behind the gear changes, so that the icon no longer fades into a light dock.

Open Preview shows the five next to today's icon, in the dock over six wallpapers, light and dark.

I would take 3: still today's gray icon, and the first one that stands out in light. The gray you once found too dark went further than this. 2 is the careful choice.

1. 1: today's silver, with a thin darker edge
2. 2: the silver one step deeper
3. 3: the silver two steps deeper
4. 4: a blue-gray
5. 5: a slate blue
6. Not yet, see my note

Lean: 3

## Answer

- 2026-12-28T10:26Z option 3: 3: the silver two steps deeper

## Thread

- 2026-12-28T09:28Z owner: I didn't ask for a radical new design. Keep what we have today, just tweak the background and give me options.
- 2026-12-28T09:29Z agent, state: Working on it: today's gear as it is, and only its background changes.
- 2026-12-28T09:51Z agent, iteration 1: Today's icon again, with the same gear, on five backgrounds. The first page has them side by side with today's.
  - 1, today's silver with a thin darker edge: the smallest change
  - 2, the silver one step deeper
  - 3, the silver two steps deeper: my pick. Still today's icon, and it stands out in light. The first gray you found too dark went further
  - 4, a blue-gray, about as deep as 3
  - 5, a slate blue: the clearest of the five, and the furthest from today's
  - Your turn: which number? In between is fine too, such as "between 2 and 3".
- 2026-12-28T10:26Z owner: Let's go with two steps deeper for now.

## Done when

- [x] Today's icon and each option measured against the dock's material, over the six wallpapers, light and dark; the numbers are on the page
- [x] Four or five options that really differ, in the dock beside their neighbors and at 16, 40, 48, 64 and 96, in a canvas entry of their own
- [x] The owner picks one
- [ ] The chosen icon replaces today's in kit/design/app-icons, with its rule in app-icons.md, and is drawn by the dock

## Log

- 2026-12-28T06:24Z started
- 2026-12-28T06:25Z Measured first: each app icon's tile against the dock's material (as it is on main since T1604), over the six wallpapers, light and dark. The figure is the tile's middle color at its worst wallpaper.
  - Settings today: 1.3 in light, 5.8 in dark. Files: 2.5 and 3.0
  - lightness alone does not explain it: Messages is at 1.4 in light, but its green differs in color. Settings differs in neither: 0.08 in Oklab, where every other tile with a color has 0.19 or more
  - so an option needs a deeper tile, or a color, or a light tile whose sign carries it as the white ones do
  - what limits it: Terminal, just before it in the dock, is graphite; a tile as dark as that is at 1.3 in dark; the folders after it may be sky blue (T1907)
- 2026-12-28T06:42Z The round is drawn and with the coordinator before the owner sees it: kit/t1907-folder-icons at 8dc274cf1, seven entries under Prototypes/Settings icon.
  - five options, contrast of the tile with the dock at its worst wallpaper, light and dark, then the sign on its tile: 1 petrol gear 2.4, 3.1, 3.5; 2 dark gear on white 1.1, 10.6, 7.6; 3 deeper gray 2.2, 3.4, 3.2; 4 faders on magenta 2.5, 3.0, 3.6; 5 screen with sliders on rose 2.3, 3.2, 3.4. Today 1.3, 5.8, 1.9; Files 2.5, 3.0, 3.7
  - drawn by the outside harness from our brief, six signs; left out: two switches (read as an S or an 8), a dial (a safe, or a volume knob)
  - the last page: Browser, Terminal and Agents with a thin lighter edge, in the icon's file, so the dock needs nothing for it
  - checked: the set's own check.py (allowed features, sizes, rules 9 and 10) on the five and the three; types; all pages looked at in light and dark, off screen
  - it is on the folder icons' branch, since a preview runs the worktree that has the branch, and T1907's has to stay open; T1907's eight pictures are byte for byte the same
  - not checked: the preview's own window, Linux, the live dock; the look at public marks (rule 12) found nothing close, but could read text only and saw no pictures
- 2026-12-28T06:42Z checked: Today's icon and each option measured against the dock's material, over the six wallpapers, light and dark; the numbers are on the page
- 2026-12-28T06:42Z checked: Four or five options that really differ, in the dock beside their neighbors and at 16, 40, 48, 64 and 96, in a canvas entry of their own
- 2026-12-28T06:42Z blocked: waiting for the coordinator's look at the round
- 2026-12-28T06:47Z preview: canvas kit/t1907-folder-icons: Settings icon: all side by side; Settings icon: 1 Petrol gear; Settings icon: 2 Dark gear on white; Settings icon: 3 Deeper gray; Settings icon: 4 Faders; Settings icon: 5 Screen; Browser and Terminal: a thin lighter edge
- 2026-12-28T06:47Z asked: Which icon should Settings have? Today's silver tile is close to the dock's color in light: a contrast of 1.3, where Files' blue has 2.5. Its white gear is weak on the silver too. Open Preview shows the five over every wallpaper, light and dark, and at every size. The first page has them side by side, with the figures. A sign and a tile can be swapped: "the screen of 5 on the petrol of 1" is an answer. A second, smaller question, on the last page: in dark, Browser, Terminal and Agents nearly have the color of the dock itself. A thin lighter edge brings their outline back, and hardly shows in light. Say in your note if you want it; without a word they stay as they are. (1: 1 Petrol gear: a white gear on deep blue-green. Stands out as Files does, in light and in dark; 2: 2 Dark gear on white: graphite with an amber center. The strongest sign; in light its tile is as quiet as Calendar's; 3: 3 Deeper gray: still gray, a step lighter than the first one you found too dark; 4: 4 Faders on magenta: another sign than a gear; may be read as sound; 5: 5 A screen with two sliders, on rose: says the computer's settings; may be read as the display's; 6: Not yet: see my note)
- 2026-12-28T09:28Z answered: option 6 (Not yet: see my note)
- 2026-12-28T09:29Z The owner answered (2026-12-28T09:28Z, option 6), in their words: "I didn't ask for a radical new design. Keep what we have today, just tweak the background and give me options."
  - the five new drawings are dropped; today's gear stays exactly as it is, only the tile changes
  - nothing was said on the thinner edge for Browser, Terminal and Agents, so those stay as they are
- 2026-12-28T09:30Z preview: canvas kit/t1907-folder-icons: Settings icon: all side by side; Settings icon: 1 A darker edge; Settings icon: 2 One step deeper; Settings icon: 3 Two steps deeper; Settings icon: 4 Blue-gray; Settings icon: 5 Slate blue
- 2026-12-28T09:30Z The second look is drawn (d2d30b77d on kit/t1907-folder-icons), and with the coordinator before it is posted: today's gear, not one line of it changed, on five tiles.
  - contrast of the tile with the dock at its worst wallpaper, light and dark, then the gear on its tile: 1 a thin darker edge 1.3, 5.8, 1.9 (the silver is today's; the edge is not in the figure); 2 one step deeper 1.6, 4.8, 2.3; 3 two steps deeper 2.0, 3.8, 2.8; 4 blue-gray 1.9, 4.0, 2.7; 5 slate blue 2.3, 3.3, 3.3
  - a warm gray was tried and left out: it turns brown
  - the page on Browser, Terminal and Agents is gone from the round
  - checked: check.py on the five, types, all six pages looked at in light and dark, off screen; Open Preview names the new pages
- 2026-12-28T09:51Z asked: Which background should the Settings icon have? It is today's icon with today's gear. Only the color behind the gear changes, so that the icon no longer fades into a light dock. Open Preview shows the five next to today's icon, in the dock over six wallpapers, light and dark. I would take 3: still today's gray icon, and the first one that stands out in light. The gray you once found too dark went further than this. 2 is the careful choice. (1: 1: today's silver, with a thin darker edge; 2: 2: the silver one step deeper; 3: 3: the silver two steps deeper; 4: 4: a blue-gray; 5: 5: a slate blue; 6: Not yet, see my note)
- 2026-12-28T09:53Z reworded the goal; it was:
  - The Settings icon stands out from the dock's material as well as Files' blue does, over every wallpaper, in light and dark.
  - The owner, 2026-12-28, in T780's thread: "Settings icon is the only one that lacks contrast a little, get the coordinator to have the icons agent to give me more options."
  - What the round shows:
  - four or five options that differ in what matters (the tile's color, the gear's color, a light or a dark tile, another sign than a gear), not five grays;
  - each over the six wallpapers, light and dark, beside its neighbors in the dock, and at 16, 40, 48, 64 and 96;
  - the contrast of the tile against the dock's material, for today's icon and for each option.
  - A second question in the same round: Browser and Terminal in dark, with and without a thin lighter edge. The dock's agent found them close to the dock's own color (T780); the owner has said nothing on it.
- 2026-12-28T10:26Z answered: option 3 (3: the silver two steps deeper)
- 2026-12-28T10:26Z The owner chose (2026-12-28T10:26Z, option 3), in their words in the thread: "Let's go with two steps deeper for now."
  - next: the tile into kit/design/app-icons with its rule, a last look at public marks, then a branch from main for the coordinator
- 2026-12-28T10:30Z checked: The owner picks one
- 2026-12-28T10:30Z The chosen tile is ready to land: kit/t2310-settings-icon at 3f9af7ab3, one commit on today's main, two files (the drawing and app-icons.md). With the coordinator.
  - only the tile and its glow changed; the drawing is the one the owner saw, but for a comment
  - app-icons.md: the neutral tiles' rule, the table of tiles and the history
  - its chroma is 0.018, over the rule's 0.015 for a neutral tile; written down as the exception, since the owner chose it as shown
  - public marks, with pictures seen this time: the nearest is the macOS settings icon, a gray tile too, but filled with nested fine-toothed gray wheels with spokes; ours is one solid white gear with eight teeth. GNOME's and Windows' were read as drawing source, not seen: neither has a tile
  - the Settings app has no icon of its own in apps/settings yet, so there is no copy to change; the dock's prototype on kit/t780-dock reads the design file, so it follows once both are on main
  - checked: check.py on all fourteen, the test that compares the apps' copies, the file looked at at 256 and 48. Not seen: the live dock, Linux
- 2026-12-28T12:48Z On main since 4c377e2b6: the silver two steps deeper, with its rule in app-icons.md. The dock draws it once the dock is built (T780); then this can be closed.
- 2026-12-28T14:28Z done

## Result

On main: the silver two steps deeper, which the owner chose (4c377e2b6). The dock that draws it is on main too since the 61st build (bf0ef2b07), and the Settings app carries it with the 62nd.
