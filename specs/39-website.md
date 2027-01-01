# 39. The public marketing website

The public marketing website for the OS, owned by `branding-coordinator` (`area: branding`). Its working plan is [branding-plan.md](branding-plan.md). Communications strategy, outreach, and non-public launch materials remain in their separate private repository and are never tracked here.

**Status: active foundation (2026-12-26).** Stack, scope, visual direction, preview workflow, and screenshot pipeline direction are set by the owner; individual page designs go through live preview rounds before hardening.

## 1. Scope and boundary

The owner, 2026-12-26: "As the branding coordinator, you'll also be responsible for the public website for rouge. This will be in the monorepo, deployed as a cloudlfare worker. We'll use tanstack start as the framework, with Vite/React. We're still quite a ways to a release, but we need to start the work now so that we can iterate."

And the same day: "To be clear: you'll be responsible for the public marketing website. A different coordinator will be responsible for the web services/account/cloud sync work. You might have to sync on some things, but for the most part that will be out of your hands."

- **Owned here (`web/`):** The public marketing site (home and feature showcase, User Guide, public RFD archive from `decisions/`, ecosystem and hardware pages, phone-friendly zero-JS `/help` recovery docs once the domain is settled, and press/media pages).
- **Owned elsewhere (separate Cloud / Web Services coordinator):** User accounts, cloud sync, hosted backups, recovery-key escrow, and backend services. Coordinate at shared seams only (domain/subdomain splits, navigation links, and signup/waitlist endpoints if backed by those services).

## 2. Tech stack (decided 2026-12-26)

The owner, 2026-12-26: "The tech stack is cloudflare/tanstack start/vite/react/tailwind/tiwi for the website."

- **Runtime & deployment:** Cloudflare Workers (`wrangler`, `@cloudflare/vite-plugin`), deployed from `web/`.
- **Framework:** TanStack Start + TanStack Router on Vite and React 19.
- **Styling & interactive primitives:** Tailwind CSS v4 + Tiwi (`tiwi`) + **Base UI (`@base-ui/react`)** for accessible interactive primitives (buttons, menus, popovers, dialogs, tabs, tooltips, collapsibles), wrapped in our own narrow typed component interfaces styled with `tiwi(BaseUI...)` following the repository's `// Props.`, `// Style.`, `// Component.` structure ([kit/docs/component-style.md](../kit/docs/component-style.md), matching the pattern of the reference app) with no class strings in JSX.
- **Workspace isolation ([D567](../decisions/D567-yarn-package-manager.md)).** The website and its Electron preview runtime have separate Yarn lockfiles under `web/`. Both use the website’s vendored Yarn in `node_modules` mode, outside the root workspace. The web workflow checks both immutable installs for warnings and exact dependency versions. Vite+ manages Node through `web/.node-version`, checks formatting, lint and types, and runs the TypeScript tests with Vitest.
- **Rename readiness (`Q79`):** All brand names, taglines, repository URLs, and domain strings come from one module (`web/src/brand.ts`) until final naming and domains are settled.

## 3. Visual, editorial, and motion direction (decided 2026-12-26)

- **Feature showcase inspiration — Apple 2022–2023 WWDC OS preview pages (Ventura / Sonoma era):**
  - The owner, 2026-12-26: "I think because of our OS design, we'll take inspiration from the pages Apple uses to list new OS features when they announce the betas at WWDC" and "(I like the Apple's web design from 3-4 years ago more than the latest crop, to be clear)."
  - Calm, airy editorial pacing; strong high-contrast typography (`Inter` and `Commit Mono`); neutral light and dark surfaces and hairlines sourced directly from [kit/design/tokens.md](../kit/design/tokens.md) and [kit/design/theme.css](../kit/design/theme.css); bento highlight cards with generous continuous corners and real app/OS screenshots; scannable multi-column "All features" breakdowns linked to real decision records and guide pages.
  - Matches [D63](../decisions/D063-the-classic-macos-guidelines-are-the-ux-reference.md): classic clarity and usability before visual effect — no Liquid Glass gimmicks.
- **Motion and interaction — modern and futuristic, never heavy:**
  - The owner, 2026-12-26: "modern, futuristic, but not too heavy: I don't want full scroll hacking with 3D visuals. I prefer a straightforward scrolling page with delightful touches everywhere (except maybe for the user guide)."
  - Straightforward native scrolling (no scroll-jacking, no WebGL/3D spectacle, no blocking splash animations).
  - Delightful, purposeful micro-interactions on marketing pages (subtle interactive previews, crisp state switches, live light/dark appearance switching, micro-polish that respects `prefers-reduced-motion`).
  - Keep the **User Guide** (`/guide`) and **RFD archive** (`/rfds`) calm, fast, and distraction-free for reading.
