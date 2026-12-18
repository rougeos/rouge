// The TypeScript half of the component equality test: the same components as
// crates/kit-macros/tests/ts_equality.rs, declared with Tiwi. components.mjs compiles this file
// with the style compiler, renders each case and prints {case: style} as JSON; the Rust test
// compares its `tiwi!` styles with it. Keep the two files in step.
import type { ReactNode } from "react";
import { act, create } from "react-test-renderer";
import { tiwi } from "@rouge-kit/style";
// The canvas's styling example (Code examples/Styling): its Rust twin is
// crates/kit-macros/examples/styling.rs, compared in ts_equality.rs.
import { Card as ExampleCard, CardBody as ExampleCardBody, CardTitle as ExampleCardTitle } from "../../apps/canvas/examples/tsx/styling.tsx";

const Card = tiwi.view`
  p-2 bg-neutral-100 rounded-lg shadow-md shadow-neutral-200
  ${{
    isUrgent: "shadow-red-200 border border-red-500",
    size: { small: "p-3 text-sm", large: "p-5 text-xl" },
    $defaultVariants: { size: "small" },
  }}
`;
const BigCard = tiwi(Card)`rounded-xl corner-continuous ${{ glow: "shadow-xl" }}`;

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
  example_card: <ExampleCard />,
  example_card_compact_warning: <ExampleCard $size="compact" $warning />,
  example_card_title: <ExampleCardTitle />,
  example_card_body: <ExampleCardBody />,
};
const out: Record<string, unknown> = {};
for (const [k, el] of Object.entries(cases)) out[k] = styleOf(el);
process.stdout.write(JSON.stringify(out) + "\n");
