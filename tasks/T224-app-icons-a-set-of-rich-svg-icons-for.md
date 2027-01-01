---
id: T224
title: App icons: a set of rich SVG icons for the core apps
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-18
updated: 2027-01-01T06:26Z
preview: page App icons: round 8
---

## Goal

The owner, 2026-12-18: "Let's use Astra, or some other agent, to start building a set of high quality SVG icons for the core apps we'll use. Let's go for a more rich style than the minimalist icons.

Different apps can have different color to make it easier to tell apart."

These are the apps' own icons (dock, app grid, launcher, window switcher), not the line glyphs of the icon set (D68). Today the desktop prototype stands in for them with a glyph on a colored tile.

Drawn by an outside drawing agent under the direction of one of ours, which looks at every result as a picture; all of it our own drawing, with no other system's icon copied or traced.

## Choice

Round 7 of the app icons: which Photos, and is the set ready to go in? Press Open Preview.

Photos has the same drawing with four treatments: a blue sky, a pale blue sky, a blue sky in a white border, and a stronger shadow on the white sky.

I recommend the blue sky. It is the clearest at every size, also at 16. The stronger shadow alone changes little where the sky meets the tile.

Everything else is as you chose. Calendar has gray days with today in red, because your white Calendar showed them that way; pink days are beside it.

You have not said anything on Files (moved up a little), Passwords, Terminal and Agents. A yes covers them too.

1. Yes: blue sky, and the whole set goes in
2. Yes, with another Photos: I say which
3. Not yet: I say what to change

Lean: 1

## Answer

- 2026-12-24T00:38Z option 3: Not yet: I say what to change

## Thread

- 2026-12-23T11:48Z agent: Round 6 is under way, on your notes from this morning.
  - You are right about Messages: the bubble was 22 units (of 1024) too far right. I had left a stray offset in the drawing and called it centered without measuring it. That is my mistake.
  - Every icon now goes through a centering measurement (its box and its mass), the overlap check, and a look at 256, 64, 32 and 16 on light and dark before it reaches you.
  - Next: Calendar and Notes tuned as one pair, white-tile suggestions, the three Music notes, new Video shapes after outside reviews, a flat smaller asterisk on the Store bag, and other versions of Browser.
- 2026-12-24T00:25Z owner: Photos: Pale blue sky.
  - Calendar: Medium, as recommended. But the two white clips at the top are not every visible at smaller size. Could we add a little outline? Or make them slightly darker?
  - Notes: Firm, as recommended.
  - Cosmos: when rasterized at smaller sizes, like in the dock, there's a little white fringe outline visible around the sphere. Let's fix that.
- 2026-12-24T00:25Z agent, state: working on it: the pale sky goes in, then the Calendar's clips and the white fringe round Cosmos
- 2026-12-24T00:44Z agent: Round 8 is ready behind Open Preview: your changes are in, and three things are yours to judge.
  - Calendar: the two clips are now the same gray as the days. Good, or one of the two beside it (darker gray, white with an outline)?
  - Cosmos: the white fringe is gone; a white ball lay under the blue one. Does the globe look right to you now?
  - Files, Passwords, Terminal and Agents: you have not said anything on these. Which of them still need a change?
- 2026-12-26T08:03Z owner: Calendar: Let's go with the day's grey.
  - Cosmos: improved version is much better.
  - Full set is still a little generic, but works as a starting point. I'll tweak further later on.
- 2026-12-26T08:03Z agent, state: recorded: the gray clips and the new globe stay; I am getting the set ready to go in as it is
- 2026-12-26T08:05Z agent: Recorded: the Calendar keeps the day's gray, the browser keeps the new globe, and the fourteen are the starting point. The files are ready and with the coordinator to put in. When you want to tweak one, a remark here is enough.

## Done when

- [x] Three style directions, each drawn for the same four apps (Files, Settings, Mail, Browser), on one review page with every size from 16 to 256 in light and dark and in a dock; the owner picks one
- [x] The chosen style written down as rules (the base shape and its grid, light, depth, color per app, what is allowed in the SVG so that our renderer and a build-time rasterizer both draw it) in kit/design
- [x] The first set in that style: Files, Settings, Browser, Mail, Calendar, Messages, Photos, Notes, Videos, Music, Passwords, Store, Terminal, Agents;
  - each an SVG of our own drawing, legible at 16 and 32
- [ ] The icons in the repository with a rule for where they live and how an app names its icon; the desktop prototype's dock, app grid and launcher use them; looked at by the coordinator on main

## Log