- **Responsive and great on mobile (decided 2026-12-26):**
  - The owner, 2026-12-26: "Also of course: fully responsive, great on mobile."
  - Every page, navigation shell, bento grid, feature breakdown, and guide layout is designed mobile-first and verified at mobile (`390 px`), tablet, and desktop widths in both light and dark modes.
- **Localized from day one (decided 2026-12-26):**
  - The owner, 2026-12-26: "Let's plan for localization from day one by the way."
  - Matches `D95` and `D217`: every user-facing UI/marketing string goes through a clean localization layer from the start (no hardcoded English strings in components, proper pluralization/interpolation, locale-aware URLs and `hreflang`/`lang` attributes on SSR HTML, and localized `<ProductShot />` assets paired with `T1653`). Note: technical RFD records from `decisions/` remain in their canonical authored language with localized UI chrome around them.
- **User Guide execution — modeled on `olo-desktop.com`:**
  - The owner, 2026-12-26: "One example of a well executed website: https://olo-desktop.com/ I like the user guide execution. But it's a completely different style."
  - Clear, well-structured guide covering the user mental model (three-folder home, immutable updates and rollback, encrypted accounts, one-dialog permissions, snapshots and backup, containers, and agents), styled in our own visual language.
- **Human copywriting — zero AI slop, sharp Apple-style wordplay, storytelling over feature lists (decided 2026-12-26 & 2026-12-27, `T1657`):**
  - The owner, 2026-12-26: "One thing about Olo, it's way too claudish in the writing. I want human level copywriter writing. Not slop." And: "Also, let's try to make the section taglines funny. Apple is so good at finding cool play on words in their copywriting."
  - The owner, 2026-12-27 (`T1657`): *"Let's maybe not mention macOS directly. Rather allude to it."* / *"Let's keep things as non technical as possible. Focus on the value prop to the target user, not the technical means."* / *"Within sections, let's make sure we do actual storytelling and focus on value prop, not feature lists."*
  - Every page, User Guide chapter, and curated public RFD follows [web/docs/voice-and-copy.md](../web/docs/voice-and-copy.md): concrete human stories over abstract feature lists, non-technical value-prop framing on main marketing pages (keeping BuildStream, btrfs, bootc, layerkeep, and MCP detail inside `/rfds` and `/for/developers`), alluding to classic desktop ergonomics rather than naming `macOS` directly (except factual cross-platform download selectors), positive framing without calling any other company's product bad, short witty Apple-style section taglines, and zero LLM clichés.
  - **Approved showcase hierarchy (`T1657`):** Lead with (1) Calm, predictable craft + (2) Five hard guarantees, (3) Assistance with OS-level safety and undo, and (4) Three folders, backups, and unbreakable updates—followed by battery-respecting sleep, cohesive apps and open accounts (holding Apple ecosystem interoperability quietly under accounts/adapters until standalone compatibility is ready), and built-in-the-open RFDs, showing the full vision with calm, honest status cues.
- **Public RFD archive — curated for external readers (`T1646`, `T1669`):**
  - The owner, 2026-12-26: "For the public RFD portal: we'll make sure to cleanup each and present them in a way that's easily digestible by an external audience. Not just the internal text as-is."
  - `decisions/D*.md` remains strictly read-only (owned by each area coordinator and validated by `tools/decisions`).
  - `web/` layers an editorial curation system (`T1669`) on top: per-record visibility (`featured` / `public` / `internal`, keeping internal operational records such as GitHub billing plans, agent delegation, and raw process logs off the public portal by default), a scannable **At a Glance / TL;DR** header card, cleaned-up prose stripped of internal task IDs (`T###`), orchestrator jargon, and "reference app" phrasing, transparent links to the raw git records, and build-time source-hash drift detection whenever a decision is refined or superseded.
- **Honest pre-release discipline:**
  - Never publish vaporware claims or unverified hardware metrics.
  - Respect cross-area disclosure rules: no unpublished test-PC GPU or laptop timing/power numbers before OS clearance; no open security issues before fixes land on `main`; no Apple wire-protocol or MMIO notes (`D195`); no other makers' icons, assets, or comparison UI screenshots; distinguish planned app roles (`D537`, `Q536`) from shipped features.

### Feature names and icons

