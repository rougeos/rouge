---
id: T194
title: Desktop: overlays for a system change (volume, brightness and the like)
status: done
owner: t194-overlays
area: kit
created: 2026-12-18
updated: 2026-12-23T23:20Z
preview: canvas kit/t194-unified-overlays: Desktop: overlays and now playing as one (try); Desktop: overlays and now playing as one, in stills (try); Desktop: overlays and now playing as one, every overlay (try)
---

## Goal

The owner, 2026-12-18: "To add to what we'll need: - UI for all the status bar controls. - UI for overlays (audio change, brightness change, etc)."

This task is the second item:

the overlay the desktop shows when a system value is changed from the keyboard or a device (the sound's volume and mute, the screen's and the keyboard's brightness, the microphone's mute, an output device that changed, caps lock, a disc ejected),

drawn by the shell above every window, full screen apps included, and never taking the focus.

## Choice

The overlay that reuses the now-playing motion is on main since 2026-12-21 (task T344). In your canvas it is under Prototypes: 'Desktop: overlay with the now-playing motion (compare)'; T344's Open Preview shows it alone.

You said of it then: 'That's pretty good! Let's go with this for now.'

Is that also the answer here: every system overlay (volume, brightness, keyboard light, microphone, output device, caps lock) is that pill, growing out of the bar with the now-playing motion?

If yes, the next step is the real overlay as a piece of the desktop on our compositor, with made-up values first.

1. Yes: that pill for every system overlay; build it as a piece of the desktop
2. Yes for volume and brightness; show me the other four in that form first
3. Not yet (I'll write what to change)

Lean: 2

## Answer

- 2026-12-22T13:40Z option 2: Yes for volume and brightness; show me the other four in that form first; Also: we will need to build this as a unified system with the now playing, as they are mutually exclusive.

## Thread

- 2026-12-22T14:02Z agent, iteration 1: Iteration 1: the six overlays in your pill, and the overlays and now playing as one system in the middle of the bar.
  - The middle holds one thing at a time: nothing, the indicator, or the pill. A change takes the middle for 1.5 s after the last change (2 s for words), then gives it back to what holds it by then.
  - Recommended hand-over: the item becomes the pill (the panel's motion: the pill grows out of the item's box, the item fades into it). Switch: the item steps aside instead.
  - Panel out (hover, or Panel: Held out): the change shows in the panel's lower row in place of the position. Switch: it waits for the panel to close.
  - The four new ones: keyboard light (a level), Microphone On/Off, Caps Lock On/Off, the output device's name. Same pill, same width, icon in the same place.
  - To try: Playing, then Volume Up, Hold Volume Up, Volume then Brightness, Caps Lock, Output; Panel: Held out, then Volume Up; Next or Nothing while the pill shows. Both screens, the notch included.
  - Not verified: the live motion itself (I can only render held moments off-screen), and the reduced-motion switch live.
  - your turn: is 'the item becomes the pill' the right hand-over, and do the four new overlays read as one family with volume and brightness?
- 2026-12-22T15:22Z owner: I'm not sure why, but the now playing previous/next tracks (without notch) looks glitchy. Could we maybe have the title and artist as two different crossblurfade so that they don't animate when one doens't change?
- 2026-12-22T15:22Z agent, state: seen
- 2026-12-22T15:22Z agent, state: working on it: the title and the artist each in their own cross-blur-fade, in this entry
- 2026-12-22T15:23Z agent, iteration 2: Iteration 2: the title and the artist now each have their own cross-blur-fade (the standard CrossFade, held), in the bar and in the panel.
  - Next goes Salt and Cedar, then Tidewater (same artist: only the title changes, the artist stays still), then another artist (both change).
  - One thing I can't remove this way: the item stays centered in the bar, so when the title's width changes the artist beside it moves sideways at once. If that is part of the glitch, I can pin the item's width while it changes, or put the artist first.
  - Not verified: the live cross-fade itself (I only render still frames).
  - your turn: is Previous / Next calm now, and is the sideways move of the artist acceptable?
- 2026-12-22T15:24Z owner: I think there's something glitchy with the core crossblurfade control, or with our layout: when the title changes, it's width changes instantly instead of animating.
  - Also, I think you misunderstood when I said the overlays and now playing needed to be one system: I don't want to have the now playing disappear when an overlay appears, and I want to keep the previous anmation of overlays starting from 50% width.
  - But expanding now playing should be exclusive with the overlay.
- 2026-12-22T15:24Z agent, state: seen
- 2026-12-22T15:25Z agent, state: seen; working on it: the indicator stays in the bar, the pill grows from half its size again, only the panel and the pill exclude each other; the title's width animated
- 2026-12-22T15:28Z agent, iteration 3: Iteration 3, after your note of 15:24 (sorry for the misreading).
  - The indicator now stays in the bar whatever happens, and every overlay grows from half its size, as you accepted. The 'item becomes the pill' motion and its switch are gone.
  - What excludes each other is the space under the bar: the panel or the pill, never both.
  - A change with the panel out shows in the panel's lower row, in place of the position (switch: it waits until the panel has gone, then the pill).
  - The pointer over the item while the pill shows: the pill goes back at once, and the panel comes out once it has gone (0.3 s).
  - Around the notch, a new track's title waits for the pill to go back.
  - Title width: the title and the artist each have their own cross-blur-fade, and each box now takes its new width on the control's spring instead of at once (it was set to jump; the control itself animates by default).
  - To try: Playing, then Volume Up and Next together; hover the item while the pill shows; Panel: Held out, then Volume Up.
  - Not verified: the live motion (I only render still frames).
  - your turn: is the panel / pill exclusion right as described, and does Previous / Next look smooth now?
- 2026-12-22T15:29Z owner: - The layout change on text change is still instant. I said I wanted it animated.
  - The expand now playing animation is completely different in Notch mode, there's no reason why. It should be the same code.
- 2026-12-22T15:29Z agent, state: seen
- 2026-12-22T15:30Z agent, state: seen; looking at the width on a text change and the notch's expansion
- 2026-12-22T15:36Z agent, iteration 4: Iteration 4, after your note of 15:29.
  - Width on a title change: it now moves. Only the cross-fade's own box was on a spring before; the boxes around it (the title's place, the item, its centering) jumped. Now they all follow the cross-fade's spring (0.35 s, bounce 0.15), so the text's edge, the artwork and the level slide. In the panel too.
  - Notch: the panel now comes out and goes back with the same code as the bar (one shared piece for the item and the two sides) and the same 0.3 s spring and fades. Before, the notch used its own eased curve with a fade to black.
  - Stills: a new last row shows the panel coming out in the bar and around the notch side by side.
  - To try: Previous / Next on the 1440 screen, then hover the item on both screens.
  - Not verified: the live motion; I can only render still frames. Your older now-playing and notch entries are unchanged.
  - Your turn: does the title change slide smoothly now, and does the notch's panel feel the same as the bar's?
