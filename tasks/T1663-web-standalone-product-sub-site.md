---
id: T1663
title: Product pages for Cosmos and Apple ecosystem support
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-26
updated: 2026-12-31T06:57Z
waiting: the owner
preview: web branding/t1663-cosmos-directions: /cosmos
priority: high
---

## Goal

Design and build reusable standalone sub-website support inside web/ for apps we publish independently — starting with Cosmos (our standalone browser, D69) and our Apple ecosystem support app — and scaling to future standalone apps (D92).

The owner asked (2026-12-26): "Also: we'll publish some apps standalone. One will be the browser, Cosmos, another will be the Apple ecosystem support. So we'll need dedicated sub-websites for these (in a way that still belongs to the same identity, and makes it easy to find the main page, but still have their own color identify and work as standalone landing pages to download these other apps)."

Each sub-site shares the Rouge visual family (surfaces, hairlines, Inter/Fira Code typography, Base UI + Tiwi components, mobile-first layout, light/dark modes, day-one localization) with a clear path back to the main OS site, while carrying its own product accent palette (data-product token overrides) and working as a standalone download landing page (supporting both path routes and future custom subdomain/domain routing on the same Cloudflare Worker).

## Thread

- 2026-12-26T14:16Z agent, iteration 1: Cosmos standalone browser sub-site (/cosmos) ready for design and copy review:
  - Built on our reusable ProductShell with Cosmos's own cobalt accent identity (data-product="cosmos"), quiet Rouge family breadcrumb back to /, interactive Sidebar vs. Top-tabs layout switcher, platform selector card, and witty Apple-style section taglines.
  - Click Open Preview to check Desktop (1280), Mobile (390), Light and Dark, and leave feedback right here.
- 2026-12-26T16:46Z agent, iteration 2: Redesigned /cosmos around a working browser preview. The download section shows the current release status for each platform.
  - Switch between Sidebar Mode and Top Tabs Mode, try Split View and search for a tab. The four highlights also support swiping.
  - Your turn: review the page at desktop and mobile widths in light and dark, and note any changes here.
- 2026-12-27T13:14Z owner: This is the first page I see that actually presents something that actually doesn't look like complete slop.
  - The topbar needs a lot of work. Looks like nothing right now.
  - Why is everything in future tense? We're describing a product, not a future product.
  - Content is very superficial, and very random, no storytelling. The titles are also very weak. Tabs with a view makes 0 sense.
  - The cosmos icon is pretty good. We might update the app icon to go in that direction.
  - App preview is very basic and looks bad. But we'll soon have actual mockups to use as reference.
  - Try to really fully understand the value prop of what we're trying to do with this browser, ask more questions if needed. Current version is very surface level.
- 2026-12-27T13:14Z agent, state: Heard — digging into the browser specs and preparing focused product-value questions before redesigning the topbar, switching to confident present tense, and rewriting Cosmos around real storytelling.
- 2026-12-27T13:15Z agent: Thank you — super helpful feedback, and glad the Cosmos icon direction landed well! I read D555, T2058, and specs/cosmos-comparison.md so we can rebuild /cosmos in confident present tense with a real product topbar and genuine storytelling. Before we rewrite, four quick questions so we nail Cosmos's real value prop:
  - (1) Primary story / hook: With Arc sunsetting and D555 positioning Cosmos as both an Arc and Chrome replacement, should the hero lead with 'a browser that fits the way you already browse' (independent tab placement + address bar or command palette + profile swiping), lean explicitly into being the open, lasting home for people who loved Arc and Chrome without ad-tech or forced AI clutter, or is there a specific core thesis you want Cosmos known for?
  - (2) Beyond layouts and profile swiping, what are the 2-3 killer reasons someone on macOS or Windows should download Cosmos standalone? (e.g., native GPU-rendered speed and calm craft, Chrome extensions + DevTools, private sync with a self-hosted option, built-in ad/tracker blocking, quick-preview links, or agent integration — tell us what actually matters most and what to leave out.)
  - (3) Standalone topbar direction: For /cosmos (and future /tether), would you like an Apple-style sticky frosted product sub-bar — Cosmos icon + wordmark on the left, clean section links in the middle, a primary Download button on the right, and a subtle Rouge family bar / back-link above it?
  - (4) Preview timing: Should we go ahead and craft the new topbar, present-tense storytelling, and sections now (leaving clean slots for the real Cosmos captures), or wait until your T2058 design round settles Cosmos's visual look so we can wire real Retina captures straight in?
