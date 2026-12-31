---
id: T629
title: Compositor: virtual desktops, and trackpad gestures to move between them
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-31T09:20Z
blocked: Built and on main: waits for the owner's words after some real use; the touchpad library's stage (item 2) is not to be started yet.
preview: canvas kit/t629-desktops: Several desktops: to try; Several desktops: held between two
---

## Goal

For later, not now. The owner, 2026-12-22, to the coordinator: "To support at some point in the compositor: virtual desktops + trackpad gestures."

What it means for the compositor, as the coordinator reads it:

- Several desktops, each with its own windows, and a way to move between them and to move a window from one to another.
- Trackpad gestures of more than two fingers that the compositor itself answers (moving between desktops, showing every window), following the fingers as they move and not after they lift.

What exists to build on: the touchpad is read by our own library (D222), whose sixth stage is gestures; today it reaches scrolling, tapping and the glide. The motion standard (D229) gives the springs a gesture would end on.

What is the owner's to say when it starts: how the desktops are laid out and shown (a row as on macOS, something else), which gestures do what, and what the menu bar and the launcher show of them. Behavior follows the classic macOS guidelines where they speak (D63).

## Thread

- 2026-12-23T22:17Z agent, iteration 1: Several desktops in a row, and the swipe from one to the next, in two looks behind the switch at the top.
  - Swipe sideways with two fingers over the screen: where you lift decides. Two fingers stand in for three here, as the canvas gets no three-finger swipe.
  - The arrow keys and the dots in the bar go to a desktop as well. The sliders under the screen set the gap and the distance. The second entry shows both looks held between two desktops.
  - Only a script has made these strokes so far: yours are the first real fingers. The first swipe after opening may catch once.
  - your turn: Does the wallpaper move with its desktop (A) or stand still (B)? (my pick: A)
  - How wide is the gap between two desktops? (my pick: 24 points, as it opens)
  - Small dots in the bar for the desktops? (my pick: yes, only when there is more than one)
  - How far do the fingers go for one desktop? (my pick: 400 points, as it opens)
- 2026-12-26T10:24Z owner: Since we're doing rounded corners UNDER the menu bar, it should be the whole desktop "card" that moves.
  - I like the dot indicators in the menu bar.
  - The swiping is very sensitive here. I often swipe right away to the 3rd. Two questions: 1. Is paginated scrolling a standard property of the core scrollview that we offer? If not, it should. 2. Is it properly tuned? It looks too sensitive here.
- 2026-12-26T10:24Z agent, state: seen
- 2026-12-26T10:24Z agent, state: working on it: the whole card moves, and one swipe goes one desktop at most
- 2026-12-26T10:28Z agent, iteration 2: The whole desktop now moves as one card, round corners included, and one swipe goes one desktop at most.
  - The bar stays black and still over the cards, with the dots in it. The wallpaper goes with its card, so the switch for it is gone.
  - Is paging a property of our scroll view? No, not today. The renderer under it can already stop on pages, so it has to be offered, tuned and checked. I am asking the Kit coordinator for that task.
  - Was it tuned? No. A fast swipe could count for two desktops, and 200 points were enough for one.
  - Now a swipe stops at the next desktop, however hard it is. The card moves about as far as your fingers scroll, where it went more than twice as far before. A weak flick no longer counts.
  - Two quick swipes still go two desktops along.
  - I tried the rule with made-up strokes only, not with fingers.
  - your turn: Does the swipe feel right now? If not, move "One desktop takes" and "A flick's speed counts for" until it does, and tell me the two numbers.
  - Does the dock stay (A), or go with the card (B)? The second entry shows both. (my pick: A, as it is the same dock on every desktop)
  - Is a gap of 24 points between two cards right? (my pick: yes)
- 2026-12-27T02:00Z owner: Yeah that's much better.
  - We can try with the dock remaining on top for now. I'll see how it feels in real use.
