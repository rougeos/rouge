# The Branding part's plan, in order

**Status: the working plan of the branding coordinator, set on 2026-12-26 after the owner's direction below. It is an order of work, not a set of decisions; it changes as bricks land. The full website vision, design guidelines, preview workflow, and screenshot pipeline live in [39-website.md](39-website.md). The board (`tasks/`) holds each item's state.**

The owner, 2026-12-26: "As the branding coordinator, you'll also be responsible for the public website for rouge. This will be in the monorepo, deployed as a cloudlfare worker. We'll use tanstack start as the framework, with Vite/React. We're still quite a ways to a release, but we need to start the work now so that we can iterate."

The owner, 2026-12-26, on scope: "To be clear: you'll be responsible for the public marketing website. A different coordinator will be responsible for the web services/account/cloud sync work. You might have to sync on some things, but for the most part that will be out of your hands."

The owner, 2026-12-26, on stack: "The tech stack is cloudflare/tanstack start/vite/react/tailwind/tiwi for the website."

The owner, 2026-12-26, on visual direction and structure: "One example of a well executed website: https://olo-desktop.com/ I like the user guide execution. But it's a completely different style. I think because of our OS design, we'll take inspiration from the pages Apple uses to list new OS features when they announce the betas at WWDC" And, clarifying the era the same day: "(I like the Apple's web design from 3-4 years ago more than the latest crop, to be clear)." And on feel and motion: "modern, futuristic, but not too heavy: I don't want full scroll hacking with 3D visuals. I prefer a straightforward scrolling page with delightful touches everywhere (except maybe for the user guide)."