- 2026-12-22T15:39Z owner: The text change move is still glitchy. Analyze it frame by frame if you must.
  - The notch transition is good.
  - Let's try using filled icons for the speaker/brightness/keyboard/mic/screen.
- 2026-12-22T15:39Z agent, state: seen
- 2026-12-22T15:39Z agent, state: seen; analyzing the text change frame by frame, filled icons next
- 2026-12-22T15:50Z agent, iteration 5: Iteration 5.
  - Text change, frame by frame (recorded on the build machine):
  - What was glitchy: the title's box did widen on the spring, but the artist jumped to its new place on the first frame, and a clip around the title wiped the new text in and cut the old one.
  - Now: the artist and the level slide with the title, nothing is clipped, and an artist that does not change does not fade. Checked frame by frame on five track changes.
  - Filled icons: speaker, sun, keyboard, microphone, and the four output devices (laptop, headphones, speaker, display). Caps Lock On is the filled arrow and Off the outlined one, in place of the dim icon (my proposal). The ones the icon set lacks are drawn in the prototype for now.
  - To try: Previous / Next on the 1440 screen; the every-overlay entry for the icons.
  - Your turn: is the title change smooth now, and do the filled icons work, the crossed-out microphone in particular?
- 2026-12-22T15:53Z owner: Ok that's much better. Ship it.
- 2026-12-22T15:53Z agent, state: seen
- 2026-12-22T15:53Z owner: We can remove the other overlay explorations.
- 2026-12-22T15:53Z agent, state: seen; design settled
- 2026-12-22T15:54Z agent: Noted, thank you. One thing so it is not a surprise: the fix for the jumping width is in this prototype only. The same fix in the framework's cross-fade, so that other cross-fades stop jumping too, is its own task, T532.
- 2026-12-22T15:57Z owner: Ok. Sounds good.
- 2026-12-22T16:07Z agent, state: seen