- 2026-12-27T02:00Z agent, state: seen
- 2026-12-27T02:00Z agent: Good. The dock stays on top, and the swipe keeps the numbers it has now. Both go into the design, and both can still change once you have used it for real.

## Done when

- [x] A design, with the choices that are the owner's put to them: the layout of the desktops, the gestures and what each does, what the bar shows
- [ ] The touchpad library's gestures stage reports swipes and pinches of three and four fingers as they move
- [x] Virtual desktops in the compositor, moved between by gesture and by key, checked, landed

## Log

- 2026-12-23T11:01Z The owner, 2026-12-23 (T607): quick switching between window modes (floating, tiling) is wanted, together with several desktops. Whether a mode belongs to one desktop, one monitor or the whole session is part of this design and of T122's (Q167).
- 2026-12-23T20:21Z assigned: t369-scroll
- 2026-12-23T20:21Z started: Reading for the design. First: what several screens (T985) must leave room for, in half a page. Then the page itself.
- 2026-12-23T20:24Z What several screens (T985) must leave room for is written and sent, before the page itself.
  - A window is on a desktop and a desktop is on a screen; a desktop outlives its screen; what is in sight is asked apart from what exists; a screen's scene is a list of desktops with an offset; a window over two screens is a guest on the second.
  - Counted on main: 41 functions of the compositor go through the list of windows. Read one by one, 17 want every window and 24 only what is in sight.
- 2026-12-23T20:28Z The design page is written: desktop/compositor/docs/proposals/several-desktops.md on kit/d-several-desktops (d58126828). Nothing is built, and nothing has been asked of the owner.
  - A row of desktops for each screen. Three or four fingers sideways move along it, the picture follows the fingers, and the keyboard goes to the new desktop at the lift, not at the end of the motion.
  - The first version needs no new touchpad code: the stock input library already reports these swipes as they move. The gestures stage of our own library replaces it later.
  - Found while reading: a hidden window's app would get no frame callback at all, because the library keeps the last screen it was seen on. The page has the remedy.
  - Seven steps, five questions for the owner with a pick each, and a canvas prototype proposed before step 2.
  - Not reached: three user threads cited for macOS were read only as a search's summary, and the page says so.
- 2026-12-23T20:38Z started: The canvas prototype is begun on kit/t629-desktops: a drawn screen with three desktops, moved by the two-finger swipe made for T973. It is there to judge by hand: the wallpaper moving with its desktop or standing still, the gap, how far the fingers go, the dots in the bar. A hosted trial draws it and makes the strokes now. It is not posted to anyone until the coordinator says so.
- 2026-12-23T21:11Z The canvas prototype is drawn and answers strokes, on kit/t629-desktops (2da21b9e3). The owner has not been asked anything, and no preview is set.
  - One entry to try with two fingers: three desktops in a row, the wallpaper behind a switch (moves with its desktop, or stands still), sliders for the gap and for the distance of one desktop, the dots in the bar on or off. Past the third there is an empty desktop, which goes when it is left. The second entry is the row held between two desktops, both ways.
  - Tried by a script on Linux arm64 (hosted trial gh-51437936443), in a window alone and in the focused canvas: a far stroke and a quick short one go one desktop on, a short slow one goes back, the row gives a little past both ends, fingers that come down while it settles stop it there, three quick keys go three desktops, a press on a dot goes to it.
  - Not known yet:
  - How smooth it is: the runner draws without a graphics card, and showed 9 to 13 frames in half a second.
  - macOS, where it would be opened, and real fingers.
  - Strokes with the wallpaper standing still: only its held picture was drawn.
- 2026-12-23T21:16Z The coordinator has looked at the pictures and wants three changes before anything is posted. All three are on kit/t629-desktops (123ea8890):
  - The row gives less past its ends: never a tenth of the screen's width, and stiff from the first point. It was an eighth, reached early.
  - The second entry shows both ways of the wallpaper whole in one picture.
  - A line under the entry says that the bar names the app you come from until the lift, as that is a choice.
  - One macOS trial is allowed and runs now (kit/t629-mac-trial, never to land). It makes the strokes with the wallpaper both ways, measures the give and counts the frames after the lift.
  - The design page still says an eighth. It gets the values when the owner has judged them.
