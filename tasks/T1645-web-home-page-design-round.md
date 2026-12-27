---
id: T1645
title: Web: home page design round
status: in-progress
owner: web home agent
area: branding
created: 2026-12-26
updated: 2026-12-27T04:52Z
waiting: the owner
preview: web branding/t1645-home: /
---

## Goal

Design and iterate on the public home page with the owner through live preview rounds before hardening.

Cover the product vision from specs/00-vision.md, core pillars, honest pre-release status and a link into the public RFD archive.

## Thread

- 2026-12-27T04:52Z agent, iteration 1: Flagship Home page (/) is ready for visual and copy review on branch branding/t1645-home (ba2a9cab2, web.yml green).
  - Built around your T1657 storytelling and non-technical value-prop rules (zero direct macOS mentions, zero systems jargon on /, witty short taglines, real human moments across every section):
  - Hero: 'Right where you left off.' with warm golden Ventura-era studio wash, live desktop menu bar, real Retina Files and Preview windows, and an interactive dock window switcher.
  - Get the highlights.: interactive 4-slide Apple-style showcase ('Monday, mid-sentence.', 'Five promises in plain sight.', 'Help with an undo button.', 'An update on your terms.').
  - The last word is yours.: interactive 4-scenario interruption demo (frozen film, mic permission, drive won't eject, sign-in apps).
  - On second thought.: interactive assistant stop + 15-minute snapshot photo restore demo.
  - A place for everything.: three-folder home (user/, apps/, config/), encrypted USB/cloud backup drive, and A/B understudy update rollback.
  - And so much more.: borderless 3x2 colorful squircle grid with storytelling lead-ins ('Sleep on it.', 'Fine print, in focus.', 'In your words.', 'One introduction will do.', 'A laptop you can lend.', 'Read the reasoning.').
  - Verified desktop (1440x900), tablet (768x1024), and mobile (390x844) in both light and dark modes with zero horizontal overflow, all interactive states, and all 5 web/ checks. Open Preview to try it live and tell us what you want to tune!

## Done when

- [ ] Owner approves the home page direction in a preview design round
- [x] Responsive desktop and mobile layouts checked in light and dark modes
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T12:51Z owner visual direction (2026-12-26): take inspiration from Apple WWDC OS preview/beta feature pages (hero, highlight bento cards, scannable feature sections) in Rouge design tokens; pair with an olo-desktop.com-caliber user guide in a separate task
- 2026-12-26T12:52Z owner clarification (2026-12-26): target Apple's WWDC OS preview web design from 3-4 years ago (~2022-2023, Ventura/Sonoma era) rather than the latest crop — crisp neutral bento cards, strong editorial typography, no Liquid Glass gimmicks
- 2026-12-27T04:29Z started
- 2026-12-27T04:29Z Unblocked by T1657 answer (2026-12-27). Creating worktree build/worktrees/branding-t1645-home on branch branding/t1645-home and delegating the flagship Apple WWDC 2022-2023 storytelling Home page (/) redesign to Codex (gpt-6.3-astra xhigh) with visual reference screenshots and mandatory Electron light/dark pixel verification.
- 2026-12-27T04:32Z Reviewed the visual references and website rules. Files and Preview share Alpine ridge.png, so the design will follow that photo from a desktop preview to a draft and a one-file restore. Installed the locked web dependencies.
- 2026-12-27T04:37Z Built the desktop focus switcher and four highlight scenes. Both real windows use the localized 2× assets. Highlights use native horizontal scrolling with snap points, keyboard navigation and buttons.
- 2026-12-27T04:42Z All five checks passed and all four routes returned HTTP 200. Offscreen checks exercised the window switcher, carousel, four interruptions, stop and restore in both themes. No page overflow at 390, 768 or 1440 px. Visual review caught carousel contrast and mobile spacing to polish.
- 2026-12-27T04:49Z Polished carousel contrast and tightened the small-screen hero to fit the dock. Rechecked all five web commands and four HTTP routes. Reviewed light and dark captures at 1440×900, 390×844 and 768×1024 with no page overflow. Keyboard, theme, window, interruption and restore checks passed.
  - Electron reported its content security policy warning on both the home and existing guide previews, with no other renderer warnings or errors.
- 2026-12-27T04:49Z checked: Responsive desktop and mobile layouts checked in light and dark modes
- 2026-12-27T04:49Z Signed commit ba2a9cab2 on branding/t1645-home contains all seven sections, local artwork and localized copy. The worktree is clean. The guide link reaches the existing planned chapters page in this checkout. Left the push, design thread and landing to the branding coordinator.
- 2026-12-27T04:52Z preview: web branding/t1645-home: /
