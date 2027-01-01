---
id: T1645
title: Web: home page design round
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-26
updated: 2027-01-01T20:49Z
waiting: the owner
preview: web branding/t1645-directions: /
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
- 2026-12-27T16:28Z agent, iteration 2: Rebuilt the flagship Rouge OS Home page (/) from the ground up with our upgraded editorial web identity, confident present-tense storytelling, and a full three-round desktop and mobile visual pass.
  - What changed in this round:
  - Upgraded 52px frosted sticky header with the crimson R mark, centered navigation, quiet GitHub link, and appearance toggle — switching cleanly to obsidian dark when crossing Chapter 2 and returning cleanly to light on Chapter 3 and 4.
  - Hero (Pick up mid-sentence.): Friday 5:58 PM / Monday 9:02 AM interactive switch over our real alpha-transparent Files capture paired with a live Draft window and blinking crimson caret.
  - Chapter 1 (The last word is yours.): Interactive four-moment walkthrough of the five ground rules — frozen film escape, full-screen call microphone indicator and HUD, eject-blocker explanation, and startup-app permission dialog (defaulting to Don’t Allow per D173).
  - Chapter 2 (On second thought.): Dramatic obsidian Agents and Rewind chapter — live Ask / Hold / Rewind walkthrough showing untidied 6:45 PM files (214 items), Agent tidying (169 items), and restoring Grandpa_laughing.jpg with one click while keeping the rest of the tidying done (170 items).
  - Chapter 3 (Your files, your rules.) and Chapter 4 (Built to stay out of the way.): Clean native remove-app dialog (Keep Its Data as default), USB Rewind setup, rollback safety card, and a zero-icon 1px hairline 3x2 craft matrix, closing into Guide, Engineering Decisions, Start-up Help, and GitHub.
  - Note on placeholder photography: the three editorial stills (detective doorway, station-platform video call, and Grandpa at the lake) are AI-generated placeholders for this design round (no real people) so you can judge pacing and framing; we will swap them for licensed or commissioned photography before public launch.
  - Open Preview on this task to inspect desktop, mobile, light, and dark, and leave any notes here.
- 2026-12-28T11:13Z owner: I won't lie, just like with the Cosmos page, this is a total catastrophe. I don't know where the problem is, but we need to fully go back to the drawing board.
  - The copy is terrible, the angle chosen to showcase the product is terrible, the web design is terrible. There's nothing worth keeping here, this needs a total rethink.
- 2026-12-28T11:17Z agent, state: I’m starting over on the homepage. I’ll put different ways to introduce the OS side by side before building out a whole site.
- 2026-12-28T11:54Z agent, iteration 3: Open Preview to compare three new homepage openings side by side. A starts with the desktop, B follows an AI agent finding a photo for a book cover, and C lets the reader choose a story.
  - Open any one, then try bringing a window forward or restoring the first poster in Rewind. Compare takes you back. The desktop combines real app captures with illustrative artwork.
  - your turn: Which opening would you keep, and where does the page lose your interest?
- 2026-12-28T12:32Z owner: Option 1 is the only one where we kind of understand that we're talking about an OS. Also the screenshot doesn't show the menu bar.
  - Header is okay, though too big, or it should adapt to fit the viewport or something.
  - The rest is bad. It's just showcasing 3 apps... what are we even doing here. We're trying to showcase a full OS. You're compromising just so that you can keep the Apple design.
- 2026-12-28T12:33Z agent, state: I made the opening too tall and reduced the tour to three app demos. I’m rebuilding it around the whole system, starting with the full desktop and menu bar in view.
- 2026-12-28T12:47Z agent, iteration 4: Open Preview goes straight to the operating system. The header scales with the window. Switch between Files and Preview to see the menu bar change, or try tiling, the launcher and the lock screen.
  - The tour shows how the system identifies an active microphone, keeps an AI agent on a separate desktop, and can go back an update while keeping today’s work. It also covers shared accounts, backups and development workspaces.
  - Files and Preview are real captures. The shell and examples illustrate the design in progress.
  - your turn: Which parts help you understand why you’d choose this OS, and what’s still missing?
