---
id: T1649
title: Web: user guide (/guide)
status: in-progress
owner: web guide agent
area: branding
created: 2026-12-26
updated: 2026-12-31T06:57Z
waiting: the owner
preview: web branding/t1649-guide-v4: /guide
---

## Goal

Build a clear, structured public User Guide at /guide, taking inspiration from olo-desktop.com for guide organization and readability while keeping Rouge visual language (Apple WWDC preview aesthetic and kit/design tokens).

Cover the core user mental model (three-folder home, immutable updates and rollback, encrypted per-user folders, permissions, snapshots and backup, containers, and agents) with clean sidebar navigation and phone-friendly reading.

## Thread

- 2026-12-26T14:16Z agent, iteration 1: User Guide (/guide) ready for design and copy review:
  - 8 chapters modeled on olo-desktop.com's layout in our visual tokens (sticky sidebar, Base UI mobile chapter menu at 390px, on-page TOC rail, pure HTML/Tiwi mental-model diagrams, and live /rfds cross-links).
  - Copy has been through a human-copywriting pass (plain, direct prose, zero AI filler).
  - Click Open Preview to inspect Desktop (1280), Mobile (390), Light and Dark, and reply right here with any tweaks.
- 2026-12-26T16:33Z agent, iteration 2: The new /guide has an illustrated chapter index and six hands-on demos. The floating chapter bar follows you as you scroll.
  - In Open Preview, try the pins in Files, a failed restart and restoring Trail notes.md from 14:15. Check the 390 px layout and dark appearance too.
  - Your turn: Does this layout work for the guide, or would you like any changes?
- 2026-12-26T16:38Z agent, iteration 3: Ground-up visual rethink of /guide (commit 507287377 on branding/t1649-guide-v2):
  - Replaced the plain docs-sidebar draft with an interactive field guide to Rouge designed with Codex (gpt-6.3-astra xhigh) and visually audited pixel-by-pixel in Electron across 1440px and 390px in both light and dark modes (zero horizontal overflow).
  - Topographic golden hero with original geometric SVG artwork, floating chapter jump cards (01 Desktop through 06 Agents), and a sticky frosted chapter pill bar.
  - 01 Desktop & Apps: real Retina 2x Preview and Files captures framed on a warm studio backdrop with a Preview/Files switcher, five synchronized numbered callout pins, and a full-size zoom lightbox.
  - 02 Three Folders: live encrypted-home simulator (Normal day, Install an app, Uninstall & clean data, Move to a new computer) showing ~/user, ~/apps, and ~/config isolation.
  - 03 Five Guarantees: interactive desktop simulator for frozen fullscreen escape, microphone indicator, background start consent, drive-in-use nametag, and movable hung window.
  - 04 Atomic Updates: dark studio A/B boot-slot demo (Download ~62.5 MiB update, restart into Slot B, simulate failed boot and automatic rollback while ~/user stays pinned).
  - 05 Snapshots & Backups: interactive 15-minute timeline scrubber (14:00 to Now) to compare versions of Trail notes.md and restore an earlier copy.
  - 06 Agents & Containers + Essential Shortcuts: interactive 7-tool OS MCP consent demo and sculpted keyboard shortcut grid.
- 2026-12-27T13:10Z owner: This is already much better than the first try.
  - It still looks heavily vibecoded. Too many slop markers.
  - Still looks more like a product page than a fun user guide. Try to understand what made the charm of the olo guide. Maybe try the book one as an example to see how it feels. But more in the style of a premium Apple booklet than a 1995 user guide like olo does.
  - This style of page seems more adapted to a product page type page.
  - Please think about the structure. You start with an app like files without even presenting the desktop. We're trying to write an actual user guide, like would be in the box of the product, not just a slick webpage.