The owner chose the names in T1675 and the language rule in [D600](../decisions/D600-feature-names-across-languages.md). Use the same labels on the desktop, in Settings, in the guide and on the website. Translate the surrounding sentence in every case.

The owner on December 26, 2026

> Also: we can brand more parts of the system. Just like Apple does with TimeMachine/Spotlight/Airdrop/etc. That gives them more personality, and matching icons.

| English name | What it means | In other languages | Icon brief for review in T2374 |
| --- | --- | --- | --- |
| Cosmos | Standalone browser (D69) | Keep in English | Use the app icon |
| Rewind | File history and encrypted backup (D38, D100, D116) | Keep in English | Two separate backward arrows cut into a coral disc |
| Keystone | Verified startup, encryption and sandboxing (D102, D120, D184) | Keep in English | A central stone supporting an indigo arch |
| Tether | Sharing and continuity across devices (T1663) | Keep in English | Two ends of a link joined by a short bar |
| Launcher | App grid and search (D99, D174) | Translate | Keep the existing treatment |
| Agents | App for managing agents (D6, D512) | Translate | Keep the app icon |
| Keyring | Synchronized passwords and autofill (D148, D196) | Translate | A key with a large loop, distinct from the Passwords app icon |
| Peek | Instant file preview (D168, D508) | Translate | Two eyes looking over a window sill |
| Workbench | Development environments in containers (D400, D409, D420) | Translate | A trestle bench with a low crossbar |

**Artwork under review.** T2374 compares the six new drawings at website and Settings sizes. Kit and Apps agreed on one SVG per feature under `kit/design/feature-icons/` once approved. Keep the filename stable and supply localized labels and accessible names outside the SVG.

**Name still open.** The focused agent mode (D89) will have its own English name in every language. Q600 and T2828 cover that choice. Keep “SkyDive” out of interface and marketing copy.

The owner on December 27, 2026

> Skydive is an OpenAI name. I called it that so that we know what we're trying to match, but we'll need a different name.

## 4. One-click design-round preview workflow

The owner, 2026-12-26: "When you want feedback on something, send a task to my inbox with a direct link that opens the local server and everything needed for me to see. We'll just need a system so that I don't have thousands of local servers running. Maybe a mix local-server + electron so that it opens a window with the website and on window close it closes the server too or something. The important thing is that I can quickly launch a preview without having to do any manual action, in the right worktree, and just provide feedback from there. Look at how we do it for desktop components."

- Mirrors [kit/docs/design-rounds.md](../kit/docs/design-rounds.md) and [14-task-board.md](14-task-board.md):
  - Task field: `preview: web <branch>: <route>` (implemented in `tools/task` and `tools/tasks` under `T1651`).
  - Launcher: `web/dev/preview-mac --task ID` (`T1650`), started directly by the Tasks app's **Open Preview** button.
  - Resolves the branch's worktree via `git worktree list`, starts its Vite / TanStack Start dev server on a free ephemeral `127.0.0.1` port inside a managed process group, opens a dedicated Electron window (`web/dev/preview-app/`, kept outside `web/package.json` with `ELECTRON_CACHE` and `userData` inside `build/`), and shows the live HMR site beside the task's `## Thread` feedback panel (plus desktop/mobile viewport presets and Light/Dark switch).
  - Closing the window — or force-killing it — terminates the entire dev server process group and updates `build/preview/<ID>/status.json` so zero local servers ever leak.

## 5. Reproducible light, dark, and localized screenshot pipeline

The owner, 2026-12-26: "Also, this website will rely on many screenshots from the actuall apps/OS. I think we need to build a pipeline that easily lets us regenerate all these so that we can always track the latest design, easily support light/dark mode, easily location the screenshots with the site. With the canvas system we already have the base bricks for this, but you may have to work with the kit coordinator to give you the exact tools to manage your own canvas that will reference real apps/components with mocked data and the tooling to get images out of that."

### Goal
Every app and desktop screenshot shown on the website is generated reproducibly from the **real native components and first-party apps** rendered by our own engine — never stale hand-cropped mockups — across:
- **Appearances:** Light and Dark (`*.light.*`, `*.dark.*`), switching automatically with the site's appearance.
- **Locales:** Matching the site's supported locales, driven by `@rouge-kit/intl` and localized fake-data fixtures (`<Fakes>`).
- **Density:** Scale 2 (Retina) source renders, compressed to web-ready formats (WebP/PNG) with explicit pixel dimensions in a generated TypeScript manifest for zero layout shift.