- 2026-12-18T23:43Z started
- 2026-12-18T23:46Z Found: the renderer (our Rune fork, default features) rasterizes color SVG with resvg 0.50 (gradients, clips, masks, filters), as images and as colour icons;
  - the framework exposes no element for it yet: our icon element takes one path and tints it. So the app icons ship as SVG masters and the build-time rasterizer is resvg 0.50, the renderer's own.
  - Reference pictures of macOS's four apps converted read-only for the private review page (not tracked).
  - Base shape fixed: 1024 canvas, 832 body at 96, our corner-continuous superellipse at r 208 (the dock tile's 12 on 48).
- 2026-12-18T23:47Z Style briefs written: one construction for all (1024 canvas, the shared base, one cast shadow, light from above, a 560 unit subject area, no line under 40 units so that 16 and 32 px hold, a per-app palette: Files blue, Settings graphite, Mail orange, Browser teal) and three directions:
  - (a) a glossy dimensional object on a pale base tinted with the app's hue, (b) paper and glass:
  - flat layers stacked with soft shadows and a frosted translucent sheet on a rich base, (c) a bold white symbol with an inner highlight and a cast shadow on a deep base with a glow.
  - Round 1 started: the outside drawing agent draws the four apps in each direction, in a neutral scratch folder.
- 2026-12-18T23:49Z Safe SVG features measured: eleven test drawings (linear and radial gradients with focal point and transform, stop and group opacity, clip, luminance mask, blurred shadow, drop shadow with flood and composite and merge, strokes, color matrix) drawn at 256 by resvg 0.50
  - and by headless Chromium agree within 0.3 to 0.6% RMS, all of them. macOS's own sips (CoreSVG) ignores every filter and so is no judge of shadows;
  - its QuickLook thumbnailer draws them. feColorMatrix is dropped from the allowed list; the rest stands.
- 2026-12-19T00:00Z Round 1 judged (resvg 0.50 renders at 256 to 16, light and dark). (a) dimensional object: closest to the bar; folder, gear and envelope clean and of one family;
  - the globe's bands read as a ball's seams, not a globe, and the pale base is weak on light grounds. (b) paper and glass: the glass does not read (a grey sheet, no frost), the globe is a line drawing;
  - too thin for 'rich'. (c) bold symbol: flat white pictograms, which is the minimalist look being replaced; the folder's cut reads as a hanger and the mail's V as a check mark.
  - All four sizes hold at 32; at 16 the subjects of (a) are small.
  - Round 2: precise corrections for each; (c) gets real depth (an extruded symbol), (b) real frosted glass (a blurred copy of what lies beneath, clipped to the sheet).
- 2026-12-19T00:09Z Round 2 judged. (a): stronger base, larger objects and an elliptical contact shadow work;
  - the globe now reads as a globe, but its latitude bands run past the sphere's edge, and the folder's papers still show only a sliver. (b):
  - the frost now reads as glass, but white blurred over white makes mud (the folder's front is a white smear, the envelope's pocket pink haze), and the globe hidden behind a glass card reads as a drawer at 32 and 16. (c):
  - the extruded symbols give real depth and hold at 16;
  - the envelope's V groove reads as an inner flap.
  - Round 3: the bands clipped to the sphere and the papers raised 60 units in (a); glass tinted with the hue, less blur and a smaller card in (b); the envelope's flap as a raised slab of its own in (c).
  - The drawing agent installed a renderer from the local npm cache into temporary folders outside its scratch folder; they were removed, and its briefs now forbid that.
- 2026-12-19T00:14Z Round 3 judged. (a): the globe's bands now end on the sphere;
  - the papers show 78 and 46 units as asked, which still reads as a sliver (the figure was mine and too small). (b): the tinted glass reads as blue and orange glass and no longer muddies;
  - the browser still fails (a dome on a plinth at 256, a blob at 16), the envelope's pocket still glows white at its center. (c): the flap as a raised slab works in principle but is too faint: at 32 and 16 the envelope is a blank white card.
  - Round 4 for all three. The drawing agent again left a renderer in a temporary folder outside its scratch folder despite the brief (from round 2); removed.
- 2026-12-19T00:19Z Round 4 judged and stage 1 finished. (a) the papers now read; (c) the flap has its own tone and shows as a V down to 32 (faint at 16); (b) the browser is now a globe with a glass lens.
  - The drawing agent missed the envelope's glow in (b) twice, so the agent directing it repaired that by hand (the letter left out of the blurred copy behind the glass), plus a light rim on (b)'s globe.
  - Review page built (one self-contained page, about 760 KB: the three directions and the reference at every size from 256 to 16 on light and dark, a dock row each, a light and dark switch).
  - Draft of the construction, the allowed SVG features and the three directions pushed as kit/design/app-icons.md on kit/t224. Recommendation: (a).
  - Waiting for the owner's choice.
- 2026-12-19T00:19Z checked: Three style directions, each drawn for the same four apps (Files, Settings, Mail, Browser), on one review page with every size from 16 to 256 in light and dark and in a dock;
  - the owner picks one
- 2026-12-19T00:19Z Correction: the first 'Done when' item was ticked too early by the directing agent; its last part (the owner picks one) is not yet true.
  - The task tool has no untick; the coordinator should untick it until the owner has chosen.
- 2026-12-19T00:24Z Stage 1 read by the coordinator: the three sheets (a dimensional object, b paper and glass, c bold symbol with depth) at every size on light and dark, and the review page's text and markup in full (it names nothing of ours).
  - The page is with the owner as a private page titled 'App icons: three directions', with the macOS reference row the owner asked for.
  - The first 'Done when' item was ticked early by the agent and is unticked: the owner has not chosen yet. Question in the inbox.
- 2026-12-19T00:24Z asked: App icons, stage 1: three style directions, each drawn for Files, Settings, Mail and Browser, are on the private page 'App icons: three directions' (link in the coordinator's message), at 256 down to 16 px, on light and dark, in a dock, with macOS's icons as the reference row.
  - A: one glossy object per app on a lightly tinted tile. B: flat layers with a frosted glass sheet on a rich tile.
  - C: a heavy white symbol with a visible side on a deep tile. The agent's pick is A (the richest, the most consistent family; its weak point is 16 px, to be fixed by larger subjects at small sizes).
  - The chosen direction is then drawn for the whole first set. A note on what to change in the one you pick is welcome (tile color strength, how glossy, the subjects).
  - (1: A, the dimensional object on a light tinted tile; 2: A's objects on C's deep colored tiles; 3: B, paper and glass; 4: C, the bold symbol with depth)
- 2026-12-19T01:01Z answered: option 4 (C, the bold symbol with depth); Given in conversation with the coordinator, 2026-12-18: "For app icons: so far Option C is by far the best.
  - But I'm not the biggest fan of the colors. Settings grey is too dark, browser is a weird color.
  - Also, the folder icon looks off. But great first attempt."
  - So: direction C; a revision round on the four before the set is drawn (Settings' grey lighter, another color for the browser, the folder redrawn).
- 2026-12-19T01:01Z Owner chose direction C (bold symbol with depth): 'so far Option C is by far the best. But I'm not the biggest fan of the colors.
  - Settings grey is too dark, browser is a weird color. Also, the folder icon looks off.'
  - Round 2 of the review started: three lighter greys for Settings, three or four browser hues shown as family rows, three folder constructions, and the palette written as a rule with a hue for each app of the first set.
- 2026-12-19T01:09Z Round 2 of direction C ready for the owner.
  - Settings: four greys from the present one to a light silver; S2, a mid grey, recommended (S3's light gear washes out at 32, S4's graphite gear breaks the white symbol).
  - Browser: teal, sky, indigo, violet and green shown as rows of the four together at 56 and 32; sky recommended with Files one step deeper toward indigo (green would take Messages' hue).
  - Folder: three constructions by the outside agent (classic closed, slightly open, a soft silhouette after the interface's folder glyph);
  - the soft silhouette recommended, the only one that reads as a folder at 16. The colors were recolored by a script from one rule, not redrawn.
  - The palette written as a rule in OKLCH, with a hue for each of the 16 apps of the first set (kit/design/app-icons.md on kit/t224); no tile takes the accent.
  - The review page rebuilt as round 2 (about 1 MB; A and B dropped from it, their files kept). The drawing agent created nothing outside its folder this round (checked).
- 2026-12-19T01:09Z Round 2 read by the coordinator (the page's text and markup in full; the folders, the browser family rows and the recommended four as pictures) and put on the owner's private page, now titled 'App icons: direction C, round 2'.
  - Question in the inbox.
- 2026-12-19T01:09Z asked: App icons, round 2 of direction C, on the same private page (now 'App icons: direction C, round 2'): only what you named changed.
  - (1) Settings: four greys from the present one to light silver.
  - (2) Browser: teal, sky, indigo, violet and green, each shown as the four icons together.
  - (3) The folder: three constructions (classic closed, slightly open, a soft silhouette after our interface's folder glyph).
  - (4) A palette strip: one tile color for each of the sixteen apps of the first set, from one rule, so you can judge the colors before the rest is drawn.
  - The agent's picks: the mid grey (S2), sky for the browser with Files one step deeper, the soft folder (F3). With your picks the whole set is drawn.
  - A note can name any other mix (for example 'S3, green, F2') and anything in the palette to change.
  - (1: The agent's picks: mid grey, sky browser with Files deeper, soft folder; 2: The agent's picks, but the lighter silver for Settings (S3); 3: Another mix: I will say which in a note; 4: Not there yet: another round on what I describe)
- 2026-12-21T02:07Z reworded: App icons, round 2 of direction C, on the same private page (now 'App icons: direction C, round 2'): only what you named changed.
  - (1) Settings: four greys from the present one to light silver.
  - (2) Browser: teal, sky, indigo, violet and green, each shown as the four icons together.
  - (3) The folder: three constructions (classic closed, slightly open, a soft silhouette after our interface's folder glyph).
  - (4) A palette strip: one tile color for each of the sixteen apps of the first set, from one rule, so you can judge the colors before the rest is drawn.
  - The agent's picks: the mid grey (S2), sky for the browser with Files one step deeper, the soft folder (F3). With your picks the whole set is drawn.
  - A note can name any other mix (for example 'S3, green, F2') and anything in the palette to change.
  - (1: The agent's picks: mid grey, sky browser with Files deeper, soft folder; 2: The agent's picks, but the lighter silver for Settings (S3); 3: Another mix: I will say which in a note; 4: Not there yet: another round on what I describe)
- 2026-12-21T03:07Z answered: option 1 (The agent's picks: mid grey, sky browser with Files deeper, soft folder); Recommended set is a good start. Let's move on to the other apps.
- 2026-12-21T03:09Z The owner chose the recommended set (Files soft silhouette in the deeper blue, Settings mid gray, Mail unchanged, Browser sky): 'Recommended set is a good start. Let's move on to the other apps.'
  - The icons agent is resumed: the style written down, then the twelve other apps of the proposed palette, judged as a family; the review page is built as a file and created by the coordinator.
- 2026-12-21T03:10Z Owner chose the recommended four (S2 mid grey, sky browser with Files deeper, the soft folder): 'Recommended set is a good start. Let's move on to the other apps.'
  - Next: the style written down as rules, and the twelve other apps of the proposed palette drawn in it and judged together.
- 2026-12-21T03:11Z The style written down as rules in kit/design/app-icons.md on kit/t224: the tile and its color rule (OKLCH lightness, chroma and hue turn), the symbol's material and depth, the sizes and what changes at 32 and 16, the allowed SVG features.
  - The four chosen icons fixed. Twelve more apps started with the outside drawing agent in three batches of four, with the four as examples and each tile's colors from the proposed palette.
- 2026-12-21T03:42Z First set drawn: the twelve other apps (Calendar, Messages, Photos, Notes, Videos, Music, Passwords, Software, Terminal, Agents, Tasks, Calculator) by the outside drawing agent in three batches of four, each tile then set to the proposed palette by script.
  - Judged together at 64, 32 and 16 on light and dark and in a dock: two collisions at 16 (the to-do check-in-a-ring read as the browser's globe, the front-view package as the folder) fixed with new symbols in a second round, with the clapperboard's bar and the calendar's grid;
  - Terminal's side was invisible on its dark tile (a color rule of ours, fixed).
  - Alternatives shown for Terminal (dark or lighter graphite), Calculator (amber beside Notes' yellow, or dark graphite) and the four blue-green hues.
  - Review page rebuilt for the coordinator, with the macOS reference row for fifteen of the sixteen apps (none for Agents). The drawing agent created nothing outside its folder (checked).
  - One run was interrupted with nothing written and was started again.
- 2026-12-21T03:42Z The first set is drawn: the four chosen and twelve more (Calendar, Messages, Photos, Notes, Videos, Music, Passwords, Software, Terminal, Agents, Tasks, Calculator), judged together at 64, 32 and 16;
  - two collisions at 16 redrawn (Tasks is a checklist, Software a cube seen from a corner).
  - The coordinator read the review page whole and created it as a private page for the owner (the link is given in the session, not here).
  - The style is written in kit/design/app-icons.md on kit/t224 (fa375678), not landed yet: it lands with the masters once the set is accepted.
- 2026-12-21T03:42Z asked: The first set of sixteen app icons is ready to judge on its review page (private; the link is in the coordinator's session).
  - It shows the family together at 64, 32 and 16 on light and dark, in a dock, each icon at every size, the open colors with their alternatives, and macOS's icons as reference.
  - (1) The set as a family: good enough to move on, or which ones to redraw?
  - Two were redrawn after being judged together at 16: Tasks is now a checklist (a check in a ring read as the Browser's globe), and Software is a cube seen from a corner (a box seen from the front read as the Files folder).
  - (2) Terminal's tile: (a) dark, as proposed; (b) a lighter graphite, which sits closer to Settings' gray.
  - (3) Calculator's tile: (a) amber, as proposed, next to Notes' yellow and Mail's orange; (b) dark graphite, a second dark tile.
  - Known and left as they are: Messages, Passwords, Tasks and Browser are the four closest hues and hold apart by their symbols only; Terminal's white prompt on a dark tile is close in idea to macOS's.
  - If the set is accepted, next: the masters go into the design folder with a palette file, the build makes the sizes a launcher reads, and the dock and app grid prototypes use them.
  - (1: Good as a first set, colors as proposed (Terminal dark, Calculator amber): put them in the repository; 2: Good, with other colors (I'll say which of 2b and 3b); 3: Some need redrawing (I'll say which); 4: Something else (I'll write it))
- 2026-12-22T07:27Z answered: option 3 (Some need redrawing (I'll say which)); I'm not the biggest fan of the new icons we've added. I think they look too childish and not precise enough. I think the calendar, the days are kind of weird. The messaging app, I think one bubble would be enough. The photos, I don't like the color. The notes, it looks more like a document than a note. Music, it looks childish. Video, I don't know if people still associate the clap. Passwords, I think the lock is too big. Software, I don't think people will understand what that icon is. Terminal, I think it's too big. Agents, this is, this is too basic to amateur. And tasks and calculator, we don't need them for now.
- 2026-12-22T07:28Z The owner's answer, 2026-12-22, option 3 (some need redrawing), in their words:
  - 'I'm not the biggest fan of the new icons we've added. I think they look too childish and not precise enough.'
  - 'I think the calendar, the days are kind of weird. The messaging app, I think one bubble would be enough. The photos, I don't like the color. The notes, it looks more like a document than a note. Music, it looks childish. Video, I don't know if people still associate the clap. Passwords, I think the lock is too big. Software, I don't think people will understand what that icon is. Terminal, I think it's too big. Agents, this is, this is too basic to amateur.'
  - 'And tasks and calculator, we don't need them for now.'
  - The coordinator's reading, not the owner's words: the four chosen first (Files, Settings, Browser, Mail) stand and are the bar for precision; the ten others are redrawn against them; Tasks and Calculator leave the set for now.
- 2026-12-22T07:28Z assigned: icons agent
- 2026-12-22T07:28Z started
- 2026-12-22T07:33Z Round 4 started (redraw of ten, after the owner's answer).
  - Rendered the sixteen at 256, 64, 32 and 16 on light and dark (resvg 0.50) and measured each symbol's extent and white area against the first four.
  - Next: the rules the first four keep and the twelve break, written into the style file; then candidates for the ten.
- 2026-12-22T07:40Z Step 1 done: eight rules that Files, Settings, Browser and Mail keep and the twelve broke, written under 'Precision' in kit/design/app-icons.md on kit/t224 (47f7a4eb, with origin/main merged).
  - One object, one outline; detail by cut and slab, never by ink; sized on keylines by mass; one weight; big corners outside, tight inside; front view at real proportions; a current, literal object; at most three levels of detail.
  - Candidates for the ten are being drawn by script on exact geometry (circles, arcs, filleted polygons), in the first four's construction.
- 2026-12-22T07:49Z Round 4 ready for the coordinator: a review page (one self-contained file, about 1.2 MB, in the untracked icons folder) with the eight rules, each of the ten with its current icon and two or three candidates at 256, 64, 32 and 16 on light and dark, and the recommended family of fourteen in a grid and a dock.
  - Drawn on exact geometry by script in the first four's construction; one Agents idea (faders) drawn by the outside drawing agent, started from an empty folder outside the repository (no instructions file loaded, nothing written outside it; folder emptied afterwards).
  - Recommended: Calendar six days cut through; Messages one rounded bubble; Photos cyan (H 200, Tasks' former hue); Notes a sticky note; Music two beamed notes redrawn; Videos a play button; Passwords the lock a size smaller; Software a shopping bag; Terminal the prompt at 64-unit strokes; Agents one task dispatched to three agents.
  - Looked at as pictures (resvg 0.50) at 256, 64, 32 and 16 on light and dark, the family at 32 and 16 enlarged, and the page itself in headless Chromium. Waiting for the coordinator.
- 2026-12-22T07:55Z preview: page App icons, round 4
- 2026-12-22T07:55Z Round 4 is drawn and its page read by the coordinator (its text whole, its script, its 57 embedded pictures checked as pictures, the family sheet and one page of the candidates looked at).
  - First the agent wrote why the twelve read as childish beside the first four, as eight rules now in kit/design/app-icons.md (branch kit/t224): one object with one outline; detail by cut and raised slab, never colored marks on the white; symbols sized by mass, none past 600 units; one line weight; large corners outside and tight ones in cuts; seen from the front; a current, literal object; at most three levels of detail.
  - Then two or three candidates for each of the ten, each beside the current icon, at 256, 64, 32 and 16 on light and dark, and the recommended family of fourteen together.
  - Tasks and Calculator are out of the set for now; their files are kept.
- 2026-12-22T07:55Z asked: App icons, round 4: the ten you named are redrawn, two or three candidates each. Press Open Preview to see them beside the current ones, at every size, light and dark. The agent's pick for each: - Calendar: six days cut through the page (B). - Messages: one rounded bubble (A). - Photos: cyan, with the pink picture gone (A). - Notes: a square sticky note with a lifted corner, no lines (A). - Music: the two notes redrawn precisely (A). Headphones are B. - Videos: a play button (A). - Passwords: the same lock, a size smaller (A). - Software: a shopping bag (A). - Terminal: a smaller, lighter prompt (A). - Agents: one task handed to three agents, as a tree (B). The last section of the page shows the fourteen together. Answer with the letters where you differ, for example "all picks, but Music B and Agents C", or say what is still wrong. (1: All ten as picked; 2: As picked, with the exceptions I name; 3: Another round: I say what is still wrong)
- 2026-12-23T04:16Z answered: option 3 (Another round: I say what is still wrong); Calendar: I like option C. Let's try two versions based on it: one without any day emphasized, and one where the emphasized day is more contrasted. Messages: I like the bubble shape in "Current", but let's just have one. Photos: I don't think every app should have a strong accent color in icon, I like the new shape, but let's see what could be done on a white background. Also, not sure the sun should be cutout. Notes: At size 64, the details are not contrasted enough to be visible on that yellow. Option B is my favorite for now, but let's first do a round of contrast improvements. For B: the lines look a little low. Music: A is good, but let's have a more neutral color, or let's go for the former Apple Music red maybe. Also, the transparent svg elements overlap and combine in a way that looks glitchy. Video: A or B are good. Both have play symbols that don't look centered. SVG overlap problems again with the TV. For option B: the play symbol could be bigger. Passwords: A or B are pretty good each. Overlap problems in the key. Let's review all icons for overlap issues. Probably lean towards B as passkeys are not and more key related. Store: A and C are pretyt good. Probably A, but the bag is a little empty. Maybe it could use a rouge logo on the bag. For now, let's try adding the asterisk that we're using for the system menu as a placeholder on the bag. Terminal: I like the smaller prompt of option A, but I prefered the rounded shapes of current. Agents: Everything's bad. Even the color. Looks like a fisher price kinda thing. Go back to the drawing board. Look online, ask other agents for inspiration. Maybe something that reminds people of the AI companies' logos? Or a robot? I don't know yet... but not this for sure.
- 2026-12-23T04:17Z The coordinator, 2026-12-23: the owner's answer to round 4 read in the task file (another round; their words are in the answer above, per icon).
  - Round 5 given to the icons agent, each icon with the owner's sentence: Calendar two versions of C; Messages one bubble in the current shape; Photos on a white tile, the sun solid; Notes B with raised lines and more contrast, measured; Music A in a neutral and in a red, overlaps fixed; Videos A and B with the triangle centered by its mass; Passwords A and B, B the lean; Store A with the system menu's asterisk on the bag; Terminal A's size with the current rounded strokes; Agents started over, color included, from a short study of the forms people read as AI today.
  - The overlap review the owner asked for covers every icon, the first four included, and becomes a ninth rule with its check.
  - The coordinator's caution on Agents, not the owner's words: a mark may recall the family of forms AI products use, but not one company's own mark closely enough to be taken for it; each candidate says which existing marks it stays clear of.
- 2026-12-23T04:17Z Round 4 answered by the owner (option 3, another round; their words are in Answer above). Round 5 started on those remarks.
  - The 'overlap' glitch the owner saw is a fault in the drawing script: the 4-unit highlight was a path under the nonzero rule, which filled white wherever two shapes of one symbol overlap (note heads and stems, the key's ring and shaft, the TV's stand). It is being replaced by a mask, for every icon.
- 2026-12-23T04:29Z Round 5, overlap review done.
  - The glitch was the highlight, drawn as 'tile minus symbol' by winding: every overlap inside one symbol filled white. Rebuilt with a luminance mask.
  - An audit script renders each translucent layer's visible effect and reports doubled effects and crossing subpaths: the 16 round-3 masters (first four included) have none; 13 round-4 candidates had the highlight fault; round-5 candidates have none.
  - Rule 9 and the owner's Terminal exception to rule 5 are on kit/t224 (8ffd50f24, merged with main first).
- 2026-12-23T04:35Z Round 5 page ready for the coordinator (in the untracked icons folder, r5/index.html).
  - Each of the ten with the owner's words, the round-4 starting point and the new candidates at 256/64/32/16 on light and dark; an Agents study by family of form and eight candidates (three by the outside drawing agent); the overlap audit; the family of fourteen.
  - Notes contrast measured (weakest line vs paper, WCAG): round 4 B 1.32:1 at 64; now 2.39 (ochre), 3.03 (deep amber), 3.10 (graphite).
  - Picks: Calendar C with today contrasted, one bubble, Photos white with a sky and a solid sun, Notes deep amber, Music our red, Videos the screen, Passwords the key, Store the bag with a raised asterisk, Terminal rounded, Agents a robot with a visor on graphite.
- 2026-12-23T04:39Z preview: page App icons: round 5
- 2026-12-23T04:39Z Round 5 drawn and read by the coordinator: the page's text whole, and every picture (the page rendered in a browser on the build machine, the family strip, the before and after of the overlap fix, the reference pictures). The owner's private page is created.
  - Each of the owner's remarks on round 4 is answered by two or three candidates beside the icon it starts from, at 256, 64, 32 and 16, light and dark.
  - The overlap glitch: the highlight along the top edges was drawn as 'the tile minus the symbol', so two overlapping pieces of one symbol came out white. Rebuilt with a mask; a script now checks every icon. 13 of round 4's candidates had it, none of the first sixteen masters, none of round 5's 38 drawings. It becomes rule 9 of the style file (branch kit/t224, not landed).
  - Agents started over: a study of what reads as 'AI' by family of form, with what each candidate must stay clear of, and eight candidates (three by an outside drawing agent).
  - Not checked: the page in Safari; the icons drawn by our own renderer.
- 2026-12-23T04:39Z asked: App icons, round 5: your remarks on round 4, each answered by two or three candidates. Press Open Preview. Which do we keep? The recommended one of each is marked on the page, and the last section shows the fourteen together at 64, 32 and 16: (1) Calendar: C with today as a red raised day (C with no day emphasized is beside it). (2) Messages: the current front bubble, alone. (3) Photos: a white tile, a pale sky, green hills, a solid sun. (4) Notes: B with the band and lines in deep amber, lines moved up. Contrast of the lines at 64 went from 1.3 to 3.0. (5) Music: a red of our own (white tiles with a red or graphite note are beside it). (6) Videos: B, the screen, with a larger play symbol centered by its mass. (7) Passwords: B, the key. (8) Store: A with the menu's asterisk raised on the bag. (9) Terminal: A's size with the current icon's rounded shapes. (10) Agents, started over: a robot's helmet with one visor slot, on graphite. Second choice: a four-point star cut in a disc. Six more are on the page. The overlap glitch you saw was one fault in how the top highlight was drawn; it is fixed in every icon and a script now checks for it. What I see in the family together: Terminal and Agents are both graphite and sit side by side, told apart by outline only. And Mail, Calendar and Music are three warm tiles in a row of fourteen. (1: The recommended fourteen as shown; 2: Mostly: I say which icons to change in a note; 3: Agents needs another round; the other nine as recommended; 4: Another round on several: I say which in a note)
- 2026-12-23T11:44Z answered: option 4 (Another round on several: I say which in a note); Calendar: I like C. Let's just have the days be slightly more contrasted so that they're more visible at small size. Maybe a little closer to the pink used in the icon top bar. Messages: I prefer the single bubble, but it's not centered. Please review icons before given them to me. Photos: White sky, solid sun is good. Let's think if some other icons could work well with white background. Make suggestions. Notes: The lines are now in the right place. But Ochre and Deep amber are too contrasted. We need this and calendar to be somewhat aligned in terms of style. Music: I kind of like White, red note. Let's go with that for now, might change my mind later. We could also have a red version and a green version depending on whether the user connects Spotify or Apple music (and start black) as a sort of fun little easter egg. Video: The centered larger option is the best so far, but something still looks off. Maybe the TV shape? Get reviews from other agents and go back to the drawing board. Passwords: Let's go with your recommended (B fixed). Store: Asterisk is a little too big. A is my favorite, but let's try a flat asterisk, like if it was printed on the bag. Terminal: A rounded is good for now. Might switch for something more colorful down the line. Agent: let's go with the recommended robot visor for now. Let's see how it fits with the full set before I can provide more feedback. Browser: Let's explore a few other versions, it's a little too generic. Browser name will probably be Cosmos.
- 2026-12-23T11:48Z Round 6 started, on the owner's answer to round 5 and the coordinator's brief.
  - Kept as they are: Photos (white tile, solid sun), Passwords (the key), Terminal (rounded), Agents (the visor).
  - Messages was off center: the script moved it 22 units right by a leftover literal while its comment said 'centered on 512'; neither I nor the coordinator had measured it. A centering check over every icon is being written.
- 2026-12-23T12:00Z Both outside harnesses looked at round 5's Videos icon (the picture and one question, nothing of the project; started from an empty folder, now deleted). They agree with each other:
  - What looks off is the stand: a thick neck on a wide foot is a desktop monitor, not a television, and at 32 and 16 neck, foot and screen melt into one lump.
  - The screen is too tall for a television (1.5 to 1, not 16 to 9), and the whole sits top-heavy; one of them measured the play triangle as too high on the screen, which was my correction in round 5 and is taken back.
  - Both would drop the television: 'my videos' reads today as stacked clips or a frame of film with a play triangle.
  - Being drawn from that: a stack of clips, two clips, a film frame, a player with its bar, and a wide television on two feet.
  - Renders waited about ten minutes on the shared slot for short jobs, held by another area's tests; mine now go in one turn.
- 2026-12-23T12:31Z Round 6 is ready for the coordinator (untracked icons folder, r6/index.html): only what changed, then the full set.
  - Calendar and Notes are one pair: bar and details in one tint, at the same contrast (1.8 and 1.7 at 64 and 32 for Calendar, 1.8 and 1.8 for Notes), three strengths, medium recommended.
  - Correction to round 5: its Notes contrasts (2.4 for ochre, 3.0 for deep amber) were wrong. The sample ran past the short line into bare paper; measured properly they were 4.2 and 6.6, which is why the owner found them too contrasted.
  - Messages centered. Music in black, red and green, colors of our own. Store's asterisk flat and 188 across instead of 256.
  - Videos: a frame of film recommended, beside a stack of clips, two clips, a player and a play button; a television on two feet was dropped (it read as a desk).
  - Browser: five versions on two tiles, a planet and its moon on an open orbit recommended; a ringed planet is not offered, since another browser uses it.
  - White tiles: Calendar, Notes, Store and Browser drawn on white; the suggestion is four white tiles in all (Photos, Music, Calendar, Notes).
  - Checks: centering of every icon by box and mass, which also found the chosen Files icon 14 units low (shown before and after, moved up); overlaps on all 41 drawings (one fault found and fixed); every candidate looked at from 200 down to 16 on light and dark, and the page itself.
  - Rules 10 (centering) and 11 (pairs), white tiles and the printed mark are in the style file on kit/t224 (e0c83748b), not landed.
- 2026-12-23T12:36Z The coordinator looked at round 6: everything stands but the Browser section, which goes back before the owner sees it.
  - The pick (planet and moon) is too close to a known app framework's logo, and two others still show a ringed planet.
  - Now: two or three new ideas that are not a disc in a circle, a look for near twins of each finalist, then the full set again.
- 2026-12-23T12:38Z Checked the public vector of Ionic's logo: a thick ring open at the upper right, a small dot in the opening, a solid disc in the middle.
  - That is the planet and moon I had recommended, almost shape for shape. It is dropped, on every tile color.
  - I should have looked before recommending it: from now on each finalist gets that look first.
  - Drawing now: a planet's edge with a light over it, the Earth rising over a horizon, a wide orbit that leaves the tile, a globe going from day to night, a window without the ring.
- 2026-12-23T13:08Z Round 6's Browser section is redrawn and the page rebuilt; it waits for the coordinator's look.
  - Five versions, each on the sky tile and on a night-sky tile: day and night (a globe turning from day to night along its meridians, recommended on the night sky), a wide orbit that leaves the tile, an Earthrise, and the eclipse and the orbit as a C from before.
  - Dropped: planet and moon (Ionic's logo), the ringed globe and the window with a ringed planet, and a planet's edge with a moon over it (it read as the picture in Photos).
  - Near twins: 6 marks were read from their public vectors and one from its description. Four could not be read (Orion, Comet, Pale Moon, the COSMIC desktop), and Samsung's browser and Cosmos DB are from memory.
  - Centering: all fourteen of the set pass. Orbit passes by what shows on its tile; Earthrise is centered across only, which the page says.
  - Overlaps: one small double shadow found in Orbit, fixed, checked again.
- 2026-12-23T13:18Z asked: Round 6 of the app icons is ready: press Open Preview. Each icon is beside what it was, and the full set is near the end. I looked at every one before sending it, and each is now measured for centering. Is the set right as recommended? (a) Calendar and Notes: the medium strength, the same rule for both. (b) Messages: the single bubble, centered. (c) Music: white tile, red note. Black and green are drawn too, for your easter egg. (d) Videos: the television is gone. Two outside reviewers found its stand was what looked off. A frame of film replaces it. (e) Store: the asterisk printed flat, about a quarter smaller. (f) White tiles: Calendar and Notes could join Photos and Music. The full set shows two white tiles; the section before it shows four. (g) Browser: five new versions. We recommend a globe turning from day to night, on a night-sky tile. On the light blue tile it looks a little like a beach ball. About the name Cosmos: Microsoft has a database called Cosmos DB, and there is a Linux desktop called COSMIC. We have not searched trademarks, so it needs a proper check before it is used in public. (1: Yes, all as recommended, with two white tiles; 2: Yes, all as recommended, with four white tiles; 3: Not yet: I say what to change)
- 2026-12-23T13:19Z Round 6 is with the owner.
  - Added to the style file on kit/t224, not landed: rule 12, an icon's shape is looked up against public marks before it is recommended (020158eaf).
  - The coordinator's two edits of the page (the dock's width, the beach ball sentence) are now in the scripts too: a rebuild gives the published file byte for byte.
- 2026-12-23T13:25Z answered: option 3 (Not yet: I say what to change); Calendar: Recommended (medium). Notes: Firm. Messages: Centered. Music: Red. Video: Stack of clips. Store: Flat (recommended). Cosmos: Day and night. White tiles: Calendar, Photos, Notes, Music. Not cosmos. For the photos icon: we need a bit more contrast between background and sky. Maybe blue sky? Or we need a stronger shadow. Let's see options.
- 2026-12-23T13:26Z The owner answered round 6. Settled: Calendar and Notes on white tiles (Calendar medium, Notes firm), Messages centered, Music red on white, Videos as a stack of clips, the Store's flat asterisk, the Browser as day and night on the night sky (not white).
  - Still open: Photos, 'a bit more contrast between background and sky. Maybe blue sky? Or we need a stronger shadow. Let's see options.'
  - Starting round 7: options for Photos, the white Notes with its lines at the firm strength, then the full set with everything chosen.
- 2026-12-23T13:29Z preview: page App icons: round 6
- 2026-12-23T13:33Z Round 7 is drawn and its page is ready for the coordinator's look.
  - Photos: four ways to set the picture apart from its tile. Contrast along the top edge at 64: 1.0 before, 1.0 with a stronger shadow, 1.4 with a pale blue sky, 2.1 with a blue sky (recommended). A fourth has the blue sky in a white border.
  - Calendar and Notes on white are set again at the strengths the owner chose: Calendar 1.8 (medium), Notes 2.1 (firm), at 64.
  - Checks: all fourteen of the set pass centering, no overlaps in the seven new drawings, looked at large and at 64, 32 and 16, light and dark.
- 2026-12-23T13:40Z preview: page App icons: round 7
- 2026-12-23T13:59Z asked: Round 7 of the app icons: which Photos, and is the set ready to go in? Press Open Preview. Photos has the same drawing with four treatments: a blue sky, a pale blue sky, a blue sky in a white border, and a stronger shadow on the white sky. I recommend the blue sky. It is the clearest at every size, also at 16. The stronger shadow alone changes little where the sky meets the tile. Everything else is as you chose. Calendar has gray days with today in red, because your white Calendar showed them that way; pink days are beside it. You have not said anything on Files (moved up a little), Passwords, Terminal and Agents. A yes covers them too. (1: Yes: blue sky, and the whole set goes in; 2: Yes, with another Photos: I say which; 3: Not yet: I say what to change)
- 2026-12-23T14:51Z On it again after the restart. Round 7's question is still with the owner; nothing lands before the answer.
  - Meanwhile: preparing the recommended set as files on kit/t224, named by app id, checked at 16, 32, 64 and 128 at 1x and 2x.
- 2026-12-23T15:04Z The set is prepared as files on kit/t224 while the owner's answer is awaited; nothing is landed and nothing uses them.
  - fourteen SVG files under kit/design/app-icons/, named by app id, and one check script beside them
  - the check passes on all fourteen: allowed features, 16, 32, 64 and 128 at scales 1 and 2, centering, no translucent layers meeting
  - drawn for the first time by our own renderer (the Image element, off screen, a module already built from the same Rust): all fourteen draw, light and dark, at both scales
  - next: the same pictures against resvg in numbers, then the push
- 2026-12-23T15:22Z The set is ready on kit/t224 (22a7b72d3, pushed, not landed): fourteen SVG files named by app id, the check beside them, the style file brought up to date.
  - the files draw byte for byte like the drawings of round 7 (resvg, 1024 and 64 px)
  - the check passes on all fourteen, and on the three other Photos, so any choice of the owner's can go in; it fails on five copies broken on purpose
  - our own renderer draws all fourteen like resvg, with one difference: it does not blur a shadow whose deviation is under 0.8 pixels, so at 32 px and below shadows are harder (a thin darker line under Mail, Videos, Photos)
  - the cause is in the renderer's SVG blur, not in the icons; the masters are not changed for it
  - not checked: Linux, the dock and the launcher
  - waiting for the owner's answer to round 7
- 2026-12-24T00:25Z The owner, 2026-12-24T00:25Z, in the thread:
  - Photos: Pale blue sky.
  - Calendar: Medium, as recommended. But the two white clips at the top are not every visible at smaller size. Could we add a little outline? Or make them slightly darker?
  - Notes: Firm, as recommended.
  - Cosmos: when rasterized at smaller sizes, like in the dock, there's a little white fringe outline visible around the sphere. Let's fix that.
  - Not said: whether the whole set goes in
- 2026-12-24T00:38Z answered: option 3 (Not yet: I say what to change)
- 2026-12-24T00:38Z The owner answered round 7's question at 00:38Z: "Not yet: I say what to change". The set does not go in; the changes are the ones in the thread.
  - They are done on kit/t224 at 298fa3efe, pushed and not landed: the pale sky in Photos, the Calendar's clips in the days' gray, the browser's globe without the white ball under it.
  - The globe's edge on its night side was up to 74 steps of 255 too light at 32 to 64 px; it is now at most 9.
  - check.py passes on all fourteen. It now allows two pixels where a globe's meridians meet at the pole.
  - Round 8's page is with the coordinator to publish. Not checked: Linux, and the icons in the real dock and launcher.
- 2026-12-24T00:43Z preview: page App icons: round 8
- 2026-12-26T08:03Z The owner answered round 8 in the thread (2026-12-26T08:03Z), in their words:
  - "Calendar: Let's go with the day's grey."
  - "Cosmos: improved version is much better."
  - "Full set is still a little generic, but works as a starting point. I'll tweak further later on."
  - So the set as it stands on kit/t224 is the one to put in, and later changes come as new remarks. They named no change to Files, Passwords, Terminal or Agents.
  - Next: bring the branch up to main, run the checks again, and hand it to the coordinator to land.
- 2026-12-26T08:05Z kit/t224 is ready to land at 1dcb4cffc: main merged in (4982ecd2c), 17 files, all under kit/design/.
  - The fourteen drawings are byte for byte the ones of round 8. Only app-icons.md changed: the owner's answer, and each app's status.
  - The set's check passes on all fourteen, in the Linux machine with resvg 0.50.
  - Not checked: our own renderer on Linux, and the icons in the real dock and launcher.
  - Landing the files changes nothing on screen: no app names one yet. For Files that takes two more changes, its placeholder apps/files/icon.svg and the icon line that service-files does not write yet (T869's proposal, section 3).
- 2026-12-26T08:12Z reworded item 3 of 'Done when'; it was:
  - The first set in that style: Files, Settings, Browser, Mail, Calendar, Messages, Photos, Notes, Videos, Music, Passwords, Software, Terminal, Agents, Tasks, Calculator;
  - each an SVG of our own drawing, legible at 16 and 32
- 2026-12-26T08:44Z checked: Three style directions, each drawn for the same four apps (Files, Settings, Mail, Browser), on one review page with every size from 16 to 256 in light and dark and in a dock; the owner picks one
- 2026-12-26T08:44Z checked: The chosen style written down as rules (the base shape and its grid, light, depth, color per app, what is allowed in the SVG so that our renderer and a build-time rasterizer both draw it) in kit/design
- 2026-12-26T08:44Z checked: The first set in that style: Files, Settings, Browser, Mail, Calendar, Messages, Photos, Notes, Videos, Music, Passwords, Store, Terminal, Agents;
- 2026-12-26T08:44Z The set of fourteen is on main in 013dce3f2, with its rules and its check. The owner takes it as a starting point and will tune it later.
  - Nothing on screen changes yet: an app of ours has no icon on the image. That step is T869's, and it is under way.
- 2026-12-26T10:24Z blocked: Waiting for the kit coordinator to land Files' icon on the image (T869, step 1: kit/t869-own-icons at e8def1a79, its run is green), then for the image's pin that brings it. After that the last item is a look at the dock and the launcher.
- 2026-12-27T21:40Z unblocked
- 2026-12-27T21:40Z Can go on: Files' icon is in the image. Left: the prototype's dock, app grid and launcher use the set.
- 2026-12-27T23:20Z assigned: kit-coordinator
- 2026-12-27T23:20Z Back in the queue: it can go on since today, and nobody is at work on it yet.
- 2027-01-01T06:26Z Preview needs an icon of the set. It comes into the image with desktop 90 (T2995) and shows a placeholder, a gray tile with a ring (apps/preview/icon.svg). It opens pictures and PDFs, for viewing. It is the only one of our apps in the image without a drawing of its own.