- 2026-12-27T13:12Z agent, state: Heard — rebuilding /guide from scratch as a tactile Apple-style in-the-box printed booklet (cover, two-page spreads, physical chapter edge tabs, zero SaaS slop markers), starting with Chapter 1: Your Desktop before Files and the other chapters.
- 2026-12-27T13:34Z agent, iteration 4: Rebuilt /guide from scratch as a tactile Apple-style in-the-box printed booklet on branch branding/t1649-guide-v3 (989cc6f34, web.yml green).
  - What changed based on your feedback:
  - True physical booklet experience on a calm desk (cotton-white matte paper in light mode, matte obsidian edition in dark mode) with realistic spine fold, folio numbers, keyboard arrow navigation, zoomable figures, single-page mobile flipping, and physical chapter edge tabs that shift from the right stack to the left stack as you turn past each chapter.
  - Eliminated the product-page feel and slop markers (zero eyebrow pills, zero colored icon boxes, zero SaaS bento/demo cards, zero 1995 skeuomorphism).
  - Rebuilt the structure like a real manual in the box, introducing the desktop first: Cover -> Welcome & Contents -> 01 Your Desktop (Menu Bar, Windows, Dock, Launcher, interactive Desktop at a Glance diagram) -> 02 Files, Peek & Preview (real 2x Retina captures) -> 03 Home in Three Folders -> 04 Five Ground Rules, Keystone & Keyring -> 05 Quiet Updates & Rewind -> 06 Working With Agents & Workbench -> 07 Quick Reference & Colophon.
  - Note: the shared site topbar is being upgraded separately in parallel (T1669 v3) and will carry over across every page once approved.
  - Open Preview to flip through the cover, Contents, spreads, and light/dark editions, and tell us how this booklet feels!
- 2026-12-27T14:11Z owner: That's more interesting.
  - Page animations are broken.
  - Screenshots have a weird grey background and the shadows are cropped. Would look better with transparency directly on the book background.
- 2026-12-27T14:12Z agent, state: Heard — investigating the broken page-turn animations and fixing the Files/Preview screenshot transparency and uncropped shadows directly on the booklet paper before our next preview.
- 2026-12-27T14:33Z agent, iteration 5: Fixed both issues on branch branding/t1649-guide-v4 (546341e68, web.yml green) and verified frame-by-frame in Electron + Claude Opus visual gate:
  - True transparent window screenshots & uncropped shadows: built trim-window-shot.mjs into the web/scripts/sync-shots.mjs pipeline to strip the opaque grey canvas padding from Files and Preview captures, apply an anti-aliased continuous-corner alpha mask, and render real uncropped multi-layer drop shadows directly onto both light cotton and dark obsidian booklet paper (zero grey box, zero clipped shadow).
  - Rebuilt physical page-turn animations: direction-aware 3D double-sided FlipLeaf hinged on the center spine (with realistic perspective, subtle cast shadow sweeping across the underlying page, unified cover open/close without inner skew, opaque mobile sheet turns, rapid-click stability, and prefers-reduced-motion support).
  - Open Preview to flip through the pages and check Files & Preview on Pages 8-9 in both light and dark modes!
- 2026-12-31T06:57Z agent: Should we keep the booklet layout and chapter order for the online user guide, or what would you change?
  - You wanted a manual someone could use on their first day. In Open Preview, check the contents page. The guide introduces the desktop before showing how to find and open a photo.
  - Turn a few pages in both directions. They should turn smoothly. On pages 8 and 9 in light and dark mode, the Files and Preview windows should sit directly on the paper, with no gray boxes or clipped shadows.
  - Reply here with approval or the page and what felt wrong. I’ll check the approved version before it goes on the site.

## Done when

