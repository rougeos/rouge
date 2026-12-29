// The sign-in window (T2161): the address it opens and shows, the name it shows, and its life as the
// controller has it (src/useSignIn.ts) over a made-up service, setting and lock. No page is loaded.
import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import * as React from "react";
import { act, create as render } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "../..");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const STAND_INS = {
  "@rouge-kit/system": `
    export { cleaned, isolated } from ${JSON.stringify(join(kit, "packages/system/src/strangerName.ts"))};
    export const network = globalThis.signIn.network;
    export const networkSettings = "settings";
    export const useNearbyNetworks = () => ({ nearby: { kind: "looking" } });
    export const useSystemValue = (source) => source === "settings" ? globalThis.signIn.settings : globalThis.signIn.read;`,
  "@rouge-kit/react": `export const controller = (hook) => hook; export const usePassword = () => ({});`,
  "@rouge-kit/shell-notices": `export const tellJoinFailed = () => {};`,
  "@rouge-kit/shell-feed": `export const watchLocked = (listener) => globalThis.signIn.watchLocked(listener);`,
  "@rouge-kit/intl": `export const t = () => "";`,
};
const bundle = async (name, ...more) => {
  await build({
    stdin: { contents: [name, ...more].map((one) => `export * from "./src/${one}.ts";`).join(""), resolveDir: app },
    outfile: join(dir, `${name}.mjs`),
    bundle: true,
    platform: "node",
    format: "esm",
    external: ["react", "react/*"],
    plugins: [{
      name: "stand-ins",
      setup: (on) => {
        on.onResolve({ filter: /^@rouge-kit\/(system|react|shell-feed|shell-notices|intl)$/ }, (it) => ({ path: it.path, namespace: "stand-in" }));
        on.onLoad({ filter: /.*/, namespace: "stand-in" }, (it) => ({ contents: STAND_INS[it.path], loader: "js", resolveDir: kit }));
      },
    }],
    logLevel: "error",
  });
  return pathToFileURL(join(dir, `${name}.mjs`)).href;
};
globalThis.signIn = { network: {} };
const { signInAddress, shownAddress } = await import(await bundle("signInAddress"));
const { signInName } = await import(await bundle("signInName"));
const controllerAt = await bundle("useSignIn", "signInAsk", "useWifi");

const NOBODYS = "http://192.0.2.1/";

test("only http with an address in numbers is opened", () => {
  for (const good of ["http://203.0.113.7/", "http://203.0.113.7", "http://[2001:db8::7]/", "http://[::ffff:192.0.2.9]/"]) {
    assert.equal(signInAddress(good), good);
  }
  const bad = [
    undefined, "", "https://203.0.113.7/", "HTTP://203.0.113.7/", "ftp://203.0.113.7/", "file:///etc/passwd", "javascript:alert(1)",
    "http://example.com/", "http://localhost/", "http://127.1/", "http://2130706433/", "http://0x7f.0.0.1/", "http://010.0.0.1/",
    "http://256.0.0.1/", "http://203.0.113.7.example.com/", "http://user@203.0.113.7/", "http://203.0.113.7@example.com/",
    "http://203.0.113.7:8080/", "http://203.0.113.7/login", "http://203.0.113.7/?a=b", "http://203.0.113.7/#a",
    " http://203.0.113.7/", "http://203.0.113.7/\n", "http://2001:db8::7/", "http://[fe80::1%eth0]/", "http://[example.com]/",
    `http://[${"0:".repeat(40)}1]/`,
  ];
  for (const text of bad) assert.equal(signInAddress(text), NOBODYS, String(text));
});