- 2026-12-27T13:19Z owner: 1. We don't need to acknowledge arc, it should stand on its own merits. It's the browser for beginners and power users alike. Designed to work like you do.
  - 2. Better, faster to use UI. Better bookmark management. Flexible layout. Built-in agents integration (will come later when we release the agents app, but we can design the marketing materials with this in mind, you can look at the cosmos branches in Studio to understand the vision).
  - 3. Apple-like is good, as long as it's space efficient.
  - 4. Start now.
- 2026-12-27T13:19Z agent, state: Heard — studying the Cosmos vision now and starting the Iteration 3 rebuild on branding/t1663-cosmos-v3 (space-efficient Apple-style product topbar, confident present tense, real storytelling around beginners & power users, faster UI, better bookmark management, flexible layout, and built-in agents integration).
- 2026-12-27T13:51Z agent, iteration 3: Rebuilt /cosmos on branch branding/t1663-cosmos-v3 (4488801d3, web.yml green) around your answers and passed it through an independent Claude Opus visual/copy gate before posting.
  - What changed:
  - Space-efficient Apple-style product topbar: single 56 px desktop / 52 px mobile frosted sticky bar with the sculpted cobalt Cosmos icon + wordmark, quiet <- Rouge back-link, centered Overview / Layout / Bookmarks / Agents links, compact 3-icon appearance switch, and cobalt Download pill CTA.
  - Confident present tense throughout, standing on Cosmos's own merits without mentioning Arc: 'Designed to work like you do.'
  - One cohesive Dolomites trip story threaded across all four value pillars:
  - 1. Flexible Layout ('Move tabs. Keep your place.') — interactive 4-way layout (left/top tabs x address bar/command palette) + Personal/Studio profile switching.
  - 2. Better Bookmarks ('Bookmarks with a memory.') — interactive 3-step story showing a Favorite keeping both your front page and your place in a story.
  - 3. Built-In Agents ('Help beside the page.') — split view pairing a train timetable with an Agent side panel, sidebar Working/Ready indicators, and Stop control.
  - 4. Faster Native UI ('Fast feels calm.') — GPU speed, Chromium extensions, keyboard palette, self-hostable sync, beginner-friendly defaults, MIT open source.
  - Kept the exact sculpted cobalt Cosmos icon you liked and wired the Rouge family banner with real Retina Files capture (ready to swap in real T2058 Cosmos captures once that design settles).
  - Open Preview to inspect desktop/mobile and light/dark, and tell us what to tune next!
- 2026-12-27T14:01Z owner: That's a little better. But you're coming back to me too quickly. I'm not a feedback machine. This is still not a pro level website.
  - Go back to the drawing board. Look at more reference, find web design skills, ask for agent reviews. Work for an hour or two, and then show me the result.
- 2026-12-27T14:02Z agent, state: Heard loud and clear — stepping back from quick turnarounds to run a full studio design sprint (deep live reference study + Mobbin research, art direction blueprint, multi-round independent visual critiques and polish passes) before bringing a genuinely pro-level /cosmos back to you.
- 2026-12-27T15:32Z agent, iteration 4: Rebuilt /cosmos from the ground up around real browser craft, confident present-tense storytelling, and a full desktop/mobile visual pass.
  - What changed in this round:
  - Upgraded 48px frosted topbar with the Cosmos glass mark, quiet return link to Rouge, section anchors with active underline, theme toggle, and cobalt Get Cosmos action — adapting cleanly when crossing into the obsidian Agents chapter.
  - Interactive hero browser window: toggle Left tabs vs. Top tabs, Address bar vs. Command palette, and Personal / Work / Studio profiles directly inside a live editorial article (Kettle & Crumb).
  - Four-layout workbench section showing the independent layout axes side by side, plus tactile three-step Bookmarks storytelling (Save it -> Wander -> Come back) with real editorial photography.
  - Obsidian Agents chapter (Skerry Ferries timetable vs. booking email) showing live permission controls (Ask again / Stop), per-tab status pill, and symmetrical row highlighting.
  - Clean 1:1 Rouge family preview using our alpha-transparent continuous-corner Files capture, followed by a hairline specs grid.
  - Open Preview on this task to test light, dark, desktop, and mobile, and leave any notes here.
