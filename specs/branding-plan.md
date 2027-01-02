# The Branding part's plan, in order

**Working plan, updated 2027-01-02.** The [website spec](39-website.md) records the owner's choices. The board holds the state of each task.

## First review

- **Home (T1645).** The fourth round showed the desktop but gave visitors little reason to switch. Get the owner's approval on the story, opening copy and section order before changing the design. Explain what Rouge is and what someone could do with it in everyday language. Leave the current preview in place. When design resumes, keep the header and laptop in view and give the text more room.
- **Cosmos (T1663).** Get the owner's approval on factual browser copy before adapting it for A, C or D. Explain how Cosmos handles open tabs and bookmarks. State performance targets clearly and give one example of a question an AI assistant could answer using selected pages. Keep tab placement secondary.
- **Feature names (T1675).** Apply [D600](../decisions/D600-feature-names-across-languages.md) across the site, guide and desktop. T2828 asks separately about the name for the focused agent mode (Q600). The owner can leave it open until there is a prototype.
- **Feature icons (T2374).** Six proposals are in the Settings example and tour. Keep their labels separate from the shared SVGs. Wait for visual approval before landing the artwork with Kit and Apps.
- **Repository gallery (T3247).** While the website awaits review, prepare a local preview of the root README with a rotating set of desktop and app screenshots. Include both appearances, a still view for reduced motion and a link to the full pictures in the repository. Get the owner’s approval in Tasks before changing the README.
- **Next.** Settle the home direction before adapting it for other audiences or building out the rest of the site. Leave the guide, audience pages and decision archive available for review on their own branches. Keep previews local under T1647.

The owner, 2026-12-26: "As the branding coordinator, you'll also be responsible for the public website for rouge. This will be in the monorepo, deployed as a cloudlfare worker. We'll use tanstack start as the framework, with Vite/React. We're still quite a ways to a release, but we need to start the work now so that we can iterate."

The owner, 2026-12-26, on scope: "To be clear: you'll be responsible for the public marketing website. A different coordinator will be responsible for the web services/account/cloud sync work. You might have to sync on some things, but for the most part that will be out of your hands."

The owner, 2026-12-26, on stack: "The tech stack is cloudflare/tanstack start/vite/react/tailwind/tiwi for the website."

The owner, 2026-12-26, on visual direction and structure: "One example of a well executed website: https://olo-desktop.com/ I like the user guide execution. But it's a completely different style. I think because of our OS design, we'll take inspiration from the pages Apple uses to list new OS features when they announce the betas at WWDC" And, clarifying the era the same day: "(I like the Apple's web design from 3-4 years ago more than the latest crop, to be clear)." And on feel and motion: "modern, futuristic, but not too heavy: I don't want full scroll hacking with 3D visuals. I prefer a straightforward scrolling page with delightful touches everywhere (except maybe for the user guide)."

Branding owns the visual identity and public pages under `web/`. Communications owns outreach and launch planning. Private materials stay out of this repository. Accounts, sync and hosted services belong to a separate team.

## Visual references for this round

The owner, 2026-12-28: "And yeah I think these classic Apple pages do a better job than the latest Golden Gate one."