### Agreed architecture (coordinated with `kit-coordinator` and `apps-coordinator`, 2026-12-26)
1. **Marketing canvas entries (`tools/website-shots/`):** Dedicated workspace package beside `demo` and `prototypes` (leaving `apps/` strictly for shipped applications) that imports real screens/components from `apps/` and `kit/` over deterministic, localized `<Fakes>` data. Opts out of `kit-canvas`'s default workspace sidebar discovery via `"isListedInCanvas": false` in its `"kit"` block (`T1654`), while remaining directly runnable via `kit-canvas snapshot tools/website-shots`. Starting targets: `Files` and `Preview`.
2. **Headless capture command:** Uses `kit-canvas snapshot` / `kit/apps/canvas/dev/snapshot-mac` with `--scale 2`, emitting exact light and dark PNGs plus a JSON summary. Asset paths include `<locale>` from day one (`en` first, falling back to `en` where a locale shot is absent); full `--locale` rendering is tracked in `T1655` once stage 4 translation catalogs land under `T165`.
3. **Web asset pipeline (`web/scripts/sync-shots`):** Converts rendered PNGs to optimized web assets (WebP + fallback PNG where needed) under `web/public/shots/<locale>/<id>.<light|dark>.webp` (or imported assets), writes a typed `web/src/shots/manifest.ts` (dimensions, alt text keys, light/dark paths per locale), and renders via a shared `<ProductShot />` Tiwi component that swaps light/dark and locale cleanly.
4. **Regeneration cadence:** One command regenerates all website shots whenever visual changes land in `kit/` or `apps/`, keeping the website permanently in sync with the real OS look.

## 6. Standalone app sub-sites (decided 2026-12-26)

The owner, 2026-12-26: "Also: we'll publish some apps standalone. One will be the browser, Cosmos, another will be the Apple ecosystem support. So we'll need dedicated sub-websites for these (in a way that still belongs to the same identity, and makes it easy to find the main page, but still have their own color identify and work as standalone landing pages to download these other apps)."

- **First standalone sub-sites (`T1663`):**
  - **Cosmos:** Our standalone Chromium-based browser (Arc-style and Chrome-style layouts, cross-platform for Rouge, macOS, and Windows per `D69`).
  - **Tether:** Cross-device sharing and continuity. Review the standalone package name and compatibility wording before public launch.
  - **Future standalone apps:** Designed as a reusable sub-site pattern so additional standalone first-party apps (`D92`, such as Mail/Calendar) plug in cleanly.
- **Shared family identity, distinct product accent:**
  - Inherits the full Rouge foundation (`Inter`, `Commit Mono`, neutral `surface-1/2/3`, hairlines, radii, shadows, Base UI + Tiwi components, mobile-first layout, light/dark modes, and day-one localization).
  - Scopes each standalone product's own accent palette (`--color-accent`, `--color-accent-hover`, `--color-accent-active`, `--color-accent-tint`, `--color-focus-ring`, `--color-selection`, `--color-accent-ink`, `--color-on-accent`) via `data-product="<id>"` so each product has its own unmistakable visual character without breaking visual harmony with the OS site.
- **Easy discovery of the main OS page:**
  - Quiet family header linking back to the main OS site (`Rouge / Cosmos`) and consistent cross-links in the hero and footer ("Built by Rouge — also included in Rouge OS").
- **Standalone landing & download pages:**
  - Each sub-site works cleanly on its own as a product and download landing page (hero, feature showcase, platform download CTA, system requirements, FAQ).
  - Routed inside the same TanStack Start Cloudflare Worker (`web/`) so it works immediately via path routes (e.g., `/cosmos`) AND can later map cleanly to custom subdomains or standalone domains (`cosmos.<domain>`) at the Worker edge with zero code duplication.

## 7. Audience-specific landing pages (direction set 2026-12-26; page list in T1665)

The owner, 2026-12-26: "Let's also make sure we understand as part of the coms strategy WHO are potential users (advanced devs on one hand, but it's also the perfect OS for children, older folks, less technical users), and communicate to these people properly. Including landing pages. Like 'The free OS for Apple fans', 'The safe system for everyone in the family', 'Give old hardware a 2nd life', and so on." And clarifying the same day: "To be clear, these were examples of landing pages I gave. I count on you to do market research and properly identify where we should go."

The same underlying architecture serves both advanced developers and non-technical everyday users — so `web/` includes dedicated, localized audience landing pages (`T1665`) tailored to each reader's language (zero systems jargon on family, organization, and everyday pages, deep engineering rigor and RFD links on developer pages), always framing Rouge positively without calling any other company's product bad.

