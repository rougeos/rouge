---
id: T251
title: Fonts on our image: fallback in kit apps for every script, and the fontconfig defaults the image ships
status: in-progress
owner: framework agent
area: kit
created: 2026-12-19
updated: 2026-12-22T15:40Z
waiting: the owner
preview: canvas kit/t251-font-compare: Interface font: Inter and Noto Sans (compare)
---

## Goal

The base system's image now carries Noto, Noto CJK and Noto emoji fonts (its T231), but no font preferences: 'sans' still resolves to DejaVu Sans, Japanese, Chinese and Korean all resolve to the Korean variant, and Arabic and Hebrew fall back to DejaVu.

The desktop's look decides the defaults (D62: Inter for the interface, Fira Code for code); the image carries the file.

Two parts:
- find out how the framework's renderer picks a fallback font on Linux for a script our bundled fonts lack (whether it reads fontconfig at all, and in what order), so that text in every script draws in our apps on our image;
- and write the fontconfig defaults for the image (the generic families, per-language variants for Han, Arabic, Hebrew and the rest of Noto's coverage, emoji), to hand to the base system's coordinator as a file its element installs.

## Choice

Fonts on the image, one choice of yours: what "system-ui" means for apps of other toolkits (GTK, Qt, a browser).

Our own apps draw in Inter. Other apps ask the system for its interface font.

The base system is installing the font preferences now with option 1, and changes one block if you say otherwise. Not urgent.

Two things come with it either way:

- text with no language draws Han characters in their Simplified Chinese forms; a Japanese, Korean or Traditional Chinese app or page gets its own forms
- the image has no SemiBold of Noto Sans, and Chinese, Japanese and Korean have only Regular and Bold; more weights are queued on the base system's side

1. Inter first, then Noto Sans: other apps look like ours
2. Noto Sans throughout: other apps look like other Linux desktops

Lean: 1

## Answer

- 2026-12-22T13:05Z wrote: Why is Noto Sans in the picture at all here? I never mentioned it. Is it because Inter lacks characters? Also, we have a separate task to pick an emoji font.

## Thread

- 2026-12-22T13:05Z agent: Yes: it is only there because Inter lacks characters. Nobody chose Noto as a look.
  - Inter has Latin, Greek and Cyrillic. It has no Arabic, Hebrew, Thai, Devanagari, Chinese, Japanese or Korean, and no emoji. Something has to draw those when a file name, a message or a web page holds them.
  - Noto is what the image already carries for that: it is the one set with every script that the base we build on provides, so it came in with no new element of ours (the base system's T231). In our own apps it is never seen unless a character is outside Inter.
  - The question here is narrower than it reads: what apps of other toolkits get when they ask the system for its interface font. Option 1 gives them Inter, with Noto only behind it for the missing scripts, as in our apps. Option 2 gives them Noto for Latin too.
  - Emoji: agreed, that is T131's choice and this decides nothing about it. The preferences name the emoji font the image has today, and that one line changes when you pick.
  - If you would rather a different fallback than Noto for some script, say which: it is an element for the base system to add, and a line here.
  - your turn: option 1 or 2 for other toolkits' apps, or say what you want changed about the fallback.
- 2026-12-22T13:10Z owner: Show me a preview to compare Noto vs Inter for UI. That way I can decide if Noto is primary or fallback.
- 2026-12-22T13:21Z agent: A preview is being made: one entry in the canvas with the same screens (a window with a sidebar and a list, a toolbar, a dialog, a settings form, a menu, text at each size and weight we use) drawn in Inter and in Noto Sans, side by side and by a switch, light and dark.
  - It is opened from this task's Open Preview when the first iteration is posted here.
  - Noto Sans is drawn from its public release, kept out of the repository for now: adding its files is your call, and only matters if you pick it.
  - One thing the preview will say for each: the image has Inter in every weight, and Noto Sans without SemiBold today.
- 2026-12-22T13:26Z agent, state: needs a rebuild of the branch's native module, about 4 minutes; the preview is not ready yet
- 2026-12-22T13:33Z agent, iteration 1: Iteration 1: Inter and Noto Sans on the same screens, side by side, at real size
  - look at: the window, dialog, menu, form, table, and the type sizes and weights at the bottom (scroll); the switch at the top draws the whole stage in one font, so you can flip in place
  - Noto here has every weight; the image's Noto has no SemiBold yet, so 600 text (titles, headers) would draw Bold there until it does
  - not verified: how either looks on the image's own renderer (these are the Mac's pictures)
  - your turn: Noto as the primary interface font, or as the fallback behind Inter
- 2026-12-22T15:20Z owner: There's an error: Noto not found.
- 2026-12-22T15:20Z agent, state: seen
- 2026-12-22T15:23Z agent, iteration 2: Iteration 2: fixed "Noto not found" (the preview took the Tasks app's font list, which has no Noto)
  - close the preview and open it again: an open window keeps what it started with
  - look at: the same page as iteration 1, now with the Noto Sans column
  - your turn: Noto as the primary interface font, or as the fallback behind Inter
- 2026-12-22T15:30Z owner: Clicking open preview doesn't do anything.
- 2026-12-22T15:30Z agent, state: seen
- 2026-12-22T15:31Z agent: Thank you. On this machine the press started nothing: no build, no window, no log line. That is the preview button's side, not this change; I have passed it to the coordinator.
  - Pressing once more may work: the button should then say building or starting for a few seconds. If it still does nothing, the coordinator will open it for you.
- 2026-12-22T15:35Z agent: Open Preview is fixed (the coordinator found it: the preview script stopped silently before doing anything). Press it once more: it opens a fresh window with Iteration 2, Noto Sans included.
  - your turn: Noto as the primary interface font, or as the fallback behind Inter
- 2026-12-22T15:37Z owner: Ok so clearly we want Inter. Can you search online if there are other fonts than noto that would look closer to inter to use as a fallback?
- 2026-12-22T15:37Z agent, state: seen
- 2026-12-22T15:37Z agent, state: searching for fallback fonts closer to Inter, script by script
- 2026-12-22T15:40Z agent: Searched. Inter itself covers Latin, Greek and Cyrillic only; for the other scripts, what exists (all SIL Open Font License 1.1, all measured from their release files):
  - Thai: Inter Thai, by Grab (inter-font-extensions 1.0). Drawn from Inter itself: same metrics, variable 100 to 900, looped and loopless, about 150 KB. The closest match of all. Also Khmer and Myanmar.
  - Korean: Pretendard 1.3.9. Its Hangul is redrawn to sit with Inter, and its Latin is Inter. Variable 45 to 930, 6.7 MB.
  - Japanese: Pretendard JP, the same project with kana and kanji (a 106 MB archive; not measured).
  - Chinese (Simplified, Traditional, Hong Kong): no Inter-matched open font found. Noto Sans CJK stays. (Sarasa UI pairs Inter with Han characters, but they are the same drawings as Noto's.)
  - Arabic: nothing drawn from Inter. Closest in spirit: Vazirmatn (low contrast, made beside Roboto; variable 100 to 900; 241 KB) and IBM Plex Sans Arabic (8 static weights, SemiBold included; about 240 KB each).
  - Hebrew: IBM Plex Sans Hebrew (8 static weights, about 100 KB each) is a grotesque like Inter; Noto Sans Hebrew is close too. Heebo (Roboto-based) is another.
  - Devanagari: IBM Plex Sans Devanagari: its headline sits at 0.70 em, near Inter's capitals (0.73); Noto's at 0.62. 8 static weights, about 360 KB each.
  - Every other script (Bengali, Tamil, Ethiopic, Armenian, Georgian and the rest): no Inter-matched option. Noto stays there.
  - What each would cost: a font element of ours in the image (freedesktop-sdk carries none of them), and its files in the repository (your call per font).
  - your turn: do you want to see them? I can add one line of each script, in each candidate beside Noto and next to Inter, to this preview (files kept out of the repository, as Noto Sans was).

## Done when

- [ ] Written down with evidence: how a kit app picks fallback fonts on Linux today, and a picture from our image of a line in Japanese, Simplified and Traditional Chinese, Korean, Arabic, Hebrew, Thai, Devanagari and emoji drawn by a kit app, each in the intended font.
- [ ] A fontconfig defaults file agreed with the base system's coordinator and installed by its element;
  - fc-match gives the intended family for sans-serif, serif, monospace, system-ui, emoji and each language above.
- [ ] Open choices put to the owner if any (the Han variant when no language is known; the emoji set, which has its own task).

## Log

- 2026-12-19T08:20Z assigned: kit coordinator
- 2026-12-21T23:14Z assigned: framework agent
- 2026-12-21T23:14Z started
- 2026-12-21T23:19Z Started on kit/t251-fonts (from main 65bcf9e1). Reading the renderer at main's pin 922c13dc, and fontique 0.12.0 under it. - How a kit app finds a fallback on Linux: rune-text asks fontique's fontconfig backend, in process (libfontconfig dlopened, fontconfig's own cache). It runs no fc-match and walks no font folder. - For a script it lacks, the pattern is the script's sample characters as a charset, plus the language when one is known, through FcConfigSubstitute then FcFontMatch. FcDefaultSubstitute is not called. The answer is the first family fontconfig names; the renderer takes up to two families and loads every face of each. - Kit sets no language, so Han text with no kana or Hangul is treated as zh-CN, and kana as ja, Hangul as ko. - Hebrew, Arabic, Devanagari, Bengali and Thai each go through that script lookup; CJK through its own; emoji through fontconfig's emoji family; anything else through the per-character lookup after the symbol families. - Face choice: CSS matching (parley), so text asking for more than 500 takes the next heavier face first. The nearest-weight correction exists only on Windows at this pin. - T356's option changes when, not what: the same lookup runs in the frame instead of on a background thread. - On the dev image (the image agent's reading, fontconfig 2.18.4): sans-serif is DejaVu Sans; :lang=he and :lang=ar are DejaVu Sans; :lang=th is FreeSerif; ja, zh-cn, zh-tw, zh-hk and ko all give Noto Sans CJK KR. - freedesktop-sdk installs Noto's hinted TTFs without the Semi*, Extra* and Condensed files: Noto Sans Hebrew has Thin, Light, Regular, Medium, Bold and Black, and no SemiBold. DejaVu Sans has Book and Bold. - Next: a probe that names the face of each line from pictures, renderer-independent, so that it can be re-run at the port's pin.
- 2026-12-21T23:33Z The probe is on kit/t251-fonts (c2791299): kit/tests/tools/font-probe/ and packages/components/test/app/fontProbe.tsx. - It draws one line a script at 400, 500 and 600, then draws the app again with each candidate face (renamed, alone) as the interface font; a line's face is the one whose pixels are the same. - It reruns at any pin in one command: kit/tests/tools/remote run BRANCH -- 'crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh'. In the kit box (Fedora fonts, main's pin 922c13dc), 21 of 27 lines named, every one by identical pixels: - Japanese, Simplified and Traditional Chinese, Korean: Noto Sans CJK, Regular at 400, Medium at 500, Bold at 600. - Arabic and Hebrew: DejaVu Sans Book at 400 and 500, DejaVu Sans Bold at 600. Intended: Noto Sans Arabic and Noto Sans Hebrew. This is the bold Hebrew of T042: a 600 request in a family with only 400 and 700 takes 700. - Thai and Devanagari: boxes; the box has no font for them. - Emoji: Noto Color Emoji. - Han with no language is drawn in none of the Japanese, Traditional or Korean forms (the same characters beside kana, bopomofo, Hangul): Simplified forms, the renderer's zh-CN rule. The CJK faces tie because the language picks the forms (locl), not the face. Next: the same probe on main's dev image, by the image agent in its kit VM.
- 2026-12-21T23:49Z The bold Hebrew of T042, named (box fonts, the probe with --only he,ar at both pins). - At main's pin, when Hebrew or Arabic is the first fallback an app loads, every weight is drawn in Noto Sans Hebrew Bold (same pixels), and Arabic in Noto Sans Arabic Bold: 400 text comes out bold. - Why, as far as read: the script route takes fontconfig's first two families (DejaVu Sans, then Noto Sans Hebrew) and at most 16 files of them. fontconfig sorts a family's files with no weight asked (FcDefaultSubstitute is not called): DejaVu Sans's 9, then Noto Sans Hebrew's Black, Bold and five Condensed faces. Noto's Regular is cut, so the normal-width faces left are Black and Bold, and a 400 request takes the next heavier, Bold. - When the symbol families are loaded first (any emoji or symbol on the page, as on the probe's whole page), the same text is DejaVu Sans Book at 400 and 500 and Bold at 600. - At the port's pin (kit/t042-rebase) the same lines alone are DejaVu Sans Book at 400 and 500, Bold at 600: what T042 saw as regular. - On the image this cut should not happen: freedesktop-sdk's Noto Sans Hebrew has 6 files, none condensed. The image run will say. The probe page now fits a laptop's screen (1000x440). The first image run stopped on a snapshot outside the 1280x800 screen. A new archive went to the image agent for two runs, whole and --only he,ar.
- 2026-12-21T23:53Z The probe on main's dev image (583fd0dd, aarch64), run by the image agent in its kit VM: 27 of 27 lines named, all but one by identical pixels. Picture and report kept untracked in the main checkout, build/t257/font-probe-run2-out/. - Japanese, Simplified and Traditional Chinese, Korean: Noto Sans CJK, Regular at 400 and 500 (the image has only the Regular and Bold collections), Bold at 600. Intended family, yes. - Arabic and Hebrew: DejaVu Sans Book at 400 and 500, Bold at 600. Intended: Noto Sans Arabic, Noto Sans Hebrew. - Thai: FreeSerif, a serif face. Intended: Noto Sans Thai. - Devanagari: FreeSans. Intended: Noto Sans Devanagari. - Emoji: Noto Color Emoji, as intended. - Han with no language: Simplified forms, the Traditional line included. With Hebrew and Arabic alone on the page (--only he,ar): Hebrew is FreeSerif at every weight; Arabic is not named (nearest DejaVu Sans Book at 400). Correction to the previous entry, read with queries.py (fontconfig asked as the renderer asks): the script route asks with fontique's sample of the script, which for Hebrew is its cantillation marks and for Arabic its number signs, not letters. In the box that answer is Noto Sans Hebrew alone (not DejaVu Sans first), and its first 16 files lack Regular. Asked the image agent for queries.py's answers on the image and a third run.
- 2026-12-21T23:56Z Part 2 draft, not agreed yet: a fontconfig file, 50-rouge-fonts.conf, kept untracked in the main checkout's build/t251/ until the coordinator has read it. Nothing under os/. - Generic families: sans-serif and system-ui Noto Sans, serif Noto Serif, monospace Noto Sans Mono, emoji Noto Color Emoji; then Noto Sans Arabic, Hebrew, Thai and Devanagari in sans-serif (Noto Naskh Arabic and Noto Serif Hebrew, Thai, Devanagari in serif). - Han by language: ja, ko, zh-cn and zh-sg, zh-tw, zh-hk and zh-mo prepend their own Noto CJK variant; with no language known, Simplified Chinese comes last (the open choice for the owner). - Numbered 50: after 49-sansserif.conf, which gives the renderer's family-less queries sans-serif, and before 60-latin.conf. In the box (Fedora fonts, through a copy of /etc/fonts and FONTCONFIG_FILE): fc-match gives Noto Sans for sans-serif and system-ui, Noto Color Emoji for emoji, and the variant of each CJK language. The box has no serif, mono, Thai or Devanagari Noto, so those wait for the image. Asked the image agent to try it on the VM the same way, with fc-match, queries.py and the whole probe. The probe app is in the kit's typecheck (tsc -p . lists it); it passes.
- 2026-12-21T23:57Z The draft file tried on main's dev image by the image agent (a copy of /etc/fonts with it added, through FONTCONFIG_FILE; nothing on the image changed). Output kept untracked in build/t257/font-probe-run4-conf/.
  - fc-match now gives the intended family for everything asked: sans-serif and system-ui Noto Sans, serif Noto Serif, monospace Noto Sans Mono, emoji Noto Color Emoji, ja, zh-cn, zh-tw, zh-hk and ko their own Noto Sans CJK, he, ar, th and hi their Noto Sans.
  - The renderer's own queries (queries.py): CJK now each its own variant, Arabic Noto Sans Arabic. Hebrew stays FreeSerif, Thai FreeSerif, Devanagari FreeSans: its query is the script's sample characters, and fontconfig ranks coverage of the charset above the family, so no preference reaches them.
  - What a kit app draws does not change: Arabic and Hebrew DejaVu Sans (the renderer's symbol families, DejaVu Sans first, are consulted before the script's own fallback), Thai FreeSerif, Devanagari FreeSans. CJK and emoji were already the intended families.
  - So the file is right for the system and for fc-match, but for kit apps at main's pin the renderer's lookup has to change too. The port samples letters for Arabic and Hebrew and calls FcDefaultSubstitute; whether it then follows the file can only be seen with the port on the image's fonts.
  - Findings and the proposal sent to the coordinator.
- 2026-12-22T00:03Z Part 1 read by the coordinator (the agent's report and the image agent's four runs on the dev image). Ruled:
  - The defaults file is agreed in substance; system-ui becomes Inter first (the owner's to confirm), then it goes to the OS coordinator as a proposal for the base's element.
  - That our apps do not follow the system's font preferences at all is its own task, T371, after the renderer update.
  - The missing weights in the image's Noto go to the OS coordinator as a question.
  - Chinese forms with no language known: the app's locale is the language (D217), Simplified as the floor; not asked of the owner.
- 2026-12-22T00:09Z Rulings from the coordinator applied to the draft (build/t251/50-rouge-fonts.conf, untracked).
  - system-ui: Inter, then Noto Sans, marked open (the coordinator has put it to the owner). Inter is not in a folder fontconfig reads on the dev image, so it gives Noto Sans until it is.
  - Chinese tags: fontconfig's lang matching did not cover them. Before, zh-hans, zh-hant and zh-hant-tw got no variant; with compare=contains, zh and zh-hant went to HK; zh-Hant as an app passes it (BCP 47 case) stayed Simplified.
  - Now one rule per tag, compared whole, in both cases, with binding=same. The first draft let the Simplified floor beat Japanese when a pattern named sans-serif strongly; fixed.
  - Checked in the kit box: every tag gives its variant, by fc-match and by the renderer's own query.
  - Sent to the OS coordinator as a proposal for the base's element, with the image agent's tables and the question of the missing weights (no SemiBold in the image's Noto, CJK only Regular and Bold). The kit coordinator is copied.
  - Merged main into kit/t251-fonts and pushed with a real run, for landing the probe: head f1657ba0, run 50932074116.
- 2026-12-22T00:09Z The OS coordinator took the proposal.
  - The file goes into the image as T373 on its board, with a VM test of every generic family and language tag.
  - system-ui ships as proposed, and changes when the owner answers.
  - The missing weights are queued as T374.
- 2026-12-22T00:33Z Run 50932074116 on kit/t251-fonts head f1657ba0 passed on arm64: build, unit and pictures, conformance, the three behaviour shards and the shard check. x86_64 and macOS were not run, because nothing they cover changed. The probe is in no shard. Ready for the coordinator to land.
- 2026-12-22T00:33Z The probe is on main (landed from kit/t251-fonts at f1657ba0, kit run 50932074116 green on arm64; in no shard, and landed without a run of its own while the runners are saturated: the next run on main covers it).
  - The fonts file went to the OS coordinator, who took it as T373 (an element and a VM test), with the missing weights as T374.
  - What kit apps themselves draw is T371, after the renderer update.
- 2026-12-22T00:33Z asked: Fonts on the image, one choice of yours: what "system-ui" means for apps of other toolkits (GTK, Qt, a browser). Our own apps draw in Inter. Other apps ask the system for its interface font. The base system is installing the font preferences now with option 1, and changes one block if you say otherwise. Not urgent. Two things come with it either way: - text with no language draws Han characters in their Simplified Chinese forms; a Japanese, Korean or Traditional Chinese app or page gets its own forms - the image has no SemiBold of Noto Sans, and Chinese, Japanese and Korean have only Regular and Bold; more weights are queued on the base system's side (1: Inter first, then Noto Sans: other apps look like ours; 2: Noto Sans throughout: other apps look like other Linux desktops)
- 2026-12-22T03:05Z The OS coordinator landed the font preferences on main (5b85fe66, run 50953214811 green) as T373: rouge/fonts.bst, described in os/docs/fonts.md.
  - system-ui, sans-serif, serif, monospace, emoji and the Han variants by language resolve as the proposed file says.
  - The font caches are valid at first use.
  - system-ui ships as proposed; the owner's choice on Inter changes one block.
- 2026-12-22T03:05Z From the OS coordinator, 2026-12-22: the image now has its font preferences (its T373): system-ui, sans-serif, serif, monospace, emoji and the Han variants by language resolve as its fonts file says, and the font caches are valid at first use. system-ui is as proposed there; the owner's choice of the interface font, when made here, changes one block of that file.
- 2026-12-22T13:05Z answered: Why is Noto Sans in the picture at all here? I never mentioned it. Is it because Inter lacks characters? Also, we have a separate task to pick an emoji font.
- 2026-12-22T13:25Z Font compare preview (design round), started on kit/t251-font-compare from origin/main.
  - Two families in one window need a small framework change: our text style has no named family, though the renderer's does. Proposed the smallest form to the coordinator (an inline-only family property, no Tiwi class) and waiting for its word.
  - Meanwhile fetching Noto Sans from its public release and writing the entry.
- 2026-12-22T13:26Z Coordinator's go for the scaffolding on the branch only (no tests; it does not land in this form).
  - Noto Sans: NotoSans-v2.015 from notofonts/latin-greek-cyrillic (archive NotoSans-v2.015.zip, SHA-256 0c34df072a3fa7efbb7cbf34950e1f971a4447cffe365d3a359e2d4089b958f5).
  - File: NotoSans/unhinted/slim-variable-ttf/NotoSans[wght].ttf, variable on weight (100 to 900), SHA-256 fb53504de62e767a54695416123d68d67f71c9b69722175184ad56e7dd13547b; OFL.txt beside it. Kept untracked in the worktree's build/t251/fonts.
  - x-height: Inter 0.546 em, Noto Sans 0.536 em (from the files' OS/2 tables); cap height 0.728 and 0.714.
- 2026-12-22T13:33Z preview: canvas kit/t251-font-compare: Interface font: Inter and Noto Sans (compare)
- 2026-12-22T13:33Z Preview entry on kit/t251-font-compare (2201215e, signed, [skip ci]): Interface font: Inter and Noto Sans (compare), in Foundations/Type.
  - The same screens in each font: a window with toolbar (buttons, a segmented control), sidebar and list; the Export dialog with large controls; an open File menu with shortcuts; a settings form (text field, select, switches); a table of numbers; type at each size token (xs to xl) and at 400, 500, 600 and 700, with the telling glyphs, digits, quotes and punctuation.
  - A switch draws it side by side, or the whole stage in Inter or in Noto Sans; light and dark follow the canvas.
  - How two fonts reach one window: Noto Sans is registered after Inter (so Inter stays the window's font), and the Noto column sets an inline-only text property, family, carried to the renderer's named family; no class can set it. Scaffolding, not for landing.
  - Checked in off-screen pictures (scale 1 and 2, light and dark, build/t251/shots-1x and shots-2x in the worktree): Noto is really Noto (R, y, 2 and the serifed capital I differ), in menus and the dialog too; Noto's Medium, Semibold and Bold each differ; nothing clipped. With and without Noto registered, the Toolbar entries' pictures are identical (8 of 8). Without the file, the entry says where it looks and draws Inter only.
  - x-heights are 2% apart, so no matched-size switch is offered; the entry says so.
- 2026-12-22T15:23Z The owner, 2026-12-22T15:20Z, in the thread: "There's an error: Noto not found."
  - Cause: the preview opened from the Tasks app inherits that app's interface font list, and the launcher keeps a list it inherits, so Noto Sans was never registered. My own pictures set no list, so they did not see it.
  - Fixed on the branch (32f80f13, [skip ci]): the preview's file is added to an inherited list too.
  - Checked with an inherited list set as the Tasks app's: Noto Sans is registered and drawn, no error line. No native rebuild needed.
- 2026-12-22T15:31Z The owner, 2026-12-22T15:30Z, in the thread: "Clicking open preview doesn't do anything."
  - What this machine shows: the press started no preview. Its status is still the window of 07:20 local (process gone), its log was not written after that, and no preview process was running a minute later.
  - So the preview script stopped before its first step or was not started. Nothing of the branch runs before that point; the script and the button are main's. Passed to the coordinator.
  - The branch's fix for "Noto not found" is in place (32f80f13).
- 2026-12-22T15:35Z The coordinator fixed Open Preview on main (the preview script ended with status 141 before doing anything: a pipe closed early with 211 worktrees). Told the owner to press it once more.
- 2026-12-22T15:37Z The owner, 2026-12-22T15:37Z, in the thread, after the preview: "Ok so clearly we want Inter. Can you search online if there are other fonts than noto that would look closer to inter to use as a fallback?"
  - Settled: Inter stays the primary interface font; Noto Sans is not chosen as primary.
  - Next: a search for fallback fonts closer to Inter than Noto, script by script (no font named in any request but the fonts themselves).
- 2026-12-22T15:37Z The coordinator read the owner's line in the thread, 2026-12-22T15:37Z: "Ok so clearly we want Inter." Inter stays the interface font; Noto's place is the fallback for what Inter lacks. The owner then asked for fallback fonts closer to Inter than Noto; the agent researches candidates (license, scripts, metrics against Inter's, size) and adds no font file. The decision is recorded once the fallback is settled.
- 2026-12-22T15:40Z Correction to the log of iteration 1: the Noto Sans file drawn (unhinted/slim-variable-ttf/NotoSans[wght].ttf) has a weight axis of 400 to 700, not 100 to 900. It covers every weight the preview draws (400, 500, 600, 700), so the pictures stand. The release's full variable file, NotoSans[wdth,wght].ttf, goes from 100 to 900. The entry's note is corrected (b2… on the branch, [skip ci]).
- 2026-12-22T15:40Z Fallback research for the owner, posted in the thread (commit of the note's correction: e938807e). Measured from release files kept untracked in the worktree's build/t251/research.
  - Thai: Inter Thai (Grab, inter-font-extensions 1.0, OFL), from Inter itself, variable 100 to 900, looped and loopless, about 150 KB.
  - Korean: Pretendard 1.3.9 (OFL), Hangul redrawn for Inter, variable 45 to 930, 6.7 MB. Japanese: Pretendard JP (not measured).
  - Chinese: no Inter-matched open font; Noto Sans CJK stays.
  - Arabic: Vazirmatn (OFL, variable 100 to 900, 241 KB) or IBM Plex Sans Arabic (OFL, 8 static weights).
  - Hebrew: IBM Plex Sans Hebrew (OFL, 8 static weights) or Noto Sans Hebrew. Devanagari: IBM Plex Sans Devanagari (headline 0.70 em against Inter's capitals 0.73; Noto 0.62).
  - Every other script: Noto stays.
  - Offered a visual comparison in the preview; waiting for the owner.