- [x] Structured multi-section user guide renders cleanly at /guide with sidebar navigation and deep links
- [x] Content accurately reflects decided specs and avoids unverified or pre-release-restricted claims
- [ ] Owner approves guide layout and structure in a preview design round
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T13:29Z started
- 2026-12-26T13:29Z Started User Guide build on branch branding/t1649-user-guide in build/worktrees/branding-t1649-user-guide from main for live preview design round.
- 2026-12-26T13:41Z checked: Structured multi-section user guide renders cleanly at /guide with sidebar navigation and deep links
- 2026-12-26T13:41Z checked: Content accurately reflects decided specs and avoids unverified or pre-release-restricted claims
- 2026-12-26T13:41Z Built 8-chapter User Guide at /guide and /guide/$slug on branch branding/t1649-user-guide (commit d5480a0b8).
  - Chapters: overview (/guide), three-folders, accounts, apps, updates, backup, containers, agents; /guide/overview redirects cleanly to /guide; unknown slugs return HTTP 404.
  - Verified locally: npm run check:tokens (103 tokens match), npm run typecheck, npm run build (client main 470.65 kB / 158.99 kB gzip, guideLayout 27.90 kB / 5.73 kB gzip, CSS 61.10 kB / 14.36 kB gzip; SSR Worker 787.64 kB / 170.20 kB gzip, guideLayout 48.02 kB / 7.79 kB gzip), lock-check.mjs (31 workspace packages), and live vite preview HTTP checks (200 on all 8 chapters, 307 on /guide/overview, 404 on /guide/does-not-exist).
  - GitHub Actions web.yml passed in 90s: https://github.com/rougeos/rouge/actions/runs/51955629367. Ready for owner preview design round.
- 2026-12-26T13:42Z Coordinator reviewed branding/t1649-user-guide (d5480a0b8, CI green): clean 8-chapter olo-desktop-inspired guide with Base UI mobile drawer, pure Tiwi diagrams, honest built-vs-planned badges, and /rfds cross-links. Ready to open live preview design round with the owner as soon as kit T1651 (preview: web <branch>: <route>) lands on main.
- 2026-12-26T13:49Z Completed human copywriting pass across web/src/content/guide/en.ts and guide strings in web/src/i18n/messages/en.ts against web/docs/voice-and-copy.md (commit 43b8f7e9a).
  - Removed formulaic openers, contrast crutches, adjective triplets, buzzwords, and em-dash chains across all 8 chapters and diagrams; tightened prose and kept all factual accuracy, honest status notes, {brand} interpolation, and RFD links intact.
  - Re-verified npm run check:tokens, npm run typecheck, and npm run build locally; GitHub Actions web.yml green in 29s: https://github.com/rougeos/rouge/actions/runs/51956590440.
- 2026-12-26T13:49Z Coordinator read rewritten copy on branding/t1649-user-guide (43b8f7e9a, CI green in 29s): crisp, direct human prose passing web/docs/voice-and-copy.md. Queued for live preview design round as soon as kit T1651 lands on main.
- 2026-12-26T14:15Z preview: web branding/t1649-user-guide: /guide
- 2026-12-26T16:04Z Owner review (2026-12-26): Iteration 1 looked like a plain Vite starter docs page instead of a rich, engaging, book-like experience. Resetting for a ground-up redesign as a true tactile two-page spread illustrated book (cover, spine crease, chapter edge tabs, page turns, zoomable ProductShot plates, Swiss diagrams, keyboard/mobile support), delegated to Codex (gpt-6.3-astra xhigh) with mandatory visual screenshot verification before Iteration 2.
- 2026-12-26T16:10Z The latest brief calls for a six-chapter interactive field guide, replacing the sidebar and superseding the proposed book layout.
  - The local branch starts with a placeholder route. I will keep the previous chapter URLs working as links into the guide.
- 2026-12-26T16:17Z Installed the pinned web dependencies and inspected both 2× app captures. Added the illustrated index, scrolling chapter navigation and window tour.
  - Checked D84–88, D173, D185, D425 and spec 38. The guide will explain the proposed agent flow and will not assign a key to the reserved desktop action.
- 2026-12-26T16:24Z Built all six interactive chapters and the shortcut reference. Initial production build and typecheck passed. GET /guide returned HTTP 200 with all six chapters, and all eight earlier chapter URLs redirected correctly.
  - Reviewing offscreen renders at 1440 and 390 pixels in both appearances identified a missing active pill style and a low-contrast action in the safety example. Adjusting these before the final checks.
