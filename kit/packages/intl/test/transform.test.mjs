// The build's transform (src/transform.mjs): each `<Tr>` and `t` becomes a message value with its
// id, its English in MF2 and its named values (D217), on a table of cases. The cases cover what
// the proposal's section 3 writes and the kinds of case Lingui's own macro tests cover (text and
// its whitespace, values, elements, plurals, ordinals, choices, nesting, ids and contexts, the
// function forms, aliases and shadowing); where we differ from Lingui on purpose (named values,
// named tags, choices lifted to the top), the case says what we do.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { messageId, transformIntl } from "../src/transform.mjs";

const HEAD = `import { Tr, t, Plural, Select, Ordinal, plural, select, ordinal } from "@rouge-kit/intl";\n`;
const run = (body, head = HEAD) => transformIntl(head + body, "case.tsx");
const one = (body, head) => {
  const out = run(body, head);
  assert.deepEqual(out.diagnostics.filter((d) => d.level === "error"), [], body);
  assert.equal(out.messages.length, 1, body);
  return out.messages[0];
};
const fails = (body, pattern, head) => {
  const out = run(body, head);
  assert.ok(out.diagnostics.some((d) => d.level === "error" && pattern.test(d.message)), `${body}\n  expected an error matching ${pattern}, got ${JSON.stringify(out.diagnostics)}`);
};

const FILES = ".input {$count :integer}\n.match $count\n0 {{No files selected}}\none {{{$count} file selected}}\n* {{{$count} files selected}}";

test("the id: base64url of sha256 of the message, U+001F and the context, 8 characters", () => {
  const expected = (m, c = "") => createHash("sha256").update(m + "\u001F" + c).digest("base64url").slice(0, 8);
  assert.equal(messageId("Welcome back"), expected("Welcome back"));
  assert.equal(messageId("Open", "verb"), expected("Open", "verb"));
  assert.notEqual(messageId("Open", "verb"), messageId("Open", "state"));
  assert.equal(messageId("Welcome back").length, 8);
});

