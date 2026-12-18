---
id: T185
title: Buttons on translucent material: a solid white style, and a raised one (try)
status: queued
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:31Z
---

## Goal

The owner, 2026-12-18: "Let's do a test of a new style of button just for when used on transclucent material that has a solid white background. Maybe even raised a little (like the segmented selected state), and have a canvas show it with the files app." Today a button on a window's translucent chrome is drawn with the same translucent gray fill as on an opaque surface (and a bare icon button with none), so over a wallpaper it takes the wallpaper's tone. To try: a button style for translucent material with a solid white fill, and a second with the small raise the segmented control's selected segment has.

## Done when

- [ ] A canvas entry showing the Files window with translucent chrome over a wallpaper, with a switch: today's buttons, solid white, solid white and raised; light and dark (dark's fill proposed from the segmented control's selected segment in dark, and said); over a light and a dark part of the wallpaper
- [ ] Every state of the new style shown: rest, pressed, toggled on, open, disabled, keyboard focus; for a text button, an icon button and joined buttons, at each control size; nothing changes on hover
- [ ] Nothing outside the entry changes; the toolbar's other controls (search field, segmented control, title) shown as they are beside the new buttons, with a note of which look out of step
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer over the wallpaper
