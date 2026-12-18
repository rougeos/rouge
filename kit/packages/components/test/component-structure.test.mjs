// Every component file in kit/ is written to the one structure (kit/docs/component-style.md, D94):
// the rules a machine can judge, stated exactly in component-structure.mjs, hold for every `.tsx`
// file of kit/ but the ones listed below.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { analyze, componentFiles, kit } from "./component-structure.mjs";

// Not judged, because they exercise class strings, spreads and odd shapes on purpose: Tiwi's own
// tests (packages/style/test/), the fixture the two style resolvers are compared on
// (tests/style-conformance/) and the renderer's conformance apps (tests/conformance/).
const OUT_OF_SCOPE = [/^packages\/style\/test\//, /^tests\/style-conformance\//, /^tests\/conformance\//];

// The files not converted yet (task T161). This list only shrinks: a file comes off it in the
// change that converts it, and nothing is added to it. A listed file that passes fails the test,
// so that the list cannot go stale.
const NOT_CONVERTED = new Set([
  "apps/canvas/entries/demo.canvas.tsx",
  "apps/canvas/entries/fake-data.canvas.tsx",
  "apps/canvas/entries/lists.canvas.tsx",
  "apps/canvas/entries/motion.canvas.tsx",
  "apps/canvas/entries/scrolling.canvas.tsx",
  "apps/canvas/entries/tokens.canvas.tsx",
  "apps/canvas/examples/examples.canvas.tsx",
  "apps/canvas/examples/page.tsx",
  "apps/canvas/src/Agent.tsx",
  "apps/canvas/src/Canvas.tsx",
  "apps/canvas/src/Snapshot.tsx",
  "apps/canvas/src/Stage.tsx",
  "apps/demo/src/App.tsx",
  "apps/demo/src/Basics.tsx",
  "apps/demo/src/Bench.tsx",
  "apps/demo/src/BigList.tsx",
  "apps/demo/src/BigListTemplate.tsx",
  "apps/demo/src/Motion.tsx",
  "apps/demo/src/Tasks.tsx",
  "apps/demo/src/TextScreen.tsx",
  "apps/demo/src/ui.tsx",
  "apps/prototypes/desktop/Desktop.tsx",
  "apps/prototypes/desktop/desktop.canvas.tsx",
  "apps/prototypes/desktop/screen-corners.tsx",
  "apps/prototypes/materials/blur-test.canvas.tsx",
  "apps/prototypes/materials/corners.tsx",
  "apps/prototypes/materials/desktop.tsx",
  "apps/prototypes/materials/looks.tsx",
  "apps/prototypes/materials/material.tsx",
  "apps/prototypes/materials/materials.canvas.tsx",
  "apps/prototypes/messages/Messages.tsx",
  "apps/prototypes/messages/messages.canvas.tsx",
  "apps/prototypes/test/app/corners.tsx",
  "apps/prototypes/test/app/desktop.tsx",
  "apps/prototypes/test/app/files.tsx",
  "apps/prototypes/test/app/materials.tsx",
  "apps/prototypes/test/app/messages.tsx",
  "apps/tasks/src/Choice.tsx",
  "apps/tasks/src/Details.tsx",
  "apps/tasks/src/Markdown.tsx",
  "apps/tasks/src/NewTask.tsx",
  "apps/tasks/src/TaskList.tsx",
  "apps/tasks/src/Tasks.tsx",
  "apps/tasks/src/main.tsx",
  "apps/tasks/src/tasks.canvas.tsx",
  "packages/canvas/src/Variants.tsx",
  "packages/components/src/Button.canvas.tsx",
  // Also the pressable() helper and its spread, open for the owner (component-style.md).
  "packages/components/src/Choices.canvas.tsx",
  "packages/components/src/CodeView.canvas.tsx",
  "packages/components/src/Focus.canvas.tsx",
  "packages/components/src/Foundations.canvas.tsx",
  "packages/components/src/Gradients.canvas.tsx",
  "packages/components/src/IconsAt1x.canvas.tsx",
  "packages/components/src/Scale.canvas.tsx",
  "packages/components/src/Shadows.canvas.tsx",
  "packages/components/src/Sidebar.canvas.tsx",
  "packages/components/src/Slider.canvas.tsx",
  "packages/components/src/Table.canvas.tsx",
  "packages/components/src/Toolbar.canvas.tsx",
  "packages/components/src/Window.canvas.tsx",
  "packages/components/src/fields.canvas.tsx",
  "packages/components/src/overlays.canvas.tsx",
  "packages/components/src/toggles.canvas.tsx",
  "packages/components/test/app/caret.tsx",
  "packages/components/test/app/desktop.tsx",
  "packages/components/test/app/fade.tsx",
  "packages/components/test/app/lists.tsx",
  "packages/components/test/app/main.tsx",
  "packages/components/test/app/menus.tsx",
  "packages/components/test/app/tables.tsx",
  "packages/components/test/perf/main.tsx",
  "tests/bench/onepass/main.tsx",
  "tests/bench/scrollref/main.tsx",
  "tests/bench/threads/main.tsx",
]);

// Breaks of a rule that were measured to cost too much to follow, each with its reason: the file,
// the problems it may have (as the check words them, without the line), and exactly how many. A
// problem beyond the count fails, and so does a count that is no longer reached.
const MEASURED = {
  // A page of code is a thousand runs or more, and each element and each paragraph is paid for on
  // every visit (the canvas's switch check): each run and each line is a plain <text> with a whole
  // class string, not a styled component. Measured in T148 (a code page's first visit 131 ms with a
  // styled component per run, 40 ms without) and T190 (a paragraph a line: 304 elements instead
  // of 1258, the switch 29 ms instead of 38). Listed in kit/docs/component-style.md.
  "packages/components/src/codeView.tsx": { problem: "class strings: className on <text>", count: 10 },
};

/** The problems of `f` less its measured exception; the exception's own error if its count is off. */
function unexcused(f, problems) {
  const m = MEASURED[f];
  if (!m) return problems;
  const strip = (p) => p.replace(/line \d+: /, "");
  const excused = problems.filter((p) => strip(p) === m.problem).length;
  const rest = problems.filter((p) => strip(p) !== m.problem);
  return excused === m.count ? rest : [...rest, `measured exception: ${excused} of "${m.problem}", ${m.count} expected (update MEASURED)`];
}

test("every component file follows the structure, or is listed as not converted yet", () => {
  const bad = [];
  for (const f of componentFiles()) {
    if (OUT_OF_SCOPE.some((r) => r.test(f)) || NOT_CONVERTED.has(f)) continue;
    const problems = unexcused(f, analyze(f).problems);
    if (problems.length) bad.push(`${f}\n  ${problems.join("\n  ")}`);
  }
  assert.deepEqual(bad, [], `component files that break the structure (kit/docs/component-style.md):\n${bad.join("\n")}`);
});

test("the list of files not converted yet holds only files that exist and still break a rule", () => {
  const stale = [...NOT_CONVERTED].flatMap((f) => !existsSync(join(kit, f)) ? [`${f}: moved or removed: update or drop this line`]
    : !analyze(f).problems.length ? [`${f}: converted: drop this line`] : []);
  assert.deepEqual(stale, [], `NOT_CONVERTED is out of date:\n${stale.join("\n")}`);
});

// The rules themselves, on small files.
const GOOD = `import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";

//
// Props.
//

interface SwitchRowProps {
  readonly label: string;
  readonly isChecked: boolean;
  readonly isDisabled?: boolean;
  readonly onChange: (isChecked: boolean) => void;
}

//
// Style.
//

const Layout = tiwi(Row)\`
  items-center
  gap-2
\`;

const Label = tiwi.text\`
  text-xs
  text-primary

  \${{
    disabled: \`text-tertiary\`,
  }}
\`;

//
// Component.
//

export const SwitchRow: FC<SwitchRowProps> = props => {
  const { label, isChecked, isDisabled, onChange } = props;

  return (
    <Layout>
      <Label \$disabled={isDisabled}>{label}</Label>
      <Switch label={label} isChecked={isChecked} isDisabled={isDisabled} className="grow" onChange={onChange} />
    </Layout>
  );
};

export const SwitchRowHint: FC = () => <Label>…</Label>;
`;

const rulesOf = (path, src) => [...new Set(analyze(path, src).problems.map((p) => p.split(":")[0]))];

test("the rules' own template passes", () => {
  assert.deepEqual(analyze("x/switchRow.tsx", GOOD).problems, []);
});

test("each rule catches what it names", () => {
  const cases = [
    ["sections", GOOD.replace("//\n// Style.\n//\n", "")],
    ["sections", GOOD.replace("//\n// Props.\n//\n", "").replace("//\n// Component.\n//\n", "//\n// Component.\n//\n\n//\n// Props.\n//\n")],
    ["class strings", GOOD.replace("<Layout>", '<Layout><view className="p-2" />')],
    ["class strings", GOOD.replace('className="grow"', 'className="grow p-2"')],
    ["class strings", GOOD.replace('className="grow"', "className={x}")],
    ["one utility a line", GOOD.replace("items-center\n  gap-2", "items-center gap-2")],
    ["one utility a line", GOOD.replace("disabled: \`text-tertiary\`", 'disabled: "text-tertiary opacity-50"')],
    ["booleans", GOOD.replace("readonly isDisabled?: boolean", "readonly disabled?: boolean | undefined")],
    ["booleans", GOOD.replace("onChange: (isChecked: boolean)", "onChange: (checked: boolean)")],
    ["booleans", GOOD.replace("interface SwitchRowProps", "type OtherProps = { a: string } & ({ filled?: true } | { b: string });\n\ninterface SwitchRowProps")],
    ["variant keys", GOOD.replace("disabled: \`text-tertiary\`", "isDisabled: \`text-tertiary\`").replace("$disabled={isDisabled}", "$isDisabled={isDisabled}")],
    ["spreads", GOOD.replace("<Layout>", "<Layout {...props}>")],
    ["spreads", GOOD.replace("const { label, isChecked, isDisabled, onChange } = props", "const { label, ...rest } = props")],
    ["static parts", GOOD + "\nSwitchRow.Hint = SwitchRowHint;\n"],
    ["exports", GOOD + "\nexport const Other: FC = () => <Label />;\n"],
    ["shape", GOOD.replace("export const SwitchRowHint: FC = () =>", "export function SwitchRowHint() { return ") .replace("<Label>…</Label>;", "<Label>…</Label>; }")],
  ];
  for (const [rule, src] of cases) assert.deepEqual(rulesOf("x/switchRow.tsx", src), [rule], `expected only "${rule}" for:\n${src}`);
  assert.deepEqual(rulesOf("x/switch.tsx", GOOD), ["exports"], "a file named after none of its components");
  // A component's own className, passed on to a styled component, but not to a host element.
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace('className="grow"', "className={className}")), []);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><view className={className} />")), ["class strings"]);
  // ...except in the renderer's own components, whose host element is where a caller's classes land.
  assert.deepEqual(rulesOf("packages/react/src/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><view className={className} />")), []);
  assert.deepEqual(rulesOf("packages/react/src/switchRow.tsx", GOOD.replace("<Layout>", '<Layout><view className="grow" />')), ["class strings"]);
  // A memoised generic component: exactly `memo(NameBody) as typeof NameBody`.
  const generic = GOOD + "\nfunction SwitchRowListBody<T>(props: { readonly items: T[] }) { return <Label />; }\n";
  assert.deepEqual(rulesOf("x/switchRow.tsx", generic + "export const SwitchRowList = memo(SwitchRowListBody) as typeof SwitchRowListBody;\n"), []);
  assert.deepEqual(rulesOf("x/switchRow.tsx", generic + "export const SwitchRowList = memo(SwitchRowListBody);\n"), ["shape"]);
  // A menu's trigger props may be spread where they are given (the same open question), and only there.
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><Menu trigger={(t) => <Button {...t}>A</Button>} />")), []);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><Menu trigger={(t) => <Button>A</Button>} /><Button {...t}>B</Button>")), ["spreads"]);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><Menu trigger={(t) => <Button {...t} {...other}>A</Button>} />")), ["spreads"]);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><Menu trigger={(t) => <Row><Button {...t}>A</Button><Button {...t}>B</Button></Row>} />")), ["spreads"]);
  // The pressable helper's host props may be spread (open for the owner).
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout {...pressable(p)}>")), []);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("const { label, isChecked, isDisabled, onChange } = props;", "const { label, isChecked, isDisabled, onChange } = props;\n  const host = pressable(p);").replace("<Layout>", "<Layout {...host}>")), []);
});
