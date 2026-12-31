// Row templates (src/template.ts): what a row function becomes. The rows here are shaped as the
// component library's are (styled components chosen by a field's value, nested three deep, parts
// shown for some records only, a glyph chosen by a field), and what each becomes is held to a
// recorded result (template.expected.json), so a change in how the walk is done cannot change
// what it makes. `node test/template.test.mjs --write` records it again.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { createElement as h } from "react";
import { capture, when } from "../src/template.ts";

// The props as the wire carries them, as the reconciler's toWire does for these props (it is
// not loaded here: its module needs the native host).
const toWire = (_type, p) => {
  const w = {};
  for (const [k, v] of Object.entries(p)) if (k !== "children" && v !== undefined && typeof v !== "function") w[k] = v;
  return w;
};

const EXPECTED = new URL("./template.expected.json", import.meta.url);

// Styled components as the library writes them: a variant prop chooses compiled classes. Each
// counts how often the walk calls it.
const calls = new Map();
const styled = (name, type, base, variants = {}) => {
  const C = ({ children, ...p }) => {
    calls.set(name, (calls.get(name) ?? 0) + 1);
    const tw = { ...base };
    const rest = {};
    for (const [k, v] of Object.entries(p)) {
      if (k.startsWith("$")) Object.assign(tw, variants[k]?.[String(v)] ?? {});
      else rest[k] = v;
    }
    return h(type, { ...rest, tw }, children);
  };
  C.displayName = name;
  return C;
};
const Outer = styled("Outer", "view", { w: "full" });
const Band = styled("Band", "view", { px: 4 }, { $band: { even: { bg: "a" }, odd: { bg: "b" } } });
const SELS = ["rest", "f1", "ft", "fm", "fb", "a1", "at", "am", "ab", "off"];
const Line = styled("Line", "view", { h: 7, px: 3, rounded: "md" }, { $sel: Object.fromEntries(SELS.map((s, i) => [s, { bg: `c${i}`, rt: i % 2 ? "md" : "none" }])) });
const Cursor = styled("Cursor", "view", { w: 1 }, { $cur: { true: { bg: "focus" }, false: {} } });
const Disc = styled("Disc", "view", { w: 6, h: 6 }, { $on: { true: { bg: "white" }, false: { bg: "accent" } } });
const Initials = styled("Initials", "text", { size: 12 }, { $on: { true: { fg: "accent" }, false: { fg: "white" } } });
const Title = styled("Title", "text", { size: 13 });
const Sub = styled("Sub", "text", { size: 12 }, { $on: { true: { fg: "white" }, false: { fg: "muted" } } });
// Present only for some values of a field.
const OnlyWhenSelected = ({ $sel, children }) => ($sel === "rest" || $sel === "off" ? null : h("view", { tw: { w: 2 } }, children));

const listRow = (r) =>
  h("view", { role: "none", style: { h: 28 } },
    h(Outer, { role: "none" },
      h(Band, { role: "none", $band: r.band.is("even", "odd") },
        h(Line, { $sel: r.sel.is(...SELS), role: "option", testID: `list-${r.key}`, "aria-label": r.name, "aria-selected": r.selected, onPress: () => {} },
          h(Cursor, { role: "none", $cur: r.cur }),
          when(r.hasIcon, h("view", { role: "none" }, h("icon", { glyph: r.glyph, stroke: 1.75 }))),
          when(r.hasAvatar, h(Disc, { role: "none", $on: r.onAccent }, h(Initials, { $on: r.onAccent }, r.avatar))),
          h("view", { role: "none" },
            h(Title, null, `${r.title}`),
            when(r.hasSubtitle, h(Sub, { $on: r.onAccent }, r.subtitle))),
          h(OnlyWhenSelected, { $sel: r.sel.is(...SELS) }, h("text", null, "•"))))));

const Icon = ({ $kind }) => h("icon", { glyph: $kind === "dir" ? "folder" : "file", filled: $kind === "dir" });
const fileRow = (r) =>
  h("view", { testID: `file-${r.id}`, onPress: () => {} },
    h(Icon, { $kind: r.kind.is("dir", "file") }),
    h("text", null, r.name),
    h("text", null, r.size.format("bytes")));

