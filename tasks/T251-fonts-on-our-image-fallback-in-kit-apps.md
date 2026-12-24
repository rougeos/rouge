---
id: T251
title: Fonts on our image: fallback in kit apps for every script, and the fontconfig defaults the image ships
status: done
owner: framework agent
area: kit
created: 2026-12-19
updated: 2026-12-24T09:29Z
preview: page Thai letters: with loops or without
---

## Goal

The base system's image now carries Noto, Noto CJK and Noto emoji fonts (its T231), but no font preferences: 'sans' still resolves to DejaVu Sans, Japanese, Chinese and Korean all resolve to the Korean variant, and Arabic and Hebrew fall back to DejaVu.

The desktop's look decides the defaults (D62: Inter for the interface, Fira Code for code); the image carries the file.

Two parts:
- find out how the framework's renderer picks a fallback font on Linux for a script our bundled fonts lack (whether it reads fontconfig at all, and in what order), so that text in every script draws in our apps on our image;
- and write the fontconfig defaults for the image (the generic families, per-language variants for Han, Arabic, Hebrew and the rest of Noto's coverage, emoji), to hand to the base system's coordinator as a file its element installs.

## Choice

Thai letters in our font: with loops, or without? Press Open Preview to see both, in menus, buttons and a paragraph.

Many Thai letters start with a small circle, the loop. It is the shape taught at school, and it helps tell similar letters apart.

- With loops: the usual choice for running text.

- Without: closer to Inter, and common in headings and advertising. For long text it is disputed.

We recommend with loops, because everyone reads an interface. On an ordinary display, not Retina, the loops shrink to small dots and the text looks a little softer.

This only changes what people who read Thai see.

1. With loops
2. Without loops

Lean: 1

## Answer

- 2026-12-24T00:15Z option 2: Without loops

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
- 2026-12-23T06:07Z owner: Ok. Let's do Inter, Inter Thai, Pretendard, and then Noto for everything else.
  - Should we create a new Rouge System font that merges Inter + Inter Thai + Pretendard?
- 2026-12-23T06:07Z agent, state: seen
- 2026-12-23T06:08Z agent: Recorded: Inter, then Inter Thai for Thai, Pretendard for Korean, then Noto for everything else.
  - One check: Pretendard is Korean only. Japanese would stay on Noto unless you also want Pretendard JP (same project, much larger).
  - On one merged "Rouge System" font, my lean is no: give the same set one name instead.
  - Licenses allow a merge (all OFL; Pretendard reserves its own name, so a merged font must be named otherwise, which Rouge System is).
  - What a merge would cost:
  - every app would load about 8 MB at start instead of under 1 MB: Pretendard's Hangul alone is 6.7 MB, loaded even when no Korean is on screen; as separate files, it loads only when Korean appears
  - Inter has an optical-size axis the other two lack, so the merged font would keep it for Latin only or drop it
  - one set of line metrics for all scripts, set once; Thai's tall marks would make every line taller or get cut
  - a font build of our own to keep current with three upstreams
  - What gives the same result without it: "Rouge System" (and system-ui) as one name in the image's font settings, meaning Inter, then Inter Thai, Pretendard and Noto in order. GTK, Qt and browsers asking for it get exactly that set, and our own apps use the same order.
  - your turn: one name for the set (my lean), or a merged file anyway; and Japanese on Noto or Pretendard JP
- 2026-12-23T06:09Z agent: Facts behind the merge question, read from the files themselves (and a correction to my first answer):
  - Inter 4.1: weights 100 to 900 plus an optical-size axis; no reserved name.
  - Inter Thai: weights 100 to 900, no optical size; the same line metrics as Inter; no reserved name.
  - Pretendard: weights 45 to 930, no optical size; nearly the same line metrics (ascent 1950 against Inter's 1984, same descent); its name is reserved, so a merge cannot be called Pretendard. Its Latin is an older Inter, about 5% narrower than ours, so a merge would keep only its Hangul.
  - Correction: Thai would not make lines taller in a merge; its line metrics are already Inter's. I said otherwise from memory.
  - The two ways, side by side:
  - (a) One name of ours, Rouge System, meaning Inter, then Inter Thai, then Pretendard, then Noto, in that order. Each font stays its project's own release.
  - You see: the same text as (b), as far as the files say; the only difference by the numbers is Pretendard's ascent, 2% shorter, which a line of our fixed heights does not show.
  - Other toolkits' apps: ask for Rouge System or system-ui and get that order.
  - To keep: replace a file when its project releases.
  - (b) One merged file, built by us from the three at each of their releases.
  - You see: the same, unless the merge changes the glyphs.
  - Other toolkits' apps: one font with all three scripts.
  - To keep: a font build of our own, redone at each of three upstreams' releases; Inter's optical sizes kept for Latin only; every app reads about 7.7 MB at start instead of 0.9 MB (our renderer reads the whole file; Pretendard's Hangul then loads even with no Korean on screen).
  - Pictures: I can show (a) here, drawn by our renderer. I cannot build (b) on this machine (it needs font tools that are not installed), so I cannot show a difference between them.
  - The coordinator's lean is (a): the same look with nothing to rebuild at each release and no question on names. Mine is the same.
  - your turn: (a) or (b)
- 2026-12-23T06:11Z owner: Can we remove the latin characters from the thai/korean/jp variants, so that they only contain the characters we don't have in Inter? And yes, let's have Rouge System be that order of fallback. And let's of course add Pretendard JP.
- 2026-12-23T06:11Z agent, state: seen
- 2026-12-23T06:12Z agent, state: checking with a picture whether the other fonts' Latin is ever drawn beside Inter; then I answer
- 2026-12-23T06:17Z agent, iteration 3: Removing the Latin from the Thai, Korean and Japanese files: it can be done, but in our apps it would change nothing you see.
  - What I checked: a picture from our renderer, with Inter, Inter Thai and Pretendard registered in that order, of a Korean line and a Thai line full of digits and punctuation ("2026년 12월 23일 10:45 (3층, 회의실 B).").
  - The digits, the colon, the parentheses and the B in both lines are Inter's: each character is taken from the first font in the order that has it, and Inter has them.
  - The same lines drawn in Pretendard alone come out narrower, so the difference would show if the fallback's Latin were used. It isn't.
  - So the fallback files' Latin is never drawn while Inter comes first. It would only show in an app that asks for Pretendard by name.
  - What cutting it would change:
  - Size, a little. Pretendard: about 6% of its outlines are characters Inter has (Pretendard JP: about 3%), so 6.7 MB becomes about 6.3 MB. Inter Thai: about 43% of 154 KB.
  - The name. Pretendard's and Pretendard JP's license reserves their names, so a cut file can't be called Pretendard; it would be ours, e.g. "Rouge System Korean". Inter Thai's license reserves nothing.
  - Upkeep: we cut the files again at each of their releases.
  - My lean: keep the files as their projects release them. The saving is small, and an untouched file keeps its name and its project's updates.
  - One thing about Pretendard JP: it has 7,138 kanji in their Japanese forms. If it sat in the one order for everyone, Chinese text would draw its shared characters in Japanese forms, and the rest in Noto, in the same line. So it is the step used for Japanese only (chosen by language), with Chinese staying on Noto.
  - Not verified: other toolkits' apps (GTK, web pages) on the image; they pick per character the same way as far as I know, but I drew only with ours.
  - Your call: cut the Latin, or keep the files whole?
- 2026-12-23T11:04Z owner: - No, cut the files and rename them all.
  - How does the choice by language works? How do we know if the text is one or the other? We might need to cut the japanese variant if this results in weird behavior.
- 2026-12-23T11:04Z agent, state: seen
- 2026-12-23T11:05Z agent, state: reading how our renderer and the image pick a font by language, then I answer
- 2026-12-23T11:27Z agent: Noted: all the files are cut and renamed. On the language: it can't be known for sure, so our renderer reads it from the text, one paragraph at a time.
  - Thai letters and Korean Hangul each belong to one language. Inter Thai and Pretendard are always picked correctly.
  - Chinese characters are shared by Chinese and Japanese, which draw some of them differently. If the paragraph has any kana (を, す), it is taken as Japanese.
  - If it has only Chinese characters, the app's language decides when it is Chinese, Japanese or Korean. Otherwise it is taken as Simplified Chinese.
  - So yes, Pretendard JP would give weird results:
  - In an English app, 設定を開く is taken as Japanese and 設定 alone as Chinese. Names, places and file names are often like the second.
  - With Noto for both, some characters change shape between two such rows, but the size and style stay the same. With Pretendard JP, the two rows would be in different fonts, and its characters are 6% narrower.
  - If it were simply in the one order, Chinese would break too: in my picture of 请直接输入骨角海的设置, 请, 输 and 设 come from another font than the rest, because Pretendard JP lacks them.
  - My lean: leave Pretendard JP out, and keep Japanese on Noto. In my picture its Chinese characters look like Noto's drawn slightly smaller, so little is lost, and it is 13 MB.
  - The Korean Pretendard also contains kana. I would cut those as well, so that a Japanese sentence stays in one font.
  - Not checked: how other toolkits' apps guess the language. The image's font settings follow the language an app declares, and pick the matching Noto.
  - Your call: leave Pretendard JP out (my lean), or keep it for paragraphs with kana and for apps in Japanese?
- 2026-12-23T11:37Z owner: Ok. No Pretendard JP then. Go for Noto. Ship it.
- 2026-12-23T11:37Z agent, state: seen
- 2026-12-23T11:37Z agent: Recorded: no Pretendard JP, Japanese on Noto. Rouge System is Inter, Inter Thai, Pretendard for Korean, then Noto, with the Thai and Korean files cut and renamed. The kit coordinator takes it from here: the decision's record, the font files and the image.

## Done when

- [x] Written down with evidence: how a kit app picks fallback fonts on Linux today, and a picture from our image of a line in Japanese, Simplified and Traditional Chinese, Korean, Arabic, Hebrew, Thai, Devanagari and emoji drawn by a kit app, each in the intended font.
- [x] A fontconfig defaults file agreed with the base system's coordinator and installed by its element;
  - fc-match gives the intended family for sans-serif, serif, monospace, system-ui, emoji and each language above.
- [x] Open choices put to the owner if any (the Han variant when no language is known; the emoji set, which has its own task).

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
- 2026-12-23T06:08Z The coordinator read the owner's lines in the thread, 2026-12-23T06:07Z: "Ok. Let's do Inter, Inter Thai, Pretendard, and then Noto for everything else." and "Should we create a new Rouge System font that merges Inter + Inter Thai + Pretendard?"
  - Settled by the first: Inter for the interface, Inter Thai for Thai, Pretendard for Korean, Noto for every other script. The second is open: the agent answers it in the thread with facts read from the release files (licenses and reserved names, axes, metrics, sizes) and two ways, one family name of ours that resolves in order, or one merged file built by us.
  - The coordinator's lean: the family name, since it gives the same look with nothing to rebuild at each release; a merged file only if a picture shows what the name cannot do.
  - Owed by the coordinator once it is settled: the decision's record, and the tasks for the font elements in the image (the base system's side) and the files' notices.
- 2026-12-23T06:08Z The owner, 2026-12-23T06:07Z, in the thread: "Ok. Let's do Inter, Inter Thai, Pretendard, and then Noto for everything else."
  - Settled: the interface font is Inter; its fallbacks are Inter Thai (Grab) for Thai and Pretendard for Korean, then Noto for every other script.
  - Asked in the same message: "Should we create a new Rouge System font that merges Inter + Inter Thai + Pretendard?" Answered in the thread; the decision is the coordinator's to record.
- 2026-12-23T06:09Z On the owner's decision of 06:07Z: it leaves out IBM Plex Sans (Arabic, Hebrew, Devanagari), Vazirmatn, Pretendard JP and every other candidate proposed: those scripts stay on Noto.
  - Facts for the merge question, read from the release files (untracked in the worktree's build/t251/research):
  - Inter 4.1 (InterVariable.ttf, 0.88 MB): OFL, no reserved font name. 2048 units per em; axes opsz 14 to 32, wght 100 to 900; ascent 1984, descent 494, no gap (typo, win and hhea alike).
  - Inter Thai 1.000 (Grab; InterThaiLooped[wght].ttf 0.15 MB, Loopless 0.13 MB, italics beside): OFL, no reserved font name. 2048 units per em; wght 100 to 900 only; typo and hhea 1984 and 494 as Inter's, win 2250 and 968.
  - Pretendard 1.309 (PretendardVariable.ttf, 6.7 MB, 14,757 glyphs): OFL with Reserved Font Name Pretendard. 2048 units per em; wght 45 to 930 only; ascent 1950, descent 494.
  - Pretendard's Latin is not Inter 4.1's: its credits name Inter without a version, and its letters are about 5% narrower than Inter 4.1's (advance of a 1096 against 1150, n 1140 against 1210, H 1446 against 1522). Inter Thai's Latin differs from Inter 4.1 too. A merged file would keep Inter 4.1's Latin and take only Thai and Hangul from the others.
  - A merged file may not be named Pretendard (its reserved name); Rouge System is free of that.
  - Correction to my first answer in the thread: Thai's marks would not force taller lines in a merge, since Inter Thai's line metrics are Inter's own; I said otherwise from memory.
- 2026-12-23T06:12Z The owner, 2026-12-23T06:11Z, in the thread: "Can we remove the latin characters from the thai/korean/jp variants, so that they only contain the characters we don't have in Inter? And yes, let's have Rouge System be that order of fallback. And let's of course add Pretendard JP."
  - Settled: (a), one name, Rouge System, for the order Inter, Inter Thai, Pretendard, then Noto; and Pretendard JP added.
  - Open: removing the Latin from the Thai, Korean and Japanese files. Checking with a picture whether it would change anything drawn, before answering.
- 2026-12-23T06:17Z Checked, with our renderer, whether a fallback's Latin is ever drawn while Inter comes first: it is not.
  - Korean and Thai lines with digits and punctuation: those characters come from Inter; Pretendard alone draws them narrower.
  - Share of each file that is characters Inter has (outline bytes, glyf and gvar): Pretendard 5.6% of 6.1 MB; Pretendard JP 2.8% of 12.2 MB; Inter Thai 43% of 98 KB.
  - Pretendard JP 1.309: OFL, Reserved Font Name "Pretendard JP"; 13.1 MB; 7,138 Han, 11,172 Hangul, 184 kana; weight 45 to 930.
  - Asked the owner: cut the Latin or keep the files whole (my lean: whole).
- 2026-12-23T06:17Z Commit 9c2ff1dac on kit/t251-font-compare [skip ci]: the preview registers every font file in its untracked folder, and a hidden entry draws the fallback order (branch scaffolding).
- 2026-12-23T11:05Z The owner, 2026-12-23T11:04Z, in the thread: "No, cut the files and rename them all. How does the choice by language works? How do we know if the text is one or the other? We might need to cut the japanese variant if this results in weird behavior."
  - Settled: the Thai, Korean and Japanese files are cut to the characters Inter lacks, and every cut file takes a name of ours.
  - Open: Pretendard JP. The owner may drop it, depending on how the language of a text is known. Reading how our renderer and the image choose, before answering.
- 2026-12-23T11:27Z How the language of a text is known, read in the renderer's source at the branch's pin (cb0f6aa; main's newer pin not read), and posted to the owner.
  - By paragraph: kana means Japanese, Hangul Korean, Bopomofo Traditional Chinese. Han alone takes the app's language if it is Chinese, Japanese or Korean, else Simplified Chinese.
  - A font the app registers itself joins the Han fallback whatever the language: with Pretendard JP registered, a line of only kanji was drawn in it in an English app (picture). So a Japanese file could not simply be registered beside Inter.
  - Pretendard JP's kanji and kana are 0.938 em wide, Noto Sans JP's 1 em. It lacks 请, 输 and 设, so a Chinese sentence mixes two fonts when it comes first (picture).
  - The Korean Pretendard has 184 kana: characters Inter lacks, so the cut must name Hangul and not only "what Inter lacks".
  - Asked the owner: leave Pretendard JP out (my lean) or keep it for Japanese only.
  - Pending: the same lines drawn with only Inter registered, queued behind other builds on the Mac's shared lock.
- 2026-12-23T11:31Z The canvas fix for panning when zoomed (T674, from main) is on kit/t251-font-compare: 3a35ec7cd [skip ci]. Type check passes. No preview window was open; the next Open Preview has it.
- 2026-12-23T11:37Z The owner, 2026-12-23T11:37Z, in the thread: "Ok. No Pretendard JP then. Go for Noto. Ship it."
  - Settled: no Pretendard JP; Japanese is drawn in Noto.
  - The whole choice, with the owner's words of 06:07Z, 06:11Z and 11:04Z: one name, Rouge System, meaning Inter, then Inter Thai for Thai, then Pretendard for Korean, then Noto for everything else. The Thai and Korean files are cut to what Inter lacks and take names of ours.
  - It follows that the Korean file keeps no kana, so that a Japanese sentence stays in one font (said to the owner before this answer).
  - Not chosen yet: the names of the two cut files, and Inter Thai's looped or loopless letters (my pictures drew the looped file).
  - The design round is over. The decision's record, the font files and the image's elements are the coordinator's; nothing on this branch lands as it is.
- 2026-12-23T11:38Z Commit fd5c2a0c0 on kit/t251-font-compare [skip ci]: a hidden entry with the characters Chinese and Japanese share. The clean picture with only Inter registered was not drawn: it waited on the Mac's build lock, and the owner decided first.
- 2026-12-23T11:59Z The decision is recorded as D232, on main.
  - Now being built: the two cut and renamed files with the script that makes them, the order in our apps, and the same name for other toolkits' apps through the base system.
  - One small choice still to come to the owner, with a picture: Thai letters with loops or without.
- 2026-12-23T11:59Z started
- 2026-12-23T11:59Z The coordinator, 2026-12-23T11:59Z: the decision is recorded as D232, and the building starts on a new branch from main, kit/t251-rouge-system.
  - 1: a script that cuts the Thai and Korean files, and the results with their licenses and hashes (Thai is not committed until the owner has chosen its form).
  - 2: a picture of Inter Thai with loops and without, for the owner.
  - 3: the order in our apps, each file read only when its script appears, with memory and start time before and after.
  - 4: a proposed change to the image's font preferences, as a patch in the report.
- 2026-12-23T12:07Z Building, first findings on kit/t251-rouge-system.
  - The cutting script (kit/fonts/cut.py) is written; it waits for fonttools behind the short-job lock of the build machines.
  - Registering a Thai file beside Inter is not enough at main's renderer pin: our controls kept the Mac's own Thai font. The order in our apps has to be written first; the picture for the owner follows it.
  - On loops, public guidance: looped letters are the usual choice for running text, loopless for headings and advertising, and loopless body text is disputed (https://en.wikipedia.org/wiki/Thai_typography). The same page says Apple used a loopless face for the interface of iOS 7 in 2013 and went back after complaints. A reading study in Bangkok in 2024 found younger readers prefer loopless at small sizes, and every age finds looped more legible (https://atypi.org/?p=34632).
- 2026-12-23T12:16Z The order in our apps is written, on kit/t251-rouge-system (fc5c0c17a), not yet built.
  - Thai's and Hangul's files are named to the renderer as those scripts' own fallbacks, after Inter and before the system's fonts. A file is mapped when a text to draw first holds its script, before that text is laid out.
  - The font probe now takes our own files as candidates, so the face is asserted pixel for pixel; the first-frame check adds Korean.
  - One job is queued on the build machine (20261223-121554-9fb3, ninth in line): it builds, makes the cut files twice with fonttools 4.69.1 from the releases' recorded hashes, asserts the faces with the image's fonts, measures memory and start, and draws the picture of the two Thai forms.
- 2026-12-23T12:26Z The cut files are made, on a build machine, with fonttools 4.69.1. Two runs give the same bytes for each.
  - Korean: 11,225 characters, Hangul only; 5,641,644 bytes from 6,739,336. SHA-256 cd7dfb522b9fe9575dd6b44584f41759caca07d8dc13d3d4aa04a054d86614db. Committed with its license text on kit/t251-rouge-system.
  - Thai: 88 characters each. With loops 61,600 bytes (df99e2e2cb808e5f37fa27ac6176cbe42776b740b0b14e94e4c413c1ae43bb7d), without 41,668 (eeeda72ffbb5c2c2059b57277a9e75a0b32d8c85accc21d138463f7f27f168ae). Neither is committed.
  - Checked against the releases, character by character: outlines, widths, variations and line metrics are the same. No name record holds a name of the source's; the license text does.
  - Two jobs wait on the build machine: the faces, the memory and the picture of the two Thai forms; then the image's rules and which of our pictures change.
- 2026-12-23T12:38Z The Korean file and the per-script order are checked on the Linux build machine.
  - Faces, by pixels, with the image's own fonts present: Korean in Rouge System Korean, Thai in the Thai file given (both forms), at 400, 500 and 600.
  - Latin only, 15 starts each: 31 ms without the script files and 30 with; 156.7 and 156.4 MB. No script file is opened before its script is drawn.
  - 504 of our pictures are the same with and without. None of them has Thai or Korean text.
  - The picture of the two Thai forms failed (a fault of my job's script) and is to be made again. The build machine takes no new run for now: 14 GB free, 15 wanted, part of it my scratch. Asked the coordinator.
- 2026-12-23T13:25Z The picture of the two Thai forms is made, with the Linux renderer, and sent to the coordinator. It shows a sidebar, a menu, buttons and a paragraph at 13 pt, light and dark, at scale 1 and 2.
  - At scale 2 the loops are clear. At scale 1 they shrink to small dots, and the text without loops is crisper.
  - The image's rules, over its full set of fonts: system-ui gives Inter, then our Thai and Korean; the other families' answers are unchanged.
  - A fault found in them: system-ui in Japanese and Chinese gives the Korean Han forms, today and with the first patch. Corrected in the patch; its check is in the build machine's line.
- 2026-12-23T13:28Z asked: Thai letters in our font: with loops, or without? Press Open Preview to see both, in menus, buttons and a paragraph. Many Thai letters start with a small circle, the loop. It is the shape taught at school, and it helps tell similar letters apart. - With loops: the usual choice for running text. - Without: closer to Inter, and common in headings and advertising. For long text it is disputed. We recommend with loops, because everyone reads an interface. On an ordinary display, not Retina, the loops shrink to small dots and the text looks a little softer. This only changes what people who read Thai see. (1: With loops; 2: Without loops)
- 2026-12-23T13:29Z preview: page Thai letters: with loops or without
- 2026-12-23T14:16Z The image's rules are checked over its full set of fonts, with the correction.
  - system-ui and Rouge System give Inter, our Thai and Korean, then Noto. Japanese and Chinese get their own Han forms; Arabic, Hebrew and Devanagari get Noto Sans. The other families are unchanged.
  - Checked with fontconfig 2.17.0; the image has 2.18.4. The image's own font test was not run.
  - The patch is with the coordinator. It waits for the owner's choice of the Thai letters.
  - With Korean on screen, the renderer still opens the system's Han fonts (38.6 MB read) though ours are drawn. It did so before this change. Proposed as a task of its own.
- 2026-12-23T14:51Z On it again after the stop. Meanwhile: main merged into kit/t251-rouge-system, and both Thai files prepared, untracked, so that the landing is short once the owner has chosen.
- 2026-12-23T14:59Z The landing is prepared for either answer.
  - Main is merged into kit/t251-rouge-system (e88ddb84d, [skip ci]). One conflict, in the list of changes; both sides kept. The type check passes. The merged native code is not built yet.
  - Each form of the Thai letters is a patch, untracked, with the font, its license text, its hash in the README, the launcher's table, the font probe's expected face and the note for app authors. Both apply to that commit.
  - With loops: 61,600 bytes, df99e2e2cb808e5f37fa27ac6176cbe42776b740b0b14e94e4c413c1ae43bb7d. Without: 41,476 bytes, 2f846cfdd58a9f066a76889489886035fb82b650e892d767621aed83cd25ca2a; it is cut again, so that it too is named Rouge System Thai.
  - Each was cut twice with the same bytes, and checked against the release character by character.
  - No Thai file is committed or pushed.
- 2026-12-23T15:01Z One hosted run started on e88ddb84d, the branch with main merged in, on the coordinator's word: the arm64 jobs and macOS (run 51362938180). It is the first build of the merge. x86_64 comes with the final head, after the owner's answer.
- 2026-12-23T15:28Z The hosted run on e88ddb84d passed: arm64 and macOS (run 51362938180). It is the first build with main merged in.
  - Read in its logs, not only its total: Korean is drawn in Rouge System Korean, pixel for pixel, at 400, 500 and 600, with the image's own fonts; the other scripts are in their Noto faces as before; 12 starts with Korean, none with another font first.
  - No font check is unjudged. The four unjudged lines are about launches in a sandbox, and the one known line is T577.
  - Both landing patches also bring the description of the font test up to date, and apply to that commit.
  - Main has moved 53 commits since. Merging it gives one conflict again, in the list of changes; it is merged at the landing, so that the head that was tested stays.
  - Waiting for the owner's answer on the Thai letters.
- 2026-12-23T15:48Z T857 has a fix for the extra memory of the first Korean line, one commit on this branch's head (8497f89e3). It is not taken in yet: the Kit coordinator was asked, and I propose to take it at the landing, before the final run.
  - Both prepared Thai files' patches apply on top of it.
- 2026-12-23T15:53Z The Kit coordinator settled when T857's fix goes in: at the landing, in the push with the Thai file, before the last run with x86_64, with its check run for Thai too.
- 2026-12-24T00:15Z answered: option 2 (Without loops)
- 2026-12-24T00:16Z The owner chose the Thai letters: "Without loops" (option 2, 2026-12-24T00:15Z).
  - Now: the branch is merged with main, takes T857's fix and the Thai file without loops, and gets its last run with x86_64.
- 2026-12-24T00:26Z On the branch at 05868222d, pushed: main merged, T857's fix, the Thai file without loops (41,476 bytes, the hash logged before), and the check of what a script opens, for Thai too.
  - arm64 (gh-51471761993): the first Korean line opens our own file alone in 12 of 12 starts, and in none of 12 with T857's fix taken out. start-failures, inline-text and word-breaks pass.
  - Not judged there: the Thai check, because the runner has no Thai font, and image-fonts, because that job had not fetched the image's fonts. The next job judges both.
- 2026-12-24T00:35Z arm64 (gh-51472930973): Thai and Korean text is drawn in our own files, pixel for pixel, at 400, 500 and 600, with the image's fonts beside them; image-fonts passes 16 of 16.
  - The first Thai line opens our own file alone in 12 of 12 starts, and in none of 12 without T857's fix.
  - The check skipped Thai where the machine has no Thai font, so no full run would ever have judged it. The skip was not needed and is out (ddd47a8f2).
  - Open: with the image's fonts the check passes without the fix too, so it can't tell the two apart there. The x86_64 job (gh-51474422196) reads which files are open, to see why.
- 2026-12-24T00:46Z x86_64 (gh-51474422196): the first Korean and the first Thai line each open our own file alone in 12 of 12 starts, and in none of 12 without T857's fix. image-fonts 16 of 16, start-failures 29 of 29, inline-text and word-breaks pass.
  - The branch is ready to land at ddd47a8f2; it merges with main without a conflict. The image's part is a patch for the OS side, not built yet.
- 2026-12-24T00:53Z The open point is explained (gh-51476147612, and the renderer's source): it maps a font file only from the system's own folders and reads any other into memory. The check looks at mapped files, so it can't see the image's fonts where a job unpacks them, outside those folders.
  - On the runner's own fonts it sees them: without T857's fix the first Korean line opens 7 files of Han characters, the first Thai line 16 others, and with it none.
  - So that pass with the image's fonts said nothing about the fault, either way. Whether the fault showed on the image itself was not tried.
  - Nothing changes on the branch: ddd47a8f2, handed over.
- 2026-12-24T02:33Z blocked: Waiting for the coordinator: the branch (ddd47a8f2) is in the joint tree kit/joint-g0, whose full run and landing are theirs. The image's part then goes to the OS side.
- 2026-12-24T05:05Z Our Thai and Korean files are on main in dedf563d5; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). The image's part, with the fontconfig file, goes to the OS coordinator with this landing.
- 2026-12-24T07:30Z The image's part is on main with the desktop's pin (T1240): Thai and Korean are drawn with our own files, in the framework's apps and in others, and F1 compares the files a program drew with by their sha256.
- 2026-12-24T07:32Z Read in the full run that landed it (51506102329), on arm64 and x86_64: image-fonts 16 of 16, with Thai and Korean in our own files at 400, 500 and 600; the first line of each opens our own file alone in 12 of 12 starts; start-failures 29 of 29.
  - The font files and the check on main are the same as those handed over.
  - macOS: both jobs pass, but neither has a check of Thai or Korean text, so nobody has looked at our two files there.
  - Nothing is open on the building side. The three items of Done when are the coordinator's to judge: item 1 asks for a picture from our image, and what I have is drawn with the image's fonts in a job, not on the image itself.
- 2026-12-24T07:33Z checked: A fontconfig defaults file agreed with the base system's coordinator and installed by its element;
- 2026-12-24T07:33Z checked: Open choices put to the owner if any (the Han variant when no language is known; the emoji set, which has its own task).
- 2026-12-24T07:33Z blocked: One thing is left: a picture taken on the image itself, with a line in each script. The OS coordinator takes it with the next desktop pin.
- 2026-12-24T09:27Z Looked at on the test PC (image 1.20261224.4875), in Files: names in 15 scripts and emoji are all drawn, no empty box, Japanese and Chinese forms each in their own names.
  - One finding for the table's side: an Arabic or Hebrew name stands at the right end of its column, far from its icon. Kit and Apps have it.
- 2026-12-24T09:28Z checked: Written down with evidence: how a kit app picks fallback fonts on Linux today, and a picture from our image of a line in Japanese, Simplified and Traditional Chinese, Korean, Arabic, Hebrew, Thai, Devanagari and emoji drawn by a kit app, each in the intended font.
- 2026-12-24T09:28Z The picture from our image is taken: the OS side photographed the test PC (image 1.20261224.4875) with Files showing names in every script of the goal, and I looked at it.
  - Thai is drawn without loops, with its marks in place; Korean, Japanese, both kinds of Chinese, Arabic, Hebrew, Devanagari and emoji are all drawn, with no empty box. Item 1 is checked.
  - Which font draws each one is read from the check image-fonts, pixel by pixel, not from this picture.
  - Seen beside it, and not a matter of fonts: a name that begins in Arabic or Hebrew stands at the far end of the Name column, away from its icon. The OS side asked Kit for a task.
- 2026-12-24T09:29Z done

## Result

On main and in the image. Our apps draw Japanese, both kinds of Chinese, Korean, Arabic, Hebrew, Thai, Devanagari and emoji, each in the intended font, with no empty box.

- Thai is without loops and Korean is Pretendard's, both cut and renamed, as the owner chose.
- The OS side took the picture on the test PC, and I looked at it. The check image-fonts compares the letters pixel by pixel on both processor types.
- Two things go on in tasks of their own: a name in Arabic or Hebrew stands at the wrong end of its row, and a check of the two files on a Mac.