const CASES = [
  // Plain text, and its whitespace as React renders it.
  ["plain text", `<Title><Tr>Welcome back</Tr></Title>`, { message: "Welcome back" }],
  ["lines collapse into one, as React's JSX text does", `<Tr>\n    Press the button\n    to continue\n  </Tr>`, { message: "Press the button to continue" }],
  ["an explicit space and a string literal", `<Tr>Hello{" "}<Key>world</Key>{"!"}</Tr>`, { message: "Hello {#key}world{/key}!", elements: { key: "<Key />" } }],
  ["braces in the text are escaped in the message", `<Tr>Use {"{"}braces{"}"}</Tr>`, { message: "Use \\{braces\\}" }],
  ["a # outside a plural is text", `<Tr>Item #3</Tr>`, { message: "Item #3" }],

  // Values: named by the expression (D217).
  ["a value is named by its identifier, a property by its last part", `<Tr>Last synced by {user.name} at {time}</Tr>`, { message: "Last synced by {$name} at {$time}", values: { name: "user.name", time: "time" } }],
  ["the same value twice is one value", `<Tr>{name} and {name}</Tr>`, { message: "{$name} and {$name}", values: { name: "name" } }],

  // Elements: tags named after the component, numbered when repeated; standalone when empty.
  ["elements become markup, the element kept without its words", `<Tr>Press <Key>Return</Key> to save, or <Link onPress={openHelp}>read the help</Link>.</Tr>`,
    { message: "Press {#key}Return{/key} to save, or {#link}read the help{/link}.", elements: { key: "<Key />", link: "<Link onPress={openHelp} />" } }],
  ["a second element of the same component is numbered", `<Tr><Link onPress={a}>one</Link> or <Link onPress={b}>two</Link></Tr>`,
    { message: "{#link}one{/link} or {#link2}two{/link2}", elements: { link: "<Link onPress={a} />", link2: "<Link onPress={b} />" } }],
  ["an element with no children is standalone", `<Tr>Tap <Icon icon={share} /> to share.</Tr>`, { message: "Tap {#icon/} to share.", elements: { icon: "<Icon icon={share} />" } }],
  ["a value inside an element", `<Tr>Shared by <Strong>{name}</Strong></Tr>`, { message: "Shared by {#strong}{$name}{/strong}", values: { name: "name" }, elements: { strong: "<Strong />" } }],

  // Choices, lifted to the top of the message (whole sentences for the translator).
  ["a plural alone", `<Tr><Plural value={count} _0="No files selected" one="# file selected" other="# files selected" /></Tr>`, { message: FILES, values: { count: "count" } }],
  ["a plural inside a sentence: the sentence repeated for each form", `<Tr>{count} <Plural value={count} one="file" other="files" /> selected</Tr>`,
    { message: ".input {$count :integer}\n.match $count\none {{{$count} file selected}}\n* {{{$count} files selected}}", values: { count: "count" } }],
  ["an ordinal", `<Tr>You finished <Ordinal value={place} one="#st" two="#nd" few="#rd" other="#th" /></Tr>`,
    { message: ".input {$place :integer select=ordinal}\n.match $place\none {{You finished {$place}st}}\ntwo {{You finished {$place}nd}}\nfew {{You finished {$place}rd}}\n* {{You finished {$place}th}}", values: { place: "place" } }],
  ["a choice by name, its variants fragments", `<Tr><Select value={status} online={<>{name} is online</>} other={<>{name} is offline</>} /></Tr>`,
    { message: ".input {$status :string}\n.match $status\nonline {{{$name} is online}}\n* {{{$name} is offline}}", values: { status: "status", name: "name" } }],
  ["a plural inside a choice: one .match with two selectors", `<Tr>
      <Select
        value={owner.pronoun}
        she={<>{name} shared <Plural value={count} one="# file" other="# files" /> with you. <Link onPress={open}>Open</Link></>}
        other={<>{name} shared <Plural value={count} one="# file" other="# files" /> with them. <Link onPress={open}>Open</Link></>}
      />
    </Tr>`,
    {
      message: [
        ".input {$pronoun :string}",
        ".input {$count :integer}",
        ".match $pronoun $count",
        "she one {{{$name} shared {$count} file with you. {#link}Open{/link}}}",
        "she * {{{$name} shared {$count} files with you. {#link}Open{/link}}}",
        "* one {{{$name} shared {$count} file with them. {#link}Open{/link}}}",
        "* * {{{$name} shared {$count} files with them. {#link}Open{/link}}}",
      ].join("\n"),
      values: { pronoun: "owner.pronoun", name: "name", count: "count" },
      elements: { link: "<Link onPress={open} />" },
    }],

  // Ids, contexts and notes.
  ["a context is part of the id", `<Button><Tr context="verb">Open</Tr></Button>`, { message: "Open", context: "verb", id: messageId("Open", "verb") }],
  ["an id of one's own", `<Tr id="sync-status">Last synced</Tr>`, { message: "Last synced", id: "sync-status" }],
  ["a note is not part of the id", `<Tr note="After a sync.">Last synced</Tr>`, { message: "Last synced", note: "After a sync.", id: messageId("Last synced") }],

  // t.
  ["t", `const label = t\`Search\`;`, { message: "Search" }],
  ["t with a value", `const title = t\`\${doc.name} — Edited\`;`, { message: "{$name} — Edited", values: { name: "doc.name" } }],
  ["t with options", `const open = t({ context: "verb", note: "The File menu's item." })\`Open\`;`, { message: "Open", context: "verb", note: "The File menu's item.", id: messageId("Open", "verb") }],
  ["t.string", `clipboard.write(t.string\`Copied from \${source}\`);`, { message: "Copied from {$source}", values: { source: "source" } }],
  ["plural inside t, lifted", `const d = t\`\${count} \${plural(count, { one: "task", other: "tasks" })} will be deleted.\`;`,
    { message: ".input {$count :integer}\n.match $count\none {{{$count} task will be deleted.}}\n* {{{$count} tasks will be deleted.}}", values: { count: "count" } }],
  ["a string literal inside t is text", `const x = t\`a \${"b"} c\`;`, { message: "a b c" }],
  ["an alias is the binding that counts", `const x = tl\`Hello\`;`, { message: "Hello" }, `import { t as tl } from "@rouge-kit/intl";\n`],
];

