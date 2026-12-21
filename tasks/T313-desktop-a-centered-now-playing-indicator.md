---
id: T313
title: Desktop: a centered now-playing indicator in the black bar (prototype)
status: in-progress
owner: now-playing prototype agent
area: kit
created: 2026-12-21
updated: 2026-12-21T11:30Z
preview: canvas kit/t313-now-playing: Desktop: now playing around a notch (compare); Desktop: now playing in the black bar (compare); Desktop: now playing in the black bar, every state (compare); Desktop: now playing in the black bar, a 1280 pt screen (compare)
---

## Goal

The owner, 2026-12-21:

"Idea to prototype: with the black menu/status bar, let's imagine what a centered 'now playing' indicator could look like."

"(Taking inspiration from the overlays too)."

A prototype in the canvas, as a design round (kit/docs/design-rounds.md): candidates for an indicator in the middle of the black bar that shows what is playing, in the manner of the overlay that comes out of the black bar (T226). The owner looks in the focused canvas from this task and answers in its thread; nothing is checked or landed before the owner says which direction is right.

## Thread

- 2026-12-21T09:30Z agent, iteration 1: Three rough candidates for a now-playing indicator in the middle of the black bar, live on the desktop, then every state side by side, then on a 1280 pt screen.
  - A. In the bar: an item like a menu title, with the artwork, the title, the artist and a tiny live level; a press drops a black panel joined to the bar.
  - B. A tab from the bar: the bar's black comes down 12 pt in the middle with the artwork, the title and a progress line; it narrows when paused, goes back into the bar when nothing plays, and grows into the panel when pressed.
  - C. A line on the edge: the title alone in the bar and the position as a thin line along the bar's lower edge; a press drops a pill apart from the bar, like the volume overlay.
  - Try them with the Candidate switch, Previous, Next and Play or Pause, and press the indicator.
  - Waiting for: which direction, and what to change.
- 2026-12-21T09:32Z owner: The "in the bar" option is not bad. We need to blurfade when the text changes, and flip the album art like Apple does, and we need to fade-truncate the end of the title/band name if too long.
- 2026-12-21T09:32Z agent, state: seen
- 2026-12-21T09:34Z agent, iteration 2: A track change now flips the artwork over and blur-fades the text; a long title or artist fades out at its end.
  - Flip: the old artwork turns away to its edge (160 ms) and the new one turns in from the other edge (160 ms), drawn with perspective.
  - Text: the new title and artist blur-fade in where the old ones blur-fade out (0.3 s), with no travel.
  - Long text: the title or the artist fades out over its last 16 pt instead of an ellipsis. The title takes up to 62% of the width, the artist the rest.
  - To see it: press Next in the first entry; Long title shows the fade. The second entry holds a moment of the flip. All three candidates share this, A included.
  - Waiting for: what to change next, or which direction.
- 2026-12-21T09:39Z owner: Ok, multiple things:
  - 1. For the spec: the flip should only be when the art changes.
  - 2. The blurcrossfade is a good effect, we should have a standard control for this, other than animated number.
  - 3. The option I like is A, and we can go with this for now, but we'll need a special case for macbooks with notches. Can you prototype that case? Maybe more a dynamic island kind of feel, where we show the art on the left of the notch and the visualizer on the right, and when the song changes it expands for just a little bit under the notch so that we can see the title or something?
  - We'll need the visualizer to be real, not just a stack animation.
