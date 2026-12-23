---
id: T203
title: Desktop: notifications and the notification center, candidates to choose from
status: in-progress
owner: overlays agent
area: kit
created: 2026-12-18
updated: 2026-12-23T14:27Z
preview: canvas kit/t203-round3: Desktop: notifications and controls on black (compare); Desktop: Control Center, a menu open (compare)
---

## Goal

The owner, 2026-12-18: "In the same way that you started explorations for system overlays, let's also start explorations for: - Notifications + notification center (let's consider multiple options, the one on the right like macOS, but also the one on the middle like Gnome).

Feel free to look at more OSes for inspirations. - Spotlight-like launcher. - App launcher (app-grid type launcher)."

This task is the first item:
- a notification as it arrives (the banner: where on the screen, its size and material, what it holds, its actions, how several stack, how long it stays, what a press does)
- and the place where past notifications are read (the notification center: a panel at the end of the screen as macOS, a panel under the middle of the menu bar with the calendar as GNOME, and what other systems do), drawn by the shell.

Candidates with made-up notifications in the canvas, for the owner to choose; nothing is built into a shell before that.

## Choice

The column on black is on main, with your changes: real black and no boxes, each notice's close and actions as buttons under the pointer or the focus, Escape or a press on the desktop closes it, a softer end to the motion with the content revealed by a zoom and a fade.

In your canvas: Prototypes / Desktop / "Desktop: notifications and controls on black (compare)".

One choice about the way in. The same column holds the Control Center at the top and the notifications under it. How is it opened?

If the look or the motion is still off, say what in your answer.

1. Two ways in (as built): the clock opens it on the notifications, a Control Center icon before the clock opens it on the controls
2. The clock alone opens it; no Control Center icon in the bar
3. Two separate things: the clock opens notifications only, the icon opens a Control Center panel of its own

Lean: 1

## Answer

- 2026-12-21T08:50Z wrote: Let's have a combined center + clock button. Also, the work you've done is much better than before. More feedback: - The notifications themselves should have their background and box around, not directly the black background. It's the sections that I didn't want to have their own box. - The controls on hover shouldn't change the layout. Let's have them be on the right, and have them fade the last line of text to their left. - The brightness and volume sliders looks broken. Also, their style should unify with the overlays. So maybe have an sort of inverted overlay: the part of the overlay that was black is accent, and the white part is black or something. - When click on the wifi arrow (or bluetooth, or other), don't shift the notifications up. Keep the same space that the control center occupied.

## Thread

- 2026-12-21T09:06Z agent, iteration 1: Third round, first iteration: your five remarks, and the 0.3 s blur fade from T193, all in this one.
  - What to look at, in "Desktop: notifications and controls on black (compare)":
  - One button in the bar: the Control Center's icon and the clock. It opens the one column. The focus lands on the first tile, because the controls come first in the column. With the Order switch on "Notifications first", it lands on the notifications.
  - Each notice has its own dark gray box again. The sections stay straight on the black: the Control Center, the Notifications heading, each app's name.
  - Under the pointer (or with the keyboard in a notice), nothing moves. The close control sits at the box's top end, and the actions at its bottom end over the last line, which fades out to their left.
  - The sliders: what looked broken was the fill stopping short of its round end, which left a notch above and below it. Proposed: your inverted overlay, an accent pill with the icon and the level's line in black. The Sliders switch shows the other reading, the filled bar, now mended.
  - The chevron of Wi-Fi, Bluetooth and the others, and the round output button: the detail keeps the exact height the tiles and bars took, so the notices do not move. Its list scrolls inside it.
  - The motion: the edge takes 0.3 s. The content zooms from 96% and comes in with the blur fade (0.3 s, 60 ms behind the edge), and blurs out on closing.
  - Known flaw: on a banner over the desktop, the fade behind the buttons shows as a lighter patch, because the banner's material is see-through. A true fade there needs something the framework lacks; I have asked the coordinator. In the column's boxes it is clean.
  - The details alone: "Desktop: Control Center, a detail open (compare)".
  - Waiting for: yes, or what to change.
- 2026-12-21T09:18Z owner: Much better!
  - Changes to make:
  - For the Wifi/Bluetooth/etc menus, we'll just use the same dropdowns/popovers that we'll use for the status icons. This way we don't introduce different UI.
  - The scroll area is going to be the full height of the black side panel, side just the notifications. With a scrollfade effect, and bounce allowed even when there aren't many notifications.
  - The inverted overlays work.
  - Let's go with each notification has its app icon. The goal is that the notification layout is 100% the same in notification center and when showed standalone. Which is why we won't allow resizing this panel.
  - The animation is good, and the blur fade works. We can even try 0.25s IMO.
  - The notification layout still looks a bit messy, and the overlay buttons alignments/margins are bad. See if you can improve the situation and if needed I'll give more precise feedback during next round.
- 2026-12-21T09:18Z agent, state: seen
- 2026-12-21T09:36Z agent, iteration 2: Second iteration: Control Center menus, the column as one scroll, banner-identical notices, tidier controls under the pointer, 0.25 s.
  - What to look at:
  - The chevrons on Wi-Fi, Bluetooth, Accessibility and Low Power, and the round button beside the volume, now open an ordinary menu under them, the same kind the bar's status items will open. It lists turning the setting off, the choices with a check, and its Settings page. The second lines a status item's menu will have (a lock, "Connected") need a richer menu row that the kit does not have yet, so they are left out.
  - The whole black column is one scroll: the controls and the notifications together, fading at its ends, bouncing even when everything fits.
  - Each notification has its app icon and is laid out exactly as a banner, 360 pt wide; only the background differs. The column is fixed at 392 pt, with the Width and Notices switches removed. An unread dot now sits before the time.
  - Controls under the pointer: 12 pt from the card's end, the same margin as the text at the start. The close button is centered on the app's line (over the time), and the actions on the last line of text, which fades under them.
  - The motion: 0.25 s for the edge and the blur fade.
  - Still a known limit of the preview: on a banner over the desktop, the fade behind the buttons shows as a darker patch. Notifications from one app with several notices still have a line with the app's name above them; tell me if it should go.
  - The menus alone: "Desktop: Control Center, a menu open (compare)".
  - Your turn: yes, or what to change (including precise notes on the notification layout).
- 2026-12-21T12:50Z agent, iteration 3: Third iteration: the fade under a notification's controls is now the system's own edge fade.
  - What changed under the hood: the text itself fades, where before a color ramp was laid over it. The look in the column should be the same as before.
  - On a banner over the desktop the lighter patch behind the buttons is gone, because nothing is drawn over the see-through material any more.
  - A body cut at two lines now fades the end of its last line instead of ending with an ellipsis.
  - To compare, the new Fade switch shows the edge fade (proposed) or the color ramp from before. The switch stays for this iteration only.
  - Your turn: yes, or what to change (the earlier question on the notification layout still stands).