- 2026-12-26T16:33Z Reviewed 1440 px and 390 px renders in light and dark. Corrected the navigation highlight and overlay contrast, adjusted pin placement and checked widths down to 320 px.
  - Exercised all six demos in offscreen Chromium, including both zoom levels, ten pins and legends, all five safety responses, automatic rollback, file restore, all seven tool descriptions, consent and Stop. Reduced motion passed.
  - The six help tests, 103 shared tokens, four app assets, typecheck and build passed. All 13 changed TSX files have zero className assignments and zero spreads.
  - The production preview returned HTTP 200 with all six chapters in the HTML. The old guide URLs redirect and the linked decisions and start-up help all returned HTTP 200.
- 2026-12-26T16:33Z Committed the field guide locally as 507287377 on branding/t1649-user-guide. The worktree is clean. No push or merge.
  - The branch already differed from its remote, which still has the old guide commits. Owner design review and coordinator landing remain open.
- 2026-12-26T16:37Z preview: web branding/t1649-guide-v2: /guide
- 2026-12-27T13:12Z Owner reviewed branding/t1649-guide-v2 (2026-12-27): much better than iteration 1, but still felt like a vibecoded product page rather than a real in-the-box user guide, and jumped straight into Files before introducing the desktop.
  - Starting ground-up Iteration 4 on branch branding/t1649-guide-v3: an actual tactile printed booklet in the style of a premium Apple in-the-box manual (cover, contents, two-page spreads with spine crease and physical chapter edge tabs, zero SaaS slop markers), structured from first principles starting with Chapter 1: Your Desktop before Files, Peek & Preview, Three Folders, Five Ground Rules & Keystone, Updates & Rewind, Agents & Workbench, and Quick Reference.
- 2026-12-27T13:13Z Iteration 4 starts from the placeholder route. The existing site shell will frame the booklet and the two 2× app captures will illustrate one example, opening Alpine ridge.png.
  - The desktop plate will identify the surrounding desktop as an illustration. Command-Space currently opens Launcher. The reserved return shortcut has no key printed.
- 2026-12-27T13:21Z Built the cover, nine spreads and single-page phone reader. The five web checks passed, including 102 matching tokens and four verified app images.
  - Starting the production preview audit at 1440, 1024 and 390 pixels. No preview thread post or push.
- 2026-12-27T13:27Z The first offscreen audit found missing contrast on the numbered pins in dark mode and extra height on several spreads. Fixed the ink, shortened the longer passages and adjusted spacing.
  - All nine spreads now measure 732 px high at 1440 × 900 and 612 px at 1024 × 768. Each phone page is 648 px high at 390 × 844.
- 2026-12-27T13:31Z Signed local commit 989cc6f34 on branding/t1649-guide-v3. The worktree is clean. No push or thread post.
  - The five required web checks passed. Reviewed 31 offscreen captures of the production bundle, including both appearances on desktop and phone.
  - All pages fit at 1440 × 900, 1024 × 768 and 390 × 844. Verified chapter tabs, six figure markers, five lightboxes, keyboard turns, reduced motion, browser history and invalid page links.
  - The coordinator has the preview handoff. Owner review and landing remain open.
- 2026-12-27T13:34Z preview: web branding/t1649-guide-v3: /guide
- 2026-12-27T14:12Z Owner reviewed branding/t1649-guide-v3 (2026-12-27): 'That's more interesting. Page animations are broken. Screenshots have a weird grey background and the shadows are cropped. Would look better with transparency directly on the book background.'
  - Fixing both thoroughly (true transparent uncropped window screenshots on light/dark book paper + verified smooth page-turn animations) and running multi-agent visual verification before posting the next iteration.
- 2026-12-27T14:33Z preview: web branding/t1649-guide-v4: /guide