- 2026-12-23T21:25Z The macOS trial passed on what it checks (run 51440032188): strokes both ways, quick ones, the empty desktop, both wallpapers. No error in the log, and the focused canvas opens.
  - The give past the end is 69 pt on a screen 900 pt wide, under the tenth that was asked for.
  - The motion after the lift is not good enough to show yet. It moved in steps 53 ms apart.
  - The cause is most likely in the prototype: it waited to hear that a frame was shown, for 50 ms at most. A virtual machine's display never says it.
  - What a real Mac's display would have given is not known.
  - The trial counted the prototype's own steps, not the frames on the screen.
  - The same wait was in the Linux trial, so its 9 to 13 frames in half a second do not only say how slow drawing without a graphics card is.
  - Changed (5686aa0cd): the motion goes by the clock, a step every 4 ms. A Linux trial that counts the drawn frames runs now.
- 2026-12-23T21:34Z The Linux trial of the changed motion is read (gh-51441812520). All 26 cases are as wanted, but the frames are not even.
  - On a 60 Hz display the entry's own window drew a frame every 37 to 39 ms, and the canvas one every 50 to 51 ms.
  - That is about as many as before the change, so on Linux the old wait was not what held them.
  - The gap grows with the window's area, which points at painting without a graphics card. That is not proven yet.
  - The second macOS trial is allowed only if Linux is even, so it is not started.
  - A second Linux run (gh-51443324908) now measures each frame's own work, the compositor's drawing, the steps of the motion, and the same motion on a small screen.
- 2026-12-23T21:39Z What holds the frames on Linux is found (gh-51443324908): painting without a graphics card, not the prototype's motion.
  - Full window, 1000x860: a frame every 32 to 33 ms, and each frame's own work is 32 to 33 ms. Of that, 31 to 32 ms is the painting.
  - The same scene and the same motion at three tenths of the size: a frame every 16.7 ms, which is every refresh of the 60 Hz display. Each frame's own work is 5 to 6 ms. 3 of 247 gaps were longer than a refresh.
  - The motion gives the row its place 132 to 147 times in 0.65 s in both, and that takes 53 to 79 ms of the app's own time.
  - The compositor's drawing takes under 1 ms.
  - Not known: how even it is with a graphics card, at the full size. No hosted Linux runner can say that. The second macOS trial could, and it waits for the coordinator's word, as Linux was not even at the full size.
- 2026-12-23T21:44Z The coordinator allowed the second macOS trial, and it is started (kit/t629-mac-trial at f771b1b3d, never to land). It counts the frames drawn after each lift, with the display's rate and each frame's own work.
- 2026-12-23T21:50Z The second macOS trial (run 51445263732) stopped after its first stroke, by a mistake in the trial's own script: two functions had one name. It was not the prototype. So there is one lift measured, and no pictures from this run.
  - What the one lift shows, on a 60 Hz display with a virtual graphics card:
  - Once frames came, they came evenly: 26 frames, one every 16.9 ms, the longest gap 20.3 ms. Each frame's own work was about 2 ms.
  - But no frame was drawn for 266 ms, from 186 ms before the lift to 80 ms after it. The app was ready, and the window system gave it nothing to draw into in time.
  - The same happened once at the app's start. This was the app's first stroke, so it is not known whether later strokes have such a hole.
  - The script is mended and was run to its end against the recorded file, with a stand-in for the app. A third run needs the coordinator's word.
- 2026-12-23T21:56Z The coordinator allowed one more macOS run, with the mended script (892959e10), and it is started. What decides is the count of holes from the last frame before each lift, over all 13 lifts in both looks.
  - If the hole is in every stroke, its cause is looked for first, beginning with a plain test app given the same strokes.