- 2026-12-21T09:39Z agent, state: seen
- 2026-12-21T09:39Z agent, state: working on it: the flip only when the artwork changes, then the notch case (a new entry)
- 2026-12-21T09:45Z agent, iteration 3: Iteration 3, after your note of 09:39.
  - The notch: a new entry, the first in the preview, "Desktop: now playing around a notch". It is a 14-inch laptop's screen (1512 by 982 pt) with a 200 pt notch in the middle of the bar.
  - The artwork sits just before the notch and the level just after it, so the title is not in the bar at all.
  - On a track change, the black under the notch grows down 40 pt and a little wider, joined to the bar, shows the new title and artist for 3 s, then goes back up. It moves on a spring with no bounce; the text comes in with the blur fade.
  - A press on either side opens the panel, joined under the notch.
  - The switch "Notch outlined / As it is seen" draws the notch's edge, or leaves it black like the real one.
  - The flip: only when the artwork changes. Next now goes through two songs of the same album (no flip) and then another album (a flip). Written for the spec.
  - The visualizer: no longer a random stack. It reads a spectrum, 26 bands by frequency from bass to treble, the shape of the data the system will give.
  - Until that exists, the spectrum is made up from each track's tempo: a kick on the beat in the bass, a snare on the off-beat, hats on top.
  - It is read 20 times a second and the bars move between readings (a proposal). The "Readings a second" switch tries 10, 15, 20 and 30, to find the lowest that still reads in time.
  - The real spectrum needs a system service; that is with the coordinator, as is your point about a standard blur cross-fade control.
  - In the bar (the second entry), the candidate switch now starts on A.
  - Your turn: open the preview again (it now holds the notch entry) and say whether the notch case is the right direction: the drop under the notch, how long it stays, and the spectrum's look and rate.
- 2026-12-21T09:45Z agent, state: your turn: the notch case, in the preview's first entry
- 2026-12-21T09:50Z owner: There's no point in keeping options B and C, I already picked A.
  - But the expanded state is interesting.
  - I think the full expanded state could be on hover, and it would hide the part that's in the bar. We would have a crossblurfade animation to transition between these two states, and re-use the liquid animation from the overlays. And also tightten the UI. Too much white space. Also, use filled icons.
  - For the notch on song change we need something more subtle, maybe the option "title under notch" you have, but with the art and visualizer moved too.
- 2026-12-21T09:50Z agent, state: seen
- 2026-12-21T09:50Z agent, state: working on it: A only, the panel on hover with the liquid motion, a tighter panel, the notch's song change
- 2026-12-21T10:00Z agent, iteration 4: Iteration 4, after your note of 09:50. B and C are gone; the entries are A and the notch.
  - The panel on hover, in the bar (first entry, live): the pointer over the item brings the panel out of the bar with the overlays' liquid motion, at the panel's size.
  - It swells out under the item, necks, pinches off and settles 8 pt under the bar in 0.4 s; it goes back in 0.32 s.
  - The item leaves the bar with a blur fade as the panel's content blur-fades in, and the reverse on the way back.
  - It goes back a quarter of a second after the pointer has left both the panel and the middle of the bar, so crossing the gap does not close it.
  - The second entry shows the way out and back in stills (15%, 35%, 60%, at rest, back at 50%).
  - The panel is tighter: 320 by 86 pt. One row holds the artwork, the title over the artist, and previous, play or pause, next; under it the position with the times. The app's name is gone. The icons are filled; a filled previous was added to the icon set for it.
  - The notch (its own entry): a track change now shows the black growing down only 26 pt, a little wider than the notch with its sides. The artwork and the level move down into it, on either side of the title and artist on one line, for 3 s. Hovering either side brings the same panel out under the notch.
  - One thing I know: under the notch the artist's share of the line is small, so it fades early ("The Long Fie").
  - Your turn: hover the item in the first entry and say how the panel's coming out and going back feel (speed, the neck, the cross-fade), and whether the notch's change is subtle enough.
