// Exercise the browser's command registry without opening a native window or running an engine.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const scratch = join(import.meta.dirname, "../../../build");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "cosmos-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "browser.mjs");
// No engine: each page is the made-up one, and what it is asked to load is kept.
const pages = {
  name: "pages",
  setup(build) {
    build.onResolve({ filter: /^\.\/useWebPage\.ts$/ }, () => ({ path: "pages", namespace: "pages" }));
    build.onLoad({ filter: /.*/, namespace: "pages" }, () => ({
      resolveDir: join(import.meta.dirname, "../../../kit/packages/web/src"),
      contents: `
        import { useState } from "react";
        import { fakeWebPage } from "./fakeWebPage.ts";
        export const useWebPage = () => useState(() => {
          const page = fakeWebPage();
          const go = page.go;
          page.go = (address) => { globalThis.cosmosLoads.push(address); go(address); };
          return page;
        })[0];`,
    }));
  },
};
await build({
  stdin: {
    contents: `
      export { Browser } from "./browser.tsx";
      export { resolveTyped, typedAddress, useBrowser } from "./useBrowser.ts";
      export { TextInput } from "@rouge-kit/components";
      export { CommandRegistry, CommandWindow } from "@rouge-kit/commands";
      export { fake, Fakes, native, WindowActionsContext } from "@rouge-kit/react";
      export { fakeWebPage } from "@rouge-kit/web";`,
    resolveDir: join(import.meta.dirname, "../src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: {
    js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);",
  },
  plugins: [pages, styleCompilerEsbuild()],
});
const bundled = await import(pathToFileURL(bundle).href);

test("Cosmos's menus and keys, and Quit with or without field focus", async (t) => {
  const {
    Browser,
    useBrowser,
    CommandWindow,
    fake,
    Fakes,
    native,
    WindowActionsContext,
    fakeWebPage,
  } = bundled;
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.mock.method(native, "publishCommands", () => {});
  const page = fakeWebPage();
  const fakes = [
    fake(useBrowser, () => ({ page, state: page.state, idleAddress: "", isInitiallyBlank: true })),
  ];
  const quit = t.mock.fn();
  const actions = { quit, close: assert.fail, isQuitByClose: false };
  const browser = createElement(Fakes, { fakes }, createElement(Browser, { testID: "cosmos" }));
  let tree;
  await act(() => {
    tree = create(createElement(WindowActionsContext, { value: actions }, browser));
  });
  t.after(async () => {
    await act(() => tree.unmount());
  });

  const { registry } = tree.root.findByType(CommandWindow).props;
  const { commands, menus } = registry.snapshot();
  assert.deepEqual(menus.map((m) => [m.title, m.items.map((i) => `${i.title} ${i.shortcut}`)]), [
    ["Cosmos", ["Quit Mod+Q"]],
    ["File", ["Open Location… Mod+L", "Close Window Mod+W"]],
    ["View", ["Reload Page Mod+R", "Stop Mod+."]],
    ["History", ["Back Mod+[", "Forward Mod+]"]],
  ]);
  assert.deepEqual(commands.find((c) => c.id === "app.quit")?.shortcuts, ["Mod+Q"]);
  const q = { key: "q", cmd: false, ctrl: false, alt: false, shift: false };
  const shortcut = { ...q, cmd: true, ctrl: registry.platform === "other" };
  assert.equal(registry.key(q), false);
  assert.equal(registry.key({ ...shortcut, shift: true }), false);
  assert.equal(quit.mock.callCount(), 0);
  assert.equal(registry.key(shortcut), true);
  assert.equal(quit.mock.callCount(), 1);
  await act(() => registry.setField({ can: ["paste"], edit: assert.fail }));
  assert.equal(registry.key(shortcut), true);
  assert.equal(quit.mock.callCount(), 2);

  // A canvas entry has no window actions and must leave its host's shortcut alone.
  await act(() => tree.update(createElement(WindowActionsContext, { value: undefined }, browser)));
  assert.equal(registry.key(shortcut), false);
  assert.equal(quit.mock.callCount(), 2);
});

