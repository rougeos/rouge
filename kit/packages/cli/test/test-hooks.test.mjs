// The behaviour checks' hooks (the `test-hooks` cargo feature: KIT_QUIET_FOR_MS,
// KIT_HOLD_BEFORE_RELEASE_MS, KIT_TEST_PANIC_IN_CALL, KIT_TEST_DEFERRED_ENDS, KIT_TEST_SLOW_ROOT_MS,
// KIT_TEST_FOREIGN_COMM, KIT_TEST_MIME_DIR, KIT_TEST_SLOW_STAT_MS, KIT_TEST_TAKEN_AFTER,
// KIT_TEST_SERVING_ENDS, KIT_TEST_LATE_CALL, KIT_TEST_OWN_USERNS, KIT_TEST_IMAGE_UNITS,
// KIT_TEST_OWN_UNIT, KIT_TEST_LOADED_WITHIN_MS, KIT_TEST_ROOT, KIT_TEST_HOLD_BEFORE_SEND_MS,
// KIT_TEST_ANSWERS_HELD, KIT_TEST_OWNER_UNCHECKED, KIT_TEST_UNIT_WITHIN_MS, KIT_TEST_PRESS_TOKEN,
// KIT_TEST_LATE_ANSWER, KIT_TEST_SHAPE_FAILS, KIT_TEST_SHAPE_VERSION, KIT_TEST_HOLD_CLOSING,
// KIT_TEST_PASSWORD_SOCKET, KIT_TEST_HOLD_SHARES, KIT_TEST_HANG, KIT_TEST_HANG_TICK_MS,
// KIT_TEST_LATE_LEAVE, KIT_TEST_APPS_SOCKET, and the native call testSurface) are built into the checks' native module only, never into the image's (T558).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

test("the image's build of the native module does not name the checks' hooks", () => {
  const element = read("../../../../os/elements/kit/node-host.bst");
  const builds = element.split("\n").filter((l) => /cargo build\b.*-p kit-node-host/.test(l));
  assert.equal(builds.length, 1, "one cargo build line of kit-node-host in os/elements/kit/node-host.bst");
  assert.match(builds[0], /--no-default-features/);
  assert.doesNotMatch(element, /test-hooks/);
});

// Without it a menu that leaves its window does not open on the image at all (T2213).
test("the image's build of the native module names the menus' surfaces and the spelling", () => {
  const element = read("../../../../os/elements/kit/node-host.bst");
  const build = element.split("\n").find((l) => /cargo build\b.*-p kit-node-host/.test(l));
  // The list, or the element's variable that holds it (T2811).
  const said = build.match(/--features[= ]["']?(%\{[a-z-]+\}|[a-z,-]+)/)?.[1] ?? "";
  const variable = said.match(/^%\{(.+)\}$/)?.[1];
  const list = variable ? element.match(new RegExp(`^  ${variable}: ([a-z,-]+)$`, "m"))?.[1] ?? "" : said;
  const features = list.split(",");
  assert.ok(features.includes("overlay-surfaces"), `overlay-surfaces in ${features}`);
  assert.ok(features.includes("hunspell"), `hunspell in ${features}`);
});

test("no crate turns the hooks on by default", () => {
  for (const crate of ["core", "backend-rune", "node-host"]) {
    const manifest = read(`../../../crates/${crate}/Cargo.toml`);
    const defaults = manifest.match(/^default = \[(.*)\]$/m)?.[1] ?? "";
    assert.doesNotMatch(defaults, /test-hooks/, `${crate}'s default features`);
    // Only another crate's hooks turn on a crate's hooks.
    for (const line of manifest.split("\n").filter((l) => l.includes("test-hooks") && !l.startsWith("#"))) {
      assert.match(line, /^test-hooks = \[("kit-[a-z-]+\/test-hooks")?\]$/, `${crate}: ${line}`);
    }
  }
});

test("the checks' build is the only place that asks for them", () => {
  const suite = read("../../../tests/ci/suite.sh");
  // The test hooks first, then any of our own crates' features the checks need (T535:
  // kit-backend-rune/overlay-surfaces), quoted as one word when there are several.
  assert.match(suite, /KIT_ADDON_FEATURES=(test-hooks|'test-hooks( kit-[a-z-]+\/[a-z-]+)+') crates\/node-host\/build-addon\.sh/);
});
