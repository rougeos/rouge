---
id: T131
title: A system emoji font: existing sets compared beside Apple's, then use one or redraw
status: in-progress
owner: t131-emoji
area: kit
created: 2026-12-18
updated: 2026-12-23T05:48Z
preview: page Emoji sets compared
---

## Goal

The owner, 2026-12-18: "New task, no need to tackle right now, but maybe when we're done with cursors: we need a system emoji font. We'll compare existing sets next to the Apple one, like we did for cursors, and decide if we use one or redraw them."

Not started; it follows the cursors (T101).

First a review like the cursor one (T093):
- the open emoji sets, each with its licence, coverage of the current Unicode emoji list (skin tones, sequences, flags), format (color font tables, vector or bitmap), size, how it draws at text sizes on 1x and 2x, and whether our renderer and the toolkits of third-party apps can draw its format;
- shown side by side with Apple's set as reference on a private review page (Apple's artwork never in a tracked file, a commit or CI).

Then the owner chooses: use one, or draw our own.

## Choice

The emoji font: which set do we start from? Press Open Preview for the comparison: nine open sets beside Apple's (drawn by your own Mac's font), 130 emoji, at 64 px and at text sizes, light and dark.

What the review found:

(a) Only Noto Color Emoji has all 3,963 emoji of the current list, and it follows each Unicode release within days. It comes as a 5 MB vector font that our renderer, GTK, Qt and the web view all draw. License: OFL 1.1.

(b) Noto 3D is the open set closest to Apple's look, and just as complete. It exists only as bitmap fonts of 36 to 229 MB.

(c) Twemoji is the most legible at text sizes. It trails Unicode by two to eight months, lives in one person's repository, and has no font: we would build it. License: CC BY 4.0 (visible credit).

(d) Fluent (Microsoft's artwork) is close to Apple's in spirit and is MIT, as our repository. It stopped in 2023 and has no country flags, no families or couples, no mixed skin tones: about one emoji in five is missing.

(e) OpenMoji is share-alike and its own font draws a quarter of its sequences wrongly in the web view.

(f) Drawing our own is 1,923 drawings before skin tones, and up to 160 more each year.

My lean is Noto Color Emoji now, as the system's emoji font, so that nothing a person types is missing; a set of our own, or a redraw of the faces and hands on top of it, is a later decision once the system is in use. What I give up: Noto's look is flat and familiar from Android, not the depth of Apple's.

Any set but Fluent is data under another license than our MIT, which is your call each time; so is adding a font file.

Not checked yet: an actual render of the chosen font by our own renderer (read from its sources only). I have that done before anything lands.

1. Noto Color Emoji now (the coordinator's lean); our own set is a later decision
2. Noto 3D: I want to see it rendered in our apps and its size in the image first
3. Start our own set now, with Noto filling what is not drawn yet
4. Something else: I say which set, or what else I need to see

Lean: 1

## Answer

- 2026-12-23T04:34Z option 2: Noto 3D: I want to see it rendered in our apps and its size in the image first

## Done when

- [ ] A private review page comparing the open sets beside Apple's, with licence, coverage, format and rendering at text sizes
- [ ] The owner's choice recorded as a decision; if a set is used, its licence checked against the project's (Q71)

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