- The archived [Ventura](https://web.archive.org/web/20220609203829/https://www.apple.com/macos/macos-ventura-preview/) and [Sonoma](https://web.archive.org/web/20230609231804/https://www.apple.com/macos/sonoma-preview/) previews show the desktop before the headline. Look at the change of scale from the whole screen to Widgets in Sonoma.
- Compare the feature sections in [iOS 16](https://web.archive.org/web/20220611221812/https://www.apple.com/ios/ios-16-preview/), [iOS 17](https://web.archive.org/web/20230610000210/https://www.apple.com/ios/ios-17-preview/) and [iPadOS 17](https://web.archive.org/web/20230609173130/https://www.apple.com/ipados/ipados-17-preview/) with the [current macOS page](https://www.apple.com/os/macos/). Archived media can be incomplete.

The owner also suggested [Ardia](https://ardia.dev/) for the website and Cosmos (2026-12-28, T1645 and T1663). Scroll from its opening landscape into the browser demo. The landscape stays in the selected tab as the sidebar comes into view. A hand-drawn circle points to the next tab to try.

For Cosmos, try keeping the same page in view as the visitor moves tabs from the side to the top. For the OS, show the desktop from the start and keep the same document recognizable through each action. These are ideas for the next round.

The owner suggested two more references on 2027-01-01 (T1645). Both let visitors try an idea right where the page introduces it.

- [Blood](https://blood-lang.org/) links highlighted words in the opening lines directly to demonstrations. In the [airlock example](https://blood-lang.org/#verify), switch between the bug and the fix and watch the same two doors. If we tell the rollback story, let visitors restart the laptop in the demo with the previous system version and find Saturday’s recording still there.
- [Bleed](https://bleed.build/) puts a movable glass drop over huge lettering. One short line explains the product. Below it, the headings double as controls for the editor view. For the Cosmos bookmark experiment (T1663), try “Tab open” and “Tab closed” above one browser window. Click the same Favorite to see the product you were looking at or the store’s homepage.

## Cross-area seams (recorded 2026-12-26)

- **OS (`os-coordinator`):**
  - Recovery `/help` page (`T1540`, `D425`): baked into signed OS images as a QR code and short URL, so its path and domain are permanent once shipped. Must render cleanly on phones with zero JavaScript and accept a short error code in the URL.
  - Early boot splash mark (`T217`, `D424`, landed at `1dc62072f` in `os/files/splash/make-splash`): uncompressed BMP, at most 640×480, black around it, never scaled on any screen (placeholder white disc until final owner mark; no public site claims yet).
  - `decisions/` front matter is checked by `tools/decisions`; read records as-is without editing record text for the site.
  - Public-disclosure limits: do not publish test-PC GPU or laptop timing/power figures until cleared, do not publish open security issues before their fix lands on `main`, and do not name who owns the second app catalogue.
- **Apps (`apps-coordinator`):** Use [17-first-party-apps.md](17-first-party-apps.md) for app scope; keep planned roles (`D537`, `Q536`) distinct from shipped features; coordinate approved sample-data screenshots before publishing.
- **Mac (`mac-coordinator`):** Apple Silicon decisions live in `D300`–`D399` and hardware status in `hardware/apple/hil/SUPPORT.md`. Per `D195`, keep all Apple hardware wire-protocol and MMIO observations strictly out of public repos and pages.
- **Web services / cloud (separate coordinator, future):** Owns accounts, cloud sync, and hosted backend services; coordinate domain/subdomain splits and any shared navigation links.

## What is on main

- T2934 brings [Commit Mono](../decisions/D492-commit-mono-is-the-monospace-font.md) to the website. Keep the shared font file and the fallback order from main when bringing in previews. Include the font in the next page measurements under T2122.
- T2697 and T2705 put the website and the Tasks preview runtime on the vendored Yarn 4.19.0 release under [D567](../decisions/D567-yarn-package-manager.md). CI checks both installs for warnings, runs Vitest and checks formatting, lint and types with Vite+. Keep the tooling from main when integrating a design preview.
- T2567 applies [D477](../decisions/D477-gpl3-with-permissive-kit-and-cla.md) to the website and its preview tool. The footer names the repository default and the Kit app framework license, and links to the full decision.
- T2122 keeps page copy with its route, avoids extra font downloads on the home, guide and decision pages and generates decision modules once per build.
- T1643 and T1644 provide the isolated `web/` workspace, its own lockfile and workflow, and the Cloudflare Workers build. The site uses TanStack Start, Vite, React, Tailwind, Tiwi and Base UI. The brand config and localized strings keep the working name replaceable while Q79 is open.
- T1650, T1651 and T2350 connect the Tasks app to the local web preview and design thread. T2375 and T2388 cover page previews and slow website starts. Hovering a link shows its destination in the lower left (T2547). T1653 supplies reproducible light and dark captures of Files and Preview.
- T1646 reads the decision records from git. The raw archive still needs editorial review before publication. T1712 serves phone recovery instructions without JavaScript.

## After the first review

1. Review the curated decision pages (T1669) and guide (T1649) against the chosen home direction. Keep the source records read-only.
2. Revisit the audience pages (T1665) and standalone products (T1663). Verify platform and availability claims with their owners. Check the localized labels against the [feature names](39-website.md#feature-names-and-icons).
3. Check the loading costs again when the preview routes join the site (T2122). The weekly performance and organization reviews were T2119 and T2120.
4. Revisit deployment after homepage approval. Check the permanent domain with OS, Apps and Communications before publishing links. Hardware pages follow measured results cleared for publication.
5. When the Cosmos page is live on the chosen domain and a signed browser preview is public, notify the owner about the Widevine application (T1959, [D159](../decisions/D159-drm-launch-bar-and-first-steps.md)).

## Design rounds

T2876 clarified the six December 30 review requests. The homepage and Cosmos threads contain the proposed text. Open Preview still shows the earlier designs until the owner approves the wording.

Use `tools/task preview ID --branch branding/… --route /…`. Only the owner opens the window. Inspect the rendered work offscreen, including phone widths, before posting an iteration. Record feedback in the task. Workflow checks and landing follow owner approval.

The T2073 comparison is historical. The last homepage and browser designs passed their reviews but the owner rejected both. For this round, judge the work against the rendered sources, the product decisions and the owner's feedback. Keep the concepts separate from production.
