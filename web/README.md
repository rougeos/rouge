# Public Website (`web/`)

The public website built with TanStack Start, Vite, React, Tailwind CSS v4, Tiwi, and Base UI (`@base-ui/react`), deployed as a Cloudflare Worker.

`web/` has its own `package.json` and `package-lock.json`, intentionally isolated from the root npm workspace so website dependencies never affect `kit/` or base-system builds.

## Commands

Run all commands from `web/`:

```bash
npm ci
npm run generate:rfds # regenerate src/generated/ RFD index & detail modules from ../decisions/
npm run dev           # local Vite + Cloudflare Workers dev server with HMR (watches ../decisions/)
npm run check:tokens  # verify web/src/styles/app.css stays aligned with kit/design/theme.css
npm run typecheck     # regenerate RFDs + TypeScript check (tsc --noEmit)
npm run build         # regenerate RFDs + production client + Cloudflare Worker bundle
npm run preview       # preview the built Worker locally in workerd
```

## Task previews on macOS

The Tasks app uses `web/dev/preview-mac --task ID` for both website branches
and pages. The Electron window keeps the task thread beside the preview. Tasks opens a
page on claude.ai in the default browser instead, where the person is signed in.

For a page, the task contains only a public name. The launcher reads that task’s
entry from the main checkout’s untracked `build/preview/targets.json`.

- An HTTPS `url` opens directly. The launcher starts no server.
- A `devServer` object takes precedence over `url`. Set `cwd` to the absolute
  directory of a trusted project. The optional `route` defaults to `/`.
  The project must already have `node_modules/.bin/vite`. The launcher runs
  that executable on a free loopback port and stops its process group on exit.

Keep the directory and URL out of the task. Setting a new address with
`tools/task preview --page` replaces the private entry, including any `devServer`.
Run `node web/dev/test-page-preview.mjs` from the repository root for the
off-screen lifecycle check with a temporary board and an offline HTTPS fixture.
Add `--slow-start` to exercise a 44-second startup followed by a 3-second render.

Local previews give Vite two minutes for the first page response. The launcher
allows three minutes in total after starting Electron. If opening a page takes a
long time, check `build/preview/<task>/preview.log` for the time to connect to
Vite and the time to receive its first response. Both are measured from the
start of the readiness check.

## Architecture & Conventions

- **Brand config (`src/brand.ts`):** Centralizes the product name, repository URL, placeholder domain, worker name, and navigation link structure so renaming under Q79 is a single-file change.
- **Design tokens (`src/styles/app.css`):** Full light/dark token set sourced from `kit/design/theme.css` and `kit/design/tokens.md`, switched via native CSS `light-dark(...)` and `data-appearance="light" | "dark"` (`src/lib/appearance.ts`). Self-hosts `Inter` and `Fira Code` via `@fontsource-variable/*` with zero third-party font requests.
- **Localization (`src/i18n/`):** Lightweight, SSR-safe localization foundation (`SUPPORTED_LOCALES`, typed message keys in `src/i18n/messages/en.ts`, `LocaleProvider`, `useLocale`, `useTranslations`, and path prefix helpers ready for additional locales).
- **Components (`src/components/`):** Every component follows the `// Props.`, `// Style.`, `// Component.` structure from `kit/docs/component-style.md` (one component per lower-camel-case file, `readonly` prop interfaces, predicate booleans, all styling via named Tiwi components). Interactive primitives wrap `@base-ui/react` via `tiwi(BaseUIPrimitive)`.
- **Worker config (`wrangler.jsonc`):** Configures `@tanstack/react-start/server-entry`, `nodejs_compat`, and observability.
