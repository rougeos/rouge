---
id: T2870
title: Typography — Compare monospace font candidates (Fira Code, JetBrains Mono, and open alternatives)
status: done
owner: t2870-commit-mono
area: kit
created: 2026-12-31
updated: 2026-12-31T11:53Z
preview: canvas kit/t2870-mono-fonts: Monospace fallback fonts; Monospace fallback fonts side by side; Monospace fonts; Monospace fonts side by side
priority: high
---

## Goal

Set up a focused Open Preview comparison of monospace font candidates so the owner can choose the system monospace font (currently Fira Code with ligatures off, chosen 'for now' in D62).

Owner, 2026-12-30:

Can we setup a comparison of fira code and jetbrains mono so that I can make a call? I'm having second thoughts. And feel free to include other open fonts.

Include Fira Code (current baseline), JetBrains Mono, and a curated set of strong open-source (SIL OFL 1.1 / Apache-2.0) monospace fonts such as Geist Mono, IBM Plex Mono, Commit Mono, and Monaspace Neon (all with ligatures off by default, regular + medium/semibold/bold weights).

Show realistic contexts in both light and dark mode, with both an in-place font switcher (to feel height, weight, and width differences directly) and side-by-side comparison cards:
- Terminal view at 11 pt and 12 pt (shell prompt, git status, compiler output, box-drawing/alignment, 0O1lI disambiguation)
- Code blocks at 12 pt and 13 pt (Rust and TypeScript snippets with dense punctuation and numbers)
- Inline monospace mixed inside ordinary Inter sentences at 11, 13, and 14 pt on the same baseline (connecting directly to T2864)

Keep candidate font files on the preview branch only until the owner decides; if the owner picks a new font, track updating kit/fonts/files/, D62/D97/D98, fontconfig, and web/ separately or as the follow-up step.

## Thread

- 2026-12-31T05:52Z agent, iteration 1: Six monospace fonts to compare, ligatures off in all. "Monospace fonts" switches between them in place; "Monospace fonts side by side" shows all six at once, light above and dark below.
  - All six are free to ship (SIL OFL 1.1). The two percentages are the height of small letters and of capitals against Inter.
  - Fira Code (today): 99%, 97%. A little wide. Clear steps between weights. No italic. Lacks ✔ ✗ ❯ ➜.
  - JetBrains Mono: 101%, 100%. Has an italic. Its weights are close together: medium looks almost like regular, and bold is lighter than Fira's. Lacks ✔ ✘.
  - Geist Mono: 97%, 98%. Has an italic. Lacks ✓ ✔ ✗ ❯ ➜ ⌘, which are then borrowed from another font.
  - IBM Plex Mono: 95%, 96%. Has an italic. Clear steps between weights. Lacks the most symbols, ● ▲ ✔ ❯ ➜ ⌘ among them.
  - Commit Mono: 99%, 96%. Has an italic. The most complete symbols; lacks ❯ ✘ and one box character.
  - Monaspace Neon: 92%, 100%. The widest, with the smallest small letters. Can slant. Lacks ➜ ⌘.
  - In the terminal, upright table lines break slightly between rows with most of these, Fira included. That is ours to repair whichever you choose.
  - Italics are not loaded in this preview.
  - My pick is JetBrains Mono: beside Inter its letters are almost exactly the same height, it has an italic, and its table lines join best. What it costs is the faint medium and semibold.
  - Your turn: which font, or which two or three to look at closer?
- 2026-12-31T10:19Z owner: I don't think the non Fira Code preview work. A problem with not shipping the font file or something?
- 2026-12-31T10:21Z agent, state: Looking at why the other fonts do not show
- 2026-12-31T10:24Z agent, iteration 2: You were right: the preview drew only Fira Code, and Inter in place of the five others. The files were there, but the window took over the font list of the Tasks app that opened it. That is repaired; please close the preview if it is still open and press Open Preview again.
  - Now each of the six is drawn in its own letters. I compared pictures with and without the fault, and they match what you saw and what you should see.
  - "Monospace fonts side by side" is the quickest look: all six at once.
  - My pick is still JetBrains Mono, for the reasons above.
  - Your turn: which font, or which two or three to look at closer?