- 2026-12-21T10:35Z agent, iteration 5: Iteration 5, a small one: the title and the artist now change with the library's new CrossFade, the standard control you asked for. Before, they used a cross-fade written by hand. It works the same: the old text leaves and the new one comes in, each with a blur fade, in place, over 0.3 s. It is used in the bar, in the notch's drop and in the panel.
  - Iteration 4 (the panel on hover with the liquid motion, the tighter panel, the notch's quieter change) is unchanged otherwise.
  - Your turn: press Next in the first entry to see the text change, and answer on iteration 4 when you have looked.
- 2026-12-21T10:59Z owner: For the notch: that's better. But there's too much space on each side of the text. There's no reason for that. Also, the animation is bugger (the black corners are glitchy, and we should crossblurfade the elements: they start moving down, but crossblurfade into the pill).
  - For the hover: we need better animations.
  - On the way down, have the content in the bar start moving down and crossblurfade with the pill, opposite on the way back. Also, it takes too long to trigger when removing cursor.
- 2026-12-21T10:59Z agent, state: seen
- 2026-12-21T11:00Z agent, state: working on it: the notch's spacing and corners, the cross-blur-fade from the bar into the pill, a quicker close
- 2026-12-21T11:04Z agent, iteration 6: Iteration 6, after your fourth note (commit be3867a6, no rebuild: close and reopen the preview, or it reloads by itself).
  - Notch, track change:
  - The pill under the notch is as wide as what it holds and no wider: 12 pt at each end, 10 pt between the artwork, the title and the level. A short title makes a narrow pill.
  - Its inside curves now travel with its sides on the same spring and fade in and out with it, instead of popping in at their end place.
  - The artwork and the level beside the notch no longer travel themselves: they start moving down 8 pt and cross-fade with a blur (0.2 s) into the pill's own. On the way back the pill's fade out as the bar's come back up.
  - Hover panel, bar and notch:
  - As the panel comes out, the item in the bar (or the notch's artwork and level) starts moving down toward it and fades with a blur, while the panel's content fades in with a blur. On the way back, the reverse.
  - The panel now goes back 90 ms after the pointer has left the item and the panel, just enough to cross the 8 pt gap (it was 250 ms, and the whole middle of the bar kept it out).
  - The stills entries show these moments held. The 8 and 10 pt moves, 0.2 s and 90 ms are proposals.
  - your turn: does the notch's change and the panel's way in and out feel right now?
- 2026-12-21T11:07Z owner: For the notch, on previous next: expand first, then switch the track title/art.
  - For the hover: keep the area in the menu bar + the space between the menu bar and pill as active hover trigger in addition to the pill. The margins in the pill need to be reworked a little so that the elements appear to be more in the center of the corner radius circles.
- 2026-12-21T11:07Z agent, state: seen
- 2026-12-21T11:07Z agent: working on it: the notch expands before the track switches, the bar and the gap keep the panel out, the panel's margins around its corners
- 2026-12-21T11:10Z agent, iteration 7: Iteration 7, after your fifth note (commit fa5ffbd0, no rebuild: it reloads by itself, or close and reopen the preview).
  - Notch, Previous or Next:
  - The pill first comes out with the song that was playing.
  - Only once it is nearly out (0.3 s) does the artwork flip and the title change with a blur fade. Its width then follows the new title on the same spring.
  - Hover, bar and notch:
  - While the panel is out, the bar above it and the 8 pt between the bar and the panel keep it out too, besides the item and the panel. It still goes back 90 ms after the pointer has left all of them.
  - The panel's margins, so what is in its corners sits on the corners' 22 pt circles:
  - The artwork is 14 pt in, so its 8 pt corner turns around the same middle as the panel's.
  - Next and the two times are centered across on their corners' circles (8 pt from the sides). The times are also centered down on them (16 pt from the bottom).
  - The panel is 4 pt taller for it: 320 by 90.
  - The 0.3 s and the margins are proposals.
  - your turn: does the switch after the expand read right, and are the panel's margins what you meant?
- 2026-12-21T11:12Z owner: The two step notch thing looks glitchy. Let's go back to just showing the new song.
  - For the hover pill exit animation: the items in the menu bar reappear too early. In the same way that they're at the leading edge of the entrance animation, they should be on the trailing edge of the exit.
- 2026-12-21T11:12Z agent, state: seen
- 2026-12-21T11:12Z agent: working on it: back to showing the new song at once under the notch; the bar's items come back at the end of the panel's way back
- 2026-12-21T11:13Z owner: Also, in addition to just slide down, I think the pill could scale up during entrance.
- 2026-12-21T11:13Z owner: The text with the times (left and right) are too close to the sides of the pill.
- 2026-12-21T11:14Z agent, iteration 8: Iteration 8, after your sixth note (commit 89eca1a2, no rebuild).
  - Notch:
  - Back to showing the new song at once: the two steps are gone. The pill comes out with the new artwork, title and level, as in iteration 6.
  - Hover panel's way back, bar and notch:
  - The items in the bar now come back on the trailing edge, as they leave on the leading edge of the way out.
  - The panel goes back in 0.32 s. The items wait 0.12 s, then come up and in with a blur over the last 0.2 s, so they are back as the black meets the bar.
  - The stills entry shows it held at 50% of the way back: the panel's content gone, the item only starting to come back.
  - your turn: do the items now come back at the right moment?
- 2026-12-21T11:15Z owner: Let's try a different effect: instead of sliding down: let's give the impression that it's the element in the menu bar that zooms and grows and becomes the pill. With its content blurcrossfading to the new content. More like the Apple dynamic island.
- 2026-12-21T11:15Z agent, state: seen
- 2026-12-21T11:16Z agent: working on it: the item in the bar grows into the panel, its content blur-cross-fading into the panel's
- 2026-12-21T11:16Z owner: Also, the space of the notch itself should count as hover (the real notch doesn't affect the software space here).
- 2026-12-21T11:16Z owner: Oh I guess that's already the case.
- 2026-12-21T11:19Z agent, iteration 9: Iteration 9, after your seventh note (commit a3b684d7, no rebuild).
  - The island effect, in the bar and at the notch:
  - A black shape starts as the item's own box in the bar (at the notch: the notch with its two sides), black on black so it is not seen.
  - It grows on a spring (0.5 s, a little bounce) to the panel's place 8 pt under the bar.
  - The item grows with it toward the panel's middle and fades out with a blur, while the panel's content grows from the item's size and fades in with a blur. So the one blur-cross-fades into the other.
  - Let go, it shrinks back into the item the same way, and the item's content comes back as the panel's fades.
  - The item's size is read as the pointer comes over it, so the shape starts exactly on it.
  - The liquid motion is gone from these entries; it stays in the branch's history if you want it back. The stills entry shows the growth held at 10%, 25%, 50%, at rest, and halfway back. The spring's 0.5 s and its bounce are proposals.
  - your turn: is this the island feel you meant?
- 2026-12-21T11:20Z owner: That's much better for the animation, but it should be a fade to black instead of a cross fade.
  - Also, the animation needs to be more snapping (shorter total time, and strong curve to ease in and out).
- 2026-12-21T11:20Z agent, state: seen
- 2026-12-21T11:21Z agent: working on it: fade to black between the item and the panel, and a shorter, snappier curve
- 2026-12-21T11:21Z owner: The notch expanded state (next song) should have the same height as the menu bar, and a bit more space around the content.
- 2026-12-21T11:22Z owner: During the zoom animation, the initial content doesn't appear to be growing at the same rate as the pill. Check the freeze frames to see what I mean.
- 2026-12-21T11:22Z owner: The content should be inside the pill at all times.
- 2026-12-21T11:26Z agent, iteration 10: Iteration 10, after your eighth note (commit f1b302a7, no rebuild).
  - Fade to black:
  - The item fades out with a blur in the first 0.1 s. The panel's content fades in with a blur only from halfway, so in between there is only black.
  - On the way back it is the other way round: the panel's content fades first, and the item comes back from halfway.
  - Snappier:
  - The growth now takes 0.3 s, eased in and out strongly (it was a 0.5 s spring with a little bounce).
  - A new Panel row of switches tries 0.2, 0.3 and 0.4 s, and three strengths of the curve: medium, strong (the default) and strongest.
  - One thing to watch for:
  - The eased curve is a stand-in until the framework has a real ease-in-out for moves (T339).
  - Unlike the spring, it does not keep its speed when it is turned around half-way. So if the pointer goes in and out quickly, the panel may jump.
  - The times and curves are proposals.
  - your turn: which time and curve feel right, and is the fade to black what you meant?
- 2026-12-21T11:30Z owner: Let's have a little more of a crossfade, but with not full cross timing. Maybe like 50% overlap. Also, the curves are still not good. Look up the dynamic island curves online (and timing).
  - Notch version is pretty good for now.
- 2026-12-21T11:30Z agent, state: seen

## Done when

- [ ] Two or three candidates in one canvas entry, at rest and in use (a track playing, paused, changing track, nothing playing), in the desktop with the black bar
- [ ] The first iteration in the owner's inbox with the focused canvas
- [ ] The owner's remarks answered in the thread; the chosen direction and its values in the log
- [ ] Only then: checks, a run, landing

## Log

- 2026-12-21T09:20Z Placed under the plan's row for the desktop's pieces chosen from candidates in the canvas (a prototype only; nothing is built into the shell from it before the owner chooses). Given to the agent that built the overlay's pill, as a design round.
- 2026-12-21T09:20Z started
- 2026-12-21T09:30Z preview: canvas kit/t313-now-playing: Desktop: now playing in the black bar (compare); Desktop: now playing in the black bar, every state (compare); Desktop: now playing in the black bar, a 1280 pt screen (compare)
- 2026-12-21T09:30Z Iteration 1 posted (local commit 82ffddef on kit/t313-now-playing, not pushed):
  - three entries: the live desktop with a candidate switch, every state side by side, a 1280 pt screen
  - candidates: A in the bar, B a tab from the bar, C a line on the edge, each with its panel
- 2026-12-21T09:34Z The owner, 2026-12-21T09:32Z, in the thread:
  - "The \"in the bar\" option is not bad. We need to blurfade when the text changes, and flip the album art like Apple does, and we need to fade-truncate the end of the title/band name if too long."
  - Done in local commit 4fdef94c (iteration 2):
  - the artwork flips over on its vertical axis: 160 ms out, 160 ms in, with perspective
  - the text blur-fades in place (0.3 s)
  - a long title or artist fades out over its last 16 pt
  - the fade is a stand-in: an end-only, sideways scroller fade, since the framework has no fade for truncated text (listed in kit/design/gaps.md)
- 2026-12-21T09:39Z The owner, 2026-12-21T09:39Z, in the thread:
  - "Ok, multiple things:
  - 1. For the spec: the flip should only be when the art changes.
  - 2. The blurcrossfade is a good effect, we should have a standard control for this, other than animated number.
  - 3. The option I like is A, and we can go with this for now, but we'll need a special case for macbooks with notches. Can you prototype that case? Maybe more a dynamic island kind of feel, where we show the art on the left of the notch and the visualizer on the right, and when the song changes it expands for just a little bit under the notch so that we can see the title or something?
  - We'll need the visualizer to be real, not just a stack animation."
  - Settled: A (in the bar) is the direction for now. The artwork flips only when the artwork changes. Point 2, a standard blur cross-fade control, is framework work and was passed to the coordinator. Next: the notch case, as a new entry.
- 2026-12-21T09:40Z Owner, 2026-12-21T09:39Z, in the thread: chose A ('in the bar') for now. Two points outside the prototype, passed to the coordinator:
  - 'The blurcrossfade is a good effect, we should have a standard control for this, other than animated number.' Becomes a framework task of its own (T318).
  - 'We'll need the visualizer to be real, not just a stack animation.' In the shell that needs the audio output's levels from the system (only levels reach the shell, never the audio), and what is playing and its controls from the players: a service piece, told to the base system's coordinator as a coming need. The prototype uses a made-up signal meanwhile and says so.
- 2026-12-21T09:42Z Owner, 2026-12-21, on the visualizer: 'It's not just output level. We need a breakdown by frequency so that we can properly animate that.' So what the shell needs from the system is the output's spectrum (the energy in each of a set of frequency bands, many times a second), not one level; the audio itself still never reaches the shell. Passed to the base system's coordinator and to the prototype's agent.
- 2026-12-21T09:43Z Owner, 2026-12-21, on the visualizer's data: 'It doesn't have to be display rate, we can animate in between points. But enough that it reads accurate on cursory glance.' So the spectrum arrives at a modest rate and the shell animates between points; the rate is whatever still reads as in time with the sound at a glance (the coordinator's guess to try: 20 to 30 a second; not the owner's number).
- 2026-12-21T09:44Z preview: canvas kit/t313-now-playing: Desktop: now playing around a notch (compare); Desktop: now playing in the black bar (compare); Desktop: now playing in the black bar, every state (compare); Desktop: now playing in the black bar, a 1280 pt screen (compare)
- 2026-12-21T09:45Z Iteration 3 (local commit 44c2a500): the notch case as a new entry; the flip only when the artwork changes; the level reads a made-up spectrum by frequency band at 20 readings a second (10 to 30 to try); A is the default candidate.
- 2026-12-21T09:50Z The owner, 2026-12-21T09:50Z, in the thread:
  - "There's no point in keeping options B and C, I already picked A.
  - But the expanded state is interesting.
  - I think the full expanded state could be on hover, and it would hide the part that's in the bar. We would have a crossblurfade animation to transition between these two states, and re-use the liquid animation from the overlays. And also tightten the UI. Too much white space. Also, use filled icons.
  - For the notch on song change we need something more subtle, maybe the option "title under notch" you have, but with the art and visualizer moved too."
  - Settled: A only (B and C removed). The panel opens on hover (the owner's own call, an exception to nothing on hover), replacing the item in the bar with a blur cross-fade and the overlays' liquid motion. The panel is tighter, with filled icons. On the notch, a song change shows the title under the notch with the artwork and the level moved down beside it.
- 2026-12-21T10:00Z Iteration 4 (local commits a46aa20f, merge of main f78b5480):
  - A only; the panel comes out of the bar on hover with the T226 liquid scene at the panel's size (320 by 86), the item and the panel's content cross-fading with a blur.
  - Tighter panel with filled icons; a filled twin of skip-back added to the icon set (kit/design/icons/lucide-filled/twins.mjs, generated into packages/icons): a framework change for the coordinator to read.
  - The notch: a quieter track change, the artwork and the level moving down beside the title.
  - The liquid scene's capsule shape did not need a corner radius: the panel element (corners 22 pt) covers the scene's capsule, and the neck joins on the flat top; checked in held stills at 15, 35, 60 and 100% out and 50% back.
- 2026-12-21T10:00Z Coordinator: the round's agent reported rule slips on the owner's Mac during iteration 4: it ran node and perl for the icon mirror and regeneration, and once a search that started at the root of the file system instead of the repository. Asked what the search was for and whether its output held paths outside the repository; told that searches stay inside the repository. Reported to the owner.
- 2026-12-21T10:35Z Iteration 5 (local commit 98d008e3, after merging main 63784d8a): the title's live change uses the library's CrossFade (D214) instead of the hand-written cross-fade. The held moment in the stills is still drawn by hand, since a cross-fade cannot be held.
- 2026-12-21T11:00Z The owner, 2026-12-21T10:59Z, in the thread:
  - "For the notch: that's better. But there's too much space on each side of the text. There's no reason for that. Also, the animation is bugger (the black corners are glitchy, and we should crossblurfade the elements: they start moving down, but crossblurfade into the pill).
  - For the hover: we need better animations.
  - On the way down, have the content in the bar start moving down and crossblurfade with the pill, opposite on the way back. Also, it takes too long to trigger when removing cursor."
- 2026-12-21T11:04Z Iteration 6 (be3867a6, local): notch pill hugs its content, its inside curves travel and fade with it, bar art and level move down and blur-fade into the pill; the bar item moves down and blur-fades into the panel and back; close after 90 ms (was 250). tsc clean; snapshots at scale 2, light and dark, looked at.
- 2026-12-21T11:07Z Owner, 2026-12-21 11:07Z, in the thread:
  - "For the notch, on previous next: expand first, then switch the track title/art."
  - "For the hover: keep the area in the menu bar + the space between the menu bar and pill as active hover trigger in addition to the pill. The margins in the pill need to be reworked a little so that the elements appear to be more in the center of the corner radius circles."
- 2026-12-21T11:10Z Iteration 7 (fa5ffbd0, local):
  - notch pill expands with the old song, then switches at 0.3 s
  - the bar above the panel and the 8 pt gap keep it out while it is out
  - panel corners: artwork 14 pt in (concentric), next and times centered on the corner circles, panel 320 by 90
  - tsc clean; snapshots at scale 2, light and dark, looked at
- 2026-12-21T11:12Z Owner, 2026-12-21 11:12Z, in the thread:
  - "The two step notch thing looks glitchy. Let's go back to just showing the new song."
  - "For the hover pill exit animation: the items in the menu bar reappear too early. In the same way that they're at the leading edge of the entrance animation, they should be on the trailing edge of the exit."
- 2026-12-21T11:14Z Iteration 8 (89eca1a2, local):
  - notch back to showing the new song at once (the two-step switch removed)
  - the bar's items come back over the last 0.2 s of the panel's 0.32 s way back
  - tsc clean; snapshots at scale 2, light and dark, looked at
- 2026-12-21T11:16Z Owner, 2026-12-21 11:15Z, in the thread:
  - "Let's try a different effect: instead of sliding down: let's give the impression that it's the element in the menu bar that zooms and grows and becomes the pill. With its content blurcrossfading to the new content. More like the Apple dynamic island."
- 2026-12-21T11:19Z Iteration 9 (a3b684d7, local):
  - hover panel is now an island: a black shape grows from the item's box (the notch with its sides at the notch) to the panel on a 0.5 s spring with a little bounce
  - the item and the panel's content blur-cross-fade as it grows; the reverse on the way back
  - the liquid motion is removed from these entries
  - tsc clean; snapshots at scale 2, light and dark, looked at
- 2026-12-21T11:21Z Owner, 2026-12-21 11:20Z, in the thread:
  - "That's much better for the animation, but it should be a fade to black instead of a cross fade."
  - "Also, the animation needs to be more snapping (shorter total time, and strong curve to ease in and out)."
- 2026-12-21T11:26Z Iteration 10 (f1b302a7, local):
  - fade to black: the item fades out first (0.1 s), the panel's content only from halfway; reversed on the way back
  - grow on a timed ease-in-out, 0.3 s by default; Panel switches for 0.2/0.3/0.4 s and three curve strengths
  - the curve is a stand-in with a hair of dip so the resolver plays it exactly; replaced when T339 lands (the coordinator's ruling, agentcom #624)
  - checked that the resolver turns the curves into timed motion (d 0.3, e [0.8,-0.001,0.2,1]); tsc clean; snapshots at scale 2, light and dark, looked at
- 2026-12-21T11:30Z Owner, 2026-12-21 11:30Z, in the thread:
  - "Let's have a little more of a crossfade, but with not full cross timing. Maybe like 50% overlap. Also, the curves are still not good. Look up the dynamic island curves online (and timing)."
  - "Notch version is pretty good for now."
