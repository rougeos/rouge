# Public Website (`web/`)

The public website built with TanStack Start, Vite, React, Tailwind CSS v4, and Tiwi, deployed as a Cloudflare Worker.

`web/` has its own `package.json` and `package-lock.json`, intentionally isolated from the root npm workspace so website dependencies never affect `kit/` or base-system builds.

## Commands

Run all commands from `web/`:

```bash
npm ci
npm run dev        # local Vite + Cloudflare Workers dev server with HMR
npm run typecheck  # TypeScript check (tsc --noEmit)
npm run build      # production client + Cloudflare Worker bundle
npm run preview    # preview the built Worker locally in workerd
```

## Configuration

- `src/brand.ts` centralizes the product name, short copy, repository link, and placeholder domain so renaming stays a single-file change.
- `wrangler.jsonc` configures the Cloudflare Worker entry (`@tanstack/react-start/server-entry`), `nodejs_compat`, and observability.
- `src/styles/app.css` defines the light/dark surface, ink, hairline, and accent tokens aligned with `kit/design/tokens.md`.
- Components use `tiwi` (`tiwi.*` for HTML elements) following the `// Props.`, `// Style.`, `// Component.` structure in `kit/docs/component-style.md`.