- 2026-12-28T10:00Z owner: This is a regression compared to the previous option.
  - Let's go back to the drawing board, and give me multiple options side by side on a canvas so that I can point you in the right direction. Try different popular styles.
  - Also, give this preview app a way to go back/forward.
- 2026-12-28T10:01Z agent, state: Heard — two things right away:
  - 1. Adding Back and Forward navigation buttons (plus standard keyboard shortcuts) to the web preview app and landing that on main first.
  - 2. Going back to the drawing board on /cosmos with a side-by-side multi-style direction canvas (5 genuinely distinct popular web styles you can compare at a glance and open full-screen) so you can point us straight at the visual direction you want.
- 2026-12-28T11:37Z agent, iteration 5: All five Cosmos designs now fit side by side. Each starts with a different way to use the browser.
  - Choose Compare two to enlarge a pair, or open one to use it. Try moving the tabs in A and searching them in C. The browser scenes use sample pages.
  - your turn: Which opening makes you want to try Cosmos? A letter and the detail worth keeping are enough.
- 2026-12-30T02:14Z owner: It's good to see more options.
  - A, C, and D could maybe work.
  - But the problem remains the content: the two tab layouts are one cool feature, not the headline. There's no mention of performance. The AI features are poorly explain. Work with a Fable agent to really nail the content first and get me to review that. Then we can see how to adapt it.
- 2026-12-30T02:14Z agent, state: seen
- 2026-12-30T02:14Z agent, state: I’ll keep A, C and D available and leave the preview alone. Fable and I will work on the copy first, including what makes Cosmos fast, what an AI assistant can do with the tabs you choose, and where the layout options belong.
- 2026-12-30T02:19Z agent: Do you approve this story and section order for Cosmos before we adapt it to A, C or D?
  - Fable and I wrote this as preview copy. The design options are unchanged. The Favorite behavior is an experiment and the AI exchange is an example of the planned Agents integration.
  - Cosmos. A browser that keeps up with you.
  - You open your browser to plan a weekend away. Thirty tabs later, you’ve got a whole island to explore. Cosmos is a new desktop browser built to stay quick as you go and help you find your way back.
  - Built for Friday afternoon.
  - A quick start on Monday is easy to appreciate. By Friday, what matters is how fast you can switch pages and start typing with a week’s worth of tabs open.
  - Cosmos uses your graphics chip to draw its controls and Chromium to display websites. Our goal is a quick launch, smooth scrolling and low memory use, even when your tabs run into the hundreds.
  - Back in a word.
  - Which page had that walk along the cliffs? Type “lighthouse” in the command palette and jump straight to the open trail guide.
  - Bookmarks with a memory.
  - Try this in the preview. Save the island guide’s homepage as a Favorite. Follow a link to the lighthouse walk, then switch to the ferry timetable. Click the Favorite and you’re back at the walk. Close that tab and the same Favorite opens the homepage again.
  - Two tabs. One question.
  - Planned for a later release with the Agents app.
  - Choose the trail guide and the ferry timetable. Give your AI assistant permission to read both, then ask, “If we start walking at ten, do we have time for lunch before the last ferry?”
  - “The guide says it’s a five-hour walk to the pier. Check-in for the last ferry closes at 4:30 pm. That leaves you an hour and a half for lunch and stops.”
  - You can see which tabs the assistant is reading, stop it at any time and check the answer against both pages. Pack the picnic.
  - Make it yours.
  - Keep tabs up top or put them in the sidebar. Pair either with an address bar or a keyboard command palette. Swipe the sidebar to switch from your work profile to your personal one. There’s your weekend.
  - Cosmos is in development. Explore the browser with sample pages. There’s no public download yet.
