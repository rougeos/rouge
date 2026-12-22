---
id: T101
title: Cursors: a set of our own, drawn in SVG
status: done
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-18T06:54Z
parent: T093
---

## Goal

The owner found the open cursor sets outdated beside macOS's (2026-12-17) and asked whether we could draw our own in SVG and render it, "inspired by the more rounded nature of Apple's, and with the accent color for the spinners".

First a draft for the direction:
- the core kinds (arrow, pointing hand, I-beam, the grab pair, two resize arrows, not-allowed, copy, crosshair, and the two busy cursors animated in the accent) in two or three drawing directions,
- shown on the private review page beside macOS's and the open sets,
- with try-it pads.

The drawings are ours (MIT like the rest), drawn from scratch: rounded and modern, never traced or copied from Apple's artwork.

Once the owner picks a direction, all 36 kinds are drawn, and the build renders them to Xcursor files at 24, 36 and 48 px and ships the SVGs for compositors that draw them.

## Done when

- [x] A draft of the core kinds in two or three directions is on the review page, with the sources as SVG under kit/design/cursors/ and a script that renders them at 1x, 1.5x and 2x.
- [x] The owner has picked a direction (inbox).
- [ ] All 36 kinds drawn in the picked direction, hot spots set, busy cursors animated, rendered at 24, 36 and 48 px; the page shows the full set.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T23:14Z started
- 2026-12-17T23:14Z started
- 2026-12-17T23:14Z Handed to the cursor review's agent with the owner's words: two or three drawing directions for the core kinds, spinners in the accent as one substitutable color, drawn from scratch (not traced from Apple's), rendered at 1x, 1.5x and 2x onto the private review page beside macOS's.
  - Branch kit/t101.
- 2026-12-17T23:26Z Three SVG drafts (A soft, B crisp, C round; 12 kinds each) in kit/design/cursors/ours/, drawn by ours/draw.mjs; accent read from theme.css and substituted at build;
  - shown on the page in build/t093-page beside macOS, with spinners in three accents. Pushed db5fbe7 to kit/t101; waiting on CI.
- 2026-12-17T23:38Z Coordinator looked at the three drafts enlarged: the arrow of draft A is close;
  - the hands of all three read as a mitten with a stick for a finger and are sent back for a redraw from real finger shapes, judged at true 24 px size.
  - The private page was refreshed as it stands (18 open sets in three groups, macOS, the three drafts), and the owner told plainly that the hands are not there yet.
- 2026-12-17T23:41Z Hands redrawn after coordinator review: each finger a separate 3 pt capsule with its own edge, drawn back to front (white gaps when filled, black lines when outlined); index as wide as the others;
  - thumb with a joint behind the palm; clean wrist cut; sides on whole points at 1x.
  - C's edge 2 -> 1.5 pt. Sheets for the coordinator: build/t101/hands-2x-enlarged.png and hands-1x-enlarged.png (rows: A filled, A outlined, C outlined; light and dark; enlarged plus true 1x and 2x).
  - Page not rebuilt yet, as asked. Pushed d4de09a to kit/t101.
  - First run 50182936242: build, unit, pictures green on both arches; conformance and behaviour still running when superseded by the push.
- 2026-12-18T00:07Z CI run 50185963972 on 2ba2171 (kit/t101) passed: build, unit, pictures, conformance and behaviour, on arm64 and x86_64.
  - Not marking done; the coordinator chooses the hand direction from build/t101/hands-*.png.
- 2026-12-18T00:10Z Owner, 2026-12-17, after the second round: "ours looks very messy right now. I wanted something a little more rounded for the sharp edges of cursors, but the hands look very amateurish.
  - Can you get Astra to take a shot at it? Maybe take inspiration from the Windows hands: more modern than the old school gloves."
  - The coordinator started Codex on the arrow and the three hands (free-form paths on the 24 pt box, judged at 24 px from its own renders), in a scratch folder that names nothing of the project;
  - the first agent stops iterating on its hands and prepares the page for one clean direction.
- 2026-12-18T00:11Z Build and page now take one direction for ours (drafts A/B/C removed) plus hand-drawn kinds: ours/drawn/<kind>.svg or --ours-drawn DIR, viewBox 0 0 24 24, hot spot in data-hot="x y" (data-delay for frames);
  - generated kinds fill the rest, spinner and accent unchanged. Tested on a sample folder into build/t101/page-test (hot spots scale correctly, no console errors). build/t093-page not rebuilt, as asked.
  - Pushed to kit/t101.
- 2026-12-18T00:13Z Owner, 2026-12-17: "for our own DE, we can just use SVG cursors everywhere, and even beyond that: not use limited framerate animations.
  - We could use real SVG animations for the spinners for example so that they render at 120hz on supported screens. We also don't need to allow apps to override cursors."
  - Recorded as Q98 with the coordinator's reading and three points to settle (bitmap files still built for programs outside the cursor-shape protocol; hiding the pointer and pictures for drawing apps; the animation declared in the drawing and evaluated by our renderer).
  - For the drawing work it means: the SVG is the shipped form, drawn for any scale, still fitted to whole pixels at 1x.
- 2026-12-18T00:17Z D83 (owner, 2026-12-17) settles the form: vector cursors drawn by the compositor, moving ones animated by our renderer at the display's rate, apps choosing a kind and supplying a picture only for a non-standard cursor;
  - the compositor's part is T106, the recognisable bitmap set is Q98.
- 2026-12-18T00:18Z Codex drew the arrow and the three hands (nine passes on its own renders): one continuous outline per hand, white fill, 1.1 px near-black outline with a thin white edge outside, no shadow;
  - the arrow black with a 1 px white edge and slightly rounded corners.
  - The coordinator looked at them enlarged and at true size on light and dark: a clear step up; the outline is on the heavy side and the open hand's last two fingers crowd at 24 px.
  - Sources copied to build/t101/astra/; the first agent wires them into the page as the single draft of ours.
- 2026-12-18T00:20Z Wired in the hand-drawn arrow, pointer, grab, grabbing (kit/design/cursors/ours/drawn/).
  - Generated kinds restyled to match: no shadow, 1 pt white edge, copy/progress use the drawn arrow at 85%, not-allowed and wait made smaller; generated hands removed.
  - Note: drawing rules as ours and a D83 paragraph. build/t093-page rebuilt with macOS and Windows rows (69 sprites, 4.0 MB; headless light/dark: no console errors, all files 200).
  - Pushed to kit/t101; CI run not read yet.
- 2026-12-18T00:22Z The review page now shows one draft of ours: the drawn arrow and three hands, and the generated text, crosshair, resizes, not-allowed, copy and busy cursors restyled to the same edge (no shadow).
  - The coordinator viewed the sheet beside the macOS and Windows rows at 2x: arrow and hands hold up;
  - the resizes, not-allowed and the spinner are heavier and plainer than the hands and are the next to redraw. Branch kit/t101 at 9f29ed2, its run 50191395849 in progress, not read yet.
- 2026-12-18T00:31Z The owner on the drawn cursors, 2026-12-17: bigger than the Mac's ("We should have roughly the same scale") and the hands "still too messy";
  - take inspiration from the plain hands macOS shipped in 2025 before returning to the glove.
  - Measured at 1x (solid pixels): arrow 13x19 against the Mac's 10x16, pointing hand 18x20 against 16x19, open hand 21x20 against 16x18, closed hand 18x15 against 13x13.
  - The cause was the coordinator's brief, which let the drawing fill the 24 box.
  - Third round started with exact sizes and a plainer hand described in words (egg palm with no wrist, even round-tipped fingers, one line between fingers, nothing inside the palm, a bolder outline);
  - reference pictures of that set are kept untracked under build/cursors/macos26/.
- 2026-12-18T00:39Z Third round drawn by Codex at the Mac's sizes (arrow 11x17, pointing hand 16x19, open hand 16x18, closed hand 14x14 at 1x, measured by the preview script): an egg palm with no wrist, even round-tipped fingers with one line between neighbours, nothing inside the palm, a 1.32 px outline.
  - The coordinator looked at the sheet on light and dark: clean and of one family; at 1x the open hand's fingers leave little white inside them and the fist's thumb is nearly lost.
  - Copied to build/t101/astra3/; the page agent wires them in and brings the generated kinds to the same scale.
- 2026-12-18T00:41Z Round 3: new drawn arrow and hands (Mac-sized, egg palm, 1.32 pt outline) in ours/drawn; every generated kind sized to the Mac's solid-pixel box at 1x within a pixel;
  - copy/not-allowed/progress carry the full-size arrow with a badge below on a 28x36 canvas. build/t093-page rebuilt with macOS and Windows rows (69 sprites, 4.0 MB; headless light/dark clean).
  - Sheets build/t101/ours-vs-ref-r3-*.png. Note updated. Pushed b46889e to kit/t101; CI not read yet.
- 2026-12-18T00:42Z The review page shows the third round: every kind of ours within a pixel of the Mac's drawn size at 1x (table in the agent's report; copy, not-allowed and progress now carry the full arrow with a badge below, as the Mac does).
  - The coordinator viewed the 2x sheet against the macOS row: arrow and hands sit at the Mac's scale;
  - the resize arrows and the badges are heavier and plainer than the Mac's and are the next to draw by hand. Branch kit/t101 at b46889e, run not read yet.