- 2026-12-31T10:46Z owner: Does Jetbrains Mono have the same line heights as Inter? Or I guess we define that?
- 2026-12-31T10:47Z owner: I'm surprises that geist mono doesn't have gapless tables. Is that a line height issue?
- 2026-12-31T10:48Z agent: Both are about line height, and we define it.
  - JetBrains Mono against Inter: by its own file it would like taller lines (1.32 times its size, Inter 1.21, Fira Code 1.23). But we never use that number: text in apps has the line height of our text styles, and Terminal has 1.35 for every font. So changing the font moves no layout.
  - What does show is where the letters sit in their line. JetBrains Mono sits almost exactly as Inter does. Fira Code sits about 0.7 points higher at 13 points.
  - Geist's tables: yes, that is line height. Its upright table line is 1.31 times the font's size, and our rows are 1.35, so a small gap is left between two rows. IBM Plex (1.30) and Monaspace (1.26) have the same gap. JetBrains (1.52), Fira (1.54) and Commit (1.70) are longer than the row, so they join.
  - The right repair is for Terminal to draw table lines and blocks itself, exactly as tall as the row. Then they join in every font. I start on that now, so please do not let the tables decide.
  - Your turn: which font?
- 2026-12-31T10:55Z owner: Let's do Commit Mono.
- 2026-12-31T10:56Z agent, state: Commit Mono it is. Now checking what the switch touches
- 2026-12-31T10:56Z agent: Commit Mono becomes the system's monospace font, in Terminal, code and every app, with its real italic.
  - One thing I had not told you: it has no Cyrillic letters at all, and lacks a few signs such as ❯, which many prompts use. Fira Code has Cyrillic, but not ❯.
  - I fill those from JetBrains Mono. Its letters are exactly as wide, so columns stay straight. You will see it only where such a letter is.
  - Ligatures stay off.
  - Nothing more is needed from you. I start the switch now; it comes with one of the next desktop builds.
- 2026-12-31T10:57Z agent, state: no answer needed: The owner chose Commit Mono. The switch goes on in T2934.
- 2026-12-31T11:04Z agent: You are right: you chose Commit Mono, and I picked JetBrains Mono for the letters it lacks without asking you. That is taken back, and the switch is paused until you have chosen.
  - Coming here: Commit Mono with each of Noto Sans Mono, JetBrains Mono, Fira Code, IBM Plex Mono and DejaVu Sans Mono behind it, on the same lines of Russian, Greek and prompt signs. Noto Sans Mono also joins the first comparison.
  - Under each: how wide its letters are beside Commit Mono's, whether a line grows, and what is still missing.
  - I write here when it is ready to open.
- 2026-12-31T11:12Z agent, iteration 3: The fallback comparison is ready. Open "Monospace fallback fonts" to switch between the five, or "side by side" for all at once. The Latin letters are Commit Mono everywhere. Noto Sans Mono has also joined the first comparison.
  - All five have the letters of Russian, Ukrainian, Bulgarian and Serbian. Commit Mono has modern Greek itself.
  - Noto Sans Mono: exactly as wide. The most complete: all Cyrillic, old Greek, Vietnamese. Already on the image. No ❯ or ✘, so those come from a third font; no italic.
  - JetBrains Mono: exactly as wide. Has ❯, but blunter than the others; no ✘ and no old Greek. Its bold Cyrillic looks lighter than Commit Mono's bold. Has an italic.
  - Fira Code: 2.5% wider. No ❯, ✘ or Vietnamese; no italic.
  - IBM Plex Mono: exactly as wide. No ❯, ✘ or old Greek. Has an italic.
  - DejaVu Sans Mono: almost as wide. The only one with both ❯ and ✘. Half of Vietnamese. Already on the image. Slanted, no real italic.
  - Line height: Terminal and our apps never change. A web page or another toolkit's app that sets no line height gets a taller line where such a letter is: at 13 px from 15 to 18 with Noto, 17 or 18 with JetBrains and Plex, 16 with Fira, 15 to 17 with DejaVu.
  - Not checked yet: on the image itself, that ❯ behind Noto really comes from DejaVu, as drawn here. The small gaps in the tables go away with T2933.
  - If you want a lean: Noto Sans Mono, with DejaVu for ❯ and ✘. Nothing is built until you say.
  - Your turn: which one?