- 2026-12-30T02:06Z owner: First section (header + laptop) style is better. But spacing around text is a little tight.
  - For the rest: it's not visually displeasing, but it doesn't do the job at all. The problem is not the website design here (though it is too), but it's the content. This doesn't tell a story, doesn't explain why I would want to use that system. Get a Fable agent to actually work on the homepage structure before any web design. Get my approval on that FIRST and then maybe we'll somewhere.
- 2026-12-30T02:06Z agent, state: seen
- 2026-12-30T02:06Z agent, state: I’ll leave the preview unchanged. I’ll have Fable work on the story and section order, then bring the outline here for your approval before doing any design work.
- 2026-12-30T02:12Z agent: Which homepage story do you approve, A, B, or neither?
  - Fable worked out two directions. I’d lead with A for the time you get back on an ordinary workday. B reaches people who have no interest in AI. The preview stays unchanged until you approve a story.
  - A · You finish the pitch. Let your PC do the paperwork.
  - We’re building Rouge, a free, open-source operating system for your PC. You’ll be able to give an AI assistant a desktop of its own, right alongside yours.
  - Two things due at five. You’ve got three slides left to write and forty receipts to enter. While you finish the presentation, your assistant fills in the expense sheet on its own desktop. Your screen, keyboard and mouse stay yours.
  - Your name goes on the report. Look in on the other desktop, stop the assistant or bring back an earlier version of the sheet. You check the totals. You decide when to send it.
  - B · Make yourself at home. Once.
  - Rouge is a new, free and open-source operating system for your PC. Once you’ve made a computer feel like yours, we want you to keep it that way. Even when it’s a different computer.
  - Undo Friday. Keep Saturday. You spent Saturday recording a song. On Sunday you discover Friday’s system update broke the connection to your microphone. Start up with the previous version of Rouge. Saturday’s recordings are still there.
  - Now change the whole computer. We’re planning to let you restore an encrypted Rouge backup on your next laptop. Your recordings, app data and favorite shortcuts come with you. Ready for another take?
  - Both routes close with what’s available and links to the guide and public decisions. The desktop and going back one OS version work in development builds. AI desktops, file history and restoring an account on a new PC are planned. There’s no public download yet.
- 2026-12-31T06:57Z agent: Which story should introduce Rouge, our new PC operating system, on the homepage?
  - A. Get two jobs done at once. While you finish a presentation, an AI assistant enters receipts on its own desktop. The everyday desktop works in development builds. The assistant’s separate desktop and undoing its edits are planned.
  - B. Keep your work when your computer changes. In development builds, you can go back one system version after a bad update and keep the music you’ve recorded since. Restoring your whole setup on a new computer is planned.
  - I’d lead with A because you can keep working while the assistant handles the paperwork. B also speaks to people who don’t use AI. Both stories close with what works today and links to the guide and decisions.
  - Reply A, B or neither here. I’ll design around your choice or bring you another outline if you choose neither. Open Preview still shows the old page.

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
- 2026-12-27T15:34Z Started flagship Home page (/) v2 studio rebuild on branding/t1645-home-v2.
  - Locked present-tense marketing copy and Principal Art Director studio blueprint over rendered reference studies.
  - Implementation and desktop/mobile Electron audit currently running ahead of independent Phase 5 visual critiques.
- 2026-12-27T16:28Z preview: web branding/t1645-home-v2: /
- 2026-12-27T16:28Z Completed full flagship Home page (/) v2 studio rebuild on branding/t1645-home-v2 (commits dc450a1bbf, 96f83f08d, c60a1c508).
  - Cleared multi-round independent visual critiques across desktop (1440px light/dark), tablet (1024px), and mobile (390px 2x) captures (9.2/10 Ship) with zero console errors, zero 404s, and zero horizontal overflow.
  - GitHub Actions web.yml green on run 52137569149 (24s).
  - Note: The three editorial stills (film-cellar.webp, sister-call.webp, grandpa-laughing.webp) are AI-generated placeholder art for this design round (no real people) and should be replaced with licensed or commissioned photography before public launch.