- 2026-12-23T22:05Z The third macOS trial passed whole (run 51447570077, 892959e10): 13 strokes in both looks, no error, the focused canvas opens. The three pictures were looked at and are right.
  - The frames after the lift, on a 60 Hz display with a virtual graphics card:
  - 332 frames drawn of about 345 due, over 13 lifts. The usual gap is 16 to 18 ms, one refresh. Each frame's own work is about 2 ms.
  - 17 gaps were longer than 25 ms. Sixteen of them were 25 to 49 ms, which is mostly one refresh missed.
  - One was 136 ms, from 0.30 s after a lift, when the row had only a few points left to go.
  - The long freeze is not in every stroke. It is in the first stroke after the app starts, while the fingers move: 192 ms in this run, 244 ms in the run before.
  - In both runs the frame before it was slow to paint (24 and 31 ms), and then the window system gave nothing to draw into for a while. So it looks like something made on first use. That is not proven.
  - Not known: a real Mac's figures, and whether the single missed refreshes are the prototype's or the virtual machine's.
  - The trial's own column 'longest hole' also counts the time the fingers rest before the lift, so it is not to be read alone. The figures above count only what was waiting to be drawn.
- 2026-12-23T22:11Z The third macOS trial is read and the pictures are looked at: both looks are drawn right. The prototype goes to the owner with the questions on its look only.
- 2026-12-23T22:12Z The coordinator allowed posting the prototype, on the condition that its branch opens with main's native module. It does not, so nothing is posted yet.
  - The prototype itself is TypeScript only. It stands on the swipe event of the back and forward prototype (T973), which is Rust, about 180 lines, and not on main.
  - Put alone on a branch from main it would have the keys and the dots, but no swipe. Main's scroll areas tell where they are, not when the fingers lift.
  - The Rust is the same as in T973's branch, and no module with it is built yet. The first of the two previews to be opened compiles it, and the other then takes that module.
  - The preview's own estimate for that build is now 11 to 12 minutes, the waiting for other builds included. T973's log says three and a half.
  - Which way to go is asked of the coordinator.
- 2026-12-23T22:14Z The coordinator chose a fourth way: the one native build that both prototypes' previews need is made now, while the owner's machine is idle, so that nobody waits for it later. It is running.
  - The iteration is posted after that, once both previews are shown to find the module without a build.
- 2026-12-23T22:17Z preview: canvas kit/t629-desktops: Several desktops: to try; Several desktops: held between two
- 2026-12-23T22:17Z The first iteration is posted with the four questions on the look: the wallpaper, the gap, the dots and the distance. The next step is the owner's.
  - The native build is made: 162 seconds, on this branch at 5686aa0cd. This preview and T973's both find that module, and each gives its own estimate as 5 seconds. Neither was opened to see it.
  - The thread says that two fingers stand in for three here, and that the first swipe after opening may catch once.
  - No real fingers have tried it yet. The five questions of the design stay held.
- 2026-12-23T22:44Z The page is on main in 87a9dcfa8.
- 2026-12-26T10:28Z The owner answered iteration 1 in the thread, 2026-12-26T10:24Z, in their words:
  - "Since we're doing rounded corners UNDER the menu bar, it should be the whole desktop "card" that moves."
  - "I like the dot indicators in the menu bar."
  - "The swiping is very sensitive here. I often swipe right away to the 3rd. Two questions: 1. Is paginated scrolling a standard property of the core scrollview that we offer? If not, it should. 2. Is it properly tuned? It looks too sensitive here."
  - Settled by it: each desktop moves with its wallpaper and its round corners, and the bar shows the dots.