for (const [name, body, expected, head] of CASES) {
  test(`case: ${name}`, () => {
    const m = one(body, head);
    assert.equal(m.message, expected.message);
    assert.deepEqual(m.values, expected.values ?? {});
    assert.deepEqual(m.elements, expected.elements ?? {});
    assert.equal(m.id, expected.id ?? messageId(expected.message, expected.context));
    assert.equal(m.context, expected.context);
    assert.equal(m.note, expected.note);
  });
}

test("the output: a message value in place of each Tr and t, in JSX and in code", () => {
  const out = run(`export const A = () => <Title><Tr>Welcome {name}</Tr></Title>;\nconst B = cond ? <Tr>Yes</Tr> : <Tr>No</Tr>;\nconst s = t.string\`Hi\`;\n`);
  const id = (m) => JSON.stringify(messageId(m));
  assert.ok(out.code.includes(`<Title>{__intlMsg(${id("Welcome {$name}")}, "Welcome {$name}", { "name": name })}</Title>`), out.code);
  assert.ok(out.code.includes(`cond ? __intlMsg(${id("Yes")}, "Yes") : __intlMsg(${id("No")}, "No")`), out.code);
  assert.ok(out.code.includes(`__intlMsg(${id("Hi")}, "Hi").toString()`), out.code);
  assert.ok(out.code.startsWith(`import { msg as __intlMsg } from "@rouge-kit/intl";\n`), out.code);
  const el = run(`<Tr>Press <Key>Return</Key></Tr>`);
  assert.ok(el.code.includes(`, { "key": <Key /> })`), el.code);
});

test("a file that does not import the package is left alone", () => {
  const out = transformIntl(`const t = (s) => s;\nconst x = t\`x\`;\n<Tr>Hello</Tr>;\n`, "plain.tsx");
  assert.equal(out.messages.length, 0);
  assert.equal(out.diagnostics.length, 0);
  assert.equal(out.code, `const t = (s) => s;\nconst x = t\`x\`;\n<Tr>Hello</Tr>;\n`);
});

test("build errors: a value that is not a name, two values of one name, what cannot sit in a sentence, a shadowed t", () => {
  fails(`<Tr>Total: {a + b}</Tr>`, /give it a name/);
  fails(`<Tr>{items.length} items</Tr>`, /give it a name/);
  fails(`<Tr>{count()} items</Tr>`, /give it a name/);
  fails(`const x = t\`Total: \${a + b}\`;`, /give it a name/);
  fails(`<Tr>{a.name} and {b.name}</Tr>`, /two values named name/);
  fails(`<Tr>a <view /></Tr>`, /cannot sit inside a sentence/);
  fails(`<Tr context={kind}>Open</Tr>`, /context is written as a string/);
  fails(`<Tr><Plural value={count} one="# file" /></Tr>`, /other/);
  fails(`tasks.map(t => <Row key={t.id} label={t\`Untitled\`} />);`, /`t` here is the local declared at 2:11 \(a parameter\), not the translation function imported at 1:/);
  fails(`function f() { const t = 3; return t\`x\`; }`, /`t` here is the local declared at/);
});

test("warnings: a local named t where t is imported, and a choice outside Tr", () => {
  const out = run(`tasks.map(t => t.title);\n<Text><Plural value={n} one="a" other="b" /></Text>;`);
  assert.deepEqual(out.diagnostics.filter((d) => d.level === "error"), []);
  assert.ok(out.diagnostics.some((d) => d.level === "warning" && /a local named `t`/.test(d.message)), JSON.stringify(out.diagnostics));
  assert.ok(out.diagnostics.some((d) => d.level === "warning" && /outside <Tr>/.test(d.message)), JSON.stringify(out.diagnostics));
});
