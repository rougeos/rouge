// Text written outside a message (the proposal's question 14): an error in the component library,
// a warning in an app, nothing in a canvas entry or a test (unwrappedLevel).
import { test } from "node:test";
import assert from "node:assert/strict";
import { checkUnwrapped, unwrappedLevel } from "../src/transform.mjs";

const LIB = "/kit/packages/components/src/thing.tsx";
const APP = "/kit/apps/notes/src/notes.tsx";
const found = (code, id = LIB) => checkUnwrapped(code, id).map((d) => [d.level, d.message.split(" is not a message")[0]]);

test("the level is decided by where the file is", () => {
  assert.equal(unwrappedLevel(LIB), "error");
  assert.equal(unwrappedLevel(APP), "warning");
  assert.equal(unwrappedLevel("/kit/packages/components/src/Button.canvas.tsx"), undefined);
  assert.equal(unwrappedLevel("/kit/apps/tasks/src/tasks.canvas.tsx"), undefined);
  assert.equal(unwrappedLevel("/kit/packages/components/test/app/demo.tsx"), undefined);
  assert.equal(unwrappedLevel("/kit/apps/canvas/entries/lab.tsx"), undefined);
});

test("text with a letter, outside a message, is found: as a child, a string child, a text prop", () => {
  assert.deepEqual(found(`const A = () => <Label>Search</Label>;`), [["error", `The text "Search"`]]);
  assert.deepEqual(found(`const A = () => <Label>{"No Items"}</Label>;`), [["error", `The text "No Items"`]]);
  assert.deepEqual(found(`const A = () => <Field label="Name" placeholder={"Your name"} closeLabel={\`Close\`} />;`), [
    ["error", `label="Name"`], ["error", `placeholder="Your name"`], ["error", `closeLabel="Close"`],
  ]);
  assert.deepEqual(found(`const A = () => <><b>Bold</b> text</>;`), [["error", `The text "Bold"`], ["error", `The text "text"`]]);
  assert.deepEqual(found(`const A = () => <Label>Search</Label>;`, APP), [["warning", `The text "Search"`]]);
});

test("a message's text, data, symbols and props that are not text are not found", () => {
  const ok = [
    `import { Tr, t } from "@rouge-kit/intl"; const A = () => <Label><Tr>Search {name}</Tr></Label>;`,
    `import { t } from "@rouge-kit/intl"; const A = () => <Field label={t\`Name\`} />;`,
    `import { Tr, Plural } from "@rouge-kit/intl"; const A = () => <Tr><Plural value={n} one="# file" other="# files" /></Tr>;`,
    `import { Tr as T } from "@rouge-kit/intl"; const A = () => <Label><T>Search</T></Label>;`,
    `const A = () => <Label>{name}</Label>;`,
    `const A = () => <Label>{"⌘"} · 12</Label>;`,
    `const A = () => <Field testID="name-field" role="textbox" className="flex" variant="light" />;`,
    `const A = () => <Field label={name} title={\`\${a} b\`} />;`,
  ];
  for (const code of ok) assert.deepEqual(found(code), [], code);
});

test("a canvas entry and a test keep their own text", () => {
  assert.deepEqual(checkUnwrapped(`const A = () => <Label>Search</Label>;`, "/kit/packages/components/src/Lists.canvas.tsx"), []);
});