// What is typed, and the address that is loaded for it. Without one, it is refused.
const TYPED = [
  ["http://example.com", "http://example.com/"],
  ["  HTTPS://Example.com/A b ", "https://example.com/A%20b"],
  ["https://intranet", "https://intranet/"],
  ["example.com", "https://example.com/"],
  [" Example.ORG ", "https://example.org/"],
  ["example.com.", "https://example.com./"],
  ["example.com/a/b?q=1#c", "https://example.com/a/b?q=1#c"],
  ["example.com?q=a@b", "https://example.com/?q=a@b"],
  ["example.com/@name", "https://example.com/@name"],
  ["example.com:8080", "https://example.com:8080/"],
  ["example.com:443/a", "https://example.com/a"],
  ["bücher.example", "https://xn--bcher-kva.example/"],
  ["192.168.1.10:3000/a", "https://192.168.1.10:3000/a"],
  ["[2001:db8::1]:8080", "https://[2001:db8::1]:8080/"],
  ["localhost", "http://localhost/"],
  ["LocalHost:3000/a?b#c", "http://localhost:3000/a?b#c"],
  ["localhost:443", "http://localhost:443/"],
  ["app.localhost:5173", "http://app.localhost:5173/"],
  ["127.0.0.1", "http://127.0.0.1/"],
  ["127.8.9.10:8000", "http://127.8.9.10:8000/"],
  ["[::1]", "http://[::1]/"],
  ["[::1]:8080/a", "http://[::1]:8080/a"],
  ["localhost.example.com", "https://localhost.example.com/"],
  ["", undefined],
  ["weather", undefined],
  ["weather today", undefined],
  ["what is example.com", undefined],
  ["example.com/a b", undefined],
  ["example.com\tb.com", undefined],
  ["intranet:8080", "http://intranet:8080/"],
  ["router", undefined],
  ["3.14", undefined],
  ["127.1", undefined],
  ["2130706433", undefined],
  ["999.1.1.1", undefined],
  ["::1", undefined],
  [".com", undefined],
  ["a..com", undefined],
  ["hello.", undefined],
  ["example.com:", undefined],
  ["example.com:99999", undefined],
  ["ex%61mple.com", undefined],
  ["//example.com", undefined],
  ["/etc/passwd", undefined],
  ["javascript:alert(1)", undefined],
  ["  JavaScript:alert('a.com')", undefined],
  ["javascript://example.com/%0Aalert(1)", undefined],
  ["FILE:///etc/passwd", undefined],
  ["data:text/html,<p>a.com</p>", undefined],
  ["about:blank", undefined],
  ["mailto:user@example.com", undefined],
  ["ftp://example.com", undefined],
  ["https:example.com", undefined],
  ["user@example.com", undefined],
  ["user:pass@example.com", undefined],
  ["@example.com", undefined],
  ["example.com\\@other.example", undefined],
  ["https://user:pass@example.com", undefined],
];

test("what a typed address loads", () => {
  for (const [typed, loaded] of TYPED) {
    assert.equal(bundled.typedAddress(typed), loaded, JSON.stringify(typed));
  }
});

