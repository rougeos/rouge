---
id: T131
title: A system emoji font: existing sets compared beside Apple's, then use one or redraw
status: done
owner: t131-emoji
area: kit
created: 2026-12-18
updated: 2026-12-27T14:01Z
preview: canvas kit/t131-emoji-render: Emoji: old, new and the Mac's size, in text fields
---

## Goal

The owner, 2026-12-18: "New task, no need to tackle right now, but maybe when we're done with cursors: we need a system emoji font. We'll compare existing sets next to the Apple one, like we did for cursors, and decide if we use one or redraw them."

Not started; it follows the cursors (T101).

First a review like the cursor one (T093):
- the open emoji sets, each with its licence, coverage of the current Unicode emoji list (skin tones, sequences, flags), format (color font tables, vector or bitmap), size, how it draws at text sizes on 1x and 2x, and whether our renderer and the toolkits of third-party apps can draw its format;
- shown side by side with Apple's set as reference on a private review page (Apple's artwork never in a tracked file, a commit or CI).

Then the owner chooses: use one, or draw our own.

## Choice

Noto 3D: which picture sizes do we put in the font?

You asked how to decide between 48/96 and 64/128, and which gives the best 1:1 result on a 2x screen. The three choices are now side by side: Open Preview, first entry, at 100%.

Why there are two numbers: the font holds each emoji as a picture, in a small size for text and a large one for big emoji. The renderer takes the smallest picture that is big enough and scales it down. The pairs are the sizes Google publishes, not sizes chosen for our text.

So neither is 1:1 at our usual sizes. On a 2x screen (100% is 1:1, more is stretched):

- 13 pt, most of the interface: 48/96 is scaled to 63%, 64/128 to 47%
- 16 pt: 78% against 58%
- 40 pt, an emoji alone in a message: 98% against 73%
- 64 pt: 156% against 117%, so both are soft there, 48/96 more

What the comparison shows: in text, 48 and 64 look alike. The exact-size line has slightly darker eyes and mouths, clear when enlarged, small at actual size.

One thing to know before choosing the exact sizes for that: by our calculation, most of that sharpness comes from the way the picture was shrunk, not from its size. We could shrink the 48 px pictures the same way in our renderer. Not tried yet.

- 48/96: the smallest file, 58 MB. Softer above about 41 pt.
- 64/128: better for emoji larger than 41 pt, the same in text. About 89 MB.
- Our own sizes: 1:1 at 2x for 13, 14 and 16 pt only. About 70 MB, an estimate.

I recommend 48/96, and that we try the sharper shrinking after it. Going to other sizes later changes only the font file, nothing in the apps.

Any of these is also your yes to a modified font under its own license (OFL 1.1) in the image.

1. 48 and 96 px pictures (58 MB), and try the sharper shrinking
2. 64 and 128 px pictures (about 89 MB)
3. Our own sizes, 1:1 at 2x for our text (about 70 MB, some more work)

Lean: 1

## Answer

- 2026-12-23T12:59Z option 1: 48 and 96 px pictures (58 MB), and try the sharper shrinking

## Thread

- 2026-12-23T11:46Z agent: The three are side by side in the preview's first entry: 13, 14 and 16 pt text on a 2x screen, from the 48 px, the 64 px and an exact-size image, at actual size and four times larger (view it at 100%).
  - What I see: 48 and 64 look alike; the exact-size line has slightly darker eyes and mouths, plain when enlarged and small at actual size.
- 2026-12-23T13:03Z agent: The preview's first entry has a new line at each size, "48 px, sharper shrinking": a trial, our renderer does not do it yet.
  - It looks like the exact-size line, from the 48 px images you chose. Nothing to answer.
- 2026-12-23T14:04Z agent, iteration 1: Emoji are now as large as the Mac's, in every entry that uses the 3D font, and the comparison pictures are drawn again at the new size. You asked for this in T616: Noto 3D is published about a fifth larger than the Mac's emoji, so we now correct it in the font itself, and every app gets it.
  - Close and open the preview once: it reads the font when it starts. View the first entry at 100%.
  - The switch above the other entries has "3D, old size", to compare. Color bitmap and Color vector are still at their published size.
  - The first entry's second line at each size is the sharper shrinking you asked to try, now drawn by the change proposed for our renderer.
  - I would like to know: is the size right?
- 2026-12-24T00:32Z owner: The 3D old size toggle doesn't do anything. Instead, can you show emojis next to standard text in inputs, with old size and new size side by side?
- 2026-12-24T00:32Z agent, state: working on it: the switch first, then old and new size side by side in input fields
- 2026-12-24T00:44Z agent, iteration 2: The old and the new size are side by side in real text fields: small, regular, large, a search field and a text area. It is the preview's first entry. You can type in them.
  - Close and open the preview once: it reads the fonts when it starts.
  - You were right about the switch: "3D, old size" drew the new size, a mistake of mine in the font's name. It works now.
  - I was wrong last time: the new size is not as large as the Mac's in small text. I had compared them at 28 pt only. The Mac enlarges its emoji in small text and stops at 24 pt.
  - In these fields, 12 to 14 pt, the old size is about 95% of the Mac's and the new one about 80%. From 24 pt up the new size matches the Mac's, and the old one is about a fifth larger.
  - A third way is the Mac's own: larger in small text, the new size from 24 pt up. A font alone cannot do it; it needs a change in how we draw text.
  - your turn: the old size, the new size, or the Mac's way?
- 2026-12-24T00:46Z agent, state: adding a third column, our emoji as large as the Mac's; the preview will need one more close and open
- 2026-12-24T00:51Z agent, iteration 3: A third column: our emoji as large as the Mac draws its own. All three sizes are now side by side in the same text fields, still the preview's first entry.
  - If the preview is open, close it and open it once more: it reads the fonts when it starts.
  - In the fields, the old size and the Mac's look nearly alike, and the new size is clearly smaller.
  - The last line, a 28 pt title, shows where they part: there the old size is a fifth larger than the Mac's, and the new size is the same as the Mac's.
  - The old and the new size need only the font. The Mac's needs a small change in how we draw text as well, and on our system emoji in web pages would then be smaller than in our own small text.
  - your turn: old, new, or the Mac's?
- 2026-12-26T11:04Z owner: The tabs at the top of canvas with the different options don't scroll, so I can't see the new pages you added.
- 2026-12-26T11:04Z agent, state: seen: cutting the preview down to the one page you need, then the tabs themselves
- 2026-12-26T11:05Z agent, iteration 4: The preview now has one page only, the one with the three sizes, so there are no tabs to reach it through. Press Open Preview and it opens straight on it.
  - The window had reopened on the last page you looked at, and the new one was out of reach in a row of nine tabs. The tabs not scrolling is a fault of the canvas itself: I have passed it to the coordinator.
  - On the page: the same text fields with emoji at the old size, the new size and the Mac's size, and a 28 pt title below.
  - your turn: old, new, or the Mac's?
- 2026-12-27T02:12Z owner: As close as possible to Mac size is what we're aiming for.
- 2026-12-27T02:13Z agent: Understood: the Mac's size, in small text and in large. Next is the change in how we draw text; the coordinator places it. The third column shows what you will get. Nothing for you to do here.
- 2026-12-27T02:14Z agent: One thing to know about the Mac's size, no question: it is one more change that we carry in the drawing library, and bring along at each of its updates.

## Done when

- [x] A private review page comparing the open sets beside Apple's, with licence, coverage, format and rendering at text sizes
- [x] The owner's choice recorded as a decision; if a set is used, its licence checked against the project's (Q71)

## Log

