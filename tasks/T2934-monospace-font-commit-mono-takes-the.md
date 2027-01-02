---
id: T2934
title: Monospace font: Commit Mono takes the place of Fira Code
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T03:17Z
parent: T2870
---

## Goal

The owner, 2026-12-31, after comparing six fonts (T2870):

"Let's do Commit Mono."

And on the fonts behind it, for the Cyrillic letters and the signs that it lacks:

"Ok. Go for Commit Mono > Noto > DejaVu."

So: Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono (D492).

## Done when

- [ ] Terminal, code and every other monospace text is drawn in Commit Mono, in the kit, on the image, on the website and in other toolkits' apps, with ligatures off and its own italic
- [ ] Cyrillic and the signs it lacks come from Noto Sans Mono, and what that lacks too, such as ❯, from DejaVu Sans Mono, in every app and on the image; columns stay straight, and each file is opened only when such a character is drawn
- [ ] Fira Code is in no place any more, its file and license text included
- [ ] The font files' sources, versions, checksums and licenses are in kit/fonts/README.md and in the notices
- [ ] Pictures of Terminal, a code view and inline code are looked at, light and dark, in regular, medium, semibold, bold and italic

## Log

- 2026-12-31T10:59Z started
- 2026-12-31T11:04Z blocked: Waits for the owner's choice of the font behind Commit Mono (T2870). JetBrains Mono was the coordinator's choice, not the owner's.
- 2026-12-31T11:04Z paused until the owner has picked the fallback. What is done so far is on kit/t2934-commit-mono, unfinished and not built; the fallback's files are left out of it.
- 2026-12-31T11:05Z reworded the goal; it was:
  - The owner, 2026-12-31, after comparing six fonts (T2870):
  - "Let's do Commit Mono."
  - It has no Cyrillic letters, and lacks a few signs, such as the ❯ of many prompts. Those come from JetBrains Mono, whose letters are exactly as wide.
- 2026-12-31T11:05Z reworded item 2 of 'Done when'; it was: Cyrillic and the signs it lacks, such as ❯, are drawn from JetBrains Mono at the same width, so that columns stay straight, and that file is opened only when such a character is drawn
- 2026-12-31T11:05Z reworded item 3 of 'Done when'; it was: Fira Code is in no place any more, its file and license text included
- 2026-12-31T11:46Z unblocked
- 2026-12-31T11:46Z reworded the goal; it was:
  - The owner, 2026-12-31, after comparing six fonts (T2870):
  - "Let's do Commit Mono."
  - It has no Cyrillic letters, and lacks a few signs, such as the ❯ of many prompts. Which font draws those is the owner's to choose, from the second comparison in T2870. This task waits for that.
- 2026-12-31T11:46Z reworded item 2 of 'Done when'; it was: Cyrillic and the signs it lacks, such as ❯, are drawn from the font that the owner chooses for them, columns stay straight, and that file is opened only when such a character is drawn
- 2026-12-31T11:46Z reworded item 3 of 'Done when'; it was: Fira Code is in no place any more, its file and license text included, unless the owner chooses it for the characters that Commit Mono lacks
- 2026-12-31T11:46Z The order is chosen, the work goes on. Also to look at on the image: which font draws the seven signs that none of the three has (⎿ ⏺ ⏵ ⏸ ✨ ⧉ ☰).
- 2026-12-31T11:47Z Going on: the owner chose Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono (D492). Merging kit/joint-86 first, then planning.
- 2026-12-31T11:50Z Pushed to kit/t2934-commit-mono: the fill font is dropped; monospace text names Commit Mono, Noto Sans Mono, DejaVu Sans Mono; the two fonts behind are the image's own, with copies for Mac development only and a check that Linux gets none; website and toolkit font names updated; a check of which font files an app holds is added to the image-fonts run. Full kit checks running.
- 2026-12-31T12:04Z Measured while the checks run:
  - Off-screen stills of Terminal, code view and inline code in regular to bold and italic, light and dark: all scripts draw and columns stay straight.
  - Image fonts with the new preference lines: monospace gives Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono.
  - A full Chromium on those rules: a page that asks only for monospace takes Commit Mono, but draws Cyrillic in a serif font, not in Noto. A page naming all three is right. Told the coordinator.
  - The kit run fails on an unused import in swipe.rs from the base branch, not from this work.