- 2026-12-18T01:15Z The owner on the third round, 2026-12-17: "we're trending in the right direction. The arrow cursors are still too big and old school, let's have a pass at that.
  - For the spinners: Let's go with Gnome's design (adwaita), only for the spinner itself not the cursor next to it, and with the accent color in it instead of just the gray."
  - The coordinator reads "the arrow cursors" as the resize arrows (solid double arrows with a shaft, 22 px wide), not the main arrow, and says so to the owner.
  - Started: Codex draws the four resize cursors smaller and plainer (targets 17x9 and 13x13 at 1x);
  - the page agent draws our own spinner in Adwaita's design from measurements (not their files: LGPL-3.0 or CC-BY-SA-3.0), with the accent in the moving part, as one vector the renderer turns (D83).
- 2026-12-18T01:18Z Round 4 spinner: measured Adwaita 51.0's wait/progress (18 pt disc with 1 pt white edge and faint shadow, grey #828282 track r 4.7 w 1.9, white 115-degree arc with round ends, 60 frames x 16 ms = 0.96 s linear clockwise).
  - Drew our own: same design, accent arc, no shadow; one SVG per busy cursor with a turning group and its period in metadata;
  - page frames made by rotation. progress = full-size arrow + spinner at 61% over its lower right. build/t093-page rebuilt (69 sprites, 4.1 MB, headless clean); sheets build/t101/spinner-r4-*.png.
  - Pushed 1e10cd8 to kit/t101; CI not read yet.
