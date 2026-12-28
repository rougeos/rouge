// The TypeScript half of the component equality test: the same components as
// crates/kit-macros/tests/ts_equality.rs, declared with Tiwi. components.mjs compiles this file
// with the style compiler, renders each case and prints {case: style} as JSON; the Rust test
// compares its `tiwi!` styles with it. Keep the two files in step.
import type { ReactNode } from "react";
import { act, create } from "react-test-renderer";
import { tiwi } from "@rouge-kit/style";
// The code examples' Style sections and Row and Column, generated from the example files by
// apps/canvas/examples/styles.mjs (their Rust twins: crates/kit-macros/tests/generated/examples.rs).
import { exampleCases } from "./examples.tsx";

const Card = tiwi.view`
  p-2 bg-neutral-100 rounded-lg shadow-md shadow-neutral-200
  ${{
    isUrgent: "shadow-red-200 border border-red-500",
    size: { small: "p-3 text-sm", large: "p-5 text-xl" },
    $defaultVariants: { size: "small" },
  }}
`;
const BigCard = tiwi(Card)`rounded-xl corner-continuous ${{ glow: "ring-4 ring-red-300" }}`;

const Button = tiwi.view`
  flex items-center justify-center h-8 px-3 rounded-lg transition duration-150 active:scale-95
  focus-visible:ring-2 ring-accent disabled:opacity-40
  ${{
    variant: {
      plain: "bg-surface-1 hover:bg-fill-1 border border-line-1",
      primary: "bg-accent text-white",
    },
    $defaultVariants: { variant: "plain" },
  }}
`;

const Switch = tiwi.view`w-9 h-5 rounded-full bg-neutral-300 checked:bg-accent dark:bg-neutral-700 ${{ busy: "opacity-50" }}`;

const Blob = tiwi.view`absolute size-24 rounded-full ${{ at: { left: "left-4 top-4", right: "right-4 bottom-4" } }}`;

const Later = tiwi.view`p-1 ${{ a: "p-2 bg-white", b: "p-3" }}`;

const Popover = tiwi.view`
  absolute top-full min-w-48 max-h-[80vh] p-1 rounded-xl corner-continuous bg-surface-2 shadow-lg
  inset-shadow-2xs inset-shadow-white/20 open:enter-scale enter-fade
`;

const Label = tiwi.text`text-sm font-medium text-primary truncate ${{ code: "font-mono text-xs" }}`;

const BarPill = tiwi.view`rounded-full corner-continuous corner-smoothing-bar-pill bg-black overflow-hidden`;

// A part of what the base draws, in a variant (T700, T679, T614).
const Bar = tiwi.view`bg-linear-to-r from-violet-500 via-sky-500 to-pink-500 ${{ at: { from: "from-10%", via: "dark:via-45%", to: "to-90%" } }}`;

// The standard entrance and exit by name (T1596): there from the start it only leaves, later it does both.
const Notice = tiwi.view`p-3 rounded-xl ${{ motion: { leaves: "exit-standard-blur", both: "enter-standard-blur exit-standard-blur" }, plain: "enter-standard exit-standard" }}`;

const Marked = tiwi.view`focus:ring-2 ring-sky-500 transition ${{ wrong: "ring-red-500 dark:ring-red-300 spring-bouncy" }}`;

function styleOf(el: ReactNode): unknown {
  let r: any;
  act(() => { r = create(el); });
  return r.toJSON()?.props?.tw ?? {};
}

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
const cases: Record<string, ReactNode> = {
  card: <Card />,
  card_urgent: <Card $isUrgent />,
  card_large: <Card $size="large" />,
  card_none: <Card $size={null} />,
  big_card: <BigCard />,
  big_card_glow_large: <BigCard $glow $size="large" $isUrgent />,
  button: <Button />,
  button_primary: <Button $variant="primary" />,
  switch: <Switch />,
  switch_busy: <Switch $busy />,
  blob_left: <Blob $at="left" />,
  blob_right: <Blob $at="right" />,
  later_a_b: <Later $a $b />,
  later_b: <Later $b />,
  popover: <Popover />,
  label: <Label />,
  label_code: <Label $code />,
  bar_pill: <BarPill />,
  bar_from: <Bar $at="from" />,
  bar_via: <Bar $at="via" />,
  bar_to: <Bar $at="to" />,
  notice_leaves: <Notice $motion="leaves" />,
  notice_both: <Notice $motion="both" />,
  notice_plain: <Notice $plain />,
  marked: <Marked />,
  marked_wrong: <Marked $wrong />,
  ...exampleCases,
};
const out: Record<string, unknown> = {};
for (const [k, el] of Object.entries(cases)) out[k] = styleOf(el);
process.stdout.write(JSON.stringify(out) + "\n");