So the public part of this area delivers the **public marketing website** under `web/` in this repository: TanStack Start on Vite, React, Tailwind CSS, and Tiwi, deployed to Cloudflare Workers, sharing the project's visual language ([kit/design/tokens.md](../kit/design/tokens.md)) and rendering live project records directly from the repository (`decisions/`). Its editorial and layout direction draws on Apple's 2022–2023 WWDC OS preview / beta feature pages (crisp typography, calm neutral bento highlight cards, sharp visual focal points, scannable multi-column feature breakdowns — matching `D63`'s pre-Liquid-Glass clarity), paired with a thorough, cleanly navigable User Guide modeled on `olo-desktop.com`'s guide execution in our own visual style. User accounts, cloud sync, backups, and web services belong to a separate coordinator; this area coordinates with them only at shared seams (domain/subdomain routing, links, and any marketing-side signup hooks). Communications strategy and non-public launch materials remain in their separate private repository.

One test decides what comes next: **does it get a real, deployable site live early so the owner can iterate on design and content in seconds?**

## Cross-area seams (recorded 2026-12-26)

- **OS (`os-coordinator`):**
  - Recovery `/help` page (`T1540`, `D425`): baked into signed OS images as a QR code and short URL, so its path and domain are permanent once shipped. Must render cleanly on phones with zero JavaScript and accept a short error code in the URL.
  - Early boot splash mark (`T217`, `D424`): 200 to 320 px uncompressed mark on black, never scaled.
  - `decisions/` front matter is checked by `tools/decisions`; read records as-is without editing record text for the site.
  - Public-disclosure limits: do not publish test-PC GPU or laptop timing/power figures until cleared, do not publish open security issues before their fix lands on `main`, and do not name who owns the second app catalogue.
- **Apps (`apps-coordinator`):** Use [17-first-party-apps.md](17-first-party-apps.md) for app scope; keep planned roles (`D537`, `Q536`) distinct from shipped features; coordinate approved sample-data screenshots before publishing.
- **Mac (`mac-coordinator`):** Apple Silicon decisions live in `D300`–`D399` and hardware status in `hardware/apple/hil/SUPPORT.md`. Per `D195`, keep all Apple hardware wire-protocol and MMIO observations strictly out of public repos and pages.
- **Web services / cloud (separate coordinator, future):** Owns accounts, cloud sync, and hosted backend services; coordinate domain/subdomain splits and any shared navigation links.

## What stands today

- `web/` is live on `main` with TanStack Start, Vite 8, React 19, Tailwind v4, Tiwi 4, Base UI, and Cloudflare Workers (`wrangler`), verified on every push by `.github/workflows/web.yml` without touching root `lock-check.mjs`.
- All 103 shared design tokens from [kit/design/theme.css](../kit/design/theme.css) are ported and checked by `npm run check:tokens`, with self-hosted `Inter Variable` + `Fira Code Variable`, light/dark appearance switching, mobile-first shell, Base UI + Tiwi wrappers, centralized brand config (`web/src/brand.ts`), and SSR-safe day-one localization (`web/src/i18n/`).
- Over 150 decision records already exist in `decisions/` (`tools/decisions` checks their front matter and index), ready to drive the public RFD portal directly from git.
- Naming and domain selection remain open (`Q79`), so copy, brand mark, and domain references are kept centralized in `web/src/brand.ts` and `web/src/i18n/messages/`.

## The bricks, in order

| # | Brick | Why it is a brick | Task | State |
| --- | --- | --- | --- | --- |
| 1 | `web/` scaffold on TanStack Start + Vite + React + Cloudflare Workers (`wrangler`), isolated from `kit/`'s workspace lock check, with a lightweight `web.yml` CI check and local/preview loop | Nothing visual can be iterated on or deployed without a working build, local preview, and Worker bundle | T1643 | **done** (2026-12-26, `467a977d3`): TanStack Start, Vite 8, React 19, Tailwind v4, Tiwi 4, Wrangler 4, `.github/workflows/web.yml` green in 25 s, root lock-check untouched |
| 1b | One-click web preview window (`web/dev/preview-mac`, Electron + auto-closing Vite dev server + right-hand thread panel), paired with `web` preview kind in `tools/task` and Tasks app (`kit` T1651) | Lets the owner click Open Preview directly in Tasks, see HMR changes in the branch's worktree, reply in the thread, and close the server automatically on window close | T1650 (with kit T1651) | **done** (2026-12-26, `5eb6b6016`): `web/dev/preview-mac` + isolated Electron 45 host, auto-closing Vite process group on close & SIGKILL, live Thread panel, Mac cache hygiene verified; `kit` T1651 landing today |
| 1c | Cloudflare Worker deployment target and staging/production preview workflow | Decides where live previews and production deploy once the scaffold builds | T1647 | waiting on the owner (non-blocking) |
| 2 | Shared web design tokens & base shell: light/dark appearance, typography (`Inter`, `Fira Code`), surfaces, hairlines, spacing, header/footer navigation, Base UI + Tiwi wrappers, day-one localization, and a single centralized brand-name config | Every page needs the same quiet, dense, neutral look as the OS and clean renameability while `Q79` stays open | T1644 | **done** (2026-12-26, `48235bfe0`): 103 tokens verified against `kit/design/theme.css`, self-hosted variable fonts, SSR-safe appearance & `i18n/`, mobile-first shell & editorial primitives, Base UI wrapped with Tiwi |
| 2b | Reproducible light, dark, and localized app/OS screenshot pipeline via `kit-canvas` (`snapshot-mac` / `kit-canvas snapshot`, localized `<Fakes>`, WebP asset manifest, `<ProductShot />` Tiwi component) | Keeps every website screenshot permanently aligned with the real OS/apps look across light/dark and locales with one regeneration command | T1653 | queued (coordinating seam with `kit-coordinator` and `apps-coordinator`) |
| 3 | Home page & OS feature showcase (design round with the owner via `tools/task preview --web ...`): Apple 2022–2023 WWDC OS preview layout (straightforward scroll, delightful touches, no 3D scroll-jacking, bento highlights, scannable feature breakdown), honest pre-release status, and links into the guide and RFD archive | Gives the project a real public face early so copy and visual direction can be refined across multiple rounds | T1645 | queued |
| 4 | Public RFD portal (`/rfds` and `/rfds/:id`): reads `decisions/D*.md` at build time, with search, status/area filters, clean typography, and links to specs | Delivers on the Oxide-style public decision-records goal in `AGENTS.md` with zero manual duplication | T1646 | in progress (branch `branding/t1646-rfd-portal`) |
| 5 | User Guide (`/guide`): thorough, cleanly navigable guide modeled on `olo-desktop.com`'s guide execution in Rouge's own visual style | Explains the OS mental model (three folders, updates/rollback, permissions, snapshots/backup, containers, agents) clearly to prospective users | T1649 | queued |
| 5b | Standalone product sub-sites (**Cosmos** browser + **Apple ecosystem support**): reusable `ProductShell` with shared Rouge family nav back to the main OS site, per-product `data-product` accent color identity, standalone download landing pages, and path/subdomain routing on the same Cloudflare Worker | Lets standalone apps ship with their own distinct color identity and download experience while reinforcing the main OS brand | T1663 | queued |
| 5c | Audience-specific landing pages (market-researched lineup in `T1665`: Wave 1 proposed `/for/developers`, `/for/apple-fans`, `/for/windows-switchers`, `/for/families`; Wave 2 `/for/old-hardware`, `/for/sovereign`, `/for/creators`): plain-language, localized pages tailored to each reader | Ensures the site targets the highest-leverage late-2026 switcher waves without burying non-technical readers in jargon or triggering compatibility cliffs | T1665 | waiting on owner sign-off (research in `T1665`) |
| 6 | Ecosystem, recovery & proof pages (iterated as each area reaches real-hardware proof): zero-JS phone `/help` recovery route (`T1540`), App Framework (`kit`), Certified Hardware & Sleep Leaderboard ([27-certification.md](27-certification.md)), Compatibility/Sync, and Press/Media kit | Turns measured engineering milestones and permanent OS recovery links into clear public pages | TBD | later |

## Rules for `web/`

- **Isolated dependencies.** `web/` keeps its own `package.json` and `package-lock.json`, outside the root workspace in `package.json`, so website upgrades never interfere with `kit/`'s native reconciler, `lock-check.mjs`, or BuildStream image builds.
- **Isolated CI.** `.github/workflows/web.yml` runs only on changes under `web/**` (and `decisions/**` once the RFD portal reads them) and never triggers OS, Kit, or Desktop workflows.
- **Design rounds first.** Visual layouts and page designs go through preview rounds with the owner (`tools/task preview ID --page "<name>" --url ...`) before hardening and landing.
- **Public-repo hygiene.** No secrets, personal details, private preview URLs, or local paths in tracked files. Brand name and domain strings come from one config file until `Q79` is settled.
- **Weekly reviews.** Once `web/` has landed, schedule a weekly performance review (bundle size, Worker cold/warm latency, Lighthouse/Core Web Vitals, build time) and a weekly organization review of `web/`.
