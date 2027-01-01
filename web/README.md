# Public Website (`web/`)

The public website built with TanStack Start, Vite, React, Tailwind CSS v4, Tiwi, and Base UI (`@base-ui/react`), deployed as a Cloudflare Worker.

The website and the Electron preview runtime in `dev/preview-app/` each have
their own `package.json` and `yarn.lock`, independent of the root workspace.
Both use the Yarn 4.19.0 release in `.yarn/releases/` ([D567](../decisions/D567-yarn-package-manager.md)).
Vite+ manages Node 26.15.1 through `.node-version` locally and in CI.
The `./yarn` launcher runs the checked-in Yarn with that Node version.
No global Yarn installation is needed.

## License

The website and its local preview tool use [GNU GPL version 3 only](LICENSE)
(`GPL-3.0-only`), the repository default. The Kit app framework and the
OS service interface files (`os/**/*.varlink`) are available under either
MIT or Apache 2.0 (`MIT OR Apache-2.0`). Third-party components retain their
own licenses. [D477](../decisions/D477-gpl3-with-permissive-kit-and-cla.md)
explains the exceptions and supersedes D122.

## Commands

Run all commands from `web/`:

```bash
./yarn install --immutable
./yarn generate:rfds # regenerate src/generated/ RFD index & detail modules from ../decisions/
./yarn dev           # local Vite + Cloudflare Workers dev server with HMR (watches ../decisions/)
./yarn check:tokens  # verify web/src/styles/app.css stays aligned with kit/design/theme.css
./yarn test:help     # run the recovery code tests with Vitest
./yarn vp check      # format, lint and type checks after generating the RFDs
./yarn typecheck     # regenerate RFDs + TypeScript check (tsc --noEmit)
./yarn build         # regenerate RFDs + production client + Cloudflare Worker bundle
./yarn preview       # preview the built Worker locally in workerd
```

Pin dependencies to exact versions. Both projects use `node_modules` and
disable install scripts by default. Only esbuild and workerd may run build
scripts. CI rejects any warning from either immutable install. To check the
runtime separately, run `../../yarn install --immutable` in `dev/preview-app/`.
The preview launcher downloads Electron on demand under `build/`.

The Vite plugin generates decision pages on startup and on each build.
It also watches the source records during development. CI runs
`./yarn check:types` after the build to reuse that output. For a standalone
type check use `./yarn typecheck`, which regenerates the records first.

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

Hover over a link in the page to see its destination in the lower-left corner.
Long addresses end in an ellipsis. The label disappears when you leave the link.
With the preview runtime already set up, run the offline link check from the repository root.

```sh
node web/dev/test-preview-links.cjs
```

## Architecture & Conventions

- **Brand config (`src/brand.ts`):** Centralizes the product name, repository URL, placeholder domain, worker name, and navigation link structure so renaming under Q79 is a single-file change.
- **Design tokens (`src/styles/app.css`)** come from `kit/design/theme.css` and `kit/design/tokens.md`. The site switches themes with CSS `light-dark(...)` and `data-appearance="light" | "dark"` (`src/lib/appearance.ts`).
- **Fonts** are served by the site. Inter comes from `@fontsource-variable/inter`. For code, the site uses the same [Commit Mono file as Kit](../kit/fonts/README.md) for regular and italic text. For missing characters, the browser tries Noto Sans Mono and then DejaVu Sans Mono if installed.
- **Localization** lives in `src/i18n/`. Keep shared text and page metadata in `messages/en.ts`. Import each page’s typed translation hook directly from its own module in `messages/` so the browser only loads that page’s copy. The locale provider supplies the current language and localized paths.
- **Components (`src/components/`):** Every component follows the `// Props.`, `// Style.`, `// Component.` structure from `kit/docs/component-style.md` (one component per lower-camel-case file, `readonly` prop interfaces, predicate booleans, all styling via named Tiwi components). Interactive primitives wrap `@base-ui/react` via `tiwi(BaseUIPrimitive)`.
- **Worker config (`wrangler.jsonc`):** Configures `@tanstack/react-start/server-entry`, `nodejs_compat`, and observability.