- 2026-12-30T03:09Z owner: This is waxing too poetic. I want to keep it more factual.
- 2026-12-30T03:09Z agent, state: seen
- 2026-12-30T03:10Z agent, state: I’ll drop the travel story and rewrite the copy around what Cosmos does. I’ll keep performance targets and planned AI features clearly identified.
- 2026-12-30T03:11Z agent: Does this more factual wording work for the Cosmos page? I’ll keep A, C and D unchanged until you approve the copy.
  - Cosmos
  - A desktop browser designed for speed. Search open tabs by title, pick up where you left off with a bookmark and keep work and personal browsing in separate profiles.
  - Performance
  - Cosmos uses Chromium to display websites and a native interface for tabs, menus and search. We’re targeting fast startup, low memory use and responsive tab switching even with hundreds of tabs open.
  - Tab search and bookmarks
  - Type part of a page title in the command palette to switch to its tab.
  - In the preview, a Favorite is a bookmark linked to an open tab. Save a store’s homepage, then open a product in that tab. Click the Favorite to return to the product. Once you close the tab, the Favorite opens the homepage again.
  - Compare pages with AI · Planned
  - Select two laptop listings and ask, “Which is lighter, and by how much?”
  - “The 13-inch model weighs 1.2 kg and the 15-inch model weighs 1.5 kg. The 13-inch model is 300 g lighter.”
  - With the planned Agents integration, you choose which tabs the assistant can read, see which ones it’s using and stop it at any time.
  - Layout and profiles
  - Put tabs across the top or in the sidebar. Use an address bar or a command palette with either layout. In sidebar mode, swipe to switch profiles.
  - Cosmos is in development. The preview uses sample pages. There’s no public download yet.
- 2026-12-31T00:26Z agent: Also combined from T1665 (Audience landing pages) so you can settle /cosmos copy and the Wave 1 page lineup together:
  - Recommended Wave 1 lineup: /cosmos, /for/developers, /for/apple-fans, /for/windows-switchers, /for/families.
  - Recommended Wave 2 (staged behind backing features): /for/old-hardware, /for/sovereign, /for/creators.
  - Questions from T1665: (a) Do you approve this Wave 1 vs Wave 2 split? (b) Any segment to move up, cut, or rename? (Preview branch branding/t1665-audience-v2 remains intact for landing after sign-off.)
- 2026-12-31T00:28Z agent: The list in the previous message came from an earlier proposal. You already approved the first group of pages in T1665 and added organizations and schools. That choice stands.
  - Only the revised Cosmos wording above needs your feedback here. We’ll review the audience page designs separately.
- 2026-12-31T06:57Z agent: Do you approve the wording below for the Cosmos browser page, or which lines would you change?
  - Open Preview still shows the earlier designs. This review covers the text only. Once you approve it, I’ll fit it to the page designs you shortlisted.
  - The speed targets are goals. We haven’t measured the browser’s performance yet.
  - Cosmos
  - A desktop browser designed for speed. Search open tabs by title, pick up where you left off with a bookmark and keep work and personal browsing in separate profiles.
  - Performance
  - Cosmos uses Chromium to display websites and a native interface for tabs, menus and search. We’re targeting fast startup, low memory use and responsive tab switching even with hundreds of tabs open.
  - Tab search and bookmarks
  - Type part of a page title in the command palette to switch to its tab.
  - In the preview, a Favorite is a bookmark linked to an open tab. Save a store’s homepage, then open a product in that tab. Click the Favorite to return to the product. Once you close the tab, the Favorite opens the homepage again.
  - Compare pages with AI · Planned
  - Select two laptop listings and ask, “Which is lighter, and by how much?”
  - “The 13-inch model weighs 1.2 kg and the 15-inch model weighs 1.5 kg. The 13-inch model is 300 g lighter.”
  - With the planned Agents integration, you choose which tabs the assistant can read, see which ones it’s using and stop it at any time.
  - Layout and profiles
  - Put tabs across the top or in the sidebar. Use an address bar or a command palette with either layout. In sidebar mode, swipe to switch profiles.
  - Cosmos is in development. The preview uses sample pages. There’s no public download yet.

## Done when