**Approved lineup (`T1665`, owner, 2026-12-27):**
- **Wave 1 (Stage 1, unblocked now):** `/for/developers`, `/for/apple-fans`, `/for/windows-switchers` (alongside standalone `/cosmos` in `T1663`).
- **Wave 1 (Stage 2, synchronized with OS `T1898` / `T1899`):** `/for/families` (aligned with `D434` parental controls once `T1899` settles) and `/for/organizations` (schools and less-technical organizations: immutable malware-resistant base, system-level passkey direction, native apps, and full offline capability — aligned with `D433` once `T1898` settles).
- **Wave 2 (staged behind backing OS/Kit features):** `/for/old-hardware` (behind non-TPM variant `D188` and USB installer), `/for/creators` (behind Display P3 `T529` and SMB/NAS `D169`), and `/for/gaming` (strict hold until OS `T1668` and Game Mode settle).

Audience pages are surfaced cleanly in the footer and a quiet home-page section (never crowding the primary top navigation bar), and every page goes through a live preview design round with full-viewport Electron visual audits before hardening.

## 8. Cross-area seams

- **OS (`os-coordinator`):**
  - Permanent zero-JS phone-friendly `/help` recovery route (`T1540`, `D425`, implemented in `T1712` at `4702f45ec`, path centralized in `BRAND.helpPath`) taking `?code=<CODE>` (`A`–`E` + optional version suffix) — ready to point at the final domain once `Q79` / `T1540` settles.
  - Early boot splash mark (`T217`, `D424`, landed at `1dc62072f` in `os/files/splash/make-splash`): uncompressed BMP, at most 640×480, black around it, never scaled on any screen (awaiting final owner brand mark; no public claims on the site yet).
  - `decisions/` front matter validated by `tools/decisions`; render read-only without editing records.
  - Decision/question number range `D600`–`D699` / `Q600`–`Q699` reserved in [open-questions.md](open-questions.md).
- **Kit (`kit-coordinator`):**
  - Source visual tokens from `kit/design/theme.css` and `kit/design/tokens.md` without drifting.
  - `T1651`: `preview: web <branch>: <route>` in `tools/task` and `tools/tasks`.
  - Canvas screenshot tooling: dedicated marketing canvas entry location (`tools/website-shots/`, `"isListedInCanvas": false` from `T1654`, wired in `T1653`) + `--locale` support in `kit-canvas snapshot` + approved desktop renders.
- **Apps (`apps-coordinator`):**
  - Source app scope from [17-first-party-apps.md](17-first-party-apps.md); coordinate approved sample-data `<Fakes>` fixtures and screen exports for marketing canvas entries.
  - Google OAuth verification (`T1951` under `T405`, `specs/19-adapters.md`, `D500`/`D503`): once `Q79` settles the permanent domain, `web/` publishes the verified domain, live public homepage, Privacy Policy (including Google API Services User Data Policy / Limited Use wording), and Terms of Service early so Apps can submit free Google OAuth verification ahead of launch.
  - **Protected video in Cosmos** (T1959, D69, D145). Under [D159](../decisions/D159-drm-launch-bar-and-first-steps.md), the owner applies to Google for a Widevine browser agreement once there is a public browser build. A copy running inside a signed development image alone does not meet that condition.
    - Branding confirms that `/cosmos` is live on the chosen domain (T1663). Apps confirms that a runnable signed preview using Kit’s Chromium engine is available to the public (T503, T1658).
    - Tell the owner when both are ready, aiming for four to six months before public beta. The owner can then apply and ask about certification for macOS and Windows. Keep playback claims off the page until the agreement is in place and the features have been tested.
- **Mac (`mac-coordinator`):**
  - Source Apple Silicon hardware status from `hardware/apple/hil/SUPPORT.md` and `D300`–`D399`; keep all hardware wire-protocol notes out of public pages (`D195`).

## 9. Open questions

- **Naming and permanent domain (`Q79`):** Brand name, domain, and permanent `/help` recovery URL (`T1540`).
- **Cloudflare deployment target (settled for now, `T1647`, 2026-12-27):** Owner chose option 3 — local `wrangler`/Vite dev and Electron previews only for now; wire remote Cloudflare Workers deployment later once the first home page design (`T1645`) is approved.
- **Website localization scope:** Which locales ship on the public website first and how URL routing (`/`, `/fr/`, `/ko/`, etc.) pairs with localized screenshots.
- **Screenshot storage in git vs. R2/assets:** Whether regenerated WebP shots live directly in `web/public/shots/` (small, self-contained git diffs) or in Cloudflare R2 / build artifacts once multiple locales multiply image count.
