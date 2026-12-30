// The window's report (the inspect interface's `window` request, docs/backend.md): each field the
// backend writes is one the checks know (T1140). The behaviour checks read the report from a real
// window, late in a run; a branch that added a field was told so there, 16 to 34 minutes after its
// push, on seven branches in three days. Here it is told from the source, with nothing built:
//
//   node --test kit/packages/inspect/test/windowReport.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const KIT = new URL("../../../", import.meta.url);
const read = (path) => readFileSync(new URL(path, KIT), "utf8");

// Each field, and the check that judges what it says: a file that reads the field by its name.
const JUDGED_BY = {
  titleBar: "../tools/tasks/test/behaviour.py",
  frameless: "packages/components/test/shape.py",
  shaped: "packages/components/test/shape.py",
  shape: "packages/components/test/shape.py",
  material: "packages/components/test/material.py",
  controls: "../tools/tasks/test/mac_window.py",
  closable: "packages/components/test/lifetime.py",
  minimizable: "packages/components/test/lifetime.py",
  buttons: "packages/components/test/window_controls_mac.py",
  fullScreen: "../tools/tasks/test/mac_window.py",
  drawnOn: "packages/components/test/drawn_on.py",
  inactive: "packages/components/test/overlay_surfaces.py",
  id: "packages/components/test/description.py",
  title: "packages/components/test/description.py",
  windows: "packages/components/test/several_windows.py",
  windowPictures: "../desktop/apps/shell-dock/test/dock.py",
};

/** The text from the first `opening` after `start` to the bracket that closes it. */
function body(source, start, opening) {
  const at = source.indexOf(start);
  const from = at < 0 ? -1 : source.indexOf(opening, at);
  assert.ok(from >= 0, `no \`${start}\` with \`${opening}\` in the source: the report is written elsewhere now, and this test must read it there`);
  let depth = 0;
  for (const m of source.slice(from).matchAll(/"(?:\\.|[^"\\])*"|\/\/.*|[{}]/g)) {
    if (m[0] === "{") depth++;
    if (m[0] === "}" && --depth === 0) return source.slice(from + opening.length, from + m.index);
  }
  assert.fail(`\`${start}\` has no end`);
}

/** The keys of a `json!` object's own level, not those of the objects in it. */
function keys(object) {
  const found = [];
  let depth = 0;
  for (const m of object.matchAll(/"((?:\\.|[^"\\])*)"(\s*:)?|\/\/.*|[{}[\]()]/g)) {
    if ("{[(".includes(m[0])) depth++;
    else if ("}])".includes(m[0])) depth--;
    else if (depth === 0 && m[2]) found.push(m[1]);
  }
  return found;
}

/** The report's fields: the object `window::report` makes, and what the request adds to it. */
function written(windowRs, inspectRs) {
  const made = keys(body(windowRs, "pub(crate) fn report(", "json!({"));
  const added = [...body(inspectRs, "fn window(&self", "{").matchAll(/\.insert\(\s*"(\w+)"/g)].map((m) => m[1]);
  return [...made, ...added];
}

const WINDOW = read("crates/backend-rune/src/window.rs");
const INSPECT = read("crates/backend-rune/src/inspect.rs");

function unknown(fields) {
  const missing = fields.filter((f) => !(f in JUDGED_BY));
  return missing.length === 0 ? undefined
    : `the window's report has ${missing.map((f) => `\`${f}\``).join(", ")}, which no check knows: name it in JUDGED_BY (packages/inspect/test/windowReport.test.mjs) with the check that judges it, and in the \`window\` request of docs/backend.md`;
}

test("every field of the window's report is known, with the check that judges it", () => {
  const fields = written(WINDOW, INSPECT);
  assert.equal(unknown(fields), undefined);
  assert.deepEqual(Object.keys(JUDGED_BY).filter((f) => !fields.includes(f)), [], "JUDGED_BY names a field the report no longer has");
});

test("a field added to the report is told, wherever it is added", () => {
  const made = WINDOW.replace('"frameless": frameless(),', '"frameless": frameless(),\n        "added": { "inside": 1 },');
  assert.match(unknown(written(made, INSPECT)), /`added`.* which no check knows/);
  const inserted = INSPECT.replace('o.insert("inactive"', 'o.insert("added".into(), json!(1));\n                o.insert("inactive"');
  assert.match(unknown(written(WINDOW, inserted)), /`added`.* which no check knows/);
});

test("the check named for a field reads it", () => {
  const unread = Object.entries(JUDGED_BY).filter(([field, path]) => !read(path).includes(`"${field}"`));
  assert.deepEqual(unread, []);
});

test("the inspect interface's page names every field", () => {
  const row = read("docs/backend.md").split("\n").find((l) => l.startsWith('| `{"op":"window"}` |')) ?? "";
  assert.deepEqual(Object.keys(JUDGED_BY).filter((f) => !row.includes(`\`${f}\``)), []);
});
