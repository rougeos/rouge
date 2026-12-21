// Every component file in kit/ is written to the one structure (kit/docs/component-style.md, D94):
// the rules a machine can judge, stated exactly in component-structure.mjs, hold for every `.tsx`
// file of kit/ but the ones out of scope below.
import { test } from "node:test";
import assert from "node:assert/strict";
import { analyze, analyzeControllers, componentFiles } from "./component-structure.mjs";

// Not judged, because they exercise class strings, spreads and odd shapes on purpose: Tiwi's own
// tests (packages/style/test/), the fixture the two style resolvers are compared on
// (tests/style-conformance/) and the renderer's conformance apps (tests/conformance/).
const OUT_OF_SCOPE = [/^packages\/style\/test\//, /^tests\/style-conformance\//, /^tests\/conformance\//];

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

test("every component file follows the structure", () => {
  const bad = [];
  for (const f of componentFiles()) {
    if (OUT_OF_SCOPE.some((r) => r.test(f))) continue;
    const problems = unexcused(f, analyze(f).problems);
    if (problems.length) bad.push(`${f}\n  ${problems.join("\n  ")}`);
  }
  assert.deepEqual(bad, [], `component files that break the structure (kit/docs/component-style.md):\n${bad.join("\n")}`);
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
  // A menu bar's title props may be spread where they are given (until the menu bar provides
  // them through PressableContext, T161), and only there; a menu's trigger takes nothing to spread.
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><MenuBar title={(t) => <Button {...t}>A</Button>} />")), []);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><MenuBar title={(t) => <Button>A</Button>} /><Button {...t}>B</Button>")), ["spreads"]);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><MenuBar title={(t) => <Button {...t} {...other}>A</Button>} />")), ["spreads"]);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><MenuBar title={(t) => <Row><Button {...t}>A</Button><Button {...t}>B</Button></Row>} />")), ["spreads"]);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout><Menu trigger={(t) => <Button {...t}>A</Button>} />")), ["spreads"]);
  // What usePressable returns may be spread, in the library's packages only: as the call, as a
  // const holding it, or as a props field typed PressableHost.
  const hook = GOOD.replace("const { label, isChecked, isDisabled, onChange } = props;", "const { label, isChecked, isDisabled, onChange } = props;\n  const host = usePressable(p);").replace("<Layout>", "<Layout {...host}>");
  assert.deepEqual(rulesOf("packages/components/src/switchRow.tsx", hook), []);
  assert.deepEqual(rulesOf("packages/components/src/switchRow.tsx", GOOD.replace("<Layout>", "<Layout {...usePressable(p)}>")), []);
  assert.deepEqual(rulesOf("apps/x/switchRow.tsx", hook), ["spreads"]);
  assert.deepEqual(rulesOf("apps/x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout {...usePressable(p)}>")), ["spreads"]);
  const field = GOOD.replace("readonly label: string;", "readonly label: string;\n  readonly host: PressableHost;").replace("const { label,", "const { host, label,").replace("<Layout>", "<Layout {...host}>");
  assert.deepEqual(rulesOf("packages/components/src/switchRow.tsx", field), []);
  assert.deepEqual(rulesOf("apps/x/switchRow.tsx", field), ["spreads"]);
  assert.deepEqual(rulesOf("packages/components/src/switchRow.tsx", field.replace("readonly host: PressableHost;", "readonly host: Record<string, unknown>;")), ["spreads"]);
  // The pressable helper's host props may be spread (open for the owner).
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("<Layout>", "<Layout {...pressable(p)}>")), []);
  assert.deepEqual(rulesOf("x/switchRow.tsx", GOOD.replace("const { label, isChecked, isDisabled, onChange } = props;", "const { label, isChecked, isDisabled, onChange } = props;\n  const host = pressable(p);").replace("<Layout>", "<Layout {...host}>")), []);
});

// Controllers (kit/docs/app-structure.md): one a file, declared one way, in the file named after it.
test("every controller is declared as the rule says", () => {
  const files = componentFiles(undefined, [], [".ts", ".tsx"]).filter((f) => !OUT_OF_SCOPE.some((r) => r.test(f)));
  const bad = files.map((f) => [f, analyzeControllers(f)]).filter(([, p]) => p.length).map(([f, p]) => `${f}\n  ${p.join("\n  ")}`);
  assert.deepEqual(bad, [], `controllers that break the rule (kit/docs/app-structure.md):\n${bad.join("\n")}`);
  // The check reads the controllers it is meant to: the Tasks app's, at least.
  assert.ok(files.includes("apps/tasks/src/useTaskDetails.ts") && files.includes("apps/tasks/src/useNewTask.ts"));
});

test("the controller rule catches what it names", () => {
  const ok = `import { controller } from "@rouge-kit/react";\n\nexport const useNoteList = controller(function useNoteList(folder: string) {\n  return { folder };\n});\n`;
  assert.deepEqual(analyzeControllers("x/useNoteList.ts", ok), []);
  assert.deepEqual(analyzeControllers("x/notes.ts", ok), ["controllers: useNoteList is not in useNoteList.ts"]);
  const shape = ["controllers: not `export const useName = controller(function useName(…) { … })`"];
  assert.deepEqual(analyzeControllers("x/useNoteList.ts", ok.replace("function useNoteList(folder: string) {", "(folder: string) => {")), shape, "an arrow, unnamed");
  assert.deepEqual(analyzeControllers("x/useNoteList.ts", ok.replace("function useNoteList(", "function useNotes(")), shape, "a function named otherwise");
  assert.deepEqual(analyzeControllers("x/useNoteList.ts", ok.replace("export const", "const")), shape, "not exported");
  assert.deepEqual(analyzeControllers("x/useNoteList.ts", ok + ok.split("\n\n")[1].replaceAll("useNoteList", "useNoteCount")), ["controllers: 2 in one file, one expected", "controllers: useNoteCount is not in useNoteCount.ts"]);
  assert.deepEqual(analyzeControllers("x/useNoteList.ts", ok.replace('from "@rouge-kit/react"', 'from "./mine.ts"')), [], "another function named controller");
});