## Done when

- [x] The list of overlays and one design for all of them (where on the screen, the size, the material, how long it stays, how it updates while a key repeats; no entrance animation unless the owner asks),
  - compared with macOS's old centered square and its newer small one, shown in a canvas entry for the owner to choose
- [x] The chosen design built as a shell piece with made-up values in the canvas's desktop prototype; it never takes the focus or a click; what it needs from the base system listed for the OS coordinator

## Log

- 2026-12-18T11:11Z assigned: kit coordinator
- 2026-12-18T12:13Z assigned: overlays agent
- 2026-12-18T12:14Z Given to an agent, first item: a canvas entry with candidate overlay designs and made-up values, for the owner to choose. Branch kit/t194.
- 2026-12-18T12:15Z started
- 2026-12-18T12:20Z Branch kit/t194: SystemOverlay (apps/prototypes/desktop/systemOverlay.tsx) in three boxes,
  - two canvas entries (systemOverlay.canvas.tsx: the screen with four candidates and ten changes, and every change over a bright and a dark wallpaper), and a behaviour check in the prototypes part (overlay_checks).
  - Running tsc and the structure test on the remote machine.
- 2026-12-18T12:22Z Remote checks at 643bdbde: tsc and the structure test pass; both entries snapshot with no error;
  - the overlay check passes (8 PASS: each box a status, live-polite, named with its value, nothing focusable or exposed inside, Tab skips it, a press takes nothing).
  - Unmarked push made for the workflow run.
- 2026-12-18T12:41Z First workflow run 50294452632 (4e6290e1) passed on arm64; its pictures showed both entries cut at 1,096 pt (a snapshot's window is 1940 by 1100).
  - Notes moved beside the screen, the classic square's cases moved to a third entry; pushed for a new run.
- 2026-12-18T12:58Z Workflow run 50297427707 on 417b78bc passed (arm64: build, unit-pictures, conformance, behaviour-1 with the prototypes part and overlay_checks, behaviour-2).
  - Looked at the three entries' pictures, light and dark, scale 1: all legible over both wallpapers; D's capsule is the faintest against its own bar in dark.
  - Missing icons: a keyboard with a light (keyboard used), a caps lock glyph (arrow-big-up-dash used). First item ready for the coordinator's review; the owner's choice is next.
- 2026-12-18T12:59Z First item landed on main as d66350cc (run 50297427707 read: arm64 green; merged tree type-checked).
  - Three entries under Prototypes / Desktop in the canvas; the canvas restarted to load the new file (healthy, 162 entries).
  - Looked at on the Mac's renderer: the top pill over the desktop in dark, the classic square over both wallpapers in light. The agent recommends B (the pill above the dock).
  - Missing icons: a keyboard with a light, a proper caps lock glyph. Not verified: that a press goes through the overlay to the window under it (the prototype only shows the overlay takes nothing).
  - For the OS coordinator, what the shell piece needs: the volume, brightness, keyboard light, microphone and eject keys delivered to the shell with repeat, also under a full-screen app;
  - the sound server's volume, mute and default output with change notices; the screen's and keyboard's brightness with the right to set them;
  - the caps lock state; a shell layer above every window with an empty input region.
- 2026-12-18T12:59Z asked: Which overlay for a system change (volume, brightness, keyboard light, microphone, output device, caps lock)?
  - All four are in the canvas under Prototypes / Desktop: 'Desktop: system change overlay (compare)' has a Design switch and a Change switch;
  - two more entries show every change over a bright and a dark wallpaper. None has an animation; each stays 1.5 s after the last change, and a repeating key moves the level in place.
  - (1: B: a pill above the dock (232 by 44 pt), near the keys and clear of the menus and notifications; where GNOME and Windows 11 put theirs. The agent's recommendation.;
  - 2: A: the same pill under the menu bar at its end, below the status items, as current macOS.;
  - 3: C: the classic centered square (200 by 200 pt) with a large icon and 16 segments, as older macOS. The most legible; covers content.;
  - 4: D: a small capsule in the menu bar itself, in place of the status items. Covers nothing; the smallest to read, and needs the bar.)
- 2026-12-18T12:59Z The OS coordinator took the base system's part into T197 (with the status items' needs): the sound server's volume, mute, default output and microphone mute with change notices;
  - the screen's and keyboard's brightness with the right to set them from the session; that the hardware keys arrive as key events.
  - The compositor's part stays with the desktop: delivering those keys to the shell with repeat under a full-screen app, the caps lock state, and the shell layer above every window with an empty input region.