- 2026-12-26T10:28Z Iteration 2 is on `kit/t629-desktops`, aef9231b9.
  - The look: a black bar that stays, and under it a row of cards with corners of 16 pt. A switch tries the dock both ways: over the cards, or moving with them.
  - Why it went to the third: the lift was limited to one desktop past the nearest, not past the one where the stroke began. 400 pt was one desktop, so a stroke of 700 pt could go two or three along.
  - Now a stroke reaches the desktop next to the one it began at, and resists past it. One desktop takes 900 pt, about the screen's width, so the card moves as far as the fingers scroll. The speed at the lift counts for 0.25 s (0.15 before). A second quick stroke counts from where the first was going.
  - Tried with 12 made-up strokes on the hook alone, all as wanted: slow, flicks, hard flicks up to 1,500 pt, two and three quick ones, there and back. Types are clean and both entries draw in light and dark. Not tried: real fingers, and strokes through a compositor.
  - The scroll view offers no paging today. The renderer has snap points that its touchpad path settles on, so it is a property to offer. Told to the coordinator as a task to make.
- 2026-12-27T02:00Z Owner, in the thread on iteration 2: "Yeah that's much better. We can try with the dock remaining on top for now. I'll see how it feels in real use."
  - Settled by it: the whole card moves under the bar, one swipe goes one desktop at most, and the dock stays where it is (A), to be judged again in real use.
  - The swipe's numbers stay as the preview opens: 900 points for one desktop, and the speed at the lift counts for 0.25 seconds.
  - Not answered: the gap. It stays at 24 points, which was my pick.
  - Next: the design page takes these values, and T1605 gets the shape of its change in the renderer.
- 2026-12-27T02:09Z The page has what was settled, and the building in ten pieces (desktop/compositor/docs/proposals/several-desktops.md, 253a6208c on kit/t1605-paged-scroll).
  - The values are in section 5 with the owner's words; the dock's place and the swipe's numbers can both change after real use.
  - Section 9 has the pieces in order, each landing by itself, and the files that T1639 and T985 share with them.
  - From reading only: nothing is built. The order is with the coordinator.
- 2026-12-27T02:13Z The coordinator agreed with the ten pieces and their order. Piece 1 has begun on kit/t629-two-names, from main: each function that reads the window list asks for all windows or for those in sight.
  - My picks hold for the first build: a new empty desktop past the last one, empty ones at the end go; three and four fingers do the same. The first is a question for the owner after real use.
- 2026-12-27T02:32Z Piece 1 is ready on kit/t629-two-names (c5b8e4980): 52 functions ask for all windows or for those in sight, and nothing changes to be seen.
  - Hosted job gh-52043090781: clippy, 463 unit tests and 1122 lines of the headless check in 26 steps, none red. The whole desktop run is the coordinator's.
  - Next: piece 2, the scene divided into what belongs to a desktop and what stays.
- 2026-12-27T02:59Z Piece 1 is accepted by the coordinator and goes into the thirty-sixth version.
  - Piece 2 is ready on kit/t629-scene-halves: the scene is divided into what belongs to a desktop and what stays.
  - Hosted job gh-52045206472: 24 still scenes drawn by the build before and after, not one pixel differs; a build with two parts in the wrong order differs in all 24. 1208 lines of the headless check, none red; held pictures could not be judged there.
  - Next: piece 3, desktops by the control socket.
- 2026-12-27T03:11Z Piece 3 has begun, on kit/t629-desktops-model from piece 2's head: a screen has a row of desktops, and shows one.
  - Nobody can reach a second one but by the check's commands.
  - The windows out of sight are kept by our own window list, with their places and order, so whoever moves or stacks a window need not know which desktop it is on.
  - The coordinator's two points are in it: what is counted for a person (the apps in the dock, those that ask for attention) goes by every desktop and says so; the record for reopening keeps a window's desktop, by its position in the row.
  - Two new checks are written: one step by step, one long and at random. A hosted job tries them now.
- 2026-12-27T03:31Z Piece 2 (the scene in two halves) has main merged into it, without a conflict: a7b9bef46.
  - Its checks run again on that tree, on both processor types: the pictures before and after, the unit tests, and the steps of the check that draw.
  - Piece 3 is being tried; pieces 4 and 5 are written on branches of their own and wait for it.