- 2026-12-31T12:09Z Web pages, measured: Firefox follows the order Commit Mono, Noto, DejaVu. A Chromium outside a sandbox draws Cyrillic in a serif font where a page asks only for monospace; no such browser is shipped.
  - Browsers from Flatpak use their own runtime's rules, so nothing changes for them.
- 2026-12-31T12:26Z First full run (3cc7bf5948): only debug check, one image-fonts check of mine and Files' start check failed.
  - The image-fonts check now watches which font files the app opens; it could not see them in the process mappings.
  - The debug check's unused import is fixed on the base branch, merged.
  - Files' start check fails in code this branch does not touch.
  - Pushed again, with the Fira Code removal as its own commit.
- 2026-12-31T12:28Z Handing over at 5c7e05f20f on kit/t2934-commit-mono: built and pushed; run 52964437409 not yet read; Files' start check is red from the base; the image's lines and the merge of the newer base are left.
- 2026-12-31T12:34Z Taking over from the earlier agent at 5c7e05f20f. Next: merge the newer base locally, redo the terminal picture, read run 52964437409 before pushing.
- 2026-12-31T12:35Z Merged kit/joint-86 (8928c0bb87) locally as 393bd87930, signed, not pushed: run 52964437409 is still going. Checked the image's lines against os/ on main: the F1 font test (os/tests/integrity_memory.py) also expects Noto Sans Mono first for monospace and must change with them.
- 2026-12-31T13:03Z Run 52964437409, behaviour-2: the font measurement failed, now understood.
  - The code font's list still ended in the renderer's ui-monospace, which loads every monospace family of the system (Liberation Mono too), as it did with Fira Code; and every named family is loaded at once, not when a character needs it.
  - Fixed what is ours: ui-monospace is out of the list, and the check asks for the three fonts and no other monospace one. 'Each file is opened only when such a character is drawn' is NOT met: that needs a change in the renderer.
  - Pushed 70790d525b with the newer base; whole kit run 52969438411 with x86_64 started.
- 2026-12-31T13:28Z Cost of naming the two fonts behind, measured on a hosted arm64 runner with the image's fonts (run gh-52972549008, 9 starts each, with and without the two families installed):
  - every program opens all 10 Noto Sans Mono and DejaVu Sans Mono files (4.8 MB on disk) at start, also one that draws no code text.
  - Memory (PSS): about 4.3 to 4.7 MB more per program (125.2 against 120.5 MB without code text, 124.8 against 120.5 with).
  - Start: no difference seen (first frame 69 to 70 ms, CPU 136 to 139 ms, both ways).
  - 'Opened only when such a character is drawn' stays open.
- 2026-12-31T13:50Z Whole run 52969438411 (70790d525b): arm64 green but one known fault of the base (sound-menu.swipe, behaviour-8); the image-fonts checks pass. x86_64 did not run, since arm64 was not all green.
  - First look at the memory: the font files are read into each program's own memory (heap), not mapped, so programs do not share them. Comparing with main now, on one runner.
- 2026-12-31T14:04Z Memory against main (08d9aadffa), both built on one hosted arm64 runner, image fonts, 9 starts each, medians (run gh-52977087297):
  - a program with no code text holds 121.6 MB (PSS) against 113.9 on main: 7.7 MB MORE; private 118.1 against 111.1.
  - a program with code text holds 122.2 against 124.1: 1.9 MB less, first frame 48 ms against 61.
  - The fonts are private copies in each program's heap, not shared (seen with two programs open).
  - So the branch is not to join as it is. Cheapest way seen: name the two fonts behind only once a program draws code text. Not built.