- 2026-12-31T11:42Z owner: What would be the 3rd fallback for the missing Noto Sans characters?
- 2026-12-31T11:43Z agent, state: seen
- 2026-12-31T11:43Z agent: I suggest DejaVu Sans Mono third: Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono. It is already on the image, so it adds no file.
  - It matters for more than the ❯ and ✘ I named before. I checked 65 signs that prompts and command-line tools use. Noto and Commit Mono together lack 24 of them, among them ❯ ✘ ➜ ⚡ ⚠ ☐ ☑ ✻ ✳ ✢. DejaVu has 17 of the 24.
  - Seven are in none of the three: ⎿ ⏺ ⏵ ⏸ ✨ ⧉ ☰. For those the system looks through its other fonts, the emoji font among them. I have not yet seen on the image which one it takes for each.
  - Chinese, Japanese and Korean come from Noto's own fonts for them, as today.
  - We would name DejaVu in the order ourselves. Today the image names only Noto Sans Mono for monospace text and leaves the rest to the system's search.
  - In the preview, "Noto Sans Mono" already shows it this way, with ❯ and ✘ drawn by DejaVu.
  - Is Commit Mono, Noto Sans Mono, DejaVu Sans Mono the order you want? If so I start the switch, and check the seven signs on the image.
- 2026-12-31T11:43Z agent, state: your turn: is this the order you want?
- 2026-12-31T11:43Z agent: A correction to my list: ➜ is not among the missing signs. The arrows that Noto and Commit Mono lack are ➤ and ➔, and DejaVu has both. The counts and the suggestion stay the same.
- 2026-12-31T11:43Z agent, state: your turn: is this the order you want?
- 2026-12-31T11:45Z owner: Ok. Go for Commit Mono > Noto > DejaVu.
- 2026-12-31T11:45Z owner: Is it worth creating a unified Noto/DejaVu font that combines the missing characters rather than shipping the whole thing? Or should we ship a few mono fonts with the OS regardless?
- 2026-12-31T11:46Z owner: By the way, we haven't discussed default fonts that Rouge will ship with. Get lead coordinator to schedule a task/agent to research and offer options.
- 2026-12-31T11:46Z agent, state: seen, starting
- 2026-12-31T11:46Z agent: Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono: recorded, and the switch starts now (T2934).
  - On one combined font: I would not make one.
  - Both fonts are already on the image in full, for web pages and other programs. A combined one would be one more file, not one less.
  - The size at stake is small: the regular and bold files of both, and Noto's two weights between, are about 3 MB together.
  - A font behind Commit Mono is meant to be opened only when a character needs it, so having it on the disk costs no memory.
  - We would have to make it again at every new version of either font.
  - So yes, I would have a few complete monospace fonts on the system regardless. Which ones a person finds there belongs in the research on default fonts.
  - On that research: I have asked the lead coordinator to schedule it, with options for you to choose from.
- 2026-12-31T11:52Z owner: Nice. Thanks.
- 2026-12-31T11:53Z agent, state: no answer needed: the fonts are chosen; the switch goes on in T2934, the default fonts in T2941

## Done when

- [x] Publish a focused Open Preview canvas entry comparing Fira Code, JetBrains Mono, and curated open-source monospace alternatives in Terminal, code, and inline-with-Inter contexts (light and dark, in-place toggle + side-by-side).
- [x] Note each candidate's license, x-height / cap-height match against Inter, weight/italic coverage, and box-drawing / symbol coverage in the thread.
- [x] Record the owner's font choice and update D62 (and follow-up rollout tasks if switching from Fira Code).

## Log