- [x] Reusable ProductShell / data-product accent-theme mechanism in web/ with shared Rouge family navigation back to the main OS site
- [ ] Cosmos browser sub-site design round and standalone download landing page reviewed with the owner via live preview
- [ ] Apple ecosystem support sub-site design round and standalone download landing page reviewed with the owner via live preview (with trademark/clean-room copy review)
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T13:42Z started
- 2026-12-26T13:42Z Started reusable ProductShell, data-product accent theme system, and initial Cosmos standalone sub-site draft on branding/t1663-standalone-subsites.
- 2026-12-26T13:52Z checked: Reusable ProductShell / data-product accent-theme mechanism in web/ with shared Rouge family navigation back to the main OS site
- 2026-12-26T13:52Z Completed stage 1 of standalone product sub-site architecture and initial Cosmos landing page on branding/t1663-standalone-subsites (commit 7f1ed12df):
  - Added web/src/products.ts registry with resolveProductFromPath and subdomain helper, plus scoped [data-product="cosmos"] cobalt-blue light-dark accent overrides in web/src/styles/app.css (all 103 shared @theme tokens untouched).
  - Added reusable ProductShell, ProductHeader (family breadcrumb back to /, accent mark, Base UI Collapsible mobile menu), ProductFooter (cross-links to / and /rfds/D69), ProductDownloadCard (Base UI Tabs platform status selector), and CosmosLayoutPreview (interactive sidebar vs top-tabs switcher) rendered on /cosmos.
  - Verified check:tokens (103/103), typecheck, production build, lock-check (31 packages), live vite preview SSR across /, /cosmos, /guide, /rfds, and GitHub Actions web.yml run 51957017868 (success). Ready for coordinator review and live preview design round.
- 2026-12-26T13:54Z Coordinator reviewed branding/t1663-standalone-subsites (7f1ed12df, CI green in 29s): clean reusable ProductShell/ProductHeader/ProductFooter/ProductDownloadCard, scoped data-product="cosmos" cobalt accent overrides (all 103 shared tokens intact), interactive sidebar-vs-top-tabs preview, and witty human copy passing web/docs/voice-and-copy.md. Queued for live preview design round on /cosmos once kit T1651 lands on main.
- 2026-12-26T14:15Z preview: web branding/t1663-standalone-subsites: /cosmos
- 2026-12-26T16:04Z Owner review (2026-12-26): Iteration 1 looked like a plain Vite starter template instead of Apple WWDC 2022-2023 craft. Holding for a ground-up visual rethink with monumental display typography, alternating studio dark/light bands, edge-bleed asymmetric bento compositions, and richly rendered interactive Cosmos browser visuals.
- 2026-12-26T16:11Z Resuming Stage 1 for the new Cosmos design round. The local branch now starts from the newer main checkout without the previous draft.
  - Keeping the current help pages, screenshot checks and shared tokens intact while rebuilding the product route.
- 2026-12-26T16:21Z Added host and path mapping for the standalone shell and the scoped product navigation. Prepared original local WebP artwork for the interactive journal and design study.
- 2026-12-26T16:35Z Initial production build and typecheck passed. Preview returned HTTP 200 for Cosmos and the family pages.
  - Inspected light and dark renders at 390 and 1280 pixels. Found toolbar overflow, label overlap and two contrast issues to correct.
- 2026-12-26T16:40Z Adjusted the hero lighting and Split View control and moved the platform labels clear of the windows.
  - Inspected both themes at 390, 768 and 1440 pixels. The built Worker served the product at its configured example host and returned the family link to the main host.
- 2026-12-26T16:46Z All six help tests, check:tokens (103/103), check:shots (4 assets), typecheck and production build passed. No className assignments or prop spreads in 16 touched TSX files.
  - The loopback preview returned 200 for /cosmos, /, /guide, /rfds, /rfds/D69 and /help. Tested both appearance choices, tab search, space and layout changes, Split View, carousel controls, platform tabs, reduced motion and family navigation offscreen.
- 2026-12-26T16:46Z Signed commit d2ea77da8 on branding/t1663-standalone-subsites. Working tree clean. The Cosmos design awaits owner review. The Apple ecosystem app remains a separate stage.
- 2026-12-26T16:48Z preview: web branding/t1663-cosmos-v2: /cosmos
- 2026-12-26T16:48Z Coordinator audited redesigned /cosmos (d2ea77da8) in Electron across 1440px and 390px in both light and dark modes (zero horizontal overflow), verified human copy and witty taglines, pushed to branding/t1663-cosmos-v2, and updated Open Preview target.
- 2026-12-27T13:15Z Owner reviewed branding/t1663-cosmos-v2 (2026-12-27): first page that doesn't look like slop and liked the sculpted Cosmos icon ('We might update the app icon to go in that direction').
  - Changes needed: (1) topbar needs a full redesign (looks like nothing right now), (2) write in confident present tense describing a real product rather than future tense, (3) replace superficial/random copy and weak titles ('Tabs with a view') with real storytelling grounded in Cosmos's true value prop, and (4) replace the basic app preview with real Cosmos mockups/captures once T2058 settles.
  - Read D555, T2058, and specs/cosmos-comparison.md; asked 4 focused product-value questions in thread before rebuilding /cosmos.