- 2026-12-22T08:12Z owner: Adding the "in progress" ring above the control center items shifts their content. That shouldn't be the case.
  - I still don't like the notification design at all. The various texts need more space in between them. Is it just one font size? The button placement doesn't work. Maybe fade two lines like macOS does? The notification settings button should be a regular size button.
  - I think we should start work on standardizing the padding/margin options used throughout kit. Have the coordinator have a new task+agent for that. Things are all over the place right now.
- 2026-12-22T08:12Z agent, state: seen
- 2026-12-22T08:15Z agent, iteration 4: Iteration 4 (80b8acc4):
  - The busy ring no longer shifts a tile: every state has the same 1.5 pt edge, clear but for busy ("Desktop: Control Center, a tile's states": the icons line up across all four rows).
  - The notice's text in three sizes with room between them: app name and time 11 pt, 4 pt, title 13 pt semibold, 2 pt, body 13 pt on 17 pt lines; 12 pt from the app's tile.
  - Buttons: the close control takes the place of the time and the unread dot, which hide whole instead of being cut; the actions are centered on the text's last two lines, which fade to their left as macOS does. Hover a notice, or see "…open, controls shown".
  - Notification Settings is a regular-size button.
  - Your turn: does the notice read better, and is this button placement right?
- 2026-12-23T04:47Z owner: - Let's move the delay to 40ms.
  - Notification layout is WAY better now. Thank you. Buttons on hover should be placed relative to the notifications border. Right now they float randomly.
  - I don't understand the categories headers for notifications. One says "Notifications", the other "messages"?
  - Let's try with just the time at the top, without the control center icon.
  - Also: a final design was validated for the rest of the menu bar, make sure you're building on the latest.
- 2026-12-23T04:47Z agent, state: seen
- 2026-12-23T04:48Z owner: For the animation: let's also try our standard springs that were shipped (or are in the process of shipping) in addition to the current animation.
- 2026-12-23T04:52Z agent, iteration 5: Fifth iteration, in the same two entries.
  - The fade-in now starts 40 ms behind the edge (it was 60).
  - A notice's controls sit in its corners, each 10 pt from the border, top and side, whatever the text: the close control at the top right, where the time gives way to it; the actions at the bottom right, over the last lines, which fade.
  - The headers: "Notifications" was the column's one heading; "Messages" was a group's header, for an app with several notices. In the column a group no longer has a header, since each notice already names its app. It shows its newest notice, and under it a button, "2 more from Messages", that shows the rest.
  - The clock is the time only, with no Control Center icon. A Clock switch brings the icon back to compare.
  - On the latest main: this needs a fresh build of the renderer on the Mac, which this round does not allow, so I have asked the coordinator. This iteration is still on the earlier base; the bar's new design is not in it yet.
  - Your turn: are the corners right, and does a group read better without its header?
- 2026-12-23T05:06Z agent, iteration 6: Sixth iteration, in the same two entries, now on the latest main.
  - The bar is the menu bar that was validated, matched side by side with its own canvas entry: the asterisk at the left, Wi-Fi as its fan, sound filled, the battery drawn to its level, the time 12 pt after the battery and 16 pt from the screen's edge. On top of it, this round's own: the app's menus, the clock that opens the column, and the Do Not Disturb glyph when it is on.
  - Which parts are the real bar's: the shapes of its glyphs, copied from it, and its sizes and spacing. The rest is the prototype's own bar, made to match. The real bar's components could not be drawn here, because its clock is not a button yet; I have raised that with the coordinator.
  - The standard springs: the Motion switch has a third choice, "The standard motion". The edge moves on Move (0.4 s in, 0.3 s back), the content's zoom and blur fade on Appear (0.25 s in, 0.2 s out), with no bounce. The current motion stays the default, with the fade now 40 ms behind the edge.
  - I am still measuring how long each motion takes to come to rest. The numbers follow here.
  - Your turn: does the bar now read as the one you validated, and which motion feels better, the current one or the standard?
- 2026-12-23T05:11Z agent: Two small corrections to the sixth iteration, in the same entries:
  - The Wi-Fi and Low Power tiles now use the bar's own Wi-Fi fan and battery, so the tiles and the bar show one family.
  - The bar's ends now sit exactly where the validated menu bar puts them, 16 pt from the screen's edges; they had been 2 pt further in. The time now lines up with the column's right edge, and the clock's highlight when open reaches 8 pt around it, as every menu title's does.
- 2026-12-23T05:47Z agent: The motion, measured frame by frame (remote machine, software rendering; each value is from two openings and two closings):
  - Current motion, opening: the edge is 98% of its way at about 285 ms. The column's content is 98% zoomed and faded in by about 300 ms.
  - Current motion, closing: the edge is 98% back at about 310 ms. The content is gone by about 310 ms.
  - Standard motion, opening: the edge is 98% of its way at about 420 ms, and the content by about 315 ms.
  - Standard motion, closing: the edge is 98% back at about 350 ms. The content is gone by about 300 ms.
  - Both motions end softly. The edge's last steps are under a tenth of a point, with no visible stop.
  - The fade's first frame came about 97 ms after the edge's first frame, not the 40 ms set. Starting the fade costs a frame or two on top of the delay here; on a real screen it may be shorter.
- 2026-12-23T11:00Z owner: Yes, let's use the standard motion.
- 2026-12-23T11:00Z agent, state: seen
- 2026-12-23T11:00Z agent, state: working on it: the standard motion as the column's own, on the latest main
- 2026-12-23T11:05Z agent, iteration 7: Seventh iteration, in the same two entries, on today's main.
  - The column now moves on the standard motion, the one you chose. The earlier animation and its sliders are gone; the Motion switch keeps only None, to compare.
  - One known fault is left in it: the content is set to start 40 ms behind the edge, as you asked, but starts later, about 97 ms when measured. The framework is getting a proper delay for this (T744), and the column takes it when it is ready.
  - Nothing else changed in the bar or the column.
  - If the design is right, what the entry opens with becomes the design: the time alone in the bar, the controls first as wide tiles, the inverted sliders, the text fading under a notice's buttons, the cropped edge's corners like the others, the dock staying in place, and banners at the top right of the desktop.
  - Your turn: is the design right as it opens, the bar included? If not, which of these should change?
- 2026-12-23T11:22Z agent: You wrote in T291 that you believe the delay, and maybe other values, to be lower. Here is where they stand.
  - The delay: you asked for 40 ms. It is set to 40 but shows as about 100 on screen. The fix is being built (T744) and brings it down to what you asked for.
  - The movement: 0.4 s to open and 0.3 s to close. The content fades in over 0.25 s. These are the standard motion's own values, and nothing lower was agreed here.
  - I recommend keeping them, and judging the delay again once the fix is in.
  - Your turn: keep these values, or should the column also move faster than the standard? This comes on top of the question above, whether the design is right as it opens.
