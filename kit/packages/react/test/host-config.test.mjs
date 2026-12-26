// Everything React's reconciler may call on a renderer is there (T733). A function it calls and
// ours lacks is no error until the commit that needs it, and then it ends the app: a transition's
// did. So the installed reconciler's own files are read for every name they take from a host
// config, and each is in ours, or is never called, or is behind a feature ours says it lacks.
// A new version of React that asks for more fails here, by name.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/reconciler.ts", import.meta.url))],
  outfile: join(dir, "reconciler.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
const { hostConfig } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

// What cannot be reached, by the flag that says so. Before a name is added here, its calls in the
// reconciler are read: each is behind the flag, or behind a state that only the flag's feature makes.
const BEHIND = {
  // A tree copied at each commit; ours is changed in place (supportsMutation).
  supportsPersistence: [
    "cloneInstance", "createContainerChildSet", "appendChildToContainerChildSet", "finalizeContainerChildren", "replaceContainerChildren",
    "cloneHiddenInstance", "cloneHiddenTextInstance",
  ],
  // Taking over what a server rendered: there is no server, so no boundary waits for its HTML.
  supportsHydration: [
    "isSuspenseInstancePending", "isSuspenseInstanceFallback", "getSuspenseInstanceFallbackErrorDetails", "registerSuspenseInstanceRetry",
    "canHydrateFormStateMarker", "isFormStateMarkerMatching", "getNextHydratableSibling", "getNextHydratableSiblingAfterSingleton",
    "getFirstHydratableChild", "getFirstHydratableChildWithinContainer", "getFirstHydratableChildWithinActivityInstance",
    "getFirstHydratableChildWithinSuspenseInstance", "getFirstHydratableChildWithinSingleton", "canHydrateInstance",
    "canHydrateTextInstance", "canHydrateActivityInstance", "canHydrateSuspenseInstance", "hydrateInstance", "hydrateTextInstance",
    "hydrateActivityInstance", "hydrateSuspenseInstance", "getNextHydratableInstanceAfterActivityInstance",
    "getNextHydratableInstanceAfterSuspenseInstance", "commitHydratedInstance", "commitHydratedContainer",
    "commitHydratedActivityInstance", "commitHydratedSuspenseInstance", "finalizeHydratedChildren", "flushHydrationEvents",
    "clearSuspenseBoundary", "clearSuspenseBoundaryFromContainer", "hideDehydratedBoundary", "unhideDehydratedBoundary",
    "shouldDeleteUnhydratedTailInstances", "diffHydratedPropsForDevWarnings", "diffHydratedTextForDevWarnings",
    "describeHydratableInstanceForDevWarnings", "validateHydratableInstance", "validateHydratableTextInstance",
  ],
  // The page's style sheets, scripts and head.
  supportsResources: [
    "isHostHoistableType", "getHoistableRoot", "getResource", "acquireResource", "releaseResource", "hydrateHoistable", "mountHoistable",
    "unmountHoistable", "createHoistableInstance", "prepareToCommitHoistables", "mayResourceSuspendCommit", "preloadResource", "suspendResource",
  ],
  // The page's one html, head and body.
  supportsSingletons: ["resolveSingletonInstance", "acquireSingletonInstance", "releaseSingletonInstance", "isHostSingletonType", "isSingletonScope"],
  // React's own test selectors (createHasPseudoClassSelector and the like), which nobody calls here.
  supportsTestSelectors: [
    "findFiberRoot", "getBoundingRect", "getTextContent", "isHiddenSubtree", "matchAccessibilityRole", "setFocusIfFocusable", "setupIntersectionObserver",
  ],
};
const behind = Object.values(BEHIND).flat();

const cjs = join(dirname(createRequire(fileURLToPath(new URL("../src/reconciler.ts", import.meta.url))).resolve("react-reconciler/package.json")), "cjs");
for (const kind of ["development", "production"]) {
  const source = readFileSync(join(cjs, `react-reconciler.${kind}.js`), "utf8");
  const names = [...new Set([...source.matchAll(/\$\$\$config\.([\w$]+)/g)].map((m) => m[1]))];
  // A name that is read and put away once, at the load (`x = $$$config.x,` or `$$$config.x;`), and
  // is found nowhere else is never called.
  const count = (pattern) => [...source.matchAll(new RegExp(pattern, "g"))].length;
  const isUsed = (name) =>
    count(`(?<![.\\w$])${name}(?![\\w$])`) > 1 || count(`\\$\\$\\$config\\.${name}(?![\\w$])`) > 1 || count(`\\$\\$\\$config\\.${name}[,;]`) === 0;

  test(`every function the ${kind} reconciler may call is defined, or cannot be reached`, () => {
    assert.ok(names.length > 100 && names.includes("createInstance"), `the names are read (${names.length})`);
    const missing = names.filter((n) => !(n in hostConfig) && !(n in BEHIND) && !behind.includes(n) && isUsed(n));
    assert.deepEqual(missing, [], "called by the reconciler and not in hostConfig (src/reconciler.ts)");
  });

  test(`what is named as out of reach is still the ${kind} reconciler's, and its flag is off`, () => {
    assert.deepEqual([...Object.keys(BEHIND), ...behind].filter((n) => !names.includes(n)), [], "no longer asked for: take it off the list");
    assert.deepEqual(Object.keys(BEHIND).filter((flag) => hostConfig[flag]), [], "on in hostConfig: its functions are needed");
  });
}