- 2026-12-31T14:06Z Before building the late loading of the two fonts behind: read in the renderer that it can be done in kit for memory and for the first code frame, but not without one re-shaping of text already drawn (inline code in a paragraph takes the window's monospace list, and changing that list drops every shaped text). Stopped to ask the coordinator. The newer base (1aa59aa987) is merged locally, not pushed.
- 2026-12-31T14:07Z The coordinator's choice: the fonts behind the code font load when a program first draws code text. Its text is then laid out again once, unseen, as Thai and Korean already do. No change to our fork of the renderer. It goes into build 86 if it is proven in time, otherwise into 87.
- 2026-12-31T14:21Z Built the accepted way (one re-shaping per program): the two fonts behind the code font are now read at the first code text or terminal (kit/crates/backend-rune/src/code_font.rs). Checked here off screen: in a code view, inline code and a terminal, the first frame is pixel for pixel that of a window that had all the fonts from the start, and earlier text is unchanged. Pushed c775b89727; whole kit run with x86_64 started. Next: frame times and memory against main on hosted runners.
- 2026-12-31T14:38Z Hosted measurement (gh-52981659205, 15 starts, medians), main 08d9aadffa -> this work, PSS MB: no code text 113.4 -> 113.0; with code text 124.7 -> 121.8; long page of 400 paragraphs 128.1 -> 127.7 and 141.5 -> 138.1. Press to presented frame for the first code text, ms: small window 42.7 -> 34.8, long page 64.9 -> 61.4 (a later code press: 43.9 -> 45.1). The image fonts checks image-fonts.mono.* pass, runs of Cyrillic and the prompt sign included. New whole kit run with x86_64 started at 5fec490f19.
- 2026-12-31T15:17Z Whole kit run 52983293463 at 5fec490f19: every arm64 job passed except behaviour-9, whose one failure is files.new-window, a known fault of the base (repaired in kit/joint-86 4ce690067f, not yet on origin). So the x86_64 behaviour and picture jobs did not run. image-fonts.mono.* all pass; the two new unit tests pass in the build job. Branch is ready for review; not merged.
- 2026-12-31T15:25Z Read and joined into build 87 (95c3c375a9), not 86: its x86_64 behaviour and picture jobs had not run, and 87's whole run covers them.
  - The memory limit is met: 0.4 MB less than main without code text, about 3 MB less with it. The first code text is drawn right in its first frame.
  - Not met: 'each file is opened only when such a character is drawn'. The two fonts behind are opened with the first code text or terminal.
  - Left: the image's own lines (sent to the OS coordinator), specs/39-website.md, and seen on an image.
- 2026-12-31T17:05Z No agent is at work on it: the piece is finished and in build 87. Its whole kit run 52995873507 is green on arm64 and in its x86_64 half; the task is looked at again when the build lands on main.
- 2026-12-31T18:45Z No agent is at work on it: the piece is finished and in build 87 (538424b461), whose last whole runs on both processors are going (kit 53018120466, desktop 53018124087). Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: the image's own lines (OS has the commit), then pictures from an image. The website's page of the specs now names the font.
- 2026-12-31T20:01Z In image 38's branch, with desktop 87: Commit Mono takes the place of Fira Code in every file of the system that named it, and "monospace" means Commit Mono, then Noto Sans Mono, then DejaVu Sans Mono.
  - Tried with fontconfig on Linux with the real files: a Cyrillic letter comes from Noto Sans Mono and the prompt sign from DejaVu Sans Mono. An image without Commit Mono falls back to Noto Sans Mono.
  - Open: seen on an image, and the line heights of Arabic, Devanagari, Bengali and Tamil beside before.
- 2027-01-01T03:16Z Branding checked the website change in 8c1d063d72. The web workflow passed every step in run 53029019529. The website guide still names the previous font package. Updating that line and checking the bundled source.
- 2027-01-01T03:17Z The website README now points to Kit’s Commit Mono source and license. Verified the stylesheet’s two font declarations use the same 280,548-byte file and its checksum matches the Kit record.
  - The site and preview shell list the same fallback order. No reference to the old font remains under web. I did not inspect a rendered page.