- 2026-12-18T13:41Z Main's run 50300663009 (on ce514035, which holds the overlay entries) passed on both architectures.
- 2026-12-21T02:07Z reworded: Which overlay for a system change (volume, brightness, keyboard light, microphone, output device, caps lock)?
  - All four are in the canvas under Prototypes / Desktop: 'Desktop: system change overlay (compare)' has a Design switch and a Change switch;
  - two more entries show every change over a bright and a dark wallpaper. None has an animation; each stays 1.5 s after the last change, and a repeating key moves the level in place.
  - (1: B: a pill above the dock (232 by 44 pt), near the keys and clear of the menus and notifications; where GNOME and Windows 11 put theirs. The agent's recommendation.;
  - 2: A: the same pill under the menu bar at its end, below the status items, as current macOS.;
  - 3: C: the classic centered square (200 by 200 pt) with a large icon and 16 segments, as older macOS. The most legible; covers content.;
  - 4: D: a small capsule in the menu bar itself, in place of the status items. Covers nothing; the smallest to read, and needs the bar.)
- 2026-12-22T07:29Z answered: I got another agent to work on a version that re-uses the "now playing" animation. Do you know where that code is? Has it been merged to main?
- 2026-12-22T07:31Z Owner, 2026-12-22, in this task's answer: 'I got another agent to work on a version that re-uses the "now playing" animation. Do you know where that code is? Has it been merged to main?'
  - Answer: yes, it is on main since 2026-12-21 (commit 1a4bb9a1, task T344). The code is kit/apps/prototypes/desktop/grownOverlay.canvas.tsx with nowPlayingGrowth.tsx beside it; the canvas entries are 'Desktop: overlay with the now-playing motion (compare)' and the same 'in stills'.
  - The owner's word on it in T344's thread: 'That's pretty good! Let's go with this for now.' The pill's longer, smoother ends asked for in the same message are T347, waiting on the owner.
- 2026-12-22T07:31Z asked: The overlay that reuses the now-playing motion is on main since 2026-12-21 (task T344). In your canvas it is under Prototypes: 'Desktop: overlay with the now-playing motion (compare)'; T344's Open Preview shows it alone. You said of it then: 'That's pretty good! Let's go with this for now.' Is that also the answer here: every system overlay (volume, brightness, keyboard light, microphone, output device, caps lock) is that pill, growing out of the bar with the now-playing motion? If yes, the next step is the real overlay as a piece of the desktop on our compositor, with made-up values first. (1: Yes: that pill for every system overlay; build it as a piece of the desktop; 2: Yes for volume and brightness; show me the other four in that form first; 3: Not yet (I'll write what to change))
- 2026-12-22T13:40Z answered: option 2 (Yes for volume and brightness; show me the other four in that form first); Also: we will need to build this as a unified system with the now playing, as they are mutually exclusive.
- 2026-12-22T13:40Z The owner answered, 2026-12-22T13:40Z: option 2, "Yes for volume and brightness; show me the other four in that form first", and added: "Also: we will need to build this as a unified system with the now playing, as they are mutually exclusive."
  - So: the pill that grows out of the bar with the now-playing motion is the overlay for volume and brightness. The other four (keyboard light, microphone, output device, caps lock) are shown in that form in a design round before they are accepted. And the overlay and the now-playing indicator become one system, one thing in the bar's center that is either the one or the other: that is designed in the same round, before the real piece is built.
- 2026-12-22T13:47Z assigned: t194-overlays
- 2026-12-22T13:47Z Design round started (overlays and now playing as one): branch kit/t194-unified-overlays from origin/main (b24ca6d9); a new entry in kit/apps/prototypes/desktop/.
- 2026-12-22T14:02Z preview: canvas kit/t194-unified-overlays: Desktop: overlays and now playing as one (try); Desktop: overlays and now playing as one, in stills (try); Desktop: overlays and now playing as one, every overlay (try)
- 2026-12-22T14:02Z Iteration 1 built on kit/t194-unified-overlays (a198bf80, pushed with [skip ci]):
  - Three entries: 'Desktop: overlays and now playing as one (try)' (live, two screens), '..., in stills (try)', '..., every overlay (try)'.
  - New: bar-center.ts (types and every value), useBarCenter.ts (the rules, a controller), barCenter.tsx, barOverlay.tsx, overlayContent.tsx, nowPlayingPosition.tsx (moved out of the panel).
  - The indicator, the notch, the panel and the hover hook take an optional part for the system; their own entries and the T344 entries draw as before (pictures byte for byte, trees equal but for node ids).
  - Type check clean; the three entries rendered off-screen at scale 1 and 2, light and dark, none failed.