- 2026-12-28T11:17Z started: Taking over the website. The next round starts from main with fresh copy, composition and product stories.
- 2026-12-28T11:17Z Owner, 2026-12-28, on the last preview
  - "The copy is terrible, the angle chosen to showcase the product is terrible, the web design is terrible. There's nothing worth keeping here, this needs a total rethink."
- 2026-12-28T11:18Z preview cleared
- 2026-12-28T11:21Z Compared the 2023 Sonoma preview text with the current macOS, iOS and iPadOS pages, plus desktop software layouts on Mobbin.
  - Three openings will share one short feature tour. One leads with the desktop, one gives an agent its own screen, and one lets the visitor recover an earlier file.
- 2026-12-28T11:23Z Opened the archived WWDC pages in an offscreen browser. The Sonoma page leads with the desktop across three screens, before the headline.
  - The Widgets section uses a wide view followed by two close-ups. I’ll use that change of scale for the app tour.
- 2026-12-28T11:25Z Owner, 2026-12-28
  - "I think one angle might be sections of \"The best OS for...\" with different target users for whom its great. Just one possible idea, don't overindex on this."
  - The third opening will explore different readers. The file history example moves into the shared tour.
- 2026-12-28T11:31Z The local branch now compares three openings and uses the native Files and Preview captures and eight app icons.
  - Two original images are placeholders for the design round. The example desktops use separate wallpapers so visitors can follow whose screen they’re looking at.
- 2026-12-28T11:39Z A second reader preferred the desktop opening and found the repeated windows and disabled Restore button confusing.
  - The agent now finds the original photo while the reader works on a cover. Each audience gets its own illustration. Rewind opens on a version the reader can restore.
- 2026-12-28T11:43Z preview: web branding/t1645-directions: /
- 2026-12-28T11:44Z Checked the comparison and stories from 320 to 1440 px in both appearances, including the laptop windows, Peek, agent focus, audience links and restoring a poster.
  - TypeScript passed. A fresh launch with the Tasks app’s Vite runner loaded all three pages on branch commit 610fb5871. Adding a shared icon study after the latest feedback.
- 2026-12-28T11:53Z Added the shared Rewind, Peek and Workbench icons from T2374 to the tour. The comparison links to the full feature set. Checked desktop, tablet and phone layouts and the feature links.
- 2026-12-28T12:33Z Owner, 2026-12-28
  - "Option 1 is the only one where we kind of understand that we're talking about an OS. Also the screenshot doesn't show the menu bar."
  - "Header is okay, though too big, or it should adapt to fit the viewport or something."
  - "The rest is bad. It's just showcasing 3 apps... what are we even doing here. We're trying to showcase a full OS. You're compromising just so that you can keep the Apple design."
- 2026-12-28T12:36Z The first screen now has one job. Identify the OS and show its whole desktop on the available display. The tour will cover window management, the rules that apply across apps, what happens to personal work when the system changes, and how people and agents share a machine.
  - I checked the actual shell. Its black menu bar includes the system asterisk, the name of the app in front, desktop dots, Wi-Fi, battery and time.
- 2026-12-28T12:37Z The homepage opens directly on the OS now. I kept the poppy desktop, added the black shell bar and made the focused app name follow the windows. The desktop can also show tiling, the launcher and lock screen. Next I’m building the system-wide examples.
- 2026-12-28T12:40Z The new tour follows a single postcard across an agent sorting the original photos and a system rollback to reconnect a printer. Added a separate section on sharing the computer and taking files, apps and settings to a new one. The new components pass type checking.
- 2026-12-28T12:44Z Reviewed the full page in the off-screen browser. At 1020 by 678 the title, full laptop and desktop controls fit at once. Added a compact Explore menu at phone sizes. The menu bar follows the active window, and switching OS versions in the diagram keeps the app and document layers still.
  - The decisions behind app rules and updates, the guide and the feature icon study all opened successfully.