- 2026-12-27T13:19Z Owner answered T1663 positioning questions (2026-12-27):
  - Stand on its own merits (do not reference Arc): 'It's the browser for beginners and power users alike. Designed to work like you do.'
  - Core value pillars: better, faster-to-use UI; better bookmark management; flexible layout; built-in agents integration (design marketing materials with this in mind).
  - Topbar: Apple-like sticky product sub-bar, kept space-efficient.
  - Timing: start Iteration 3 now.
- 2026-12-27T13:23Z Started iteration 3 on branding/t1663-cosmos-v3. D555 and the T2058 window trial guide the four layouts, separate profile histories and Favorite home example.
- 2026-12-27T13:33Z Implemented the single-row header, interactive window and trip story, platform selector and family banner. The six help tests, 102 shared tokens, four shot assets, typecheck and production build passed. Starting offscreen review in both themes.
- 2026-12-27T13:39Z The offscreen audit passed the layout, profile history, palette search, bookmark, agent, platform and appearance interactions in both themes. Header heights were 56 and 52 pixels with no horizontal overflow at 1440, 1024 or 390 pixels.
  - Corrected foreground contrast on the photographic stages. Refining narrow tab labels, the hut guide and the lighting under the controls.
- 2026-12-27T13:45Z Reran all five web checks after the visual fixes. All passed, including the 102 shared tokens and four shot assets.
  - Inspected 68 final Electron captures. Both themes passed navigation, preview, profile history, Favorite, agent, platform and appearance checks at 1440, 1024 and 390 pixels. No horizontal overflow. Header height is 56 pixels on desktop and 52 on mobile.
  - The v2 icon matches byte for byte. The disclosure, copy, JSX and whitespace scans passed.
- 2026-12-27T13:46Z Iteration 3 signed locally as c8a66f193379a478b5331b61b96615b278142bfa on branding/t1663-cosmos-v3. Verified the commit signature and clean worktree.
  - The browser uses interactive sample pages pending the window mockups. The family banner uses the real Files capture. The coordinator has the local audit set for the live preview. No push or thread post.
- 2026-12-27T13:51Z preview: web branding/t1663-cosmos-v3: /cosmos
- 2026-12-27T14:02Z Owner reviewed branding/t1663-cosmos-v3 (2026-12-27): 'That's a little better. But you're coming back to me too quickly. I'm not a feedback machine. This is still not a pro level website. Go back to the drawing board. Look at more reference, find web design skills, ask for agent reviews. Work for an hour or two, and then show me the result.'
  - Starting a multi-phase studio sprint on branding/t1663-cosmos-v4: (1) live rendered study of world-class browser/product sites + Mobbin sections + pro web craft research, (2) Claude Opus + Neon copywriting & storytelling script, (3) Principal Art Director visual blueprint eliminating repetitive gradient boxes and rainbow icon tiles, (4) clean implementation, and (5) 2-3 ruthless multi-agent visual critique & polish rounds until independent critics rate it >=9/10 before ever posting back to Tasks.
- 2026-12-27T15:32Z preview: web branding/t1663-cosmos-v4: /cosmos
- 2026-12-27T15:32Z Completed full studio rebuild of /cosmos on branding/t1663-cosmos-v4 (commits 14e273e4f, a5b570c36, 2c6a3fc49, 67755726e).
  - Passed multi-round independent visual critiques across desktop (1440px light/dark) and mobile (390px 2x) captures with zero console errors, zero 404s, and zero horizontal overflow.
  - GitHub Actions web.yml green on run 52130663904 (26s).
