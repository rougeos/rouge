---
id: T310
title: Lock screen: a design round with the owner, in the focused canvas
status: in-progress
owner: lock screen design agent
area: kit
created: 2026-12-21
updated: 2026-12-21T12:04Z
waiting: the owner
preview: canvas kit/t310-lock: Lock screen (compare)
---

## Goal

The owner, 2026-12-21:

"The lock screen is trending in the right direction, but I still want to make more changes. Let's get an agent to start work and create a task blocked with the isolated canvas so that I can give rapid fire feedback before we start merging/testing."

A design round on the lock screen (the way of working is in kit/docs/design-rounds.md). The owner opens the focused canvas from this task's Open Preview and answers in this task's thread; the agent shows each change there, and nothing is pushed, run or landed until the owner says the design is right.

It starts from the lock screen as it is on main (T232: the gold scene in the chosen person's color, one account in the middle, the bar at the top right, the time lit by the scene).

## Thread

- 2026-12-21T08:46Z agent, iteration 1: The lock screen as it is on main, ready for your remarks
  - press Open Preview on this task; the password is letmein
  - waiting for: what to change
- 2026-12-21T08:53Z agent: the preview window's layout and dragging are fixed: close it and open it again
- 2026-12-21T08:59Z owner: Feedback for this round:
  - Time text is still too white, we don't see enough the interaction with the elements.
  - I don't like the sizes of items in the top right. We should pull the avatars out, so that the bar can be smaller (and match avatars), and have the controls have the same y margin as they have x margin.
  - The center control (avatar, name, password box) are too high. They should be centered within the space under the time.
  - Also, in the case when the person is not "signed in", the white space where that text should be is weird. Let's either reclaim that space when it's not there, or let's try having it under the input.
- 2026-12-21T08:59Z agent, state: seen
- 2026-12-21T08:59Z agent, state: working on it: the person's place and the 'Signed in' line first, then the bar, then the time (the time is lit in the shader, so it needs a rebuild)
- 2026-12-21T09:01Z agent, iteration 2: The person, name and field are now centered in the space under the time; 'Signed in' has a switch in the panel: under the field (shown now) or under the name, with its space taken back when nobody is signed in
  - choose Tomás (TR) in the bar to see a person with no session; the bar and the time are still to come
  - waiting for: which place for 'Signed in', and whether the height is right
- 2026-12-21T09:02Z agent, iteration 3: The other people are out of the bar, to its left; the bar is 32 pt tall (it was 37) and the pictures 32 pt to match (they were 28)
  - inside the bar the icons are now as far from its ends as from its top and bottom (the bar's distance from the screen's top and right edges was already equal, 24 pt)
  - waiting for: the bar; the time is next (a shader change, so a rebuild)
- 2026-12-21T09:03Z owner: Much better for the layout. Wifi is probably going to be an icon, so users can click an have a menu to pick a network. So it might be only the battery to the left of the buttons.
- 2026-12-21T09:03Z agent, state: seen
- 2026-12-21T09:03Z agent, state: working on it: wifi as a button with a menu of networks; the time's lighting is being made tunable (a rebuild, after this)
- 2026-12-21T09:05Z agent, iteration 4: Wi-Fi is now a button with a menu of networks (Home, Home 5G, Corner Café, Library); the battery alone is left of the buttons
  - waiting for: the bar; the time's lighting comes next, after a rebuild
- 2026-12-21T09:07Z agent, iteration 5: The time is now part of the scene: tinted toward the person's color, darker between the shafts, brighter where a shaft crosses it, and the flakes' glow shows on it (it was held at a 4.5:1 contrast, which lifted it to near white)
  - close the preview and open it again (the scene was rebuilt); five new knobs tune it live: timeTint, timeShade, timeLight, timeGlow, timeContrast (the old look was 0.28 / 0.3 / 0.95 / 0.6 / 4.5)
  - waiting for: the time, and anything else
- 2026-12-21T09:22Z owner: That's much better. We're getting somewhere. More things:
  - Let's use our new fancy animated text effect on the time.
  - The margin around the battery are a bit weird. Should be a little more space to the left, and a little less to the right.
  - The color of the background should transition smoothly when changing profile, and profile picture/text should cross-blurfade.
- 2026-12-21T09:22Z agent, state: seen
- 2026-12-21T09:22Z agent, state: working on it: the battery's margins first, then the time's animated text, the cross blur fade of the person, then the background's color transition (likely a rebuild)
- 2026-12-21T09:23Z agent, iteration 6: The battery has more room on its left (12 pt, was 8) and less on its right (8 pt to the Wi-Fi button, was 12)
  - the animated time, the person's cross blur fade and the color's transition are still coming
  - waiting for: the battery
- 2026-12-21T09:25Z owner: What do you mean by "waiting for"? Should I wait?
- 2026-12-21T09:25Z agent, state: seen
- 2026-12-21T09:27Z agent: No need to wait: 'waiting for' is what I need from you next. Write whenever you like, several remarks at once is fine; I keep working through them and post each change as it lands.
- 2026-12-21T09:27Z agent, iteration 7: The time is now the animated number: when the minute changes, the changed digits roll up with a blur fade, still lit by the scene
  - in the preview the clock moves a minute every 3 s so you can see it (knob 'clock': still, to stop it)
  - next: the person's cross blur fade, then the background's color transition
- 2026-12-21T09:27Z agent, iteration 8: Choosing another person now crosses the picture and name with a blur fade (300 ms, ease out); 'Signed in' under the field blurs in and out the same way
  - not on the screen's first frame, only when someone is chosen (press a picture in the bar, or Left and Right in the empty field)
  - next: the background's color moving smoothly to the new person's (a rebuild, a few minutes)
- 2026-12-21T09:28Z agent, state: the background's color: building the scene (a few minutes)
- 2026-12-21T09:30Z agent, iteration 9: The background now moves smoothly to the new person's color (0.6 s, eased, the hue going the short way round so it never passes through gray)
  - close the preview and open it again (the scene was rebuilt); the knob 'colorChange' sets its length live (0 to 2 s)
  - waiting for: the color change, the animated time and the cross fade
- 2026-12-21T09:47Z owner: That's pretty good. We're adding a standard crossfade component, so that we can move the centered controls to that.
  - Let's add icons to the items in the power dropdown.
  - I'm not sure that's the right icon for accessibility.
  - Are the avatars exactly the same height as the bar? Because of the color, they read as bigger. Could we maybe have a little grey circle around them, that switches to accent color when selected? (Show current user too).
- 2026-12-21T09:47Z agent, state: seen
- 2026-12-21T09:47Z agent, state: working on it: power menu icons and the accessibility icon first, then the rings around the pictures (with you in the row)
- 2026-12-21T09:52Z agent, iteration 10: Power menu: Sleep, Restart and Shut Down have icons (a moon, a turning arrow, power); accessibility is now the figure with arms spread, like macOS's (the system's 'accessibility' icon, a wheelchair, is the other choice)
  - the pictures: everyone is in the row now, you included; each picture is 24 pt inside a 2 pt ring, 32 pt in all like the bar; the ring is gray, the accent around the chosen person
  - on the crossfade component: noted, the person and field move to it once it exists
  - your turn: the rings and the icons