test("only a remote numeric address is opened, in whatever way it is written", () => {
  const own = Object.values(process.getBuiltinModule("node:os").networkInterfaces()).flat()
    .filter((one) => !one.address.includes("%"))
    .map((one) => (one.family === "IPv4" ? `http://${one.address}/` : `http://[${one.address}]/`));
  const near = [
    "127.0.0.1", "127.255.255.254", "0.0.0.0", "0.1.2.3", "[::1]", "[::]", "[0:0:0:0:0:0:0:1]", "[0000::0001]",
    "[::ffff:127.0.0.1]", "[::ffff:7f00:1]", "[0:0:0:0:0:ffff:127.0.0.1]", "[::ffff:0.0.0.0]", "[::127.0.0.1]",
    "[::7f00:1]", "[::ffff:0:127.0.0.1]", "[64:ff9b::127.0.0.1]", "[64:ff9b::7f00:1]", "[64:ff9b::0.0.0.0]",
  ];
  // Short, octal, hex and one-number forms: a URL parser reads each as this computer or nobody.
  const short = ["127.1", "127.0.1", "2130706433", "017700000001", "0177.0.0.1", "0x7f.1", "0x7f000001", "0", "0.0"];
  for (const host of short) assert.match(URL.parse(`http://${host}/`).hostname, /^(127\.0\.0\.1|0\.0\.0\.0)$/, host);
  for (const text of [...[...near, ...short].map((host) => `http://${host}/`), ...own]) assert.equal(signInAddress(text), NOBODYS, text);
  // The same forms of another computer are not refused for their form.
  for (const good of ["http://10.0.0.1/", "http://192.168.77.201/", "http://169.254.7.9/", "http://[64:ff9b::203.0.113.7]/", "http://[fd00::203.0.113.7]/"]) {
    assert.equal(signInAddress(good), good);
  }
});

test("a page's address is shown as its scheme and host, and a long host by its end", () => {
  assert.equal(shownAddress("http://bank.example@evil.example/bank.example?x=1"), "http://evil.example");
  assert.equal(shownAddress("https://Portal.Example:8443/a/b"), "https://portal.example:8443");
  assert.equal(shownAddress("http://[2001:db8::7]/"), "http://[2001:db8::7]");
  // Letters that look like others are shown as what they are.
  assert.equal(shownAddress("http://\u0430pple.example/"), "http://xn--pple-43d.example");
  const long = shownAddress(`http://bank.example.${"a.".repeat(80)}evil.example/`);
  assert.ok(long.startsWith("http://…") && long.endsWith(".evil.example") && long.length === "http://".length + 64, long);
  for (const other of ["", "nonsense", "data:text/html,hello", "about:blank", "javascript:alert(1)", "file:///etc/passwd"]) {
    assert.equal(shownAddress(other), undefined, other);
  }
});

test("a network's name is one short line that cannot turn the writing around", () => {
  const inside = (name) => signInName(name)?.slice(1, -1);
  assert.equal(signInName("Cafe"), "\u2068Cafe\u2069");
  assert.equal(inside(" Free\n\tWi-Fi\u2028here\u0007 "), "Free Wi-Fi here");
  assert.equal(inside("a\u202Eb\u2066c\u2069d\u200Fe\u061Cf"), "abcdef");
  assert.equal(inside("Ca\u200Bf\uFEFFe\u{E0041}\u00AD"), "Cafe");
  // The joiner that makes one emoji of two stays.
  assert.equal(inside("\u{1F469}\u200D\u{1F4BB}"), "\u{1F469}\u200D\u{1F4BB}");
  assert.equal(inside("\u{1F600}".repeat(100)), `${"\u{1F600}".repeat(39)}…`);
  for (const empty of ["", "   ", "\u202E\u200B\n", "\u200D"]) assert.equal(signInName(empty), undefined);
});

const wifiState = (more, name = "Cafe") => ({
  kind: "value",
  value: {
    internet: "signIn", isChecked: true, signInPage: "http://203.0.113.7/", cable: "unplugged",
    wifi: { isOn: true, joined: { name: { text: name, bytes: name }, security: "open" } }, ...more,
  },
});
const unchecked = (name) => wifiState({ internet: "unknown", isChecked: false, signInPage: undefined }, name);
const offline = { kind: "value", value: { internet: "offline", isChecked: false, cable: "none", wifi: { isOn: true } } };