- 2026-12-28T11:17Z started: Taking over the browser page. T2350 already added Back and Forward to the preview app.
- 2026-12-28T11:17Z Owner, 2026-12-28
  - "Let's go back to the drawing board, and give me multiple options side by side on a canvas so that I can point you in the right direction. Try different popular styles."
- 2026-12-28T11:18Z preview cleared
- 2026-12-28T11:18Z The unpublished comparison on this branch shows two full pages and part of a third at desktop width. All five open with the same pitch.
  - I’m fitting all five openings into the comparison and giving each its own browser story. The interactive windows still use sample pages pending T2058.
- 2026-12-28T11:21Z Found a local five-way comparison that had never reached the thread. Reviewing it against the brief for distinct choices side by side.
- 2026-12-28T11:24Z Implemented a five-page overview and a two-page comparison with a selector on each side. Each opening now shows a different reason to use the browser.
  - The mobile review exposed crowding in the top bar and a collision between layout controls and the window at 320 px. Adjusted the spacing and moved the window into normal page flow.
  - TypeScript passed. Checking revised offscreen views.
- 2026-12-28T11:28Z All five homepage designs now fit one desktop overview. Compare two enlarges any pair, and opening a design preserves the selected section.
  - Checked both appearances and the five pages at 320, 390, 1080 and 1440 px offscreen. TypeScript passed. Tab search, the mobile sidebar and switching pairs in the Agents section worked.
  - The browser scenes use sample pages pending T2058. Favorites is an experiment under Q543 and comparing tabs with an agent is a planned feature.
- 2026-12-28T11:37Z Reviewed the running comparison at desktop width. The left and right selectors follow the same section in both pages.
  - Saved the local round at a3c3ebda7. The public site is unchanged.
- 2026-12-28T11:37Z preview: web branding/t1663-cosmos-directions: /cosmos
- 2026-12-29T03:41Z Owner, 2026-12-28
  - "Other references for web work: the ardia website (also for Cosmos work, if you want to message the apps agent)."
- 2026-12-29T03:41Z Reviewed https://ardia.dev/ at desktop and phone widths. The opening illustration becomes the selected tab as the browser appears around it. A mark points to one other tab to try. For Cosmos, keep the same page visible as visitors switch between sidebar and top tabs. Sent the reference to Apps for T2058.
- 2026-12-30T00:54Z priority: high
- 2026-12-30T02:14Z Owner, 2026-12-29
  - "It's good to see more options."
  - "A, C, and D could maybe work."
  - "But the problem remains the content: the two tab layouts are one cool feature, not the headline. There's no mention of performance. The AI features are poorly explain. Work with a Fable agent to really nail the content first and get me to review that. Then we can see how to adapt it."
- 2026-12-30T02:16Z The T503 brief sets a target for startup, memory and responsiveness with 200 or more tabs. The T2054 timings measure the web engine in isolation. They cannot substantiate speed claims about Cosmos. I checked the command palette and experimental Favorites in the T2058 prototype and asked Apps about current evidence. Fable is drafting the page as a product preview.
- 2026-12-30T02:18Z The copy review is with Fable. The draft will separate the speed of the controls from the time saved finding an open page, and show the question, source pages and answer together in the AI example. The existing A, C and D previews are untouched.
- 2026-12-30T02:19Z Apps confirmed there is no browser benchmark yet. The draft follows Fable’s weekend walk and ferry example. A fresh reader flagged a headline that sounded like a measured result, the timing of Agents and what a swipe changes. I’ll make the speed target, planned integration and work and personal profiles explicit.
- 2026-12-30T02:34Z T503 now shows navigation with the actual Chromium engine in a development window on Linux x86_64 and arm64. The trial used local pages. It establishes no speed or memory result. The copy remains with the owner and the previews are unchanged.
- 2026-12-30T03:10Z Owner, 2026-12-29
  - "This is waxing too poetic. I want to keep it more factual."
- 2026-12-30T03:11Z Fable rewrote the draft in plain language. I kept its product comparison and shortened the performance section. After a fresh read, the draft now defines a Favorite as a bookmark and specifies that the profile swipe is for sidebar mode. The web preview is unchanged.
- 2026-12-31T06:57Z reworded the title; it was: Web: standalone product sub-site architecture (Cosmos and Apple ecosystem support)