- 2026-12-18T01:23Z Resize cursors (ew, ns, nwse, nesw) wired in from the hand-drawn set; generated resizes dropped. build/t093-page rebuilt (69 sprites, 4.1 MB, headless clean); sheets build/t101/resize-r4-*.png.
  - Smaller than the Mac's (16x8 vs 22x14 at 1x); diagonals read as a cut square at 1x, as two heads at 2x. Pushed to kit/t101; CI not read yet.
- 2026-12-18T01:25Z Diagonal resizes replaced by the ew pair turned 45 degrees; build/t093-page rebuilt (headless clean); sheets build/t101/resize-r5-*.png.
  - They read as two heads at 1x and 2x; 1x softer than the straight pair, white edge grey on dark. Pushed to kit/t101; CI not read yet.
- 2026-12-18T01:40Z The owner on round 4 (2026-12-18): much better than before, the resize arrows are good for now.
  - What remains: one consistent way to show a small sign next to the pointer (today the plus and the spinner do it in two ways): try the pointer without its tail and a circle in that place, the same for every cursor of that kind;
  - and the plus and the 'minus' (read as the not-allowed sign) redrawn, with some color, perhaps the accent on the plus alone.
  - Round 5 started on exactly that: copy, not-allowed and progress from one head and one disc.
- 2026-12-18T01:50Z Round 5 drawn and looked at by the coordinator: copy, not-allowed, progress, alias, help and context-menu from one tailless head and one disc in the tail's place, all 15 x 18 at 1x with the same hot spot;
  - the plus on an accent disc, not-allowed red (a neutral one kept beside it), the spinner inside the disc.
  - Weak at 1x: the progress ring inside the disc and the question mark; white on the yellow accent is low in contrast. Being put into the set and the review page.