/** The controller over stand-ins. `lock`: what the feed says at the start. */
async function start(t, read, { lock = false, isCheckOn = true } = {}) {
  const made = {
    read,
    settings: { kind: "value", value: { isSignInCheckOn: isCheckOn } },
    checks: 0,
    listener: undefined,
    watchLocked: (listener) => {
      made.listener = listener;
      return { now: lock ?? undefined, stop: () => { made.listener = undefined; } };
    },
    network: { state: "state", checkInternet: () => { made.checks += 1; return Promise.resolve({ kind: "done" }); } },
  };
  globalThis.signIn = made;
  const { useSignIn, useOpenSignIn, useWifi } = await import(`${controllerAt}?${Math.random()}`);
  let shown;
  let open;
  let isMenuOpen = false;
  const Menu = () => { useWifi(isMenuOpen); return null; };
  const Probe = () => { shown = useSignIn(); open = useOpenSignIn(); return React.createElement(Menu); };
  let root;
  await act(async () => { root = render(React.createElement(Probe)); });
  // Also after a check that failed: a timer left behind would keep the run from ending.
  t.after(() => act(async () => { root.unmount(); }));
  const again = () => act(async () => { root.update(React.createElement(Probe)); });
  return {
    made,
    page: () => shown.page,
    name: () => shown.name,
    become: async (state) => { made.read = state; await again(); },
    close: () => act(async () => { shown.close(); }),
    isOffered: () => open !== undefined,
    reopen: () => act(async () => { open(); }),
    menu: async (isOpen) => { isMenuOpen = isOpen; await again(); },
    lock: (isLocked) => act(async () => { made.listener(isLocked); }),
    set: async (isOn) => { made.settings = { kind: "value", value: { isSignInCheckOn: isOn } }; await again(); },
  };
}

const PAGE = "http://203.0.113.7/";

test("it opens by itself when a sign-in is wanted, and closes when the network no longer asks", async (t) => {
  const it = await start(t, offline);
  assert.equal(it.page(), undefined);
  await it.become(unchecked());
  assert.equal(it.page(), undefined);
  await it.become(wifiState());
  assert.equal(it.page(), PAGE);
  assert.equal(it.name(), "Cafe");
  await it.become(wifiState({ internet: "noInternet" }));
  assert.equal(it.page(), undefined);
  // Once for each join: the same one asking again brings nothing.
  await it.become(wifiState());
  assert.equal(it.page(), undefined);
});

test("closed by the person, it stays closed for that join, and the next join has its own", async (t) => {
  const it = await start(t, wifiState());
  await it.close();
  assert.equal(it.page(), undefined);
  await it.become(wifiState());
  await it.become({ kind: "unknown" });
  await it.become(wifiState({ signInPage: "http://203.0.113.8/" }));
  assert.equal(it.page(), undefined, "the same join");
  // The same network again: the service takes away what it had found.
  await it.become(unchecked());
  await it.become(wifiState());
  assert.equal(it.page(), PAGE);
  await it.close();
  // Another network, also where no reading in between showed it unchecked.
  await it.become(wifiState({}, "Station"));
  assert.equal(it.page(), PAGE);
  await it.close();
  await it.become(offline);
  await it.become(wifiState({}, "Station"));
  assert.equal(it.page(), PAGE);
});

test("the address stays as it was opened, and one that is not the service's kind is not opened", async (t) => {
  const it = await start(t, wifiState({ signInPage: "http://evil.example/" }));
  assert.equal(it.page(), NOBODYS);
  await it.become(wifiState({ signInPage: PAGE }));
  assert.equal(it.page(), NOBODYS);
});

test("a cable has no name, and a reading that is not known leaves the window", async (t) => {
  const it = await start(t, wifiState({ cable: "joined", wifi: undefined }));
  assert.equal(it.page(), PAGE);
  assert.equal(it.name(), undefined);
  await it.become({ kind: "unknown" });
  assert.equal(it.page(), PAGE);
  await it.become({ kind: "noService" });
  assert.equal(it.page(), undefined);
});

test("with the person's choice off, or not known, nothing opens and nothing is asked", async (t) => {
  const off = await start(t, wifiState(), { isCheckOn: false });
  assert.equal(off.page(), undefined);
  await off.become(unchecked());
  assert.equal(off.made.checks, 0);
  off.made.settings = { kind: "unknown" };
  await off.become(wifiState());
  assert.equal(off.page(), undefined);
  assert.equal(off.made.checks, 0);
  await off.set(true);
  assert.equal(off.page(), PAGE);
});

