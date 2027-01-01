// A `useMemo` that makes words names the language (memo-language.mjs, T3130), in the apps, the
// desktop and the framework's packages.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { check, sources } from "./memo-language.mjs";

const repository = join(new URL(".", import.meta.url).pathname, "../../../..");

test("no useMemo of the apps, the desktop or the packages keeps words past a change of language", () => {
  const bad = [join(repository, "apps"), join(repository, "desktop/apps"), join(repository, "kit/packages")]
    .flatMap(folder => sources(folder)).flatMap(path => check(path, repository));
  assert.deepEqual(bad, [], `add \`const { language } = useLocale();\` and \`language\` to the dependencies:\n${bad.join("\n")}`);
});

test("it finds words made by a memo or by what it calls, and passes what names the language", t => {
  const folder = mkdtempSync(join(tmpdir(), "memo-language-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  writeFileSync(join(folder, "places.ts"), 'import { t as text } from "@rouge-kit/intl";\nexport function places() { return [text.string`Files`]; }\n');
  writeFileSync(join(folder, "list.tsx"), `import { useMemo } from "react";
import { plural, t } from "@rouge-kit/intl";
import { places } from "./places.ts";
const label = count => t\`\${plural(count, { one: "#", other: "#" })}\`;
export function List({ rows, select, language, view }) {
  useMemo(() => rows.map(() => t\`Untitled\`), [rows]);
  useMemo(() => places(), []);
  useMemo(() => rows.map(label), [rows]);
  useMemo(() => t.string\`Files\`, [language]);
  useMemo(() => label(1), [view?.locale]);
  useMemo(() => rows.map(select), [rows]);
  useMemo(() => t\`Each time\`);
}
`);
  assert.deepEqual(check(join(folder, "list.tsx"), folder).map(line => line.split(":")[1]), ["6", "7", "8"]);
});