- 2026-12-28T12:47Z The final layout check covered twelve viewport sizes from 320 by 568 to 1440 by 900, in light and dark. The first pass cut off the laptop on landscape phones. That size now puts the copy beside the computer. The menu bar, laptop, controls and caption fit on all twelve.
  - Checked the four desktop states and four system questions, undid the photo sort and switched the OS version. TypeScript passed. Signed design branch commit d402c288d.
- 2026-12-28T12:47Z Opened the signed branch off screen through the same Vite runner the Tasks preview uses. The homepage loaded with its menu bar, and T2374 still displays all six icon options. Both requests returned 200 and both servers shut down.
- 2026-12-28T13:37Z Owner reports a Vite timeout in Tasks. The launch record has the correct target. Checking the 45-second server start limit and the first request on that exact branch.
- 2026-12-28T13:50Z T2388 landed in f65c34ca9. The homepage and thread opened through the Tasks launcher on main in 18.5 s. No Tasks restart or change to the design branch is needed.
- 2026-12-29T03:41Z The owner added the Ardia website as a visual reference on 2026-12-28. Its opening scene stays recognizable as the browser appears around it. For the OS, keep the desktop visible from the start and carry one piece of work through several actions. No change to the current review.
- 2026-12-30T02:06Z Owner, 2026-12-29
  - "First section (header + laptop) style is better. But spacing around text is a little tight."
  - "For the rest: it's not visually displeasing, but it doesn't do the job at all. The problem is not the website design here (though it is too), but it's the content. This doesn't tell a story, doesn't explain why I would want to use that system. Get a Fable agent to actually work on the homepage structure before any web design. Get my approval on that FIRST and then maybe we'll somewhere."
- 2026-12-30T02:07Z Fable is working from a brief about why someone with a perfectly good computer would consider switching. Asked for two distinct stories, one recommended section order and a reason for each transition. No design or code changes before the owner approves the structure.
- 2026-12-30T02:08Z Owner, 2026-12-29
  - "More feedback: I don't think you understand the underlying value prop? What are these 5 principles? That makes no sense. We need marketing copy. We need people to understand what this is about."
- 2026-12-30T02:09Z The first Fable outline led with rules shared by all apps. That repeats the problem the owner identified. Asked Fable to write two different openings and short sections in the language a visitor would actually read, including a reason to choose the system without using AI.
- 2026-12-30T02:12Z Fable proposed two stories. One gives AI a separate desktop for the work you hand off. The other keeps your setup with you through changes of system and machine. A fresh reader could tell them apart but read some planned features as available now. I’ll mark those next to the example and make clear that going back means one OS version.
- 2026-12-31T00:56Z Checked the homepage proposals, Cosmos copy and website previews against the owner’s T2096 answer (D572). None claims that agents already run on local models.
  - The website may describe “Help that stays on your computer” as a goal. The plan includes using downloaded models in Agents, subject to hardware limits, with no automatic switch to an online service. No release date or promise that every model works.
  - The separate desktop in story A describes where the agent works. It makes no promise about where the model runs. The preview stays unchanged until the owner approves the story.
- 2027-01-01T20:45Z Owner, 2027-01-01
  - "Interesting websites for reference: https://blood-lang.org/ https://bleed.build/"
- 2027-01-01T20:49Z Reviewed Blood and Bleed at 1360 and 390 pixels wide. Both make the words that introduce a feature part of the demonstration.
  - Blood links to examples from its opening lines. Bleed uses the names of the editor modes to switch the view. Its phone layout crops the editor around the work.
  - Keep the whole desktop and menu bar in our opening. Save close-ups for later in the story. The references and two possible examples are in the branding plan. The preview and story choice are unchanged.