// What is typed, and what is asked for: an address, the words of a search, or nothing (a refusal).
const search = (words) => ({ words });
const ASKED = [
  ["example.com", "https://example.com/"],
  ["  google.com ", "https://google.com/"],
  ["localhost:3000", "http://localhost:3000/"],
  ["[::1]", "http://[::1]/"],
  ["1.1.1.1", "https://1.1.1.1/"],
  ["https://example.com/@name", "https://example.com/@name"],
  // A last part that cannot be a top-level domain is not told apart: these open as addresses.
  ["notes.txt", "https://notes.txt/"],
  ["node.js", "https://node.js/"],
  ["weather", search("weather")],
  ["weather today", search("weather today")],
  ["how tall is a giraffe?", search("how tall is a giraffe?")],
  ["3.14", search("3.14")],
  ["127.1", search("127.1")],
  ["999.1.1.1", search("999.1.1.1")],
  ["what is 1.1.1.1 used for", search("what is 1.1.1.1 used for")],
  ["node.js tutorial", search("node.js tutorial")],
  ["what is example.com", search("what is example.com")],
  ["날씨", search("날씨")],
  ["Łódź & ß = 100% #1 + 2", search("Łódź & ß = 100% #1 + 2")],
  ["define: cat", search("define: cat")],
  ["define:cat", search("define:cat")],
  ["time 10:30", search("time 10:30")],
  ["C++: templates", search("C++: templates")],
  ["std::vector", search("std::vector")],
  ["javascript: closures", search("javascript: closures")],
  ["data: structures", search("data: structures")],
  ["site:example.com cats", search("site:example.com cats")],
  // Computers on the person's own network, by one name.
  ["intranet:8080", "http://intranet:8080/"],
  ["intranet:8080/status", "http://intranet:8080/status"],
  ["Intranet:65535", "http://intranet:65535/"],
  ["nas/photos", "http://nas/photos"],
  ["router/", "http://router/"],
  ["nas/users/a@b", "http://nas/users/a@b"],
  ["and/or", "http://and/or"],
  ["?and/or", search("and/or")],
  ["router", search("router")],
  ["10:30", search("10:30")],
  ["3/4", search("3/4")],
  ["1/2", search("1/2")],
  ["0x10/2", search("0x10/2")],
  ["C++/CLI", search("C++/CLI")],
  ["nas photos/2", search("nas photos/2")],
  ["chapter:intro", search("chapter:intro")],
  // Meant as an address, with a port that is none: not searched for.
  ["intranet:99999", undefined],
  ["intranet:0", undefined],
  ["intranet:80a/status", undefined],
  ["localhost:abc", undefined],
  ["localhost:", undefined],
  ["example.com:99999", undefined],
  ["192.168.1.1:abc", undefined],
  ["[::1]:abc", undefined],
  ["?localhost:abc", search("localhost:abc")],
  // A name or a password, or a known scheme, comes first.
  ["user@nas/photos", undefined],
  ["user:pass@intranet:8080", undefined],
  ["user:12/34@intranet", undefined],
  ["tel:123", undefined],
  ["ssh:22/a", undefined],
  ["@nasa", search("@nasa")],
  ["email user@example.com", search("email user@example.com")],
  ["read https://medium.com/@name today", search("read https://medium.com/@name today")],
  ["what is\r\n\ta  monad", search("what is a monad")],
  ["a".repeat(2048), search("a".repeat(2048))],
  ["?example.com", search("example.com")],
  ["? node.js", search("node.js")],
  ["?https://example.com", search("https://example.com")],
  ["", undefined],
  ["   ", undefined],
  ["?", undefined],
  ["a".repeat(2049), undefined],
  ["/etc/passwd", undefined],
  ["/home/someone/my notes", undefined],
  ["'/home/someone/notes'", undefined],
  ["~/notes", undefined],
  ["?~/notes", undefined],
  ["C:\\Users\\someone", undefined],
  ["\\\\server\\share", undefined],
  ["//example.com", undefined],
  ["file:///etc/passwd", undefined],
  ["FILE:/etc/passwd", undefined],
  ["?file:///etc/passwd", undefined],
  ["javascript:alert(1)", undefined],
  ["  JavaScript:alert('a b')", undefined],
  ["data:text/html,<p>a b</p>", undefined],
  ["about:blank", undefined],
  ["chrome://settings", undefined],
  ["mailto:user@example.com", undefined],
  ["tel:5550100", undefined],
  ["ftp://example.com", undefined],
  ["unknown://a b", undefined],
  ["https:example.com", undefined],
  ["http://", undefined],
  ["user@example.com", undefined],
  ["@example.com", undefined],
  ["user:pass@example.com", undefined],
  ["?user:pass@example.com", undefined],
  ["user:pa/ss@example.com", undefined],
  ["user:pa#ss?@intranet", undefined],
  ["example.com\\@other.example", undefined],
  ["https://user:pass@example.com", undefined],
  ["https://user:pa#ss@example.com", undefined],
  ["?https://user:pass@example.com", undefined],
  ["curl https://user:pass@example.com/a", undefined],
  ["git clone ssh://user@example.com", undefined],
  ["login user:pass@example.com", undefined],
  ["the key\nuser:pass@host", undefined],
];

test("what is typed opens, is searched for, or is refused", () => {
  for (const [typed, asked] of ASKED) {
    const answer = bundled.resolveTyped(typed);
    const label = JSON.stringify(typed);
    if (asked === undefined) {
      assert.deepEqual(answer, { kind: "refusal" }, label);
    } else if (typeof asked === "string") {
      assert.deepEqual(answer, { kind: "address", address: asked }, label);
    } else {
      assert.equal(answer.kind, "search", label);
      const url = new URL(answer.address);
      assert.equal(url.origin + url.pathname, "https://www.google.com/search", label);
      assert.deepEqual([...url.searchParams], [["q", asked.words]], label);
    }
  }
});

