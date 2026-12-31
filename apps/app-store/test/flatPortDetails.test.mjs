import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = join(import.meta.dirname, "..");
const scratch = join(app, "../../build");
await mkdir(scratch, { recursive: true });
const dir = await mkdtemp(join(scratch, "store-flatport-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "details.mjs");
await build({
  stdin: {
    contents: `export { FlatPortDetails } from "./src/flatPortDetails.tsx";
      export { setLanguage } from "@rouge-kit/intl";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
const { FlatPortDetails, setLanguage } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const strict = { wayland: "native", sandbox: "strict", disclosures: [] };
const tested = { tier: "silver", version: "3.84.1", date: "2026-01-01", architectures: ["x86_64"] };

function report(t) {
  let tree;
  t.after(() => act(() => tree.unmount()));
  return async validation => {
    const element = createElement(FlatPortDetails, { validation });
    await act(async () => {
      if (tree) {
        tree.update(element);
      } else {
        tree = create(element);
      }
    });
    return tree.root.findAllByType("text").map(node => node.children.join("")).join("\n");
  };
}

test("the last hardware test keeps its calendar day, version and only the tested architectures", async t => {
  const { TZ, LC_ALL } = process.env;
  t.after(() => {
    for (const [key, value] of Object.entries({ TZ, LC_ALL })) {
      if (value === undefined) {
        delete process.env[key];
      } else {
        process.env[key] = value;
      }
    }
  });
  process.env.TZ = "America/Los_Angeles";
  process.env.LC_ALL = "en_US.UTF-8";
  const render = report(t);
  const single = await render({ ...strict, tested });
  assert.match(single, /Flatport Report\nIn its last hardware test \(Jan 1, 2026\), Flatport rated version 3\.84\.1 Silver on x86_64\./);
  assert.doesNotMatch(single, /aarch64|this build|your device|Disclosures/);
  for (const tier of ["gold", "compatible"]) {
    const both = await render({ ...strict, tested: { ...tested, tier, architectures: ["x86_64", "aarch64"] } });
    assert.ok(both.includes(tier === "gold" ? "Gold on x86_64 and aarch64" : "Compatible on x86_64 and aarch64"));
  }
});

test("an offer without a test result loses the rating but retains display and sandbox information", async t => {
  const render = report(t);
  await render({ ...strict, tested });
  const missing = await render({ ...strict, tested: { ...tested, architectures: [] } });
  assert.doesNotMatch(missing, /Silver/);
  const pending = await render(strict);
  assert.match(pending, /Native Wayland · Strict sandbox/);
  assert.doesNotMatch(pending, /Gold|Silver|Compatible|3\.84\.1|x86_64|2026|Disclosures/);
});

test("Flatport disclosures are localized independently of permissions and publisher confirmation", async t => {
  const render = report(t);
  const validation = {
    wayland: "xwayland-required", sandbox: "disclosed", tested,
    disclosures: [
      "secret-service-keyring", "documents-folder-access", "pictures-folder-access", "videos-folder-access",
      "music-folder-access", "media-folders-access", "direct-camera-v4l2", "usb-license-dongle",
      "xwayland-required", "proprietary-extra-data",
    ],
  };
  const text = await render(validation);
  assert.match(text, /Requires XWayland · Sandbox with disclosed exceptions/);
  assert.equal(text.match(/XWayland/g).length, 1);
  assert.match(text, /Disclosures.*keyring.*Documents.*Pictures.*Videos.*Music.*media folder.*camera.*V4L2.*USB license key.*proprietary data/);
  assert.doesNotMatch(text, /permission|publisher|granted|unrecognized|folder-access|extra-data/i);
  setLanguage("pseudo-long");
  t.after(() => setLanguage("en"));
  const localized = await render(validation);
  assert.match(localized, /3\.84\.1.*x86_64/);
  assert.doesNotMatch(localized, /Report|hardware test|Silver|Requires|sandbox|Disclosures|keyring|access|license key|proprietary data/);
});