- 2026-12-21T09:53Z owner: That's pretty good!
  - Are we using standard dropdown components for the power menu? The icon placement looks off.
- 2026-12-21T09:53Z agent, state: seen
- 2026-12-21T09:53Z agent, state: looking at the power menu's icons
- 2026-12-21T09:58Z agent: Yes: the power menu is the library's standard Menu, unchanged (the same component as the File menu in Components / Menu); its icons sit in the menu's icon column, 14 pt, 8 pt before the label. Drawn off screen here it matches the File menu exactly, so what you see may be the Menu itself.
  - One question: what looks off to you: the icons' size, their height against the text, the space between icon and label, or the space at the menu's left edge? (If it is the Menu itself, the fix goes to the library, through the coordinator.)
- 2026-12-21T09:59Z agent: your turn: the question just above about the power menu (this note only puts the task back in your inbox; a reply of the agent's did not do that until a fix a minute ago).
- 2026-12-21T09:59Z agent: your turn: in the power menu, what looks off: the icons' size, their height against the text, the space between icon and label, or the menu's left edge? (It is the library's standard Menu, drawn the same as the File menu.)
- 2026-12-21T10:35Z agent, iteration 11: The picture and name now use the new standard CrossFade component (300 ms), as you asked; the look should be the same as before
  - your turn: the power menu question above, and anything else
- 2026-12-21T11:04Z owner: When we remove the "signed in", it moves to the right as part of the animation and looks glitchy. Might be a problem with the underlying component? investigate.
  - Also, the +X pill to overflow avatars could be a circle with the same size as an avatar.
  - Battery needs to be optional for desktops, and wifi could be replaced with just an non-clickable ethernet icon.
  - Also: do a review of the gnome code for their login screen and see if we're forgetting some cases.
  - For the animation on sign in, it's not just the flakes, but everthing that should zoom in. Also, let's add some blur to that zoom in fade in/out.
- 2026-12-21T11:04Z agent, state: seen
- 2026-12-21T11:05Z agent, state: working on it: the 'Signed in' glitch and the +n circle first, then battery/ethernet for desktops, then the sign-in zoom with blur; the GNOME login screen review is running in parallel
- 2026-12-21T11:06Z agent, iteration 12: 'Signed in' no longer slides right as it leaves: the line under the field was a row as wide as its text, centered; when the text left, the row shrank and re-centered, and the leaving text (drawn inside its row) moved with it. The line is now as wide as the field. Not a fault of the fade itself: a leaving element stays where it stood inside its parent, so a parent that re-centers carries it along (I've told the coordinator)
  - the '+n' is now a ringed circle the size of a picture (choose Eight people to see '+4')
  - still coming: battery and ethernet for desktops, the sign-in zoom with blur, the GNOME review
  - your turn: these two
- 2026-12-21T11:07Z agent, iteration 13: Desktops: a new knob, machine (laptop or desktop). On a desktop the bar has no battery, and the Wi-Fi menu is replaced by a plain wired-network icon that opens nothing, in the battery's place (12 pt before it, 4 after)
  - also in the entry 'one person, a bar at the top right': a desktop's bar under the laptop's
  - still coming: the sign-in zoom with blur, then the GNOME review
  - your turn: the desktop bar
- 2026-12-21T11:09Z owner: I don't see the laptop/desktop choice?
  - Also, I think a new version of the animatedtext component was shipped on main, can you pull it?
- 2026-12-21T11:09Z agent, state: seen
- 2026-12-21T11:10Z agent, state: working on it: the laptop/desktop switch where you can see it, and pulling main's new animated text
- 2026-12-21T11:10Z agent, state: main merged (the new animated text came with Rust changes): rebuilding the native module, a few minutes; I'll say when to close and reopen the preview
- 2026-12-21T11:14Z agent, iteration 14: Close the preview and open it again (main's new animated text came with Rust changes; the module is rebuilt, so it opens at once)
  - the laptop/desktop choice is now a switch beside the screen, Machine: Laptop / Desktop (it was a knob in the knob panel, which you could not see)
  - signing in: the whole screen, not only the flakes, now grows (to 1.1) and blurs (to 8 pt) as it fades, and the desktop comes in from the same blur to sharp as it settles. Knobs zoom (none, 1.05, 1.1, 1.2, 1.4) and blur (none, 4, 8, 12, 20 pt); hold at lets you stop it at a moment; reduced motion keeps the plain fade
  - your turn: the sign-in zoom and blur, and the Machine switch
- 2026-12-21T11:14Z agent: The GNOME login and lock screen review (gnome-shell's main branch, read file by file). What they handle that our design does not, most important first:
  - 1. Sign-in that asks more than one password: codes, a password that has expired and must be changed now, the questions in sequence with a Back button.
  - 2. Messages from the system shown as text (account locked, expired, attempts left), each kept up long enough to read.
  - 3. An account with no password: ours could never get in (an empty field does nothing).
  - 4. The sign-in service failing: an 'Authentication error' state.
  - 5. Escape during the check cancels it and counts as a failure, so it cannot be used to dodge the limit.
  - 6. Left unattended for 2 minutes, the screen drops back and throws away a half-typed password.
  - 7. After too many failures: our 60 s lockout carries over when another person is chosen; per person or per machine is not decided.
  - 8. Other ways in: fingerprint ('or place finger on reader'), smartcard, a code from a phone.
  - 9. A fuller accessibility menu: high contrast, zoom, large text, screen reader, screen keyboard, sticky/slow/bounce keys.
  - 10. Locking itself: a dim first, a grace period, locking before sleep. We only designed the leaving.
  - 11. Wi-Fi on the lock screen: a network that needs a password asks for it there; ours lists unknown networks with no way to join.
  - 12. Power menu rules: Restart and Shut Down hidden when others are signed in or when not allowed; a warning about unsaved work.
  - 13. Several screens: the scene on each, the field on the main one.
  - 14. A 'Switch user' policy (allowed or not); a hidden people list with a 'Not listed?' name field (for the sign-in screen).
  - 15. Smaller: long names, show/hide the password, the clipboard cleared on lock, typing before the screen is ready kept, right-to-left.
  - What we do that they do not: a countdown lockout, 'Signed in' as text, Left/Right between people, the person named in the field's accessible name, a background that stills on battery.
  - your turn: which of these to design now (I'd suggest 2, 3, 6 and 7 for this round, as states in the entry), and which to leave for later
- 2026-12-21T11:19Z owner: Not sure that's a good icon for ethernet.
  - Locking should play the opposite animation.
  - Right now it's very laggy now that we've added the blur, so we'll have to see how that behaves on a dedicated system, because that's not viable this slow. We might have to revert to just fade if it's not better.
  - I'm not seeing the new animated text logic? Or at least it's still clipping, there should be an option for that now.
- 2026-12-21T11:19Z agent, state: seen
- 2026-12-21T11:20Z agent, state: working on it: the ethernet icon, the lock animation in reverse, the animated time's clipping, and a cheaper blur
- 2026-12-21T11:22Z agent, iteration 15: Ethernet: a Wired icon switch beside the screen when Machine is Desktop, with four to compare: Network (now the default), Cable, Port (the one you saw), Globe
  - locking: Lock again now plays the sign-in backward. The lock screen comes in from grown and blurred to its place while the desktop shrinks back and blurs under it. The flakes do not fly backward; that would need a change in the scene, and I can make it if you want it
  - the lag: the blur was driven by a value sent from the app every frame. It is now set once and the renderer eases it on its own, so there is far less work per frame. The blur itself still costs a full-screen pass, scene included. The blur knob has none, for comparing with the plain fade
  - the animated time's clipping: the option (isClipped) is in the animated number's work, which is being verified and lands on main within the hour; I'll bring it in then and turn the clipping off on the time
  - your turn: the lock animation, the wired icon, and whether the lag is better
- 2026-12-21T11:24Z owner: During the lock animation, the time text appears to be animated in full pixels only, so the animation aliases. We need to support subpixel positioning.
  - The icon: let's go with the "network" icon, with a tooltip.
- 2026-12-21T11:24Z agent, state: seen
- 2026-12-21T11:24Z agent, state: working on it: the network icon with a tooltip first; the time's pixel snapping I'm looking into
- 2026-12-21T11:29Z agent, state: network icon with tooltip done; the time's pixel stepping is in our scene's shader: needs a rebuild, about 3 minutes
- 2026-12-21T11:34Z agent, iteration 16: Close the preview and open it again (a change in the scene's shader; the module is rebuilt)
  - the time no longer steps a pixel at a time: the scene drew it from a picture placed at whole pixels; it now places and samples it between pixels, so it glides as it grows. At rest it is as sharp as before
  - the time now blurs with the rest of the screen during the move (before, it stayed sharp)
  - locking: the flakes now fly backward too, so the whole move plays in reverse
  - the lag: the zoom was growing the gold scene itself, and a scene that changes size every frame starts over every frame (new textures each frame). Now only the interface grows and blurs; the scene makes its own move under it, as it did before. This should be much lighter
  - Ethernet: the network icon, with the tooltip 'Ethernet: Connected' (the switch is gone)
  - your turn: the sign-in and lock moves, and whether the lag is gone
- 2026-12-21T11:37Z owner: That's much better, but the flakes animation is too dramatic. Also, the animation curve feels wrong. I want something much smoother.
- 2026-12-21T11:37Z agent, state: seen
- 2026-12-21T11:37Z agent, state: working on it: a gentler flight through the flakes and a smoother curve
- 2026-12-21T11:38Z agent, iteration 17: Smoother and calmer (no rebuild needed: it is already on your screen)
  - the curve: the screen, the desktop and the blur now move together on one exact sine ease in-out, over 1 s instead of 0.7 s. Before, the screen was on a spring that starts quickly, the flakes on a different ease, and the blur on a third, shorter one
  - the flakes: the flight through them is gentler, travel 0.4 against 1 before
  - two switches beside the screen to compare: Sign-in curve (sine in-out, cubic in-out, ease out, spring (before)) and Flight through the flakes (gentle, short, first design, long). The length stays in the knob panel (signIn: 0.7 to 1.5 s)
  - your turn: the curve and the flight
- 2026-12-21T11:47Z owner: The flake get distorted during the animation. Could we not? But instead increase the Z distances, to give a feeling of acceleration (but without changing their shape).
- 2026-12-21T11:47Z agent, state: seen
- 2026-12-21T11:47Z agent, state: working on it: flakes keep their shape during the move, and fly further instead; needs a rebuild, about 2 minutes
- 2026-12-21T11:49Z owner: Also, a different option will be for users to just show their wallpaper, or a blurred version of their wallpaper as background. In which case, choosing such user should change the background.
  - The enter animation will also be different when it's the same background.
- 2026-12-21T11:49Z owner: For the underlying desktop: show the option with the black bar and rounded corner on the wallpaper, that's what we're going for anyway.
  - Also, we should have similar rounded corners here.
- 2026-12-21T11:51Z agent, iteration 18: Close the preview and open it again (a change in the scene; the module is rebuilt)
  - the flakes keep their round shape during the move: they only grow as the camera nears them, no more streaks
  - the camera travels much further, 1.6 instead of 0.4, on the same sine in-out curve, so they rush past
  - beside the screen: Flight through the flakes (0.4, 1, 1.6, 2.4, 3.2) to tune the distance, and Flakes during the move (keep their shape, or streak as before)
  - your turn: the flight
- 2026-12-21T11:57Z owner: 1. Please take into account my other messages.
  - 2. Yes that's better for the flakes. But the animation curve is still off. Please look up standard animation curves for good feelings in apps, because this is really bad. The start should be SMOOTH and the end as well. Like a very soft landing.
- 2026-12-21T11:57Z agent, state: seen
- 2026-12-21T11:57Z agent, state: working on it: reading all your messages again, and a softer start and landing
- 2026-12-21T12:00Z agent, state: working on it, in order: the curve (rebuilding, about 2 minutes), the desktop with the black bar and rounded corners under it, then each person's own wallpaper or a blurred one as the background
- 2026-12-21T12:04Z agent, iteration 19: Iteration 19: a soft landing, the desktop with the black bar, and each person's own wallpaper. Close the preview and open it again (the scene changed).
  - The curve: the whole sign-in now follows one Bézier, 0.5, 0, 0.1, 1 over 1.2 s: it starts as gently as a standard ease-in-out, then spends most of its time slowing down, a long soft landing. The flight through the flakes was on its own S-curve until now; it takes the same curve, so the flakes, the interface, the desktop and the blur all arrive together. The switch 'Sign-in curve' holds the standard ones to compare: quart in-out (both ends very soft), CSS ease-in-out (0.42, 0, 0.58, 1, the platforms' default) and the sine in-out from before. The length is the knob 'signIn'.
  - Underneath: the desktop now has the black bar and 16 pt rounded corners. The lock screen sits under a black band as tall as that bar, with the same rounded corners, so the two line up at sign-in; the switch 'Lock screen top' puts it back over the whole screen.
  - Backgrounds: two new choices, 'Their wallpaper' and 'Their wallpaper, blurred'. Each person has their own (a stand-in picture in their color, there are no photographs in the prototype); choosing another person crosses to theirs, and the desktop behind shows the same one. Over the same background, sign-in has no flight: the background stays put, the interface leaves, and a blurred wallpaper comes into focus as the desktop. A new entry beside this one shows the three people sharp, blurred and on their desktop.
  - your turn: does the landing feel soft now, and is this the right reading of the wallpaper option?

## Done when

- [ ] The focused canvas opens from this task with the lock screen's entry, and the first iteration is in the owner's inbox
- [ ] The owner's remarks are answered one by one in the thread, each settled remark copied into the log in the owner's words
- [ ] The owner has said the design is right; the entry, the commit and the values chosen are in the log
- [ ] Only then: checks, a workflow run, and the work reported for landing

## Log

- 2026-12-21T08:42Z preview: canvas kit/t310-lock: Lock screen (compare)
- 2026-12-21T08:43Z Created at the owner's request; the preview names the branch kit/t310-lock and the entry 'Lock screen (compare)'. An agent is setting up: its worktree on that branch, the first iteration in the thread. The main checkout's native module is being rebuilt at main's head so that the first press needs no build. A change to the scene's Rust or shader is a rebuild of a few minutes; the agent is asked to turn values the owner tunes into live controls.
- 2026-12-21T08:43Z started
- 2026-12-21T08:46Z Set up the round: branch kit/t310-lock from origin/main (eac9896d) in the agent's worktree.
  - The worktree's native module is cloned from the main checkout's (same Rust inputs), so a press on Open Preview needs no build.
  - The entry 'Lock screen (compare)' drawn off screen from the worktree at scale 2: layout D over the gold in the chosen person's color, as on main.
  - Iteration 1 posted: the lock screen as it is on main.
- 2026-12-21T09:07Z Owner, 2026-12-21 08:59Z, in the thread (four remarks):
  - 'Time text is still too white, we don't see enough the interaction with the elements.'
  - 'I don't like the sizes of items in the top right. We should pull the avatars out, so that the bar can be smaller (and match avatars), and have the controls have the same y margin as they have x margin.'
  - 'The center control (avatar, name, password box) are too high. They should be centered within the space under the time.'
  - 'Also, in the case when the person is not "signed in", the white space where that text should be is weird. Let's either reclaim that space when it's not there, or let's try having it under the input.'
  - Done: iteration 2 (18aca62c) the person and field centered under the time, and a switch for 'Signed in' (under the field, or under the name with its space taken back); iteration 3 (39d3a071) the other people outside the bar, bar and pictures 32 pt, icons as far from the bar's ends as from its top and bottom; iteration 5 (0db0b23d) the time's lighting (below).
- 2026-12-21T09:07Z Owner, 2026-12-21 09:03Z, in the thread: 'Much better for the layout. Wifi is probably going to be an icon, so users can click an have a menu to pick a network. So it might be only the battery to the left of the buttons.'
  - Layout (centering, the bar) settled by that remark. Wi-Fi done in iteration 4 (b088a8ae): a button with a menu of networks, the battery alone before the buttons.
- 2026-12-21T09:07Z Iteration 5 (0db0b23d): the gold's lighting of its shape is now five scene parameters (timeTint, timeShade, timeLight, timeGlow, timeContrast; Rust defaults are T232's 0.28 / 0.3 / 0.95 / 0.6 / 4.5, so nothing else changes), exposed as knobs in the live entry.
  - The entry now uses 0.6 / 0.1 / 0.7 / 2 / 1.5: the 4.5:1 contrast floor was what lifted the time to near white.
  - One native build in the worktree (its own target folder); the owner is asked to reopen the preview. Still to do in phase 2: docs/scenes.md lists the five parameters.
- 2026-12-21T09:30Z Owner, 2026-12-21 09:22Z, in the thread: 'That's much better. We're getting somewhere. More things:
  - Let's use our new fancy animated text effect on the time.
  - The margin around the battery are a bit weird. Should be a little more space to the left, and a little less to the right.
  - The color of the background should transition smoothly when changing profile, and profile picture/text should cross-blurfade.'
  - Done: iteration 6 (1635f44b) the battery 12 pt before, 4 after (8 to the Wi-Fi button); iteration 7 (79b7b7f4) the time is the animated number (changed digits roll up with a blur fade; the live entry's clock moves a minute every 3 s, knob 'clock'); iteration 8 (cfaf017a) the picture and name cross with a blur fade, 300 ms ease out, 'Signed in' under the field the same; iteration 9 (22bd1cbb) the scene eases a change of color over colorLength (0.6 s) in Oklch, a native rebuild (90 s).
  - Owner, 09:25Z: 'What do you mean by "waiting for"? Should I wait?' Answered: no need to wait, it names what is needed next.
- 2026-12-21T09:52Z Owner, 2026-12-21 09:47Z, in the thread: 'That's pretty good. We're adding a standard crossfade component, so that we can move the centered controls to that.
  - Let's add icons to the items in the power dropdown.
  - I'm not sure that's the right icon for accessibility.
  - Are the avatars exactly the same height as the bar? Because of the color, they read as bigger. Could we maybe have a little grey circle around them, that switches to accent color when selected? (Show current user too).'
  - Done: iteration 10, 7835dc62 (power menu icons moon / rotateCw / power; accessibility personArmsSpread, was hand) and fc4bd814 (everyone in the row, chosen included; 24 pt picture in a 2 pt ring, 32 pt in all; ring white/35, accent when chosen; otherPeople.tsx renamed barPeople.tsx).
  - The crossfade component: the person and field move to it once it exists (not built here).
- 2026-12-21T10:35Z Iteration 11 (68a95cc7): main merged (CrossFade on main, a9c54312, D214); the chosen person crosses with CrossFade (contentKey the person's id, 300 ms) in place of the hand-written keyed fade. 'Signed in' under the field still appears and leaves with its own blur fade.
  - Owner, 09:53Z, in the thread: 'That's pretty good! Are we using standard dropdown components for the power menu? The icon placement looks off.' Answered: it is the library's Menu, drawn off screen identical to the File menu; asked what looks off.
- 2026-12-21T11:10Z Owner, 2026-12-21 11:04Z, in the thread: 'When we remove the "signed in", it moves to the right as part of the animation and looks glitchy. Might be a problem with the underlying component? investigate. / Also, the +X pill to overflow avatars could be a circle with the same size as an avatar. / Battery needs to be optional for desktops, and wifi could be replaced with just an non-clickable ethernet icon. / Also: do a review of the gnome code for their login screen and see if we're forgetting some cases. / For the animation on sign in, it's not just the flakes, but everthing that should zoom in. Also, let's add some blur to that zoom in fade in/out.'
  - 'Signed in' sliding: the line under the field re-centered as its text left; made as wide as the field. Iteration 12 (b970e409).
  - '+n' as a ringed circle the size of a picture: iteration 12 (b82cbcd9).
  - Desktop bar (no battery, a plain wired icon): iteration 13 (c1252f75).
- 2026-12-21T11:14Z Owner, 2026-12-21 11:09Z, in the thread: 'I don't see the laptop/desktop choice? Also, I think a new version of the animatedtext component was shipped on main, can you pull it?'
  - The choice was a knob; now a Machine switch beside the screen. Main merged (f6685701), the module rebuilt in the worktree (178 s).
  - Sign-in zoom and blur (11:04Z remark): the whole screen grows to 1.1 and blurs to 8 pt as it fades; the desktop comes in from the same blur. Iteration 14 (d5b1b60d).
  - GNOME login/lock screen review posted in the thread: 15 cases ranked; asked which to design now.
- 2026-12-21T11:22Z Owner, 2026-12-21 11:19Z, in the thread: 'Not sure that's a good icon for ethernet. / Locking should play the opposite animation. / Right now it's very laggy now that we've added the blur, so we'll have to see how that behaves on a dedicated system, because that's not viable this slow. We might have to revert to just fade if it's not better. / I'm not seeing the new animated text logic? Or at least it's still clipping, there should be an option for that now.'
  - Four wired icons to compare; reverse animation on lock; blur no longer driven per frame. Iteration 15.
  - The clip option is on the animated number's branch (T283), not on main yet; the coordinator lands it within the hour, then it is merged here.
- 2026-12-21T11:34Z Owner, 2026-12-21 11:24Z, in the thread: 'During the lock animation, the time text appears to be animated in full pixels only, so the animation aliases. We need to support subpixel positioning. / The icon: let's go with the "network" icon, with a tooltip.'
  - Settled: the network icon with the tooltip 'Ethernet: Connected' (72ca0a49).
  - The pixel stepping was ours: the gold placed the time's mask at whole pixels. Now sampled between pixels; the time also blurs with the interface during the move; locking runs the flakes backward (gold.wgsl, gold.rs, scene.rs; rebuilt in the worktree).
  - Found while doing it: the zoom of iteration 14 scaled the scene, whose size then changed every frame and rebuilt its textures each frame, likely the lag of 11:19Z. Now only the interface zooms. Iteration 16.
- 2026-12-21T11:38Z Owner, 2026-12-21 11:37Z, in the thread: 'That's much better, but the flakes animation is too dramatic. Also, the animation curve feels wrong. I want something much smoother.'
  - One exact sine in-out curve (cubic-bezier 0.37, 0, 0.63, 1) over 1 s for the screen, the desktop and the blur; travel 0.4. Switches to compare. Iteration 17.
- 2026-12-21T11:51Z Owner, 2026-12-21 11:47Z, in the thread: 'The flake get distorted during the animation. Could we not? But instead increase the Z distances, to give a feeling of acceleration (but without changing their shape).'
  - The streak is a scene parameter (streak, 0 here); travel 1.6; switches for both. Rebuilt in the worktree. Iteration 18.
- 2026-12-21T11:57Z Owner, 2026-12-21 11:49Z, in the thread (two messages I missed at first): 'Also, a different option will be for users to just show their wallpaper, or a blurred version of their wallpaper as background. In which case, choosing such user should change the background.' / 'For the underlying desktop: show the option with the black bar and rounded corner on the wallpaper, that's what we're going for anyway.'
  - Owner, 11:57Z: '1. Please take into account my other messages. 2. Yes that's better for the flakes. But the animation curve is still off. Please look up standard animation curves for good feelings in apps, because this is really bad. The start should be SMOOTH and the end as well. Like a very soft landing.'
  - Flakes keeping their shape and flying further: settled ('Yes that's better for the flakes'), iteration 18 (75510bcb).
- 2026-12-21T12:04Z Iteration 19 (commit 6c58114e) answers the owner's 11:49Z and 11:57Z messages; not yet settled.
  - Owner, 11:57Z: 'the animation curve is still off ... The start should be SMOOTH and the end as well. Like a very soft landing.' The whole sign-in now takes one Bézier, 0.5, 0, 0.1, 1, over 1.2 s; the gold's flight takes it too (a scene parameter, enterX1..enterY2). Others to compare: quart in-out, CSS ease-in-out, sine in-out.
  - Owner, 11:49Z: 'For the underlying desktop: show the option with the black bar and rounded corner on the wallpaper ... we should have similar rounded corners here.' The desktop behind has the black bar and 16 pt corners; the lock screen sits under a black band of the bar's height with the same corners (switch 'Lock screen top').
  - Owner, 11:49Z: 'a different option will be for users to just show their wallpaper, or a blurred version of their wallpaper as background. In which case, choosing such user should change the background. The enter animation will also be different when it's the same background.' Backgrounds 'Their wallpaper' and 'Their wallpaper, blurred': a stand-in picture per person, crossed on a change of person, the same on the desktop; no flight over it, and a blurred one comes into focus. New entry: 'Lock screen: each person's own wallpaper, sharp and blurred (compare)'.
  - One rebuild of the native module (160 s).
