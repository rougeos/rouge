# Website Shots (`@rouge-kit/website-shots`)

Dedicated marketing canvas entries that render **real first-party apps and native components**
over deterministic, localized `<Fakes>` fixtures for the public website (`web/`).

This package sets `"kit": { "isListedInCanvas": false }` in `package.json` so `kit-canvas` omits
these entries from default workspace discovery while `kit-canvas snapshot kit/apps/website-shots`
renders them directly.

## Regenerating website screenshots

From `web/`:

```sh
npm run shots:generate
```

That runs `kit/apps/canvas/dev/snapshot-mac kit/apps/website-shots --scale 2` (or `kit-canvas snapshot`
on Linux), converts the light and dark Retina renders into optimized assets under
`web/public/shots/<locale>/`, and updates the typed manifest at `web/src/shots/manifest.ts`.

To verify all manifest entries and asset dimensions without re-rendering:

```sh
npm run check:shots
```

## Adding a new marketing shot

1. Confirm the target app or component has settled its design review with its area coordinator.
2. Add a new `src/<name>.canvas.tsx` entry that imports the **real** component directly from
   `apps/` or `kit/` — never copy app UI code into this package.
3. Wrap the component in `<Fakes>` with deterministic, invented sample data structured by locale
   using `resolveShotLocale()` from `src/locale.ts` (ready for `--locale` once translation catalogs
   land under T1655). Never use real personal names, third-party trademarks, or external image files.
4. Give the entry `group: "Website"` and a clean sentence-case title matching the desired shot ID
   (for example `"Files"` -> `files`, `"Preview"` -> `preview`).
5. Run `npm run shots:generate` and `npm run check:shots` from `web/`, then inspect both the light
   and dark renders before committing.