- 2026-12-27T03:58Z Pieces 3 to 6 on hosted arm64 runners.
  - Clippy is clean both ways and 469 unit tests pass at the head of piece 6. 32 older steps of the compositor's check are green there.
  - Found by the random run: a menu that closes because the desktop changes has to end in the same way as at the lock. Corrected.
  - The same is done for a change of scale and for a screen that goes, with a check of its own.
  - The menu bar has its dots, one for each desktop while there are several. A press on one goes there. The picture is as in the prototype.
  - Still running: piece 2 after main's merge on both processors, and pieces 3 to 6 with the correction.
- 2026-12-27T04:01Z Piece 2 is handed in for the next joint tree: `kit/t629-scene-halves`, a7b9bef46, with main merged in.
  - On both processors: clippy clean, 463 unit tests, 1208 lines of the compositor's check passed and none failed.
  - 24 scenes on both renderers against main's drawing: not one pixel differs. A planted fault shows in all 24.
  - Not judged there: the pictures that a client holds (T1573). Not tried: a real screen.
- 2026-12-27T04:32Z kit/t629-menu-ends (8f469c3f4) is handed in.
  - Its check is green on arm64 and x86_64, on both renderers, and red with the change taken out.
  - Pieces 3 and 5: three red lines were the checks' own. The test app showed a press of its own where it was to ask by itself. Corrected in both, to be run again.
- 2026-12-27T05:33Z Piece 3 (a screen has a row of desktops and shows one) is handed in: `kit/t629-desktops-model`, 5c712008f, on top of piece 2.
  - On arm64 and x86_64: clippy clean, 466 unit tests, the new steps and the older ones they touch without a failure.
  - The random run, 200 steps with each of 12 seeds, is right on both. On the way it found one gap in the check's own model: a window that lies on a screen that came beside. The model knows it now.
  - Nobody can reach a second desktop yet but by the check's commands.
  - Pieces 4 to 6 are in their runs. Piece 7 (a desktop as a picture, at any place in the row) passes its own new step on both renderers. Piece 8 (the motion by keys) moves and is being checked.
- 2026-12-27T05:50Z Pieces 4, 5 and 6 are ready, each on a branch of its own on the one before.
  - 4: an app whose window is out of sight is told so, and may stop drawing.
  - 5: a new window opens on the desktop where the person asked for it; going to a window brings its desktop into sight.
  - 6: Super and Control with the arrow keys, and the dots in the menu bar.
  - Piece 6 on arm64 and x86_64: clippy clean, 469 unit tests, ten random runs of 200 steps and 915 lines of older checks, none red. Pieces 4 and 5 by themselves on arm64.
  - Not tried: a real screen.
  - Piece 7 (a desktop as a picture) is in its runs. Pieces 8 (the motion by the keys) and 9 (three or four fingers) are written and pass their own checks. Piece 10 (a window taken along) is being written.
- 2026-12-27T06:00Z Pieces 7 and 8 have passed their runs, piece 10 is written, and the trial for the frame time is made.
  - Piece 7, a desktop as a picture (kit/t629-row-picture, 93a9423a9): green on both processor types, gh-52063417156 and gh-52063422467. 1414 older lines right. Not checked: a real card.
  - Piece 8, the motion by the keys (kit/t629-row-moves, 817751d3b): green on arm64 one commit before the head, gh-52063489813.
  - Piece 9, the swipe (kit/t629-row-swipe, fc55e207a): in its run.
  - Piece 10, a window taken along (kit/t629-window-along, 61096764e): a window that is moved, or something dragged out of an app, goes along by a key, a swipe, or held at the side of the screen. In its runs.
  - The speed trial has a row of desktops (kit/t629-row-pack, 4ebc63436): one desktop, two at rest, held half way, and moving. Hosted jobs under way; then it goes to the real machines.