- 2026-12-23T03:49Z started
- 2026-12-23T03:49Z assigned: t131-emoji
- 2026-12-23T03:49Z The coordinator, 2026-12-22: started, on the owner's question ("Do we have an agent who works on finding a good emoji font?"). Its condition is met: the cursors reached their first version.
  - Handed to a review agent: the open sets with licence, coverage, formats and what can draw each here, and one self-contained comparison page with Apple's set drawn by the viewer's own system font, so that none of its artwork is copied.
  - No font is added to the repository and nothing is chosen: the page goes to the owner as a private page, then the choice.
- 2026-12-23T03:51Z Started the review: reading what each open set publishes
  - current Unicode list: Emoji 18.0 (3,963 fully-qualified emoji in its test file)
  - candidates found so far: Noto Color Emoji (2D, and a new 3D style), Twemoji (artwork only upstream; fonts are community builds), OpenMoji, Fluent Emoji (artwork only; a community webfont), Blobmoji (archived 2024), Tossface
  - fonts and pictures are kept outside the repository, in the gitignored build folder
- 2026-12-23T04:07Z Coverage measured from each set's own files against the Emoji 18.0 test list (3,963 emoji)
  - Noto Color Emoji 2.057 (bitmap and vector builds) and Noto 3D 3.054: 3,963, all of 18.0
  - OpenMoji 17.0 and Twemoji 17.0.3: 3,944, everything up to 17.0, none of 18.0's 19
  - Blobmoji (archived): 3,788; Tossface 1.6.1: 3,664
  - Fluent (Microsoft's artwork, community font build): 3,145; no country flags, no families, no mixed skin tones
  - method: shaped every sequence with HarfBuzz, counted it when it gives one glyph that has color data
  - sample subsets made for the page (about 130 emoji), and the renderer's color table support read from its sources
- 2026-12-23T04:20Z Comparison page made, for the coordinator to publish as a private page (4.2 MB, one self-contained file, kept untracked in the worktree's build folder)
  - columns: Apple (the viewer's own system font, no artwork copied), Noto Color Emoji, Noto 3D, Twemoji, OpenMoji, Fluent Color, Flat, High Contrast and 3D, Blobmoji; 130 sample emoji at 64 px and at 16, 20 and 28 px, light and dark
  - checked in headless Chromium 159: no network request, every glyph cell drawn by its own set's font, a set's missing emoji shown as a mark (never another font's glyph)
  - found: OpenMoji's own font draws 973 of its 3,944 sequences wrongly in Chromium (parts side by side, empty keycaps); Noto, Fluent, Blobmoji and Tossface draw as HarfBuzz predicts
  - renderer at the pinned commit (from its sources): draws COLR v0 and v1, CBDT and sbix; not SVG-in-OpenType
  - licences: Noto OFL 1.1; Twemoji CC BY 4.0; OpenMoji CC BY-SA 4.0; Fluent MIT; Blobmoji OFL and Apache 2.0; Tossface its own (no modified versions)
  - not shown: Tossface (its licence forbids modified versions, a subset is one)
  - full downloads removed; nothing tracked was changed; done on my side, the choice is the owner's
- 2026-12-23T04:23Z preview: page Emoji sets compared
- 2026-12-23T04:23Z The review is done and its page read by the coordinator, 2026-12-23 (its text and script whole, with the embedded fonts and pictures cut out for the reading; one of the agent's browser pictures looked at; the page makes no outside request and holds no artwork of Apple's: that column is drawn by the viewer's own system font).
  - Sets on the page: Noto Color Emoji, Noto 3D, Twemoji, OpenMoji, Fluent (Color, Flat, High Contrast, 3D), Blobmoji; 130 emoji at 64 px and at 16, 20 and 28 px, light and dark.
  - Coverage of Emoji 18.0 (3,963), measured by shaping every sequence: Noto 3,963 (both styles); Twemoji and OpenMoji 3,944; Blobmoji 3,788 (stopped); Fluent 3,145, with no country flags, no families or couples and no mixed skin tones.
  - Following Unicode: Noto within days to three weeks of each release; Twemoji two to eight months, in one person's repository, no font of its own; OpenMoji seven to fifteen months; Fluent nothing since 15.1.
  - Formats: CBDT bitmaps and COLR v1 vectors are drawn by our renderer (read from its sources, not rendered), current GTK, Qt 6.9 and the web view; SVG-in-OpenType by none of ours. Noto's vector build is 5.0 MB, its bitmap build 10.7 MB; Noto 3D exists only as bitmaps of 36 to 229 MB.
  - Licences, as facts: Noto OFL 1.1; Twemoji's artwork CC BY 4.0; OpenMoji CC BY-SA 4.0; Fluent MIT. Any set but Fluent would be data under another licence than the repository's: the owner's decision.
  - A finding: OpenMoji's own published font draws 973 of its 3,944 sequences wrongly in Chromium 159.
  - Drawing our own: 1,923 drawings without skin tones (1,400 single characters, 249 joined sequences, 270 flags, 13 keycaps), and 8 to about 160 more each year.
  - Not established: a real render by our renderer (and whether it treats the 19 emoji of 18.0 as emoji: its Unicode data is at 17.0); sbix in Qt and the web view; the page in Safari.
  - The reviewer's own ranking: Noto Color Emoji, Twemoji, Fluent Color, Noto 3D, OpenMoji.
- 2026-12-23T04:23Z asked: The emoji font: which set do we start from? Press Open Preview for the comparison: nine open sets beside Apple's (drawn by your own Mac's font), 130 emoji, at 64 px and at text sizes, light and dark. What the review found: (a) Only Noto Color Emoji has all 3,963 emoji of the current list, and it follows each Unicode release within days. It comes as a 5 MB vector font that our renderer, GTK, Qt and the web view all draw. License: OFL 1.1. (b) Noto 3D is the open set closest to Apple's look, and just as complete. It exists only as bitmap fonts of 36 to 229 MB. (c) Twemoji is the most legible at text sizes. It trails Unicode by two to eight months, lives in one person's repository, and has no font: we would build it. License: CC BY 4.0 (visible credit). (d) Fluent (Microsoft's artwork) is close to Apple's in spirit and is MIT, as our repository. It stopped in 2023 and has no country flags, no families or couples, no mixed skin tones: about one emoji in five is missing. (e) OpenMoji is share-alike and its own font draws a quarter of its sequences wrongly in the web view. (f) Drawing our own is 1,923 drawings before skin tones, and up to 160 more each year. My lean is Noto Color Emoji now, as the system's emoji font, so that nothing a person types is missing; a set of our own, or a redraw of the faces and hands on top of it, is a later decision once the system is in use. What I give up: Noto's look is flat and familiar from Android, not the depth of Apple's. Any set but Fluent is data under another license than our MIT, which is your call each time; so is adding a font file. Not checked yet: an actual render of the chosen font by our own renderer (read from its sources only). I have that done before anything lands. (1: Noto Color Emoji now (the coordinator's lean); our own set is a later decision; 2: Noto 3D: I want to see it rendered in our apps and its size in the image first; 3: Start our own set now, with Noto filling what is not drawn yet; 4: Something else: I say which set, or what else I need to see)
- 2026-12-23T04:34Z answered: option 2 (Noto 3D: I want to see it rendered in our apps and its size in the image first)
- 2026-12-23T04:36Z started
- 2026-12-23T04:36Z The owner answered, 2026-12-23T04:34Z: option 2, "Noto 3D: I want to see it rendered in our apps and its size in the image first". Nothing is chosen yet.
  - Stage 2 given to the review's agent: which builds of Noto 3D exist and what each adds to the image (measured, compressed as a layer is); a canvas entry drawn by our own renderer with Noto 3D and Noto Color Emoji side by side (text sizes, a text field, a conversation, skin tones, flags, the 19 emoji of 18.0), light and dark, at scale 1 and 2, on the Mac and on Linux; and what it costs at run time (first frame, first draw of 130 emoji, memory).
  - The font files stay untracked for this stage: in the agent's own build folder, fetched by a script that pins each by its hash. Adding a font file to the repository stays the owner's call.
- 2026-12-23T04:39Z Stage 2, the files: Noto 3D release v2026-09-24 (font version 3.054), every build is sbix PNG only (no CBDT, no vector table)
  - Noto-3D-128 (147.9 MB): four strikes, 48, 64, 96 and 128 px images (ppem 41, 55, 82, 109), 3,994 images each
  - Noto-3D-192 (229.0 MB): 48, 72, 128 and 192 px (ppem 41, 61, 109, 164)
  - Noto-3D-watch (35.6 MB): 40 and 64 px (ppem 34, 55)
  - each also comes as -noflags (141.0, 218.3, 33.9 MB) and -flagsonly (7.2, 11.0, 1.8 MB)
  - one 64 px strike alone is 23.6 MB of PNG, one 48 px strike 15.3 MB, one 128 px strike 65.7 MB
  - for comparison, Noto Color Emoji 2.057: one CBDT strike of 136x128 px images, 10.6 MB; the COLRv1 build 5.0 MB
  - all builds, 3D and 2D, name their family 'Noto Color Emoji' (name ID 1), so the two cannot be told apart by family name
- 2026-12-23T04:39Z Licence and sources of Noto 3D, as shipped
  - 3D/fonts/LICENSE is the SIL Open Font License 1.1 text with no copyright line; the copyright is in the font: 'Copyright 2022 Google Inc.'; name ID 7 says 'Noto is a trademark of Google Inc.'
  - no Reserved Font Name is declared in the licence text
  - OFL clause 3: a Modified Version may not use a Reserved Font Name; clause 4: the holders' names may not promote a Modified Version; clause 5: modified or not, it stays under the OFL; clause 2: each copy carries the copyright notice and the licence
  - the artwork is published as rendered PNGs, not as 3D models: 3D/png at 32, 72, 128 and 512 px, 4,007 files each (512 px: 886 MB in all); they sit under the root LICENSE, which is also the OFL text (the README says image resources are Apache 2.0 and links to that same file)
  - so a strike of any size up to 512 px can be built from the published 512 px renders
- 2026-12-23T04:40Z What each build adds to the image, measured (zstd -19 -T4 and gzip -9 of each file, one run; image figures from the OS coordinator)
  - Noto-3D-128: 147.9 MB on disk; compresses to 99.4% (gzip) and 99.3% (zstd): +146.9 MB to a first pull, +7.3% of the dev image's x86_64 pull (2,016 MB), +11.2% of the product image's x86_64 zstd archive (1,307 MB)
  - Noto-3D-192: 229.0 MB on disk; +228.1 MB to a pull; +11.3% of the dev pull, +17.5% of the product archive
  - Noto-3D-watch: 35.6 MB on disk; +35.0 MB to a pull; +1.7% and +2.7%
  - Noto Color Emoji CBDT: 10.7 MB on disk; +9.9 MB (gzip) or +9.7 MB (zstd); +0.5% and +0.7%
  - Noto Color Emoji COLRv1: 5.0 MB on disk; +2.9 MB (gzip) or +2.5 MB (zstd); +0.1% and +0.2%
  - the PNG strikes do not compress: an update that changes the font's layer pays the whole compressed figure again; a layer that does not change is paid once, at the first pull
- 2026-12-23T04:49Z Render trial set up on branch kit/t131-emoji-render (not pushed yet), dev-only, none of it to land as it is
  - a finding for how a large emoji font could ship: our renderer refuses font bytes over 64 MiB (add_font, the path the interface fonts take); a system font found through fontconfig may be up to 256 MiB, memory-mapped only under /usr/share/fonts, read onto the heap elsewhere
  - so on the Mac the trial draws the watch build (35.6 MB) and local splits of the 128 build (strikes 48+96 px, 58.4 MB; strike 128 px, 66.0 MB), never distributed; on Linux the full published file through fontconfig
  - the renderer takes the smallest strike at or above the pixel size it draws, so each split holds the strike the full build would use at the sizes read from it
  - backend: KIT_DEV_EMOJI_FONTS (label=path pairs), each font renamed in memory so the builds do not replace each other, the first one the emoji family
  - a dev call from the canvas switches the emoji family live, on T343's precedent (coordinator's yes)
  - the entry: Prototypes/Emoji, 'Emoji: Noto 3D and Noto Color, drawn by us'; the type check is clean
- 2026-12-23T05:10Z Pictures from our renderer on the Mac, off-screen, at scale 2 and 1, light and dark, for five fonts (3D 128 as two local splits, 3D watch, Noto Color bitmap, Noto Color vector), on six pages of the entry
  - finding: the Emoji 18.0 additions that are one code point (cracking face, the two thumbs, monarch, pickle, lighthouse, meteor, eraser, net) draw as a missing-glyph box in every font, although the fonts have them; with a skin tone or U+FE0F after them they draw from the emoji font
  - cause, from the renderer's source: a grapheme goes to the emoji font when it holds U+FE0F, a keycap, a skin tone, a flag or a tag, or when its first character is Emoji_Presentation in its Unicode 17.0 data; the 18.0 characters are not in that data
  - remote job 20261223-051044-a542 started for the Linux pictures and measurements (both painters)
- 2026-12-23T05:15Z Waiting on the remote machine: run 20261223-051044-a542 is fifth in the line for its two slots (05:15Z); the Mac work goes on meanwhile
- 2026-12-23T05:34Z Mac measurements done (off-screen pictures, scale 2, three runs a figure, each font alone, footprint from the system's own count since the Mac has no Pss)
  - entry times in ms (no emoji / 130 first / 130 again / 1,000 others): none 41/37/36/40; system emoji font 48/127/124/378; 3D 128 split 44/150/149/554; 3D watch 44/148/145/539; Color bitmap 46/134/129/357; Color vector 48/129/133/339
  - first frame of the conversation page: none 43, system 154, 3D 176, watch 173, Color bitmap 174, Color vector 184 ms
  - footprint after the font is registered from bytes rises by about 2.2 times the file (58 MB split +127 MB; watch +80 MB; Color bitmap +25 MB); after the 1,000: 3D split 407 MB, watch 338, Color bitmap 317, Color vector 301, system font 288, none 184
  - the second pass of the 130 is not faster than the first in any font: the picture time is dominated by something other than the glyph images
  - finding: Noto Color Emoji's own bitmap for the smiling face with hearts has a dark patch on one cheek and no blush on the other (read from the font's PNG); its vector build has both blushes; our renderer draws each as the font has it
  - remote job restarted as 20261223-051643-ed34, still fourth in the line at 05:34Z
- 2026-12-23T05:48Z Remote job: the first try failed after 52 s on a fault of mine in its script (fixed); started again as 20261223-054844-574a
  - read from it: the container's /usr/share/fonts is not writable, so the builds given through fontconfig from the job's own folder are read onto the heap, not mapped; its own Noto Color Emoji (vector) is mapped and is measured as a baseline
  - own-build arithmetic, 256-color palette PNGs of the 3D strikes (a quick quantizer; it shifts colors, a better one was not tried): 48 px 8.3 MB (54% of 15.3), 64 px 10.2 MB (43% of 23.6), 96 px 14.2 MB (33% of 42.7), 128 px 18.6 MB (28% of 65.7); a lossless re-encode gains nothing (105%)
- 2026-12-23T06:08Z Linux measurements done: remote job 20261223-054844-574a passed in 248 s; three rounds a figure, both painters, scale 2
  - builds given through fontconfig from the job's folder, read onto the heap (the container's font folder is not writable); its own Noto Color Emoji vector, mapped, as a baseline
  - Pss before any emoji / after the 130 / after the 1,000 (software painter, MB): no emoji font 176/177/177; mapped vector 178/217/248; 3D 128 179/351/384; 3D 192 178/430/462; Color bitmap 179/224/256; Color vector on the heap 178/218/248; 3D watch from bytes 212/246/278
  - so the 3D 128 build adds about 172 MB to the process when its file is on the heap, the 192 build about 252 MB, against about 40 MB for either Noto Color build
  - wall time of the thousand distinct, software painter: 3D 128 521 ms, 3D 192 527, watch 513, Color bitmap 342, Color vector 307, mapped vector 305; the GPU painter (Mesa's software drivers in the container) 602/606/600/417/387/395
  - the 130 drawn again: same wall time as the first time on both systems, but its frames' own work falls from 38 to 15 ms (3D 128, software): the rest of the wall time is the picture tool's own waiting and capture
  - first frame of the conversation (wall, software / GPU): none 36/101 ms, mapped vector 129/217, 3D 128 132/230, 3D 192 132/231, Color bitmap 132/217, Color vector 134/215
  - Linux pictures agree with the Mac's, the 18.0 boxes included
- 2026-12-23T06:08Z Proposal only, nothing built: an emoji font of our own made from Noto 3D's published images
  - one 64 px strike: about 24 MB, under the renderer's 64 MiB limit for a font given as bytes; draws text sizes sharp by scaling down, 64 pt at scale 2 blurry (as the watch build shows)
  - 64 and 128 px: about 89 MB, so only as a system font, mapped only from the system font folder
  - the same two with 256-color images: about 29 MB measured with a quick quantizer that shifts colors; a better quantizer was not tried
  - making it is a small script on the published font (keep its character map and sequences, replace the image strikes), run again at each Noto release; the result stays under the OFL as a modified version
  - work branch kit/t131-emoji-render at 48219e62d, dev-only, not to land as it is; report sent to kit-coordinator
- 2026-12-23T06:24Z preview: canvas kit/t131-emoji-render: Emoji: Noto 3D and Noto Color, drawn by us; Emoji: drawn by us, at 20 and 28 pt; Emoji: drawn by us, at 64 pt; Emoji: drawn by us, sequences; Emoji: drawn by us, flags, keycaps and Emoji 18.0; Emoji: drawn by us, in text, fields and a conversation
- 2026-12-23T06:25Z asked: Noto's emoji are now drawn by our own renderer, in running text, in fields and in a conversation. Open Preview shows five builds behind a switch: Noto 3D at three levels of sharpness, and the flat Noto Color as pictures and as vectors. Which one do we ship? What each costs in the image (the dev image's pull / the product archive): (1) Noto 3D, a build of ours with the 48 and 96 px pictures: 58 MB (+2.9% / +4.4%). Sharp at every text size, slightly soft at 64 pt on a 2x screen. (2) Noto 3D with the 64 and 128 px pictures: about 89 MB (+4.4% / +6.8%). Sharp at 64 pt too. (3) Noto 3D with the 64 px pictures only: about 24 MB (+1.2% / +1.8%). Sharp in text, blurry at 64 pt. (4) Noto Color as vectors: about 3 MB. Crisp at every size, the flat look. Memory is the cost no picture shows. Measured the worst way (each app reads the font whole), an app that has drawn emoji holds about 100 to 135 MB more with a 3D build than with the vector font. Installed as a system font the file is shared between apps; that figure is not measured yet, and it is measured before anything lands. Speed: a thousand different emoji drawn for the first time take about 0.5 s with 3D against 0.3 s with vectors; a conversation's first frame is the same within 5 ms. Two faults that every choice has, fixed apart from it: the emoji added in Emoji 18.0 draw as a NO GLYPH box unless a variation mark follows (our renderer's Unicode data is one version behind), and the family emoji are grey silhouettes in both Noto sets (the fonts' own art). A build of ours from the published pictures is a modified font under the OFL 1.1; choosing 1, 2 or 3 is also your yes to carrying that font in the image. Not checked by me: selecting across emoji in a field, and the switch pressed in a live window (only you open the preview). (1: Noto 3D, 48 and 96 px pictures (58 MB); 2: Noto 3D, 64 and 128 px pictures (about 89 MB); 3: Noto 3D, 64 px only (about 24 MB); 4: Noto Color as vectors (flat, about 3 MB))
- 2026-12-23T06:25Z The coordinator looked at stage 2's pictures (the 64 pt, 13 pt and text comparisons; the 130 at 13, 16 and 64 pt in the 48 and 96 px build, light and dark; the sequences and the newest) and set the preview to the six entries on kit/t131-emoji-render. Seen: baselines and spacing right beside Latin; the 96 px pictures slightly soft at 64 pt on a 2x screen beside the 128 px ones; Emoji 18.0's single characters as NO GLYPH boxes; families as grey tiles. The choice is in the owner's inbox with the sizes; the memory of a 3D build mapped as a system font is still to measure.
- 2026-12-23T06:26Z Coordinator asked for one more measurement: a 3D build mapped as a system font (Pss and private memory after the 130 and the 1,000; the 58 MB split and the full 128 build; one process and two at once)
  - plan: one remote job that first tries an unprivileged user and mount namespace binding a fonts folder onto /usr/local/share/fonts for the measured processes; if the container refuses it, the job says so and stops
- 2026-12-23T06:32Z Mapped measurement started: remote job 20261223-063200-0738, branch at ae15db5f7
  - it tries a user and mount namespace first, and the container's own sudo if that is refused (the coordinator's word); it stops before building if both are refused
  - six conditions (no color font, the container's own vector font, the 58 MB split and the full 128 build, each mapped and on the heap), one process and two at once, both painters, three rounds
  - its shell part was tried in a Linux machine first, without the renderer
- 2026-12-23T06:35Z Mapped measurement: refused by the remote container both ways, so there is still no figure for a mapped 3D build
  - run 20261223-063200-0738 ended in under a second (exit 4), before building or downloading anything
  - the user and mount namespace: "unshare failed: Operation not permitted"
  - the container's sudo: it ignores the job user's rule because that file is world-writable, and then asks for a password
  - stopped there as told; waiting for the coordinator's word on a run in a Linux machine on the Mac, where the namespace is allowed (tried without the renderer)
- 2026-12-23T06:37Z Mapped measurement started in the framework's Linux machine, on the coordinator's word: the same script, through the shared lock at low priority, from a clone of its own that is removed at the end
- 2026-12-23T07:17Z Mapped measurement done in the framework's Linux machine (aarch64): a 3D build mapped as a system font costs a process about what Noto Color's vector font does
  - all 108 processes finished: three rounds, both painters, one process and two at once; the unprivileged namespace was allowed there
  - Pss in MB, software painter, one process, before any emoji / after the 130 / after the 1,000: 58 MB split mapped 180/215/253; full 128 mapped 180/216/252; Noto Color vector mapped 180/215/246; split on the heap 180/264/297; full 128 on the heap 180/350/383
  - private dirty memory after the 1,000: 142 mapped for either 3D build, 143 for the vector font, 198 and 283 on the heap
  - of the full 128 build's 141 MB, 5 MB were read in for the 130 and 11 MB for the 1,000, all clean pages
  - two processes, both Pss added, after the 1,000: split mapped 428, full mapped 428, vector 422, split on the heap 527, full on the heap 699; the font's pages are counted once between them
  - limits: one text size only (20 pt at scale 2, so the 48 px images); times from this run are not usable, the machine was busy
  - the native build took 1511 s there; the fonts, the clone, the build and the renderer checkout it fetched are removed
- 2026-12-23T07:17Z reworded: Noto's emoji are now drawn by our own renderer, in running text, in fields and in a conversation. Open Preview shows five builds behind a switch: Noto 3D at three levels of sharpness, and the flat Noto Color as pictures and as vectors. Which one do we ship? What each costs in the image (the dev image's pull / the product archive): (1) Noto 3D, a build of ours with the 48 and 96 px pictures: 58 MB (+2.9% / +4.4%). Sharp at every text size, slightly soft at 64 pt on a 2x screen. (2) Noto 3D with the 64 and 128 px pictures: about 89 MB (+4.4% / +6.8%). Sharp at 64 pt too. (3) Noto 3D with the 64 px pictures only: about 24 MB (+1.2% / +1.8%). Sharp in text, blurry at 64 pt. (4) Noto Color as vectors: about 3 MB. Crisp at every size, the flat look. Memory, now measured with the font installed as a system font, which is how we would ship it: 3D and vectors cost the same. An app that has drawn 130 different emoji holds about 35 MB more with any of them; after a thousand it is 66 MB with vectors and 73 MB with 3D. The size of the file does not matter for this: the 58 MB font and one of 141 MB came out alike. Measured at one text size on a Linux machine with an ARM processor, not on the laptop. Speed: a thousand different emoji drawn for the first time take about 0.5 s with 3D against 0.3 s with vectors; a conversation's first frame is the same within 5 ms. Two faults that every choice has, fixed apart from it: the emoji added in Emoji 18.0 draw as a NO GLYPH box unless a variation mark follows (our renderer's Unicode data is one version behind), and the family emoji are grey silhouettes in both Noto sets (the fonts' own art). A build of ours from the published pictures is a modified font under the OFL 1.1; choosing 1, 2 or 3 is also your yes to carrying that font in the image. Not checked by me: selecting across emoji in a field, and the switch pressed in a live window (only you open the preview). (1: Noto 3D, 48 and 96 px pictures (58 MB); 2: Noto 3D, 64 and 128 px pictures (about 89 MB); 3: Noto 3D, 64 px only (about 24 MB); 4: Noto Color as vectors (flat, about 3 MB))
- 2026-12-23T07:17Z The coordinator settled the memory question on these figures: the font ships as a mapped system font, never as bytes
  - limits of the mapped figures: aarch64 only, 4 KiB memory pages (not a machine with 16 KiB pages), one text size (20 pt at scale 2)
  - the measuring script stays on the work branch (kit/t131-emoji-render at ae15db5f7)
  - nothing more is done here until the owner chooses
- 2026-12-23T11:25Z answered: How am I supposed to decide between 48 / 96 and 64 / 128. Please explain the pros and cons. At the standard sizes of text we have, what provides the best 1:1 results at x2 scaling without us having to always scale down? Or is there a different reason for these choices?
- 2026-12-23T11:26Z Facts for the owner's question (48 and 96 against 64 and 128), sent to the coordinator; from the renderer's source and arithmetic, nothing was run
  - neither pair is 1:1 at our text sizes; they are sizes Google publishes, not derived from our type scale
  - at x2, 13 / 14 / 16 pt need 31 / 33 / 38 px: the 48 px image is scaled to 63 / 68 / 78%, the 64 px one to 47 / 51 / 58%
  - 48 and 96 px are within 2% of 1:1 at 20 and 40 pt; at 64 pt the 96 px image is stretched by 56% and the 128 px one by 17%
  - a build of ours could carry images made for our sizes from the 512 px originals (about 70 MB with 31, 33, 38 and 96 px, an estimate); a picture comparing them waits for the coordinator's word
- 2026-12-23T11:31Z The canvas's zoomed scrolling fix (T674) is on the work branch at e740908e8, type check clean; the preview was closed at the time, so the next Open Preview has it
- 2026-12-23T11:32Z asked: Noto 3D: which picture sizes do we put in the font? You asked how to decide between 48/96 and 64/128, and which gives the best 1:1 result on a 2x screen. Why there are two numbers: the font holds each emoji as a picture, in a small size for text and a large one for big emoji. The renderer takes the smallest picture that is big enough and scales it down; if none is big enough it stretches the largest, which looks soft. The pairs are simply the sizes Google publishes. They were not chosen for our text sizes. So neither is 1:1 at our usual sizes. On a 2x screen (100% is 1:1, more is stretched): - 13 pt, most of the interface: 48/96 is scaled to 63%, 64/128 to 47% - 16 pt: 78% against 58% - 20 pt: 98% against 73% - 40 pt, an emoji alone in a message: 98% against 73% - 64 pt: 156% against 117%, so both are soft there, 48/96 more 48/96, for: closer to 1:1 in all our text, and the smaller file (58 MB). Against: softer above about 41 pt. 64/128, for: better for emoji drawn larger than 41 pt. Against: scaled down more in all our text, and 89 MB. There is a third way that is truly 1:1 on a 2x screen: a font of our own with pictures made for our sizes (13, 14 and 16 pt, and one large). It would be about 70 MB, an estimate. Other screen scales would still scale down. I recommend 48/96 for now. It is the closest of the published ones, and going to our own sizes later changes only the font file, nothing in the apps. How visible the difference is in text has not been measured. Any Noto 3D choice is also your yes to a modified font under its own license (OFL 1.1) in the image. (1: 48 and 96 px pictures (58 MB); 2: 64 and 128 px pictures (about 89 MB); 3: Our own sizes, 1:1 at 2x for our text (about 70 MB, some more work); 4: Show me the three side by side at 13, 14 and 16 pt first)
- 2026-12-23T11:46Z preview: canvas kit/t131-emoji-render: Emoji: 48, 64 or exact-size images, at 13, 14 and 16 pt; Emoji: Noto 3D and Noto Color, drawn by us; Emoji: drawn by us, at 20 and 28 pt; Emoji: drawn by us, at 64 pt; Emoji: drawn by us, sequences; Emoji: drawn by us, flags, keycaps and Emoji 18.0; Emoji: drawn by us, in text, fields and a conversation
- 2026-12-23T11:46Z The three image sizes are side by side in the preview's first entry (commit feffc04ca, dev-only, no workflow run).
  - Lines of 13, 14 and 16 pt text drawn off-screen by our renderer for a 2x screen, from the 48 px, the 64 px and exact-size images, kept as pictures so that zooming the canvas does not draw them again from another image. The pictures and trial fonts stay out of the repository.
  - Checked: the exact-size line is the font's own image pixel for pixel (within 1 level of 255), and the entry shows all 27 pictures unchanged in light and dark. Type check and component structure test pass. The preview window itself was not opened.
  - The real sizes are 30, 32 and 37 px (the renderer drops the fraction): 63, 67 and 77% of the 48 px image, 47, 50 and 58% of the 64 px one.
  - Finding: the sharper look comes from the filter, not from the exact size. The exact-size images were made with a sharper filter (Lanczos) than the renderer's area averaging. In a side calculation at 30 px, outside the renderer, area averaging gives 93 to 94% of the exact line's edge strength from 48, 64, 96 or 128 px alike; Lanczos gives 105 to 108%, and from the 48 px image too.
  - Finding: emoji are drawn at the text color's opacity, 90% in primary text, so they are slightly faded in every entry. Whether that is wanted is a separate question.
- 2026-12-23T11:47Z reworded: Noto 3D: which picture sizes do we put in the font? You asked how to decide between 48/96 and 64/128, and which gives the best 1:1 result on a 2x screen. The three choices are now side by side: Open Preview, first entry, at 100%. Why there are two numbers: the font holds each emoji as a picture, in a small size for text and a large one for big emoji. The renderer takes the smallest picture that is big enough and scales it down. The pairs are the sizes Google publishes, not sizes chosen for our text. So neither is 1:1 at our usual sizes. On a 2x screen (100% is 1:1, more is stretched): - 13 pt, most of the interface: 48/96 is scaled to 63%, 64/128 to 47% - 16 pt: 78% against 58% - 40 pt, an emoji alone in a message: 98% against 73% - 64 pt: 156% against 117%, so both are soft there, 48/96 more What the comparison shows: in text, 48 and 64 look alike. The exact-size line has slightly darker eyes and mouths, clear when enlarged, small at actual size. One thing to know before choosing the exact sizes for that: by our calculation, most of that sharpness comes from the way the picture was shrunk, not from its size. We could shrink the 48 px pictures the same way in our renderer. Not tried yet. - 48/96: the smallest file, 58 MB. Softer above about 41 pt. - 64/128: better for emoji larger than 41 pt, the same in text. About 89 MB. - Our own sizes: 1:1 at 2x for 13, 14 and 16 pt only. About 70 MB, an estimate. I recommend 48/96, and that we try the sharper shrinking after it. Going to other sizes later changes only the font file, nothing in the apps. Any of these is also your yes to a modified font under its own license (OFL 1.1) in the image. (1: 48 and 96 px pictures (58 MB), and try the sharper shrinking; 2: 64 and 128 px pictures (about 89 MB); 3: Our own sizes, 1:1 at 2x for our text (about 70 MB, some more work))
- 2026-12-23T12:59Z answered: option 1 (48 and 96 px pictures (58 MB), and try the sharper shrinking)
- 2026-12-23T12:59Z The owner chose 48 and 96 px (58 MB), and to try the sharper shrinking. Started on the sharper shrinking.
  - First, what it would look like, without changing the renderer: the 48 px images shrunk with two sharper filters in a local trial font, drawn 1:1 by our renderer at 13, 14 and 16 pt.
  - The renderer change itself looks small (one call, only for color glyphs that are scaled down); it waits for the coordinator's word, since it is a change in our fork.
- 2026-12-23T13:01Z The sharper shrinking, tried without changing the renderer: from the 48 px images it looks the same as the exact-size line.
  - The 48 px images were shrunk to 30, 32 and 37 px with two sharper filters, put in a local trial font, and drawn 1:1 by our renderer in light and dark.
  - Edge strength against the exact-size line, at 13, 14 and 16 pt: today's shrinking 86 to 90%, Catmull-Rom 93 to 95%, Lanczos 99 to 101%.
  - Looked at six times larger, 14 emoji at 13 pt: no halo outside the shapes. Lanczos leaves a faint dark rim inside white strokes (the check mark, the keycap's digit); the exact-size line has the same one.
  - My choice would be Lanczos. Not done yet: the change in the renderer itself and its cost per emoji. It waits for the coordinator's word.
- 2026-12-23T13:03Z preview: canvas kit/t131-emoji-render: Emoji: 48, 64 or exact-size images, at 13, 14 and 16 pt; Emoji: at the text's opacity, or fully opaque; Emoji: Noto 3D and Noto Color, drawn by us; Emoji: drawn by us, at 20 and 28 pt; Emoji: drawn by us, at 64 pt; Emoji: drawn by us, sequences; Emoji: drawn by us, flags, keycaps and Emoji 18.0; Emoji: drawn by us, in text, fields and a conversation
- 2026-12-23T13:03Z Two additions to the preview, looked at off-screen in light and dark.
  - First entry: a fourth line at each size, the 48 px images with the sharper shrinking (Lanczos), labeled as a trial. All 36 pictures are drawn pixel for pixel.
  - New second entry: emoji at the text's opacity against fully opaque. Primary text is 90%, where the difference is slight; secondary text is 58%, where emoji look washed out in light and dim in dark.
  - A correction: at 13 pt the exact-size line sat one pixel lower than the renderer places the others. It is now level.
  - Next: the change in the renderer. The Mac's build goes to T310 first; the patch is written meanwhile.
- 2026-12-23T13:22Z Noto 3D draws too large, as the owner saw in T616; tried a fix in the font itself, on a local trial copy.
  - The images stay; the font's own numbers change: every emoji at 84%, exactly one em wide, raised by 0.11 em, line heights kept.
  - At 16 pt a standard face is 15.5 x 14.5 pt, against 15 x 15 for the Mac's font and 18.5 x 17.5 before. A line of 14 emoji is 274 pt against 275.5, and 325 before.
  - Chromium and Pango with Cairo draw it at the smaller size too. Not tested: Qt, GTK 4's own renderer, our web view.
  - 48 and 96 px still fit: at 2x they now cover text up to 24 and 49 pt.
  - The sharper shrinking is written for the renderer. Tested alone on all 3,994 images of 48 px, it is within 1 level of 255 of the reference. One native build is running to try it in place and time it.
- 2026-12-23T14:04Z Emoji at the size of the Mac's, in the preview (commit 463a41a0c, no workflow run).
  - The owner, in T616's thread, 2026-12-23: "For Noto, the emojis are too big. Not sure if that's a general issue with the font (in which case we'll need to scale it down at the system level) or just with the way you've displayed the images here. Let's have the standard faces be the same size as Apple's emojis as reference."
  - It is the font, so it is corrected in the font: the coordinator's decision, so that every toolkit gets it.
  - The build script is on the branch (emoji-build.py): Python's standard library alone, the published file in, the 58 MB font out, the same bytes each time. Every picture is unchanged.
  - The native build has run. The renderer's own sharper shrinking equals the reference exactly: 14 emoji at 13, 14 and 16 pt, in light and dark. It is again level with the exact-size line (100 to 101%, today's shrinking 88 to 90%).
  - Its cost, the first time an emoji is drawn, on the Mac while busy with other work: about 170 microseconds at text sizes against 110 today. 125 emoji at 20 pt: about 26 ms in all against 13, once. After that the drawn emoji is kept.
  - Next: the renderer change as a proposed patch, for the coordinator.
- 2026-12-23T14:07Z The renderer change is a proposed patch, and the font's build script is ready (commit 276a58778 on the work branch, no workflow run).
  - The patch: kit/patches/rune/proposed/emoji-sharper-downscale.patch, against the pin 0a1cf38f. Only emoji pictures that are scaled down use the sharper filter; images and video keep theirs.
  - It applies cleanly to an untouched copy of the pin. Its four small tests pass on their own; the renderer's own tests were not run, and there is no Linux build with it yet.
  - Its cost at 28 pt: about 630 microseconds for an emoji's first draw against 330 today, so a picker page of 125 drawn at once would take about 80 ms against 40, by arithmetic. Whether it goes in as it is, is the coordinator's call.
  - The font: the published file in, 58 MB out, the same bytes each time. Left for the base system: the element, and checks on an image (fontconfig's rule for scaling bitmap fonts, GTK 4, Qt, the web view, our renderer).
  - The branch is not merged with main yet, so that Open Preview keeps its ready native module.
- 2026-12-23T14:10Z The corrected font is in the emoji picker too (T616): a standard face is 26 x 25 pt there at 28 pt text, against 26 x 26 for the Mac's.
  - It stands 0.5 pt left of the cell's middle. Tried a pixel of offset in the font: our renderer draws the same picture, because it drops the fraction of the offset. The font stays as it is; rounding in the renderer would be a separate change.
  - The sharper filter's cost in the picker, by arithmetic: at most 66 emoji in view, about 42 ms for the first page against 22 today, and about 5 ms a new row against 2.6, on first draw only.
  - Recommended to the coordinator: take the patch as it is.
- 2026-12-23T14:13Z The coordinator's decisions on the renderer patch and the font.
  - The sharper filter goes to our fork as it is. It enters a pin after the owner has said in this thread that the size is right.
  - Patch note, not part of the patch: the renderer drops the fraction of a color bitmap glyph's offset, so an emoji stands 0.5 pt left of its cell's middle at 28 pt. Left as it is; rounding it would be a change of its own.
  - The coordinator opens the base system's task for the font.
  - The branch stays unmerged until the owner has answered, so that Open Preview keeps its ready module.
- 2026-12-23T14:51Z On it again after the stop; it waits for the owner's word on the size. Meanwhile the same agent works on T861.
- 2026-12-24T00:32Z The owner answered in the thread (2026-12-24T00:32Z): "The 3D old size toggle doesn't do anything. Instead, can you show emojis next to standard text in inputs, with old size and new size side by side?"
  - Under way: why the switch does nothing, and an entry with both sizes in input fields. The size is not settled yet.
- 2026-12-24T00:44Z preview: canvas kit/t131-emoji-render: Emoji: old and new size, in text fields; Emoji: 48, 64 or exact-size images, at 13, 14 and 16 pt; Emoji: at the text's opacity, or fully opaque; Emoji: Noto 3D and Noto Color, drawn by us; Emoji: drawn by us, at 20 and 28 pt; Emoji: drawn by us, at 64 pt; Emoji: drawn by us, sequences; Emoji: drawn by us, flags, keycaps and Emoji 18.0; Emoji: drawn by us, in text, fields and a conversation
- 2026-12-24T00:45Z Iteration 2 is posted (8be8de19b, pushed, no workflow run): the old and the new size side by side in real text fields, the preview's first entry.
  - The switch: "3D, old size" drew the new size, because the renderer reads a family name with a comma as a list. Reproduced (same picture as "3D"); with the comma gone it draws its own.
  - A correction: the new size is as large as the Mac's emoji only from 24 pt up. Iteration 1 said so of every size; I had measured at 28 pt only.
  - Measured from Core Text: the Mac draws emoji at 1.25 em up to 16 pt, 1.1 em at 20 pt and 1 em from 24 pt. At 12 to 14 pt the old size is about 95% of the Mac's, the new one about 80%.
  - Checked off-screen, light and dark: the letters are the same pixels in both columns, and the six earlier live entries are unchanged. Not opened in a window by me.
  - Not settled: the owner is asked for the old size, the new size, or the Mac's way, which needs a change in how text is drawn. Nothing of that is started.
- 2026-12-24T00:51Z preview: canvas kit/t131-emoji-render: Emoji: old, new and the Mac's size, in text fields; Emoji: 48, 64 or exact-size images, at 13, 14 and 16 pt; Emoji: at the text's opacity, or fully opaque; Emoji: Noto 3D and Noto Color, drawn by us; Emoji: drawn by us, at 20 and 28 pt; Emoji: drawn by us, at 64 pt; Emoji: drawn by us, sequences; Emoji: drawn by us, flags, keycaps and Emoji 18.0; Emoji: drawn by us, in text, fields and a conversation
- 2026-12-24T00:51Z Iteration 3 is posted (83c962174, pushed, no workflow run, no native build): a third column with our emoji at the Mac's size, asked for by the coordinator.
  - Measured in the pictures: in 12 to 14 pt fields the old size is 93 to 96% of the third column's height, the new one 77 to 78%; at 28 pt they are 122% and 100%.
  - The letters are the same pixels in the old and new columns; in the third they differ by at most 2 of 255. The six earlier live entries are unchanged.
  - The estimate for the Mac's way is in kit/docs/proposals/emoji-size.md on the branch: decided in the renderer where a line is shaped, about 150 lines and one check, one more patch to carry. Nothing of it is built.
  - Not settled: the owner is asked for old, new or the Mac's.
- 2026-12-24T03:04Z The design note with the estimate is on main in 4e7b33605 (kit/docs/proposals/emoji-size.md).
- 2026-12-26T11:05Z preview: canvas kit/t131-emoji-render: Emoji: old, new and the Mac's size, in text fields
- 2026-12-26T11:05Z The owner could not reach the new page (2026-12-26T11:04Z): "The tabs at the top of canvas with the different options don't scroll, so I can't see the new pages you added."
  - The preview now names the one entry with the three sizes: it opens on it, with no tabs. Drawn off-screen again today; its fonts and native module are in place. Iteration 4 is posted.
  - The tabs are a fault of the focused canvas, not of this change: passed to the coordinator.
  - Not settled: the size.
- 2026-12-27T02:13Z The owner chose the size, in the thread (2026-12-27T02:12Z): "As close as possible to Mac size is what we're aiming for."
  - That was the answer to old, new or the Mac's: the third column of the preview, "Emoji: old, new and the Mac's size, in text fields" (branch kit/t131-emoji-render, 83c962174).
  - The values: an emoji is 1.25 times the text's size up to 16 pt, half a point larger for each point of text after that, and the text's own size from 24 pt. Its middle stays 0.375 em above the baseline.
  - What it takes: the font at 84% as made today, and the renderer's rule by text size (kit/docs/proposals/emoji-size.md). The font alone gives the Mac's size only from 24 pt up.
  - Not started: the renderer's part waits for the coordinator's word.
- 2026-12-27T02:14Z The coordinator gave the go-ahead for the renderer's rule (2026-12-27): one patch file against the present pin, with a check.
  - The check: seven text sizes, line height, caret and selection unchanged, monospace text left out, an emoji made of several signs keeps one width, a line that ends in an emoji breaks where it should.
  - The font at 84% and the rule go into the same image, never the font alone.
  - Started: the patch.
- 2026-12-27T02:24Z The renderer's rule is written, with its check; one hosted job runs it with and without the patch.
  - The patch: kit/patches/rune/proposed/emoji-by-text-size.patch on kit/t131-emoji-rule, against the present pin 918b033e. The sharper filter's patch applies to the same pin, on top of it.
  - What it changes: only the picture of an emoji and its width. The run keeps the text's own measures, so the line, the caret, a selection and an underline have nothing to follow.
  - Why so: enlarging the emoji's whole run, as my note proposed, would have moved the caret's foot, since the caret takes the taller of the line and its letters.
  - It is off unless the framework turns it on, with one line. So the patch can be in a pin before the font at 84% is in the image, and the line lands with the font.
  - The check, behaviour emoji-size: seven sizes, the line, monospace, emoji of several characters, the caret, a selection, and a line that ends in an emoji.
- 2026-12-27T02:38Z First job (gh-52044099270): the patch builds and does what it says; my check was wrong in three places, and is corrected.
  - Measured at scale 2, text of 14 points: an emoji 12.25 high, 10.5 to the next, as wanted. The caret, fields, inline text, cut text, highlights and the two earlier emoji checks had no failure with both patches in.
  - The check drew all its sizes at 14 points (a size named by a bare number is ignored), compared letters at different parts of a pixel, and looked for a highlight in the accent color.
  - Found on the way, not caused by the rule: a line with an emoji is one device pixel taller than one without, at most text sizes, and so is its caret. It is so today.
  - The cause is the emoji font's own ascent and descent, a little different from the interface font's. We make that font, so two numbers in it end the fault: I propose that to the coordinator.
  - Second job: without the patch, with it at three scales, and with a simpler rule put in on purpose that must fail.
- 2026-12-27T02:58Z Second job (gh-52045525758): the rule is right at scales 1, 1.5 and 2, and a simpler rule fails the check where it should.
  - Emoji heights at 12, 13, 14, 16, 20, 24 and 28 points are the Mac's to the hundredth of a point. The line, the letter beside, the caret and the selection are the same with an emoji and without.
  - A line that ends in an emoji breaks one point below the width it asks for, and not before. An emoji of several characters is one emoji wide.
  - With the emoji's whole range enlarged instead, on purpose, the line grew by 1 to 3 pixels and the caret by 4: the check fails there, on the line, the caret, the selection and the break.
  - Caret, field, inline text, cut text, fallback font, highlight and the two earlier emoji checks pass with both patches in, none unjudged.
  - Three faults were left in the check, all its own; a third job runs it as corrected, at 1, 1.25, 1.5 and 2.
- 2026-12-27T03:06Z The size rule and its check are ready for the next pin: the third hosted job is green (gh-52047483969, branch kit/t131-emoji-rule at 26b8ad691).
  - Without the patch the check fails where it should: the five text sizes below 24 pt, and the line that ends in an emoji.
  - With both emoji patches all 25 checks pass at each of the scales 1, 1.25, 1.5 and 2: the Mac's size at seven text sizes, the line, the letters, the caret and the selection unchanged, code text left out, a joined emoji one emoji wide, the wrap where it should be.
  - The two patches give the same source in either order at the present pin, and the branch merges with main without a conflict.
  - The rule is off until the framework turns it on, so the pin can move first. The line that turns it on, the check and the font at 84% land together.
  - Found on the way, and there before this change: a line with an emoji is one device pixel taller than a line without at some text sizes. Our emoji font's ascent and descent differ from the interface font's; a fix in the font's build is proposed to the coordinator.
  - Not checked: our real emoji font together with the rule, web views, other toolkits, macOS.
- 2026-12-27T03:07Z The coordinator takes both patches into the pin after the next, and agrees to give our emoji font the interface font's ascent and descent.
  - Now: the font's change on a branch of its own for OS, proved on the built font at seven sizes and four scales, with a look at clipping at the top and bottom, and at one GTK and one Qt program if that can be done on this machine.
- 2026-12-27T03:19Z Both patches for the renderer are read by the coordinator and accepted for the build after next: the size by the text's own size, and the sharper scaling down.
- 2026-12-27T03:28Z The font's change is ready on a branch of its own for the base system (kit/t131-emoji-font at 77de795dd, no workflow run).
  - Two faults of the published Noto 3D came out when it was drawn in other programs, and our font now avoids both: GTK 4 cut off the lower two fifths of each emoji, and Qt 6 made a line of 12 px text 176 px high.
  - With the real font, 12 to 28 pt, at the scales 1, 1.25, 1.5 and 2: in our own text the line, the letters, the caret and the selection are the same with and without an emoji. In GTK 4 and Qt 6 the line is the same too, and emoji are whole.
  - Left as it is: in Chromium, where a page sets no line height, such a line is one device pixel taller at 9 of 28 combinations of size and scale (1 with today's font).
  - Left as it is: in our apps, a text of 12 to 16 pt that is cut to its box loses one device pixel at the top of the tallest emoji at some scales.
  - Not checked: a build of the element, an image, x86_64, Firefox, GTK 3, our web view, a sandboxed app.
  - Next: it lands with the renderer's pin after the next, in the same image as the line that turns the size rule on.
- 2026-12-27T03:44Z The coordinator accepted the font's branch as it is. The license question is answered: the published font names no Reserved Font Name.
  - Read at the pinned tag: the font's license text, the project's own license, its README and AUTHORS, and the names inside the font.
  - A separate fact, told to the coordinator: the font says that Noto is a trademark of Google Inc. The notice we install repeats that and says that Google did not make this version.
  - Next: when the thirty-seventh build of the desktop is on main, the rule's branch is brought to it. The pin with the two renderer patches comes after that.
- 2026-12-27T05:45Z The size rule's branch is brought to main with the desktop's thirty-seventh build (kit/t131-emoji-rule at 433ec456b, no workflow run).
  - One conflict, in the list of renderer patches: both sides had added notes at its end, and both are kept.
  - The check's test page broke a rule that main now has for test pages, one utility a line. It is corrected; types and the library's 199 plain tests pass.
  - The two renderer patches still apply on the present pin, in either order.
  - Not run: the size check itself on the merged branch. It needs the next pin, and runs once against it when the coordinator names it.
- 2026-12-27T05:59Z The size rule is in the renderer's new pin (pin-2026-12-27w) and in the desktop's thirty-eighth build, turned on there. That build's whole run is under way.
  - Running now, in one hosted job on the joint branch (gh-52065979290): the emoji size check at the scales 1.25, 1.5 and 2, and once with the rule turned off, where it must fail.
- 2026-12-27T06:09Z The emoji size check passes on the desktop's thirty-eighth build, and fails without the rule (hosted job gh-52065979290, arm64, joint branch at d5226417a, renderer pin fe146d9d).
  - With the rule: 25 of 25 at each of the scales 1.25, 1.5 and 2. Scale 1 is in that build's whole run.
  - With the rule's one line taken out and the module built again, at scale 1: 19 pass and 6 fail. The six are the ones expected: text of 12, 13, 14, 16 and 20 pt, and the line that ends in an emoji.
  - The pictures of the page with the rule at scale 2, and without it, were looked at: they show the same.
  - Next: the font goes to the base system when the thirty-eighth is on main, for the first image that has that build.
- 2026-12-27T07:09Z The size rule is on main with the desktop's thirty-eighth build (6c6f47353, 696cdd40c). The font's element was handed to the base system today, for the first image that has that build: over the font of today the rule would draw emoji too large.
  - Left: the font on an image, then the decision's record.
- 2026-12-27T07:18Z checked: The owner's choice recorded as a decision; if a set is used, its licence checked against the project's (Q71)
- 2026-12-27T07:18Z checked: A private review page comparing the open sets beside Apple's, with licence, coverage, format and rendering at text sizes
- 2026-12-27T07:18Z The owner's choice is recorded: D253 (Noto 3D, 48 and 96 px, under the OFL 1.1, as large as on a Mac). The license is checked against the project's: data in the image alone, with its notice. Left: the font seen on an image.
- 2026-12-27T08:58Z The work asked for is done; the task now waits for the desktop's thirty-eighth build to be on main
  - The renderer's rule, its switch and the check of the sizes are in that build, whose whole run the coordinator reads.
  - The font waits on its own branch, and the coordinator hands it to the base system once that build is on main, so that both reach the same image.
  - Still not checked: the font built as an element, an image with it, x86_64.
- 2026-12-27T08:59Z Correction of the entry above (08:58Z): the thirty-eighth build is on main already, as the entry of 07:09Z says
  - Read on main just now: the renderer's pin fe146d9d, the switch in text_look and the check of the sizes are there.
  - The font is not on main yet. It is on its own branch at 77de795dd, handed to the base system for the first image that has that build.
  - Left: the font built as an element and seen on an image, on both architectures.
- 2026-12-27T08:59Z The font's way into the image is T1991 (area os), and it is further than the entry above says
  - By that task's log, its first run (52073866289) built the image with the font: the picture shows the emoji whole and as high as the text in Files.
  - Its second run (52081710318) repeats the check of a sandboxed app, whose test was at fault, and takes a GTK program's own picture.
  - This task waits for T1991; nothing is asked of its agent now.
- 2026-12-27T10:39Z Seen by the base team on an image with the font and the thirty-ninth: emoji are whole in Files and in a GTK 3 app, and the line is no taller.
- 2026-12-27T10:39Z blocked: the font on main's image: it comes with the base team's eleventh joint branch (T1991)
- 2026-12-27T10:39Z The font is on an image and checked there, by T1991's log; it lands on main with the base system's eleventh joint branch
  - Run 52081710318, green: the image's emoji font is ours (version 200147), a sandboxed app is given it, and the line with an emoji in Files is no taller.
  - Run 52088767782, green: a GTK program's picture shows the emoji whole and its line no taller.
  - Left: that branch's full run and its landing, which are the OS coordinator's.
- 2026-12-27T10:39Z blocked: The font is in the base system's eleventh joint branch (T1991); its full run and the landing on main are the OS coordinator's.
- 2026-12-27T14:01Z unblocked
- 2026-12-27T14:01Z done

## Result

The emoji font is our own build of Google's open Noto set, drawn at the Mac's size (D253), and it is in the image on main since 2026-12-27 (90c7e62ba, T1991). A sandboxed app gets it too, and a line with an emoji is no taller.