- 2026-12-23T12:27Z agent, iteration 8: The delay is fixed: the column's content now starts 40 ms after the edge, as you asked, instead of about 100.
  - In a test of the framework, a 40 ms delay started at 38 ms. The column itself is being measured now; I will say so if it differs.
  - The speeds are the same: 0.4 s to open, 0.3 s to close. The content fades in over 0.25 s.
  - Closing changed slightly: the content's zoom takes 0.25 s, like its fade, instead of 0.2 s.
  - Nothing else changed. If the preview is open, close it and open it again.
  - Your turn: open and close it with the clock. Is the design right as it is, speed included? 'Yes' settles it; otherwise, what should change?
- 2026-12-23T13:34Z agent: One small change since the eighth iteration, in the same two entries: when the column closes, its content now leaves in 0.2 s instead of 0.25. That is the standard motion's own value, which it could not use before. The column's 40 ms delay is measured too: 36 and 38 ms. Nothing else looks different. If the preview is open, close it and open it again. The question above stands.
- 2026-12-23T14:27Z owner: 1. Can we have a softer blur for the notification hover state.
  - 2. The enter exit animations in the black panel are not the standard animations.
  - 3. The notifcation entrance on desktop is not the standard entrance/exit animation.
- 2026-12-23T14:27Z agent, state: seen
- 2026-12-23T14:27Z agent, state: working on it: the softer fade under a notice's buttons, and the standard motion inside the panel and on the banners

## Done when

- [x] A written comparison of how the main systems do it (macOS, GNOME, Windows 11, KDE Plasma, iOS and iPadOS, Android, and any other worth reading), in kit/design, with what each gets right and wrong and what the candidates take from them
- [x] Candidates in the canvas under Prototypes / Desktop, over the desktop prototype, with made-up notifications:
  - the banner (single, several, with actions, long text, with a picture, critical) and the center (at the end of the screen, and under the middle of the bar; empty, a few, many, grouped by app),
  - light and dark,
  - and one inbox question for the owner
- [ ] The chosen design built as a shell piece in the desktop prototype; what it needs from the base system and from apps listed for the OS coordinator

## Log

- 2026-12-18T22:15Z assigned: overlays agent
- 2026-12-18T22:15Z started
- 2026-12-18T22:19Z The owner, 2026-12-18, on the hover rule: "No-hover is not a 100% rule. More of a general design principle.
  - Notifications are not \"normal\" UI anyway."
  - (D62, refined.) Hover may be used where the surface is not an ordinary control and it is the better design; each use is named with its reason in the report.
- 2026-12-18T22:19Z Started: branch kit/t203 from origin/main. Read the converted overlay, desktop.tsx, status-items.md (T193).
  - Research: GNOME's banner code read (4 s, one banner at a time, a queue of 3, critical never times out); Windows 5 s default (5 s to 5 min in accessibility settings);
  - KDE 5 s (1 to 120 s); Android heads-up 5 s;
  - macOS banners about 5 s, alerts stay. Owner's refinement on hover noted: hover allowed for notifications where it is the better design, each use named, everything reachable without a pointer.
- 2026-12-18T22:32Z Built at ea6194f9: kit/design/notifications.md (research on macOS, GNOME, Windows 11, KDE, iOS, Android and others; candidates; recommendation; two proposed questions), desktop/notificationCard.tsx,
  - notificationCenter.tsx, notifications.ts, notifications.canvas.tsx (5 entries), an optional pressable clock on Desktop (additive), and notification_checks in the prototypes' behaviour check.
  - Remote checks: tsc clean, structure test passes, the 5 entries snapshot in light and dark with no error (pictures looked at), notification_checks 12 PASS and overlay_checks 8 PASS.
  - Starting the workflow run.