- 2026-12-27T06:18Z The timing pack for the row of desktops is ready for both processor types (kit/t629-row-pack, hosted runs 52066006457 and 52066017010, both passed). The base's and the Mac's coordinators are asked for one reading on each real machine: one desktop as today, two at rest, the row half way, the row moving. The hosted machines have no card, so nothing of this is measured on one yet.
- 2026-12-27T06:22Z Both real machines have been read with the pack of kit/t629-row-pack: the card's way was had and all four scenes were measured on each. Two desktops at rest cost no more than one. The first picture of each movement costs more than those after it, and on one of the two machines with a large display it comes late. That is looked at before the pieces land. The figures stay off the board.
- 2026-12-27T06:45Z The first picture of a movement: its cause is found, and two corrections are written.
  - A change of who is active made both windows' shadows anew, in the first picture. It does so on main today too, at any click on another window.
  - `kit/t629-shadows` 32d7b9110, a commit of its own from main: windows share their shadows' pictures, and the eight used last are kept. Three windows clicked in turn make 2 (or 4 with the painter's) at first and none after. Seen red with none kept. Its hosted checks run on both processor types: gh-52069794569, gh-52069799811.
  - `kit/t629-row-moves` 7a10f53b6, in piece 8: the step after a movement's first picture is one refresh, however late that picture was, so the row does not jump. The desktop's end edge and the fade of reduced motion use the same rule. 472 unit tests right.
  - Pieces 9 and 10 have it too: 5d2a1252c and e9e97ab49. Piece 10's head runs on both processor types: gh-52070633029, gh-52070641891.
- 2026-12-27T06:45Z Before that:
  - Piece 5 was repaired after its review (e385a4661): a window opened on a desktop out of sight is told at once that it is hidden, and the check asks the app itself.
  - Piece 10's random run went red with two of ten seeds. The fault was in the run's own model (an empty last desktop goes as the row comes to rest), not in the compositor; corrected, and both seeds are right.
  - One line was red once on the build machine: `popup_exit` on GLES at scale 1.5, the picture after a popup's fade. Three repeats alone were right. It is not explained; the hosted run repeats that step three times.
- 2026-12-27T06:53Z Hosted jobs that ended, all green:
  - Piece 8 on x86_64 at 6e370215c (gh-52068503779): 471 unit tests, 280 lines of the new steps, 747 of the older ones, ten seeds of the random run.
  - Piece 10 on arm64 at 681a04c5f (gh-52068512411): 475 unit tests, 372 and 1108 lines, ten seeds.
  - The trial's pack with the parts of each picture timed (`kit/t629-first-picture` 280461618, not to land): gh-52070740553 and gh-52070750675. No shadow is made while the row moves.
  - Both pieces ran from before the clock's correction. The heads with it still run.
- 2026-12-27T06:56Z The shared shadows are handed in: 32d7b9110 on `kit/t629-shadows`, a commit of its own from main.
  - Green on both processor types (gh-52069794569, gh-52069799811): 468 unit tests and 963 lines in the 20 steps that draw shadows, frames and corners, on both renderers. Not checked: a real screen, and the old build's pictures against the new ones pixel by pixel.
- 2026-12-27T07:12Z A correction: the two hosted jobs named here for the clock's correction (gh-52070633029, gh-52070641891) ran piece 10's head from before it, 681a04c5f. The pushes of pieces 7 to 10 had been refused and that was not seen.
  - So far the clock's correction is checked on the build machine only, on arm64. gh-52070633029 is green for the old head: 475 unit tests, 372 and 1108 lines, and `popup_exit` right in three turns on GLES.
- 2026-12-27T07:12Z Main (0a4ee3a16, with pieces 1 to 3) is merged once into every piece. The heads, compared with origin:
  - piece 4 6590ff6ae, piece 5 e0d6f179f, piece 6 0bf77c4bd
  - piece 7 76ba01ae7, piece 8 b3628a49a
  - piece 9 0bdc188fd, piece 10 2384fd87e
  - Conflicts were in four files of the menu bar alone, both sides kept. Running at piece 10's head on both processor types: the pieces' checks (gh-52073435452, gh-52073445338) and the menu bar's (gh-52073456234, gh-52073465841).