- 2026-12-18T01:53Z Round 5: the pointer-with-a-sign family (copy, not-allowed, progress, alias, help, context-menu) is in ours/drawn, replacing the generated copy/not-allowed/progress;
  - progress turns about (15, 16) from progress.json (960 ms, clockwise, linear), checked: only pixels inside the disc change between frames. copy/progress take the accent (checked in the files and on the accent rows);
  - not-allowed fixed #ff453a. Merged origin/main first. build/t093-page rebuilt (72 files, 69 sprites, 4.1 MB; headless clean).
  - Sheets build/t101/badges-r5-*.png. Pushed f1a9c8d; run 50204741884 in progress (previous push 31e7efb passed, run 50200962164).
- 2026-12-18T01:54Z Round 5 is in the set on kit/t101 (f1a9c8d) and on the owner's review page (updated by the coordinator after reading the sheets and scanning the page).
  - Seen beside the Mac's: our disc is about half the width of the Mac's badge (the whole cursor 15 x 18 at 1x against the Mac's 19 x 31), which is why the ring, the question mark and the curved arrow are soft at 1x;
  - everything reads at 2x. Open for the owner: whether the disc should grow.
- 2026-12-18T02:15Z The owner on round 5 (2026-12-18): a lot better; likes the circles and their consistency;
  - their position is what must change: "Let's take inspiration from macOS who manages to center them in the center line of the cursor while at the same time not moving the base cursor."
  - Measured on the Mac's copy cursor at 1x: the badge's centre is on the line through the tip at 22.5 degrees from vertical (the arrow's own axis), directly under the head, its left edge level with the arrow's, and the head is the unchanged base arrow.
  - Round 6, made by the coordinator from round 5's drawings: the whole base arrow, unmoved, and the same disc with its sign moved onto that line under the head (centre 6 right of and 15 below the tip), over the tail;
  - the drawing sits one unit higher in its box so the disc is not clipped, with the hot spot moved with it (6 3).
- 2026-12-18T02:19Z Round 6: the sign family with the whole plain arrow and the disc on its axis (hot 6 3, disc at 12 18); progress turns about (12, 18) from its own data-centre.
  - Build takes each drawn file's own data-hot (nothing assumed 6 4).
  - Checked from the page's images: aligned at hot spots, the head of all six is pixel for pixel the plain arrow's at 1x and 2x except where the disc's edge meets it;
  - the try-it pads set each cursor's own hot spot. build/t093-page rebuilt (72 files, 4.1 MB; headless clean); sheets build/t101/badges-r6-*.png and badges-r6-overlay.png.
  - Pushed 41a7c93.
- 2026-12-18T02:20Z Round 6 is in the set (kit/t101 at 41a7c93) and on the owner's review page (updated by the coordinator after reading the sheet and scanning the page).
  - Checked by the agent: with hot spots aligned, every pixel of the arrow's head in the six cursors equals the plain arrow's, apart from the few where the disc's white edge meets it.
  - Weak: on light grounds at 1x the black discs (progress, alias, help, context-menu) merge with the black arrow, the seam between them being one pixel; the signs at 1x as in round 5.
- 2026-12-18T04:45Z The owner on round 6, 2026-12-18: "the circles under the pointer are WAY too small. I said to look at macOS: you should clearly see that these are not at all comparable right now."
  - "Also, the hand cursors are nice but too small." "I think the default cursor could also have a very subtle shadow."
  - Measured by the coordinator from the reference pictures at 2x, in points: the reference arrow is 10.5 x 17.5 with its outline (8 x 14.5 black);
  - its copy badge is a disc 18 across, its centre 9.5 right of and 22 below the tip (24 away, on the arrow's axis), its left edge level with the arrow's black left edge, its top 2 above the arrow's black bottom;
  - the whole cursor is 19 x 31.5. Ours in round 6: arrow 11.5 x 17.5 (9.5 x 15.5 black), badge 11.25 across with its ring (9.25 coloured): about half the diameter, a quarter of the area.
  - So the coordinator's mistake in round 6 was to move the badge and keep its size.
  - Hands: ours 16.5 x 19 (pointing), 17 x 18 (open), 15 x 14 (closed) against the reference's 16.5 x 19.5, 16.5 x 19.5, 14 x 14.5: the same size by the numbers, and still too small to the owner's eye, so round 7 offers them larger.
  - Round 7: the badge at the reference's proportion, larger hands, and a faint shadow to choose.
- 2026-12-18T04:58Z Round 7, owner on round 6: "the circles under the pointer are WAY too small. I said to look at macOS: you should clearly see that these are not at all comparable right now."
  - "Also, the hand cursors are nice but too small." "I think the default cursor could also have a very subtle shadow."
  - "Standalone spinner cursor is also too small."
- 2026-12-18T04:58Z Round 7 done on kit/t101 (93f37787, merged with main as 1c43a657): badge disc 18 pt + 1 pt ring centred (15, 25) in a 28 x 40 box, hot spot (6, 3) unmoved, measured 20 x 33 pt against the Mac copy 19 x 31.5 (disc centre 9 right and 22 below the tip against 9 and 21);
  - signs re-weighted after the Mac plus (2 pt in 18); hands +15% shipped (+25% shown);
  - wait 22 pt shipped (20, 24 shown), same spinner proportions as the progress badge;
  - subtle shadow 1 pt down, 1.5 pt blur, 22% on every kind as a set parameter baked by the build (reference strength fitted at 1/2/33%).
  - Review page rebuilt with a round-7 block (123 new images under img/r7).
- 2026-12-18T04:58Z Review page strip cells now grow with the 28 x 40 cursors (667c60fd); page checked headless light and dark, no console errors, all files 200 but the favicon; name scan clean.
  - Waiting on the kit run for 667c60fd.
- 2026-12-18T05:08Z Round 7 reviewed by the coordinator (the page's screenshots and the overlay looked at; the text scanned for private names, none) and the private review page updated with it: the sign disc 18 pt with a 1 pt ring, centred 9 right of and 22 below the tip (the reference: 9 and 21);
  - hands shipped at +15% with +25% beside them; the wait spinner at 22 pt with 18, 20 and 24 beside it;
  - a shadow of 1 pt down, 1.5 pt of blur, 22% black on every kind, with none and the reference's strength beside it. Waiting for the owner's look.
  - Not landed: kit/t101 and its run are still to be read.
- 2026-12-18T05:08Z Kit run 50228637991 on 667c60fd: every arm64 job green so far (build, unit, pictures, behaviour 1-3, macOS); conformance still running when read.
- 2026-12-18T05:11Z The owner on round 7: "For the cursors: when there's a circle, remove the pointer's tail."
  - Round 8: the pointers that carry a disc use the arrow's head without its tail; the disc placed again under the head; the rest of round 7 unchanged and still waiting for the owner's word.
- 2026-12-18T05:13Z The owner, on the coordinator's brief for round 8: "I didn't ask for the circle to be moved."
  - The brief had invited the agent to place the disc again; corrected: round 8 removes the tail and changes nothing else (the disc stays at round 7's position and size).
  - The coordinator's mistake: adding a change the owner had not asked for to something they had just reviewed.
- 2026-12-18T05:14Z Round 8, owner on round 7: "For the cursors: when there's a circle, remove the pointer's tail." Then, correcting the brief: "I didn't ask for the circle to be moved."
  - Done on kit/t101 (985546bd): the six pointers with a sign (and the neutral not-allowed alternate on the page) draw the plain arrow's head without its tail;
  - disc, tip, hot spot and 28 x 40 box exactly as round 7. A trial that moved the disc 3 pt up the axis was dropped before anything was built from it.
  - Left as is: about 2 pt of ground between the head's underside and the disc's ring. Page rebuilt with a round-8 section.
- 2026-12-18T05:15Z Round 8 reviewed by the coordinator (the enlarged row looked at; the page's text scanned) and the private review page updated: the pointers that carry a disc draw the head alone, the disc exactly where round 7 had it.
  - What it leaves, shown as it is: about 3 pt between the head's black underside and the disc's colour, about 1 pt of bare ground between their white edges on a light ground;
  - the reference's disc sits closer to its arrow. For the owner to say.
- 2026-12-18T05:16Z The owner, 2026-12-18: "Also for our cursors: I'm not sure I love the big white outline around every single one. There should be a rule for when it's needed and when it's not.
  - The macOS and windows hand pointers don't have an outside and they work tell. So maybe the outline is only when the middle is primarily black?"
  - Round 9: the rule written (the white outer edge only where a shape's outermost ink is dark; a white body inside a black line gets none), every kind classified, the set redrawn to it with nothing else changed, the undecided kinds (coloured discs, the spinner) shown both ways.
- 2026-12-18T05:18Z Round 9, owner 2026-12-18: "Also for our cursors: I'm not sure I love the big white outline around every single one. There should be a rule for when it's needed and when it's not.
  - The macOS and windows hand pointers don't have an outside and they work tell. So maybe the outline is only when the middle is primarily black?"
- 2026-12-18T05:18Z Round 9 on kit/t101: rule written in kit/design/cursors.md (outer white edge where the outermost ink is a solid fill a ground can match; none for a black line around a white body) with a table of every kind.
  - Only the hands changed (white outside removed, nothing else): now 17 x 20, 17.5 x 19, 15.5 x 14.5 pt against the Mac 16.5 x 19.5, 16 x 19, 14 x 13.5.
  - Coloured discs keep their ring (no-ring contrast: accent 1.9:1 on white, red 1.2:1 on mid-grey); both shown. Our edge is 1.0 pt at 2x, the same as the Mac arrow (Windows none), so no narrower option.
  - Page has a round-9 section.
- 2026-12-18T05:20Z Round 9 reviewed by the coordinator (the page's round-9 block looked at; the text scanned) and the private review page updated.
  - Only the three hands changed: their white outside the black line is gone, nothing else.
  - The agent's rule: a shape has the 1 pt white outer edge when its outermost ink is a solid fill a ground can match (black, or a colour); a black line around a white body has none.
  - The coloured discs of copy and not-allowed keep their ring by the agent's call, shown both ways for the owner (without the ring the accent disc is 1.9:1 on white, the red 1.2:1 on mid-gray).
  - Hands now: pointing 17 x 20 pt (the reference 16.5 x 19.5, Windows 17 x 23), open 17.5 x 19, closed 15.5 x 14.5. The edge where it stays is 1.0 pt, the same as the reference's arrow.
  - Waiting for the owner's word on rounds 7 to 9.
- 2026-12-18T06:37Z Round 10 asked of the agent, from the owner's words: "The arrow cursors (left right resize and all) are just a little too small. But only by a little bit."
  - The double-arrow family only, 10% larger as shipped with 5% and 15% shown beside it; stroke, white edge and shadow unchanged; nothing else touched.
- 2026-12-18T06:38Z Round 10, owner: "The arrow cursors (left right resize and all) are just a little too small. But only by a little bit."
  - Family: ew-, ns-, nwse-, nesw-resize (the only kinds drawn with the shared double-arrow head; the set has no col/row/one-way/move cursor of its own).
  - Shipped +10% (head scaled 1.113 about the centre, 1 pt edge and shadow kept, hot spot (12, 12)): left-right 17.25 x 9.5 -> 19 x 10.25 pt, diagonals 13 -> 14.25 pt square (Mac 23 x 14 and 15 x 15, Windows 23 x 9.5 and 17 x 17). +5% and +15% shown on the page (img/r10).
  - At 1x the scaled heads are a little softer.
- 2026-12-18T06:39Z Round 10 is on the owner's private review page (updated by the coordinator after reading the section and looking at the before, +10% and reference strips): the four resize kinds at +10% as shipped on the branch (ee51537a), with +5% and +15% beside them.
  - Waits for the owner's pick.
- 2026-12-18T06:54Z checked: A draft of the core kinds in two or three directions is on the review page, with the sources as SVG under kit/design/cursors/ and a script that renders them at 1x, 1.5x and 2x.
- 2026-12-18T06:54Z checked: The owner has picked a direction (inbox).
- 2026-12-18T06:54Z checked: Checked by the coordinator and on main.
- 2026-12-18T06:54Z done

## Result

On main as b250d68b (signed), on run 50241610273 read by the coordinator (16 of 16).

The owner, 2026-12-18: cursors are "good enough for a v1. We'll tweak again after we get some miles on it."

The set is as round 10 left it, the four resize cursors 10% larger. 17 of the 36 kinds are drawn; the other 19 are T160, so the third item stays unchecked.

Scanned before landing: no binary file, no embedded image, nothing of another system's artwork.