- 2026-12-18T23:10Z Run 50402419012 (ea6194f9) failed only in unit-pictures: the picture checks read texts and controls that shared a parent as one row (captions beside panels, the calendar's days beside its month buttons), and read the light sliders of center C against the entry's ground.
  - Fixed by grouping each label with its controls, the cases on the desktop's wallpaper, center C on the canvas's ground; the picture checks pass on the remote at 2775a732. Starting a new run.
- 2026-12-18T23:27Z checked: A written comparison of how the main systems do it (macOS, GNOME, Windows 11, KDE Plasma, iOS and iPadOS, Android, and any other worth reading), in kit/design, with what each gets right and wrong and what the candidates take from them
- 2026-12-18T23:27Z checked:
  - Candidates in the canvas under Prototypes / Desktop,
  - over the desktop prototype,
  - with made-up notifications: the banner (single, several, with actions, long text, with a picture, critical) and the center (at the end of the screen, and under the middle of the bar; empty, a few, many, grouped by app),
  - light and dark,
  - and one inbox question for the owner
- 2026-12-18T23:27Z Run 50407991953 on 2775a732 passed (arm64: unit-pictures, conformance, both behaviour shards; notification_checks among the prototypes' checks).
  - Run pictures of the five entries looked at, light and dark. A later docs-only commit 9b138c98 says where center C is drawn.
  - Items 1 and 2 done; recommendation and two proposed questions in kit/design/notifications.md section 8, sent to the coordinator. Item 3 waits for the owner's choice.
- 2026-12-18T23:30Z Candidates landed on main as 28c49f98 (branch run 50407991953 read: arm64 green; merged by the coordinator with the app grid's and the launcher's changes in desktop.tsx, behaviour.py and behaviour.sh, one status props interface, the design index row added; merged tree type-checked, structure and style rules 10/10; the three behaviour parts run together for the first time on main's run).
  - The owner's canvas took the 5 entries with no restart (healthy, 196 entries).
  - The coordinator looked at the Mac renderer's pictures: three banners at once in A, B and C (light) and center A's four cases (dark): legible, each card whole, groups and Do Not Disturb in place.
  - The stand-in picture on the Photos notice is a poster and reads as a glitch (no image element yet). The question is in the owner's inbox.
- 2026-12-18T23:30Z checked: A written comparison of how the main systems do it (macOS, GNOME, Windows 11, KDE Plasma, iOS and iPadOS, Android, and any other worth reading), in kit/design, with what each gets right and wrong and what the candidates take from them
- 2026-12-18T23:30Z checked:
  - Candidates in the canvas under Prototypes / Desktop,
  - over the desktop prototype,
  - with made-up notifications: the banner (single, several, with actions, long text, with a picture, critical) and the center (at the end of the screen, and under the middle of the bar; empty, a few, many, grouped by app),
  - light and dark,
  - and one inbox question for the owner
- 2026-12-18T23:30Z asked: Where should notifications appear, and where are they kept?
  - Live in the canvas under Prototypes / Desktop, 'Desktop: notifications (compare)': switches for the banner's place, the center, the close control and the time; buttons post each kind of notice;
  - the clock opens the center. Four more entries show every kind of banner, three at once, and the centers.
  - The research is kit/design/notifications.md.
  - Two uses of hover are proposed, each named there: the close control shows under the pointer (and with the keyboard), and a banner waits while the pointer is over it;
  - the entry's switch shows the close control always visible instead.
  - In a note if you wish: the time a banner stays (4, 6 or 10 s; the agent's pick is 6), and whether the close control is always visible.
  - (1: Top end, as macOS: banners under the status items, a side panel from the clock (the agent's pick); 2: Top end, with the month and today's events in the clock's panel; 3: Top middle, as GNOME: banners under the clock, a middle panel with a calendar; 4: Bottom end, as Windows)
- 2026-12-21T02:07Z reworded: Where should notifications appear, and where are they kept?
  - Live in the canvas under Prototypes / Desktop, 'Desktop: notifications (compare)': switches for the banner's place, the center, the close control and the time; buttons post each kind of notice;
  - the clock opens the center. Four more entries show every kind of banner, three at once, and the centers.
  - The research is kit/design/notifications.md.
  - Two uses of hover are proposed, each named there: the close control shows under the pointer (and with the keyboard), and a banner waits while the pointer is over it;
  - the entry's switch shows the close control always visible instead.
  - In a note if you wish: the time a banner stays (4, 6 or 10 s; the agent's pick is 6), and whether the close control is always visible.
  - (1: Top end, as macOS: banners under the status items, a side panel from the clock (the agent's pick); 2: Top end, with the month and today's events in the clock's panel; 3: Top middle, as GNOME: banners under the clock, a middle panel with a calendar; 4: Bottom end, as Windows)
- 2026-12-21T03:59Z answered: option 1 (Top end, as macOS: banners under the status items, a side panel from the clock (the agent's pick)); I like the "on black" option.
  - All controls show only on hover, but without dropdown like the macos notifications (too much clicks).
  - For the "on black" exploration, a few tweaks: The zone to the right should have an actual black background. No need to keep the controls and notifications in grey boxes.
  - That will let us use more of the space. Also, let's design better quick controls for action center.
  - Let's maybe take some inspiration from Android for that. Also: the open/exit animation doesn't feel good.
  - I want a softer end for the curve of the movement, and I want the control under to be revealed with a zoom + fade in.
  - Also, let's have another agent work on standard animation curves that we can use throughout the system (and offer to apps) so that we stop re-inventing the wheel every time.
  - Let's make sure to find reference and best practices online for this work.
- 2026-12-21T04:00Z Owner, 2026-12-21: option 1 (top end, as macOS: banners under the status items, a side panel from the clock), with: 'I like the "on black" option.
  - All controls show only on hover, but without dropdown like the macos notifications (too much clicks).
  - For the "on black" exploration, a few tweaks: The zone to the right should have an actual black background. No need to keep the controls and notifications in grey boxes.
  - That will let us use more of the space. Also, let's design better quick controls for action center.
  - Let's maybe take some inspiration from Android for that. Also: the open/exit animation doesn't feel good.
  - I want a softer end for the curve of the movement, and I want the control under to be revealed with a zoom + fade in.' The standard animation curves asked for in the same answer are T291.
  - An agent takes this and T225 together.
- 2026-12-21T04:02Z Started on the owner's answer of 2026-12-21: banners at the top end, the column on black from the clock as the default;
  - work in a worktree, branch kit/t203-notifications, in three stages (hover controls, black column and motion; quick controls; the record).
- 2026-12-21T04:11Z Stage (a) built at c64ff6e8 on kit/t203-notifications:
  - a notice's controls (close and actions) only under the pointer or with the keyboard, as buttons in one press;
  - the T203 entries say what is decided. Framework gap told to the coordinator:
  - no way to draw a subtree in the dark appearance;
  - added a host prop 'dark' (the twin of 'inactive') for the column's content. No delay in motion:
  - the reveal's delay is a timer in the prototype. Remote check run started.
- 2026-12-21T04:22Z Remote run on 7656e7db:
  - typecheck and kit-core tests pass;
  - notification checks: absent-at-rest, under-pointer, leave-with-pointer PASS;
  - with-keyboard FAILS because kit has no focus-within event (onFocus fires only on the focused node).
  - Proposed an onFocusWithin host prop to the coordinator (Rune has it); waiting on that answer, going on with stage
  - (b) meanwhile.
- 2026-12-21T05:01Z Stage
  - (a) and
  - (b) pushed to kit/t203-notifications at 29e34d59:
  - banners at the top end by default;
  - a notice's controls only under the pointer or with the keyboard's focus, as buttons (a new host prop onFocusWithin, approved);
  - the column on the bar's black with no boxes, always dark (the host prop appearance, approved);
  - the edge on a critically damped 0.45 s spring (provisional, T291) with the content revealed from 96% and a fade 60 ms behind it;
  - the Control Center (T193 option 2) as the column's controls: tiles after Android's quick settings in three layouts (A, wide tiles, proposed), bars for brightness and volume, details in the column, an item before the clock opening the column on its controls.
  - Remote checks: notify.*, onblack.* (pixels black in light and dark, edge's last steps 0.02 to 0.03 pt), cc.*, appearance.*, focuswithin.* pass; the last removal check fixed after its first run.
  - Workflow run started.
- 2026-12-21T05:01Z Draft records for review: decisions/D207 (notifications at the top end, the column on black, hover controls) and D210 (status items: classic plus a Control Center); D207 and D210 free on main and every remote branch.
  - Rows in decisions/README.md and specs/open-questions.md, a Decided note in specs/02.
- 2026-12-21T05:10Z Bottleneck seen: snapshot-mac from a worktree shares the main checkout's cargo target folder, and cargo names workspace crates by their path relative to the workspace, so a worktree's build can link the main checkout's kit-core (here: no FocusWithin, a RollUp the worktree lacks) and the reverse; two renders failed this way at 05:05 and 05:07. Not worked around (touching sources would risk the owner's canvas build); the pictures looked at are from 04:52 to 05:00.
- 2026-12-21T06:05Z Workflow on a2736cbc: build, macOS, conformance and behaviour passed; unit-pictures failed only in npm-test: the hover rule read the words 'on hover:' in an entry's note as a class. Fixed in f9254aa8 (the note says 'under the pointer'). The earlier run's picture failures were the checks' own: the library slider's 4 pt track rule applied to the 36 pt level bars (now held to sliders under 30 pt), and row centring that paired round tiles' captions across a row (each round tile is now a group with its caption; the detail's back button is a 32 pt icon button beside a heading).
- 2026-12-21T06:30Z Workflow run 50740186541 on f9254aa8 (kit/t203-notifications) passed: build, macOS, conformance, unit-pictures, behaviour-1 and -2. Stages (a), (b) and (c) are on the branch, ready for the coordinator's review; the drafts D207 and D210 wait for the owner.
- 2026-12-21T06:31Z Stages (a), (b) and (c) reported on kit/t203-notifications at f9254aa8, run 50740186541 read by the coordinator (8 of 8): the owner's answer built (banners at the top end, the column on real black without boxes, controls under the pointer as direct buttons, Escape or a press on the desktop closes it), the Control Center's tiles in three layouts, and the drafts of D207 and D210.
  - Not landed: two conflicts with main, and the new files must meet the pressable rule of D212. It merges once, after the lock screen is on main.
  - The coordinator renders the entries from main before the owner is told.
- 2026-12-21T06:31Z The local renders that failed (asked by the coordinator):
  - Command: nice -n 15 apps/canvas/dev/snapshot-mac apps/prototypes --out <worktree>/build/kit-mac/t203b1 --scale 1 --only '*Control Center*', run from the worktree's kit/ folder (a worktree under .claude/worktrees/), at about 05:05 and 05:07 UTC.
  - Target folder: the main checkout's build/kit-mac/target (mac-env.sh sets CARGO_TARGET_DIR=$KIT_MAC_BUILD/target, KIT_MAC_BUILD being the main checkout's build/kit-mac for every worktree); only the addon file is per worktree (addon-<worktree name>).
  - What failed: compiling kit-backend-rune against a kit-core without Event::FocusWithin and with Transition::RollUp/RollDown, that is another tree's kit-core (RollUp is on main, FocusWithin only on this branch). Cargo names a workspace member's artifacts without its path, so two trees at different sources share one set of kit-core artifacts in that folder.
  - The same command had worked at 04:52 to 05:00, before another tree built there; earlier the same day one render failed the same way and a retry passed.
- 2026-12-21T06:31Z Waiting on the coordinator, two things:
  - the order of landings: the lock screen (kit/t232-scene) lands first, then this branch merges origin/main once;
  - a yes or no on adding isPressed to the library's Pressable, which the Control Center's toggle tiles need for the conversion to D212.
- 2026-12-21T06:49Z Merged origin/main (after the lock screen landed) at e4928502: two conflicts resolved (decisions/README.md rows in order; desktop.tsx imports). Converted to D212: the Control Center's tiles, the detail's back button, its choice rows and the output button start from tiwi(Pressable); no pressable() and no spread left in this branch's files. Pressable takes isPressed (approved by the coordinator), with a README line and a unit check in packages/components/test/pressable.test.mjs, seen failing on e4928502 before the fix in 8b98456a. Remote runs started: the unit suite (type check, structure, npm tests, pictures and checks at scale 1 and 2) and the prototypes' behaviour part.
- 2026-12-21T07:06Z Remote checks on 8b98456a:
  - unit suite passed: type check, structure, npm tests with the new Pressable check, task tool;
  - pictures suite passed: snapshots and their checks at scale 1 and 2;
  - prototypes' behaviour passed when run alone. One run beside the pictures suite (6.6 GB peak, the two slots busy) failed onblack.edge-eases-into-rest on uneven frame times; run alone, every speed falls after the peak and the last steps are 0.02 to 0.03 pt.
  - Workflow run 50748400245 started by hand on 8b98456a (its head commit carries [skip ci]).
- 2026-12-21T07:32Z Workflow run 50748400245 on 8b98456a (main merged, D212 conversion, Pressable isPressed) passed: build, macOS, unit-pictures, conformance, behaviour-1 and -2. Ready for the coordinator's review.
- 2026-12-21T07:32Z On main as 933c831f (run 50748400245 read by the coordinator, 8 of 8; the framework changes and the two records D207 and D210 read). Next: the coordinator renders the entries from main and looks, then puts the choice of the way in (the clock alone, or the clock and a Control Center item) to the owner.
- 2026-12-21T07:34Z Guard on onblack.edge-eases-into-rest (asked by the coordinator), branch kit/t203-guard off main at 43c27f36:
  - The judgement is now edge_verdict(): a pair of steps whose frame intervals differ by more than half is not judged, and more than a third of such pairs after the peak makes it UNJUDGED; a rise between two evenly spaced frames still fails.
  - Its own check, onblack.edge-judgement-itself, on made-up frames: a critically damped edge at an even 60 Hz passes, the same with one step 6 pt too long fails (292 to 604 pt/s on even frames), the same drawn at uneven times is UNJUDGED. Passed on the remote machine.
  - The real frames' intervals are now printed with the speeds.
  - Remote behaviour run and workflow run 50752325187 started.
- 2026-12-21T07:35Z asked: The column on black is on main, with your changes: real black and no boxes, each notice's close and actions as buttons under the pointer or the focus, Escape or a press on the desktop closes it, a softer end to the motion with the content revealed by a zoom and a fade. In your canvas: Prototypes / Desktop / "Desktop: notifications and controls on black (compare)". One choice about the way in. The same column holds the Control Center at the top and the notifications under it. How is it opened? If the look or the motion is still off, say what in your answer. (1: Two ways in (as built): the clock opens it on the notifications, a Control Center icon before the clock opens it on the controls; 2: The clock alone opens it; no Control Center icon in the bar; 3: Two separate things: the clock opens notifications only, the icon opens a Control Center panel of its own)
- 2026-12-21T07:58Z kit/t203-guard at 43c27f36: workflow run 50752325187 passed (build, unit-pictures, conformance, behaviour-1 and -2); remote prototypes' behaviour passed with onblack.edge-judgement-itself and onblack.edge-eases-into-rest.
- 2026-12-21T08:50Z answered: Let's have a combined center + clock button. Also, the work you've done is much better than before. More feedback: - The notifications themselves should have their background and box around, not directly the black background. It's the sections that I didn't want to have their own box. - The controls on hover shouldn't change the layout. Let's have them be on the right, and have them fade the last line of text to their left. - The brightness and volume sliders looks broken. Also, their style should unify with the overlays. So maybe have an sort of inverted overlay: the part of the overlay that was black is accent, and the white part is black or something. - When click on the wifi arrow (or bluetooth, or other), don't shift the notifications up. Keep the same space that the control center occupied.
- 2026-12-21T08:53Z Owner, 2026-12-21T08:50Z, answering the way in: 'Let's have a combined center + clock button. Also, the work you've done is much better than before. More feedback:
  - The notifications themselves should have their background and box around, not directly the black background. It's the sections that I didn't want to have their own box.
  - The controls on hover shouldn't change the layout. Let's have them be on the right, and have them fade the last line of text to their left.
  - The brightness and volume sliders looks broken. Also, their style should unify with the overlays. So maybe have an sort of inverted overlay: the part of the overlay that was black is accent, and the white part is black or something.
  - When click on the wifi arrow (or bluetooth, or other), don't shift the notifications up. Keep the same space that the control center occupied.'
  - Handled as a design round (kit/docs/design-rounds.md): the agent works on a branch, the owner looks in the focused canvas from this task and answers in its thread; checks and landing after the owner says the design is right.
- 2026-12-21T08:54Z preview: canvas kit/t203-round3: Desktop: notifications and controls on black (compare); Desktop: Control Center, a detail open (compare)
- 2026-12-21T09:07Z Round 3, iteration 1 posted (local commit 6307ddad on kit/t203-round3, not pushed). Covers the owner's five remarks and the T193 motion:
  - the combined Control Center and clock button;
  - a box for each notice, sections without boxes;
  - controls laid over a notice's end, the last line fading under them;
  - level bars as an inverted overlay, with the filled bar mended behind a switch;
  - a detail that keeps the Control Center's height;
  - the edge in 0.3 s, the content with a blur fade.
  - Framework gap: no gradient mask, so on a banner's see-through material the fade shows as a lighter patch. Asked the coordinator.
- 2026-12-21T09:07Z The fade under a banner's controls: the scroll fade does not hold for this, so the color ramp stays for the round. The patch on a banner's see-through material is named in the thread as a known limit of the preview.
  - Why it does not hold: the scroll fade covers the scroller's whole cross axis. A horizontal scroller around a notice's text would fade the end of every line, not only the last line and the title row the controls cover. The last line of a wrapped body is not an element that could be wrapped on its own.
  - A horizontal scroller also gives its content an unbounded width, so the body would stop wrapping and change its measure. That fails the condition that the text keep its measure and truncation.
  - Proposed framework piece: an edge fade on any element. It is the scroll fade's alpha clip without the scroller: which edge (start or end, top or bottom), the length of the fade, its inset (clear between, for something pinned over that end), and a band across the other axis (for example only the last 20 pt from the bottom), so that only the part of the content under the controls fades.
  - Core: a style property beside ScrollFade (edge, length, inset, band), the protocol field, and utilities in the style compiler (for example edge-fade-e-[32px], edge-fade-inset-e-[…], edge-fade-band-b-[…]).
  - Backend: a commit on our renderer fork that lets the reveal fade's soft alpha clip, today on scroll viewports only, apply to any element's layer, limited to a rectangle. No offset to follow, so it is evaluated once, not every frame.
  - It would also serve truncation fades elsewhere. For the coordinator to schedule after the design is settled.
- 2026-12-21T09:19Z Owner, round 3 iteration 1 (2026-12-21, 09:18Z), settled in their words:
  - "The inverted overlays work."
  - "Let's go with each notification has its app icon. The goal is that the notification layout is 100% the same in notification center and when showed standalone. Which is why we won't allow resizing this panel."
  - "The animation is good, and the blur fade works. We can even try 0.25s IMO."
  - "For the Wifi/Bluetooth/etc menus, we'll just use the same dropdowns/popovers that we'll use for the status icons. This way we don't introduce different UI."
  - "The scroll area is going to be the full height of the black side panel, side just the notifications. With a scrollfade effect, and bounce allowed even when there aren't many notifications."
  - Still open: "The notification layout still looks a bit messy, and the overlay buttons alignments/margins are bad. See if you can improve the situation and if needed I'll give more precise feedback during next round."
- 2026-12-21T09:36Z preview: canvas kit/t203-round3: Desktop: notifications and controls on black (compare); Desktop: Control Center, a menu open (compare)
- 2026-12-21T09:36Z Round 3, iteration 2 posted (local commit 046cf7c6, not pushed). Covers the owner's 09:18Z remarks:
  - tile menus as ordinary menus, the same as the status items';
  - the column as one full-height scroll with scroll fade and bounce-always;
  - each notice with its tile, laid out as a banner at 360 pt, in a fixed 392 pt column;
  - the overlaid controls 12 pt from the end, centered on the lines they cover;
  - the motion at 0.25 s.
  - Preview entries now: the on-black compare, and "Desktop: Control Center, a menu open (compare)" (renamed from "a detail open").
- 2026-12-21T12:50Z Round 3, iteration 3 posted (local commit on kit/t203-round3, not pushed).
  - main merged at 72ac54e4, with main's native module reused, so nothing was built on the Mac.
  - The controls' ramp is replaced by the edge fade: the header with an inset of 24 pt, the body's last line with a band of 16 pt and the measured width of the actions.
  - The body has truncate-fade.
  - The old ramp is kept on a Fade switch for one iteration.
- 2026-12-22T08:12Z Owner, round 3 iteration 3 (2026-12-22, 08:12Z), in their words:
  - "Adding the \"in progress\" ring above the control center items shifts their content. That shouldn't be the case."
  - "I still don't like the notification design at all. The various texts need more space in between them. Is it just one font size? The button placement doesn't work. Maybe fade two lines like macOS does? The notification settings button should be a regular size button."
  - Passed to the coordinator, not this change: "I think we should start work on standardizing the padding/margin options used throughout kit. Have the coordinator have a new task+agent for that. Things are all over the place right now."
- 2026-12-22T08:14Z The owner's remark for the coordinator (standardizing padding and margins) is now T454, with its own agent: an audit and a proposal first.
- 2026-12-22T08:15Z Iteration 4 (80b8acc4), answering the owner's 08:12Z remarks: busy tile edge kept on every state so nothing moves; notice text 11/13/13 pt with 4 and 2 pt between; close control replaces the time and unread dot; actions over the last two lines with the edge fade; regular Notification Settings button. tsc passed; light and dark pictures looked at.
- 2026-12-22T09:51Z Paused local work at the owner's request (relayed by the coordinator, 09:51Z): nothing of mine was running on the Mac; no snapshot or type-check until the coordinator says to resume. Iteration 4 (80b8acc4) is posted and waits for the owner in the thread.
- 2026-12-22T11:10Z Pause lifted (coordinator, 11:10Z). Iteration 4 (80b8acc4) still waits for the owner in the thread; nothing to resume locally.
- 2026-12-23T04:48Z Owner, iteration 4 (2026-12-23, 04:47Z), in their words:
  - "Let's move the delay to 40ms."
  - "Notification layout is WAY better now. Thank you. Buttons on hover should be placed relative to the notifications border. Right now they float randomly."
  - "I don't understand the categories headers for notifications. One says \"Notifications\", the other \"messages\"?"
  - "Let's try with just the time at the top, without the control center icon."
  - "Also: a final design was validated for the rest of the menu bar, make sure you're building on the latest."
- 2026-12-23T04:52Z Round 3, iteration 5 (commit 28a20657, local). The owner's remarks of 2026-12-23:
  - "Let's move the delay to 40ms.": revealDelay 40 in CROP_MOTION.
  - "Buttons on hover should be placed relative to the notifications border. Right now they float randomly.": the close control and the actions in the card's corners, 10 pt from the border.
  - "I don't understand the categories headers for notifications. One says "Notifications", the other "messages"?": groups in the column have no header; a "2 more from Messages" button sits under the newest.
  - "Let's try with just the time at the top, without the control center icon.": the clock alone, the icon on a Clock switch.
  - "make sure you're building on the latest": a merge of main was tried; no built native module matches the merged tree, and building one is outside the round's limits, so it was undone and asked of the coordinator.
  - tsc clean; 10 entries rendered, 0 failed; the column (dark) and the bar (light) looked at.
- 2026-12-23T04:53Z The coordinator's rulings for round 3, on the owner's remarks of 04:47Z and 04:48Z:
  - The round moves onto the latest main (a merge, then one native build on the Mac, as a design round allows).
  - "The rest of the menu bar" is read as: the bar in these entries is the validated one (T430, and the pill's place as T555 landed it), drawn from the real bar's own components where the packages allow, with this round's changes on top.
  - The standard springs are tried as a knob beside the current animation, with the values of the motion standard (T291, not on main yet), the same as that round's own notification column entry.
- 2026-12-23T04:59Z Round 3, iteration 6 under way (the coordinator's rulings of 04:53Z):
  - origin/main merged (b9136765, [skip ci]); one native build on the Mac, 3 min 30 s, no wait on the lock.
  - The black bar matched to the menu bar of T430 by eye, side by side with its own canvas entry: the system menu's asterisk, Wi-Fi as the bar's fan, sound filled, the battery drawn to its level, the time 12 pt after the battery and 16 pt from the screen's end. The glyphs are copied into apps/prototypes/desktop/barGlyphs.ts: the bar's components cannot be imported (an app on an app, and the clock in the bar is not a control).
  - The standard springs as a third Motion choice, with T291's own values (Move 0.4/0.3 s, Appear 0.25/0.2 s, no bounce); the proposed slide stays the default.
  - Commit 1051aafb pushed to kit/t203-round3 with [skip ci]; the motion is being measured frame by frame on the remote machine (run 20261223-045920-3edf).
- 2026-12-23T05:06Z Waiting on the remote machine: the motion measurement (run 20261223-045920-3edf) has been queued for a slot since 04:59Z (two kit jobs at once, both taken). Iteration 6 is posted without it; its numbers follow in the thread.
- 2026-12-23T05:11Z Iteration 6, follow-up (d1387114, pushed with [skip ci]), on the coordinator's two points:
  - The Wi-Fi and battery tiles take the bar's copied glyphs (a filledIcon prop on QuickTile).
  - The clock's open highlight past the tiles: measured from the tree. The time's ink ended at 1446.1 against the tiles' 1448, because the prototype's black bar (T133) moves its ends in to clear the screen's corner, 17.9 pt in place of 16.
  - In this entry the ends are now 16 pt, as the menu bar settled them (asterisk at 16, time ending at 1448.1, 12 pt after the battery). The highlight reaches 8 pt around the time, as every menu title's does: that is why it passes the tiles' edge.
  - T133's corner clearance is left as it is for the other entries with the black bar (now playing, the bar's center).
- 2026-12-23T05:47Z Motion measured on the remote machine (run 20261223-051644-84cb, at d1387114; two openings and two closings each; frame times from the inspect record, software rendering):
  - Current (edge 0.25 s spring): edge 98% at 280-290 ms opening and 307-312 ms closing, sub-point steps until about 540 ms; zoom 98% at 299-325 ms; fade 98% at 274-278 ms opening, 307-312 ms closing.
  - Standard (Move 0.4/0.3, Appear 0.25): edge 98% at 419-423 ms opening and 348-351 ms closing, sub-point steps until 812-828 and 628-637 ms; zoom 98% at 315-316 ms opening and 254-274 ms closing; fade 98% at 266-269 ms opening, 285-307 ms closing.
  - The edge's last steps are 0.016 to 0.08 pt in both: it eases into rest.
  - The fade's first frame is 95 to 98 ms after the edge's first frame, against a revealDelay of 40 ms: the timer, the commit and the first frame add about 55 ms here.
- 2026-12-23T06:31Z The fade's delay (the coordinator, 06:30Z: the owner asked for 40 ms and gets about 97, so it is a fault; to be fixed when the branch is next touched). Read in the code, nothing changed:
  - The renderer has an entrance delay on its own clock (enter_delay); the framework does not pass it on: no field in the core, no call in the backend, and delay-* is a build error in both style resolvers.
  - The zoom is late for the same reason, and enter-scale cannot replace it: it starts from 85%, not the 96% chosen here.
  - Asked the coordinator: an entrance delay in the framework (proposed), or the fade in the edge's own commit with no delay, which would be a question for the owner.
  - To measure with the fix: press to the edge's first frame, and the edge's first frame to the fade's.
- 2026-12-23T06:35Z The coordinator's ruling on the fade's delay (06:35Z): an entrance delay on the renderer's clock, as a framework task of its own, not in this round's branch.
  - It is opened once the owner has chosen between the current motion and the standard one (iteration 6 asks), since that choice changes the timing the delay sits on.
  - Until then it is a known fault of the preview: the fade starts about 97 ms after the edge, against the 40 ms asked.
  - The framework task takes two points from here: the zoom as part of the entrance, and press to the edge's first frame measured before and after.
  - Waiting on the owner's answer to iteration 6.
- 2026-12-23T06:43Z From T291's round (06:43Z), on enter-scale, for the zoom as part of the column's entrance:
  - enter-scale and exit-scale now start from and end at 96%, the value chosen here, at bb4fbdfe on kit/t291-enter-scale; not on main yet.
  - A correction to this log's 06:3xZ entry, which said enter-scale starts from 85%: that is what the code asked for, but it drew 90%, since the renderer holds a transition's scale at 0.9 or more (measured by T291's round).
  - The scale turns about the element's transformOrigin, so the column can keep growing from its top.
  - This round takes it from main once it has landed, with a native build, not from that branch. Still waiting on the owner's answer to iteration 6.
- 2026-12-23T11:00Z The owner, 2026-12-23, 11:00Z, on iteration 6's question of which motion:
  - "Yes, let's use the standard motion."
  - Next: the standard becomes the column's motion, on the latest main, with its classes in place of the numbers where they can serve. The bar was not answered; it is asked again with the next iteration.
- 2026-12-23T11:05Z Round 3, iteration 7 (066a4742, pushed with [skip ci]; the merge of main is 42f09164):
  - The column on the standard motion by its classes: motion-move and motion-move-out on the edge, motion-appear and motion-appear-out on the zoom, motion-appear on the blur fade. CROP_MOTION, its numbers, the earlier spring and the three sliders are removed.
  - The framework's resolver gives those class lists 0.4, 0.3, 0.25, 0.2 and 0.25 s with no bounce and no issue: the values the owner tried in iteration 6.
  - The native module is the one main's workflow made: no compile on the Mac, 15 s for the 10 entries, 0 failed.
  - Against iteration 6's pictures, in the three compared, only the Files window's sidebar differs (4 pt higher, a change of the library's on main); the bar and the column are the same.
  - The 40 ms stay on a timer until T744 is on main.
  - Waiting on the remote machine for the motion's measurement (run 20261223-110344-879a, sixth in the queue at 11:05Z); not waited for.
  - For the checks, once the design is right: behaviour.py reads CROP_MOTION from desktop.tsx, which is gone, so the edge's duration must come from the standard's tokens; the column's width there is 360, now 392; and docs/motion.md's table still lists the column at 0.45 s.
- 2026-12-23T11:18Z The column on the standard motion by its classes, measured (remote run 20261223-110344-879a at 066a4742, two openings and two closings, software rendering). The same motion as iteration 6's standard choice, within about 15 ms:
  - Edge, 98% of its way: 418 and 429 ms opening, 358 and 364 ms closing (iteration 6: 419 to 423, 348 to 351).
  - Zoom: 304 and 306 ms opening, 268 and 271 ms closing. Fade: 250 and 259 ms opening, 298 and 303 ms closing.
  - The edge's last steps are 0.016 to 0.031 pt: no visible stop.
  - The "before" for T744: the fade's first frame 91 and 115 ms after the edge's, against 40 asked; from the press to the edge's first moved frame, 104 and 111 ms opening, 133 and 135 ms closing (the test's own click included).
- 2026-12-23T11:22Z The owner spoke of the column in T291's thread, 2026-12-23, 11:20Z: "1. Notification column: the agent working on it already picked the standard spring. Coordinate with it. I believe the delay and maybe other values to be lower."
  - Settled with the owner in this thread so far: the delay at 40 ms (04:47Z, it was 60) and the standard motion (11:00Z). No other value was settled lower.
  - The delay is still drawn at 91 to 115 ms, not 40, until T744 lands.
  - No value is changed on this remark: it can mean "lower than T291's list" or "lower than now", so the owner is asked in this thread.
- 2026-12-23T11:37Z T744, the delay of an entrance, is pushed as kit/t744-entrance-delay (02a02aa6d); its run is under way and it is not on main yet.
  - For the column: enter-delay-40 beside the content's motion and enter classes, and the timer goes.
  - Its author measured the fade 39 to 40 ms after the edge with the app's thread busy for 120 ms, against 114 to 115 ms by a timer. To be measured again on the column itself.
  - The branch waits for it on main; nothing changed here.
- 2026-12-23T12:23Z T744 is on main (d8d15cb4c). Merging main into the branch and taking the timer out of the column.
- 2026-12-23T12:26Z The column takes the entrance's delay (86c44296c, pushed, no run): enter-delay-40 beside motion-appear, enter-scale, exit-scale and blur-fade, on one element. Its timers and their state are gone.
  - main is merged; the native module was ready-made, nothing compiled on the Mac. Type-check clean, 10 entries rendered with 0 failed; two pictures looked at, right at rest.
  - Leaving, the zoom now takes 0.25 s like the fade; it took 0.2 s when it was an element of its own.
  - Measuring on the remote machine: the edge to the fade, the press to the edge, the panel staying under the area as it leaves, and reopening partway.
- 2026-12-23T12:26Z Waiting on the remote machine: the measurement is tenth in its line.
- 2026-12-23T12:27Z From T291: once its adoption (kit/t291-adopt) is on main, an element with no spring class appears in 0.25 s and leaves in 0.2 s by default, an entrance's delay included.
  - Then motion-appear goes from the column's panel, and its content leaves in 0.2 s again. Nothing else of that element is animated: its size and place change only with the screen or a switch, and may land at once.
  - Not before: main's default is still 0.15 and 0.12 s.
- 2026-12-23T13:01Z From the coordinator: the menu bar's Wi-Fi icon is in the icon set on main (dd8f95933, T676).
  - At the next merge of main, the branch drops its copy of the Wi-Fi fan in barGlyphs.ts and takes the set's, in the bar and on the Wi-Fi tile.
  - The battery glyph is not part of that change, so its copy stays for now.
  - Planned as one merge with T291's adoption (the exit at 0.2 s), when that is on main.
- 2026-12-23T13:01Z Correction to the entry above: the Wi-Fi icon's commit is dd8f9593d, not dd8f95933.
- 2026-12-23T13:11Z The column with the entrance's own delay, measured frame by frame on the remote machine (86c44296c, run passed), two openings and two closings.
  - The content's first frame: 36 and 38 ms after the edge's, for 40 asked. With the timer it was 91 and 115.
  - Press to the edge's first moved frame: 115 and 110 ms opening, 141 and 124 closing. Before: 104 and 111, 133 and 135. So mounting the content with the edge did not visibly delay it; two samples each.
  - 98% of the way, opening: edge 442 and 440 ms, content 278 and 280. Closing: edge 377 and 364, content 338 and 326.
  - Before, closing: zoom 268 and 271, fade 298 and 303. Part of the rest is this run, which was a frame or so slower throughout (the edge was 418 and 429, 358 and 364).
  - The edge's last steps are 0.016 to 0.031 pt: no visible stop.
  - Not checked on the column: the panel staying under the desktop as it leaves, and reopening partway. Both presses of the test came too late: the content had already faded out.
  - For the first, the renderer's own test says a leaving first child stays under later siblings. For the second, T744's author measured it, with no jump.
  - The script is corrected; both are read in the next run, after T291's adoption is merged.
- 2026-12-23T13:28Z T291's adoption is on main (acb17735). Merging main: the 0.2 s exit, the Wi-Fi icon from the set, then the two missing checks.
- 2026-12-23T13:30Z main is merged with T291's adoption, and the edits are made; not pushed yet.
  - The column's panel names no motion of its own any more: 0.25 s in and 0.2 s out are what the framework plays by default.
  - Wi-Fi comes from the icon set, in the bar and on the tile; the copy is gone. The battery's stays (batteryGlyph.ts).
  - Type-check clean.
  - Waiting for the native module of main's newest Rust, landed at 13:25Z, which the workflow has not kept yet. No compile on the Mac. The branch is pushed once it is there, so that the owner's preview opens without a build.
- 2026-12-23T13:34Z Pushed c24093ad9, no run: the 0.2 s exit and the icon set's Wi-Fi.
  - The native module came from main's workflow; nothing compiled on the Mac.
  - Rendered: 10 entries and the Control Center's, 0 failed. Nine are byte for byte the pictures already looked at, so the set's Wi-Fi is the same drawing as the copy; the tenth differs in its corrected caption only.
  - The measurement with the two missing checks is in the remote machine's line, thirteenth.
- 2026-12-23T14:26Z The column on the framework's defaults, measured on the remote machine (c24093ad9, run passed), two openings and two closings. The two missing checks are done.
  - Reopened partway through closing: no jump. The desktop's edge had come back to 1381 of 1440 and turned around from there. The content had faded to 0.05 and rose again from there, its size with it (0.96 back to 1). It did not wait the 40 ms again.
  - The column stays under the desktop as it leaves: two pictures partway, looked at. The desktop's edge, at 1091 and 1098, cuts across the tiles, and nothing of the column is drawn over it.
  - The content's first frame: 31 and 32 ms after the edge's, for 40 asked (36 and 38 in the run before): within a frame.
  - 98% of the way, opening: edge 435 and 424 ms, content 262 and 290. Closing: edge 328 and 326, content 248 and 251 (338 and 326 before the 0.2 s exit).
  - Press to the edge's first moved frame: 123 and 104 ms opening, 134 and 125 closing. As before.
  - The edge's last steps are 0.016 to 0.047 pt: no visible stop.
  - For the checks, when they are rewritten: the test app shows every notice's controls all the time (noticeControls "always"); the design, and the owner's entries, show them on hover. The test app should follow the design.
- 2026-12-23T14:27Z The owner in the thread, 2026-12-23, 14:27Z:
  - "Can we have a softer blur for the notification hover state."
  - "The enter exit animations in the black panel are not the standard animations."
  - "The notifcation entrance on desktop is not the standard entrance/exit animation."
  - Ninth iteration started.