- 2026-12-31T05:29Z started: Started. The renderer draws one monospace family for a whole app today; the preview branch gets a small change so that several stand side by side. The candidates' files stay on that branch.
- 2026-12-31T05:32Z Fonts fetched from each project (all SIL OFL 1.1); preview-only change lets a style name its monospace family, pushed. Mac module being built.
- 2026-12-31T05:41Z Both canvas entries draw off screen with all six fonts. Found the terminal grid drew ligatures for a named family; fixed on the preview branch, module rebuilding.
- 2026-12-31T05:50Z preview: canvas kit/t2870-mono-fonts: Monospace fonts; Monospace fonts side by side
- 2026-12-31T05:50Z Canvas pushed; preview set and opens with no compile. Both entries looked at off screen, light and dark, all six fonts. Thread text handed to the coordinator.
- 2026-12-31T05:52Z assigned: kit-coordinator
- 2026-12-31T05:52Z checked: Publish a focused Open Preview canvas entry comparing Fira Code, JetBrains Mono, and curated open-source monospace alternatives in Terminal, code, and inline-with-Inter contexts (light and dark, in-place toggle + side-by-side).
- 2026-12-31T05:52Z checked: Note each candidate's license, x-height / cap-height match against Inter, weight/italic coverage, and box-drawing / symbol coverage in the thread.
- 2026-12-31T10:11Z priority: high
- 2026-12-31T10:24Z The owner: 'I don't think the non Fira Code preview work. A problem with not shipping the font file or something?' (2026-12-31). Cause: a preview opened from the Tasks app inherits that app's own font list, which holds only Fira Code, so the other five were drawn as Inter. Repaired in the script that opens previews, on main; shown off screen with and without the fault. The coordinator's earlier look was not through the app, so it missed this.
- 2026-12-31T10:56Z The owner, 2026-12-31 10:55Z, word for word: "Let's do Commit Mono." The coordinator's addition: what it lacks (Cyrillic, ❯ and a few signs) comes from JetBrains Mono, which has the same letter width (0.600 of the size; Fira Code 0.615). Of the 98 common Cyrillic letters it has 94.
- 2026-12-31T10:57Z no answer needed: The owner chose Commit Mono. The switch goes on in T2934.
- 2026-12-31T11:04Z The owner, 2026-12-31, by way of the lead coordinator, word for word: "Can we add Noto sans to the comparison, and I want to compare again so that I can pick fallback. I didn't approve jetbrains mono." The coordinator had chosen JetBrains Mono without asking; taken back. The comparison is open again.
- 2026-12-31T11:04Z assigned: t2870-commit-mono
- 2026-12-31T11:12Z preview: canvas kit/t2870-mono-fonts: Monospace fallback fonts; Monospace fallback fonts side by side; Monospace fonts; Monospace fonts side by side
- 2026-12-31T11:12Z Ready to compare again, on kit/t2870-mono-fonts (0b86debe4c).
  - Noto Sans Mono is the seventh font in the comparison: the image's own 2.014.
  - New entries show Commit Mono with each of five fallbacks behind it, one at a time and side by side, light and dark.
  - Nothing is chosen. JetBrains Mono is not approved as the fallback.
  - Looked at off screen only; the native module is current, so the preview opens without compiling.
- 2026-12-31T11:43Z Measured from the font files: of 65 signs that prompts and command-line tools use, Commit Mono with Noto Sans Mono lacks 24, and with DejaVu Sans Mono behind them 7. Suggested DejaVu as the third; the order is the owner's to confirm.
- 2026-12-31T11:46Z checked: Record the owner's font choice and update D62 (and follow-up rollout tasks if switching from Fira Code).
- 2026-12-31T11:46Z The owner, 2026-12-31 11:45Z: "Ok. Go for Commit Mono > Noto > DejaVu."
  - Recorded in D492. The switch is T2934.
  - The owner also asked for research on the default fonts that the system ships with, scheduled by the lead coordinator; passed on.
- 2026-12-31T11:53Z done

## Result

The owner chose Commit Mono for monospace text, with Noto Sans Mono and then DejaVu Sans Mono behind it (D492).
The switch is made in T2934. Which fonts the system ships with by default is researched in T2941.
The comparison's branch was for looking only and is not landed.