test("the field asks the page for the address, or says why not; other addresses stay strict", async (t) => {
  const { Browser, TextInput, native } = bundled;
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  globalThis.cosmosLoads = [];
  t.mock.method(native, "publishCommands", () => {});
  let tree;
  // A first address without a scheme is not taken for one.
  await act(() => { tree = create(createElement(Browser, { defaultAddress: "example.com", testID: "cosmos" })); });
  t.after(() => act(() => tree.unmount()));
  const field = () => tree.root.findByType(TextInput).props;
  assert.equal(field().value, "");
  const type = async (text) => {
    await act(() => field().onChange(text));
    await act(() => field().onSubmit(text));
  };
  await type("user:pass@example.com");
  assert.deepEqual(globalThis.cosmosLoads, []);
  assert.ok(field().error);
  assert.equal(field().value, "user:pass@example.com");
  await type("example.com");
  assert.deepEqual(globalThis.cosmosLoads, ["https://example.com/"]);
  assert.equal(field().error, undefined);
  assert.equal(field().value, "https://example.com/");
  await type("what is C++");
  assert.equal(globalThis.cosmosLoads.at(-1), "https://www.google.com/search?q=what+is+C%2B%2B");
  assert.equal(field().error, undefined);
});

// Each key under both choices of shortcut key (Command, and Control: `other`), and from the address
// field. A page that has the keyboard takes all of these but Quit's until Kit lets them out of the web
// view (kit/docs/web-view.md): nothing here, nor in window.py, says they reach the window from a page.
for (const platform of ["mac", "other"]) {
  test(`${platform}: the window's keys run what can run`, async (t) => {
    const { Browser, useBrowser, CommandWindow, CommandRegistry, fake, Fakes, native, WindowActionsContext, fakeWebPage } = bundled;
    t.mock.getter(CommandRegistry.prototype, "platform", () => platform);
    t.mock.method(native, "publishCommands", () => {});
    const ran = [];
    t.mock.method(native, "focus", () => ran.push("focus"));
    t.mock.method(native, "edit", (_node, edit) => ran.push(edit));
    const page = fakeWebPage();
    let state = { ...page.state, canGoBack: false, canGoForward: false, isLoading: false };
    const fakes = [fake(useBrowser, () => ({
      page, state, idleAddress: "", isInitiallyBlank: true,
      back: () => ran.push("back"), forward: () => ran.push("forward"),
      reload: () => ran.push("reload"), stop: () => ran.push("stop"),
    }))];
    const actions = { quit: () => ran.push("quit"), close: () => ran.push("close"), isQuitByClose: false };
    const draw = () => createElement(WindowActionsContext, { value: actions },
      createElement(Fakes, { fakes }, createElement(Browser, { testID: "cosmos" })));
    let tree;
    await act(() => {
      tree = create(draw(), { createNodeMock: (element) => element.type === "input" ? {} : null });
    });
    t.after(() => act(() => tree.unmount()));
    const { registry } = tree.root.findByType(CommandWindow).props;
    // The window's own actions, in place of the ones of a window behind a test's renderer.
    await act(() => registry.setWindowActions(actions));
    const press = async (key) => {
      let took;
      ran.length = 0;
      await act(() => { took = registry.key({ key, cmd: true, ctrl: platform === "other", alt: false, shift: false, repeat: false }); });
      return took ? ran.join() : undefined;
    };
    for (const isInField of [false, true]) {
      await act(() => registry.setField(isInField ? { can: ["paste"], edit: assert.fail } : undefined));
      assert.equal(await press("l"), "focus,selectAll");
      assert.equal(await press("w"), "close");
      assert.equal(await press("r"), "reload");
      for (const key of ["[", "]", "."]) assert.equal(await press(key), undefined, key);
    }
    state = { ...state, canGoBack: true, canGoForward: true, isLoading: true };
    await act(() => tree.update(draw()));
    assert.equal(await press("["), "back");
    assert.equal(await press("]"), "forward");
    assert.equal(await press("."), "stop");
    assert.equal(await press("r"), undefined, "nothing to reload while it loads");
  });
}