- 2026-12-27T07:37Z Pieces 9 and 10 (the fingers move the row, and a window that is moved goes along) are read and joined with the others for the thirty-ninth version: kit/joint-39-2. The desktop's whole workflow runs on it on both processor types.
- 2026-12-27T07:41Z Piece 10's head with main and the clock's correction (2384fd87e), two red checks found, both mine:
  - arm64 is green (gh-52073435452): 480 unit tests, 372 lines of the new steps, ten seeds, 1108 older lines.
  - x86_64 is red in the end edge's step (gh-52073445338): 2.5 and 1.7 points off where 1.5 is allowed. The clock's rule was too strict: it cut the second step also when it was only a millisecond late.
  - The menu bar's check is red on arm64 (gh-52073456234), though the job said passed: it read the bar's tree just as the Control Center's surface went, which the check itself had caused.
  - Repairs, not proven yet:
  - 00b7cf413 on `kit/t629-row-moves`: the rule acts only when the first picture missed a whole refresh. Forward in pieces 9 (2d8fef745) and 10 (bf1f63a5c). The end edge ten times on both processor types: gh-52076458639, gh-52076472239.
  - 6ce306d71 on `kit/t629-keys-dots`: the check waits for that surface to go. Five turns on both: gh-52076245579, gh-52076250202.
- 2026-12-27T07:44Z The thirty-ninth's first run (pieces 4 to 8) was red in one step on both types, the desktop's end edge, by a rule that was too strict: a movement's second step was cut for any lateness of the first picture. Corrected by its author, read and joined; the whole runs start again on that state (kit/joint-39-3).
- 2026-12-27T08:14Z Both repairs hold, on arm64 and x86_64. Pieces 9 and 10 are handed in.
  - The clock's rule (00b7cf413): the end edge ten times on both renderers, 0 red. The stricter rule before it, on the same x86_64 machine: 21 red of 60. gh-52076458639, gh-52076472239.
  - The check now makes a first picture miss its refresh and asks that the movement waits for it (d7354b6df). Right in every turn; with a fault that makes up for the late picture it is red 10 of 10. gh-52076948011, gh-52076956759.
  - The menu bar's check (6ce306d71): five turns on each, all right. gh-52076245579, gh-52076250202.
  - The heads, compared with origin: piece 7 11d5c228f, piece 8 872f6f841, piece 9 2025e35a6, piece 10 7f76aa482. The page has one list of what to ask the owner after some real use.
  - Not checked: a real screen, a graphics card, fingers on a touchpad.
- 2026-12-27T08:15Z checked: A design, with the choices that are the owner's put to them: the layout of the desktops, the gestures and what each does, what the bar shows
- 2026-12-27T08:15Z checked: Virtual desktops in the compositor, moved between by gesture and by key, checked, landed
- 2026-12-27T08:15Z On main with the thirty-ninth version (ae8d13980): the row of desktops with its keys, the dots in the bar, three or four fingers that take the row along, and a window that is moved and goes along at the screen's side. The full runs were green on both processor types before it landed.
  - Item 2 stays open: the strokes come from the general input library today, not from a stage of our own touchpad library.
  - Left: the owner's words after some real use (the page has the list), and the readings of both real machines with the last pieces.
- 2026-12-27T09:01Z The repeat on one of the two real machines with its newer system is in, for the moving row and for windows that come and go: read, nothing in it asks for a change.
- 2026-12-27T10:41Z blocked: Built and on main: waits for the owner's words after some real use; the touchpad library's stage (item 2) is not to be started yet.
- 2026-12-31T09:20Z D575 (owner, 2026-12-31): a swipe up with three or four fingers returns to the desktop. An overview of the windows needs another gesture, or has to share this one.