test("the network is asked once after each join, and every 5 seconds while the window is open", async (t) => {
  mock.timers.enable({ apis: ["setInterval"] });
  try {
    const it = await start(t, offline);
    assert.equal(it.made.checks, 0);
    await it.become(unchecked());
    await it.become(unchecked());
    assert.equal(it.made.checks, 1);
    await act(async () => mock.timers.tick(60_000));
    assert.equal(it.made.checks, 1, "nothing by the clock without a window");
    await it.become(unchecked("Station"));
    assert.equal(it.made.checks, 2);
    await it.become(wifiState({}, "Station"));
    await act(async () => mock.timers.tick(4999));
    assert.equal(it.made.checks, 2);
    await act(async () => mock.timers.tick(1));
    assert.equal(it.made.checks, 3);
    await act(async () => mock.timers.tick(5000));
    assert.equal(it.made.checks, 4);
    await it.close();
    await act(async () => mock.timers.tick(60_000));
    assert.equal(it.made.checks, 4, "closed");
  } finally {
    mock.timers.reset();
  }
});

test("while the screen is locked, or before the feed has said, nothing is asked", async (t) => {
  mock.timers.enable({ apis: ["setInterval"] });
  try {
    for (const lock of [true, null]) {
      const it = await start(t, unchecked(), { lock });
      assert.equal(it.made.checks, 0);
      await it.lock(false);
      assert.equal(it.made.checks, 1);
      await it.lock(true);
      await it.become(wifiState());
      await act(async () => mock.timers.tick(60_000));
      assert.equal(it.made.checks, 1);
    }
  } finally {
    mock.timers.reset();
  }
});

test("one \"not known\" leaves the window, and one that stays closes it", async (t) => {
  mock.timers.enable({ apis: ["setInterval", "setTimeout"] });
  try {
    const it = await start(t, wifiState());
    await it.become(wifiState({ internet: "unknown", signInPage: undefined }));
    assert.equal(it.page(), PAGE);
    await act(async () => mock.timers.tick(9999));
    await it.become(wifiState());
    await act(async () => mock.timers.tick(60_000));
    assert.equal(it.page(), PAGE, "asked again in time");
    await it.become(wifiState({ internet: "unknown", signInPage: undefined }));
    await act(async () => mock.timers.tick(9999));
    assert.equal(it.page(), PAGE);
    await act(async () => mock.timers.tick(1));
    assert.equal(it.page(), undefined);
  } finally {
    mock.timers.reset();
  }
});

test("a closed window can be opened again for the same join, while the network asks", async (t) => {
  const it = await start(t, wifiState());
  assert.equal(it.isOffered(), false, "it is open");
  await it.close();
  assert.equal(it.isOffered(), true);
  await it.reopen();
  assert.equal(it.page(), PAGE);
  assert.equal(it.isOffered(), false);
  await it.close();
  await it.lock(true);
  assert.equal(it.isOffered(), false, "locked");
  await it.lock(false);
  await it.set(false);
  assert.equal(it.isOffered(), false, "switched off by the person");
  await it.set(true);
  for (const state of [wifiState({ internet: "online" }), unchecked(), offline, { kind: "unknown" }]) {
    await it.become(state);
    assert.equal(it.isOffered(), false, JSON.stringify(state));
  }
});

test("opening the network list has the network asked again, only while a window can be opened", async (t) => {
  const it = await start(t, wifiState());
  await it.menu(true);
  await it.menu(false);
  assert.equal(it.made.checks, 0, "the window is open and asks by itself");
  await it.close();
  assert.equal(it.made.checks, 0, "the list is closed");
  await it.menu(true);
  assert.equal(it.made.checks, 1);
  await it.become(wifiState());
  assert.equal(it.made.checks, 1, "once for each opening");
  await it.menu(false);
  await it.menu(true);
  assert.equal(it.made.checks, 2);
  await it.menu(false);
  await it.become(wifiState({ internet: "online" }));
  await it.menu(true);
  assert.equal(it.made.checks, 2);
});