- 2026-12-22T15:22Z Owner, 2026-12-22T15:22Z, in the thread:
  - "I'm not sure why, but the now playing previous/next tracks (without notch) looks glitchy. Could we maybe have the title and artist as two different crossblurfade so that they don't animate when one doens't change?"
- 2026-12-22T15:23Z Iteration 2 (d42e8cd9, pushed with [skip ci]), after the owner's 15:22Z note:
  - In this entry the title and the artist each have their own CrossFade (the library's, held), keyed by their own text: a new track of the same artist cross-fades the title only.
  - A new mode of NowPlayingTitle's switch ('separate'), set by this entry only; the now-playing entries keep theirs and draw as before (pictures byte for byte).
  - Type check clean; the entries rendered off-screen at scale 1 and 2, none failed.
- 2026-12-22T15:25Z Owner, 2026-12-22T15:24Z, in the thread:
  - "I think there's something glitchy with the core crossblurfade control, or with our layout: when the title changes, it's width changes instantly instead of animating."
  - "Also, I think you misunderstood when I said the overlays and now playing needed to be one system: I don't want to have the now playing disappear when an overlay appears, and I want to keep the previous anmation of overlays starting from 50% width."
  - "But expanding now playing should be exclusive with the overlay."
- 2026-12-22T15:27Z Iteration 3 (730534d8, pushed with [skip ci]), after the owner's 15:24Z note:
  - The indicator stays in the bar whatever happens; every overlay grows from half its size, as in T344. The hand-over switch and the item's growing into the pill are gone.
  - One system now means the space under the bar: the panel or the pill, never both. A change with the panel out shows in its lower row (or waits, the switch); the pointer over the item while the pill shows sends the pill back, and the panel comes out once it has gone (0.3 s).
  - Around the notch, a new track's title waits for the pill to go back.
  - The title and the artist's CrossFades now take their new width on the control's spring (resize animated) instead of at once.
  - Existing entries unchanged (pictures byte for byte). Type check clean; rendered at scale 1 and 2, light and dark, none failed.
- 2026-12-22T15:30Z Owner, 2026-12-22T15:29Z, on iteration 3:
  - "The layout change on text change is still instant. I said I wanted it animated."
  - "The expand now playing animation is completely different in Notch mode, there's no reason why. It should be the same code."
- 2026-12-22T15:36Z Iteration 4 (4a765a92), after the owner's note of 15:29:
  - Width on a text change: the item's box in the bar's middle and the title's own box now move on the cross-fade's spring (0.35 s, bounce 0.15). Before, only the cross-fade's box sprang; the boxes around it took the new width at once, which is what was seen.
  - The notch: the panel now comes out with the item's code (new shared nowPlayingAway.tsx, used by the bar's item and the notch's two sides) and, in this entry, the bar's 0.3 s spring and fades instead of the notch's eased curve.
  - The owner's existing now-playing, notch and T344 entries render the same pictures and trees as before.
  - Not verified: the live motion (only held frames render here).
- 2026-12-22T15:36Z The width jump the owner saw was not the prototype's setting alone: the cross-fade control animates only its own box, and the boxes around it took the new size at once. Fixed in the round's entry by asking for motion on those boxes; the gap in the control is its own task, T532.
- 2026-12-22T15:39Z Owner, 2026-12-22T15:39Z, on iteration 4:
  - "The text change move is still glitchy. Analyze it frame by frame if you must."
  - "The notch transition is good."
  - "Let's try using filled icons for the speaker/brightness/keyboard/mic/screen."
- 2026-12-22T15:44Z Frame recording of the title change started on the remote build machine (run 20261222-154433-eec4, branch at 2ca7b394: iteration 4 plus test ids only), analysis only, as the coordinator agreed.
- 2026-12-22T15:48Z Frames of iteration 4's title change (remote run 20261222-154433-eec4, Next four times in the 1440 bar):
  - The title's box and the item take the new width on the spring (title 70 to 108 pt, item 199 to 236 pt, about 300 ms), the item re-centering smoothly.
  - The artist jumps: on the first frame its box lands where it ends relative to the new title (+38 pt, then -16 pt), then only drifts; in the second case it sits on the leaving title for about 300 ms. Its fade-truncating wrapper does not follow its parent's spring (a renderer flow question, sent to the coordinator).
  - The title is wiped: the fade-truncating place around the CrossFade clips the arriving text to the box's moving width with a hard edge, and cuts the leaving one as it shrinks.
- 2026-12-22T15:50Z Iteration 5 (dfaabd72), frames confirmed on the remote machine (run 20261222-154829-6634, Next five times):
  - The artist's place and the level now move on the spring with the title's box (for example the artist 1043 to 1062 pt over about 300 ms, no jump); an artist that does not change does not fade.
  - Neither title is clipped any more: each layer keeps its own width while it crosses.
  - Filled icons in the overlay: the set's twins for volume, the sun and the microphone; stand-ins drawn by the twins' rules for the other volumes, the keyboard, the microphone off and the four outputs; Caps Lock On filled, Off outlined (replacing the dim icon, my proposal).
- 2026-12-22T15:53Z Owner, 2026-12-22T15:53Z, on iteration 5: "Ok that's much better. Ship it."
  - The design is settled: entry "Desktop: overlays and now playing as one (try)" with its stills and every-overlay entries, branch kit/t194-unified-overlays at dfaabd72.
- 2026-12-22T15:54Z The design is right (owner, 15:53Z: "Ok that's much better. Ship it."). Handed to verification:
  - Settled remarks, in the owner's words: 13:40Z "Yes for volume and brightness; show me the other four in that form first; [...] we will need to build this as a unified system with the now playing, as they are mutually exclusive." 15:24Z "I don't want to have the now playing disappear when an overlay appears, and I want to keep the previous anmation of overlays starting from 50% width. But expanding now playing should be exclusive with the overlay." 15:22Z and 15:29Z: title and artist cross-fade on their own, the width animated. 15:39Z "The notch transition is good." and "Let's try using filled icons for the speaker/brightness/keyboard/mic/screen."
  - Entry: group Prototypes/Desktop, "Desktop: overlays and now playing as one (try)" with "..., in stills (try)" and "..., every overlay (try)"; branch kit/t194-unified-overlays at dfaabd72; files barCenter*.tsx, bar-center.ts, useBarCenter.ts, barOverlay.tsx, overlayContent.tsx, nowPlayingAway.tsx, nowPlayingPosition.tsx.
  - Values (bar-center.ts): pill 232 by 44 pt, 8 pt under the 28 pt bar, grown from half its size on the 0.3 s spring, bounce 0.15, fades 200/200 at 100 ms (T344); stays 1.5 s after the last level change, 2 s for words, at least 1 s at rest; 16 volume steps; reduced motion: no blur, in 0.1 s, out 0.2 s; text width on spring-settle (0.35 s, bounce 0.15); CrossFade 300 ms; the notch's panel on the bar's grow.
  - Rules (useBarCenter.ts): the indicator always stays in the bar; the panel and the pill exclude each other; a change with the panel out shows in its lower row (alternative: waits); the pointer over the item sends the pill back, then the panel comes out; a change while the pill shows changes it in place.
- 2026-12-22T15:54Z The coordinator read the owner's two lines in the thread, 2026-12-22T15:53Z: "Ok that's much better. Ship it." and "We can remove the other overlay explorations." The design is settled. Next: the other explorations removed (the agent lists them first), pictures, a behaviour check of the bar's middle rules and a recorded check of the title change, then one workflow run and landing. The real shell piece is a task of its own after that.
- 2026-12-22T15:55Z Verification, step 1: the removal list sent to the coordinator before deleting anything.
  - Remove: systemOverlay (3 entries, test app overlay.tsx and its checks), grownOverlay (2 entries, its test app and checks), liquidOverlay's 2 canvas entries.
  - Asked: the liquid overlay is also the only fixture of the renderer's liquid scene and of the drawing-thread binding check; proposed to keep its component, test app and checks.
  - Keep: the three unified entries and the now-playing entries (not overlay explorations).
- 2026-12-22T15:55Z Removal ruled by the coordinator from the agent's list: the system overlay, the grown overlay and the liquid overlay's canvas entries go, with the first two's test apps and checks (the new bar-middle check takes over what still applies). The liquid overlay's component and checks stay as the only fixture of the renderer's liquid scene and of the drawing-thread binding checks; the scene's fate is T536. The now-playing entries are kept: they are not overlay explorations and hold variants the unified entry does not offer.
- 2026-12-22T15:58Z Step 1 done (03d7e30e): the system change overlay and the overlay with the now-playing motion removed with their test apps and checks; the liquid overlay's compare entry removed, its stills entry kept hidden from the canvas's list (the canvas's hidden setting) as the fixture of pill-ends' hand-over check until T536; BAR_PILL owns 232/44/8.
- 2026-12-22T16:09Z Verification: the bar-middle check committed and pushed (fa7f41a2, part bar-center in shard 1), its first run started on the remote machine (20261222-160148-e54a).
  - Waiting since 16:05Z: the remote machine cannot be reached from the Mac (the remote tool: 'the machine cannot be reached'). The run goes on there; I read it when the machine answers.
- 2026-12-22T16:20Z Merged origin/main (e46b1440, clean); the bar-center part renumbered 460 after main's new 450-range (shards check passes: 58 parts in 4 shards). Type check of the merged head clean on the Mac.
  - Step 6: nothing under packages/ changes for an app's author (only the new part's file), so no changes.md entry.
  - The remote run of the check (20261222-160148-e54a) is queued behind others; the coordinator says to wait for it, not use a workflow run.
- 2026-12-22T16:28Z Waiting on the remote machine since 16:05Z: every call of the remote tool fails because the remote session holds its maximum of 64 windows (rex: 'limit reached ... status=409'). Told the coordinator at 16:40Z with the cause; I close no windows of others. The proof job for the merged head is written and waits for the first run to end (one job at a time).
- 2026-12-22T16:42Z First remote run of the bar-center check (20261222-160148-e54a, at fa7f41a2): the title checks pass (no first-frame jump, 3 changes judged; no clipping), and so do the overlay's announced, focus, starts-at-half, comes-to-rest, content-with-pill, press-takes-nothing, leaves and the panel's lower row.
  - Two failures were the check's own: the pointer left on the pill after pressing it held the panel out (as designed: the panel stays under the pointer), and statuses were looked for under an id that is not a node. Fixed in 7b937f0c.
  - The proof job of the merged head (build, type check, bar-center, prototypes, the three entries' pictures at scale 1 and 2 with their checks, pill-ends with the hidden stills, and the title checks on the pre-fix title) started: 20261222-164207-26d1.
- 2026-12-22T16:49Z Merged origin/main again (611c56a6) for the remote tool's new queue (T540). One conflict in nowPlayingTitle.tsx with T342 (one CrossFade, the compare context removed): resolved as main's, with the bar's middle's own mode kept (NowPlayingTextChangeContext: together, the default, or separate). tsc clean on the Mac; shards check passes. Asked the coordinator whether the proof job queued at 7b937f0c is replaced by one at 611c56a6.
- 2026-12-22T16:50Z Proof job of the merged head 611c56a6 submitted on the coordinator's word (20261222-165000-93c1); the one at 7b937f0c stopped.
- 2026-12-22T17:08Z Proof job of 611c56a6 (20261222-165000-93c1) passed its steps:
  - bar-center: 16 of 16 PASS, 12 s (bar-center.exclusive over 354 frames, none with both out).
  - Fail first: on the title as it was before the fix (2ca7b394), title.no-jump and title.unclipped FAIL (the artist's first frame 2.0, 0.41 and 1.95 of its way; the title cut by up to 14.6 pt).
  - prototypes' checks pass; pill-ends at scale 1 and 2 pass with the hidden liquid stills; pictures 0 failed.
  - The pictures' checks found 36 failures in the every-overlay entry (its flat captions read against every panel) and, at scale 2, 4 in the live entry (the second window's close button cut by the screen's edge). Fixed in d987ca22, checks pass locally.
  - bar-center's time added to kit/docs/ci.md. Proof job of d987ca22: 20261222-170801-d1be (every prototype at scale 2 with the suite's checks, the three entries at scale 1, pill-ends, bar-center).
- 2026-12-22T17:18Z Proof of d987ca22 (20261222-170801-d1be) passed, nothing failing:
  - bar-center 16 of 16 PASS in 12 s (exclusive over 352 frames).
  - Every prototype at scale 2 (114 entries, 0 failed) with the suite's checks, window-layout and blur: all pass.
  - The three entries at scale 1: checks pass. pill-ends at 1 and 2 with the hidden liquid stills: pass.
  - Earlier, on 611c56a6: the title checks fail on the pre-fix title (2ca7b394), as they must.
  - Head d987ca22 reported to the coordinator for the one workflow run, on its word.
- 2026-12-22T17:18Z Proof of d987ca22 (20261222-170801-d1be) passed, nothing failing:
  - bar-center 16 of 16 PASS in 12 s (exclusive over 352 frames).
  - Every prototype at scale 2 (114 entries, 0 failed) with the suite's checks, window-layout and blur: all pass.
  - The three entries at scale 1: checks pass. pill-ends at 1 and 2 with the hidden liquid stills: pass.
  - Earlier, on 611c56a6: the title checks fail on the pre-fix title (2ca7b394), as they must.
  - Head d987ca22 reported to the coordinator for the one workflow run, on its word.
- 2026-12-22T17:18Z Second remote proof (170801-d1be) passed with nothing failing: the bar's center part 16 of 16 in 12 s (pill and panel never out together over 352 frames), all 114 prototype entries at scale 2 with their picture checks, the round's three entries at scale 1; both title checks fail on the title from before the fix. The two picture failures seen on the Mac do not happen on Linux. The coordinator gave the go for the one workflow run, on the head merged with main.
- 2026-12-22T17:23Z Merged origin/main (df6ed695) on the coordinator's word and pushed without [skip ci]: workflow run 51121165739, queued at 17:19Z.
  - Two picture failures seen only on the Mac's renderer (not on Linux) sent to the coordinator for a task on the Mac's text metrics.
- 2026-12-22T17:42Z Workflow run 51121165739 on df6ed695: success, every arm64 job green (build 4m10s, conformance 10m35s, unit-pictures 7m50s, behaviour 1-4 8m56s to 10m01s, the shards check). bar-center ran in behaviour-1: 16 of 16 PASS, 'part bar-center took 12 s', exclusive over 437 frames. x86_64 and macOS not run on this branch (nothing architecture-specific, no Rust). Reported to the coordinator for landing.
- 2026-12-22T17:43Z Landed on main as 28d3218c, on run 51121165739 (head df6ed695, the branch merged with main; every arm64 job green). The coordinator read five test logs: 0 FAIL, 0 UNJUDGED; the bar's center part, 16 of 16 in 12 s: the title does not jump and is not cut, the overlay starts at half width and comes to rest, its content moves with the pill (0.016 pt apart at most), and over 437 frames the pill and the panel are never out together. Stays open until main's next run has seen it. Next: the overlay as a real shell piece, a task of its own.
- 2026-12-22T18:16Z checked: The list of overlays and one design for all of them (where on the screen, the size, the material, how long it stays, how it updates while a key repeats; no entrance animation unless the owner asks),
- 2026-12-22T18:16Z checked: The chosen design built as a shell piece with made-up values in the canvas's desktop prototype; it never takes the focus or a click; what it needs from the base system listed for the OS coordinator
- 2026-12-22T18:16Z done
- 2026-12-23T23:20Z A question for the bar's own round, from T606: what happens when the menus reach the middle of the bar, on a screen with no camera housing?
  - The now playing item is centered and up to 380 pt wide, so a long menu list runs under it. In T606's entry, 16 menus end at 930 pt of 1480, past where the item starts.
  - T606 hides the item in that case, for its round only (the coordinator, 2026-12-23). Nothing on T194 or T313 settles it.

## Result

One overlay for volume, brightness and the like, coming out of the bar's center, and exclusive with the expanded now playing.

The owner settled it in the task's thread: the overlay grows from half its width and the now playing indicator stays in the bar while it shows; expanding now playing and the overlay exclude each other; the title and the artist change as two cross-fades. Then: "Ok that's much better. Ship it." and "We can remove the other overlay explorations."

Landed as 28d3218c on run 51121165739 (16 lines of the bar's center pass). Main's run 51129720537 on bacd3199, read by the coordinator: every job green on both architectures; 717 picture lines, 252 conformance lines and the four behaviour shards pass with nothing failing; the only unjudged lines are the parts that run under our compositor on x86_64, which never gets one there (kit/docs/ci.md). The coordinator looked at the stills from the Mac's renderer.

It is a prototype over made-up values. The real piece, with what it needs from the base, is T555.