const ROWS = { list: listRow, files: fileRow };
const made = () => Object.fromEntries(Object.entries(ROWS).map(([k, row]) => {
  const c = capture(row, toWire);
  return [k, { root: c.root, handlers: c.handlers.length }];
}));

if (process.argv.includes("--write")) {
  writeFileSync(EXPECTED, JSON.stringify(made(), null, 1) + "\n");
} else {
  test("row templates are what they were recorded as", () => {
    const want = JSON.parse(readFileSync(EXPECTED, "utf8"));
    const got = JSON.parse(JSON.stringify(made()));
    for (const k of Object.keys(ROWS)) assert.deepEqual(got[k], want[k], k);
  });

  test("a part has a press, a held press and a secondary press, each with its own number", () => {
    const c = capture((r) => h("view", { onPress: () => "row" }, h("view", { testID: `cell-${r.id}`, onPress: () => "press", onLongPress: () => "held", onContextMenu: () => "menu" })), toWire);
    assert.deepEqual([c.root.on, c.root.children[0].on], [{ press: 0 }, { press: 1, longPress: 2, context: 3 }]);
    assert.deepEqual(c.handlers.map((f) => f()), ["row", "press", "held", "menu"]);
    assert.throws(() => capture(() => h("view", { onHoverIn: () => {} }), toWire), /only onPress, onLongPress and onContextMenu/);
  });

  test("a description follows a field, as a name does", () => {
    const c = capture((r) => h("view", { "aria-description": r.why }), toWire);
    assert.deepEqual(c.root.bind, { description: { f: "why" } });
  });

  test("named actions keep their names in the props and their handlers' numbers beside the press's", () => {
    const c = capture((r) => h("view", {
      "aria-disabled": r.state.eq("off"), onPress: () => "press",
      accessibleActions: [{ name: "Open", onInvoke: () => "open" }, { name: "Remove", onInvoke: () => "remove" }],
    }), toWire);
    assert.deepEqual(c.root.on, { press: 0, actions: [1, 2] });
    assert.deepEqual(c.handlers.map((f) => f()), ["press", "open", "remove"]);
    assert.deepEqual(c.root.bind, { disabled: { eq: [{ f: "state" }, { lit: "off" }] } });
  });

  test("a named action may depend on a field, and keeps its place and its name", () => {
    const action = (isDisabled) => ({ name: "Open", isDisabled, onInvoke: () => "open" });
    const row = (first) => capture((r) => h("view", { accessibleActions: [first(r), { name: "Remove", onInvoke: () => "remove" }] }), toWire).root;
    const said = (root) => [root.props.accessibleActions.map((a) => a.isDisabled), root.on.actions, root.bind];
    assert.deepEqual(said(row((r) => action(r.isShut))), [[false, undefined], [0, 1], { actionsDisabled: [{ f: "isShut" }, null] }]);
    assert.deepEqual(said(row(() => action(true))), [[true, undefined], [0, 1], undefined], "never offered: no field is read");
  });

  test("a part inside another `when`, or shown for some values only, is shown where both hold", () => {
    const part = h("view", { tw: { w: 2 } });
    const shown = (row) => capture(row, toWire).root.children[0].bind.shown;
    const inside = (own) => ({ case: { not: { f: "isOpen" } }, cases: { false: own }, else: { lit: false } });
    assert.deepEqual(shown((r) => h("view", null, when(r.isOpen, part))), { f: "isOpen" });
    assert.deepEqual(shown((r) => h("view", null, when(r.isOpen, when(r.hasIcon, part)))), inside({ f: "hasIcon" }));
    const alone = shown((r) => h("view", null, h(OnlyWhenSelected, { $sel: r.sel.is(...SELS) })));
    assert.deepEqual(shown((r) => h("view", null, when(r.isOpen, h(OnlyWhenSelected, { $sel: r.sel.is(...SELS) })))), inside(alone));
  });
  test("a part under a variant is made once, not once per value", () => {
    // Before T075 the walk made every part again for every value of every variant above it:
    // the cursor, under the band's 2 values and the line's 10, was made 20 times.
    calls.clear();
    capture(listRow, toWire);
    assert.equal(calls.get("Line"), SELS.length);
    assert.equal(calls.get("Cursor"), 2);
    assert.equal(calls.get("Title"), 1);
  });
}
