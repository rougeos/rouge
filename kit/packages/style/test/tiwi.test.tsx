// Tiwi's own tests (src/__tests__/tiwi.test.tsx in github.com/baqhub/tiwi 4.0.0, MIT), ported to
// our entry. Where Tiwi checks the merged class string, these check the compiled style the host
// element receives (`tw`) against the same classes compiled alone with the layer's `tw` tag: the
// claim under test is that merging compiled styles property by property, in declaration order,
// gives what Tiwi's class merge gives. Run through the build step (test/run-tiwi.mjs), so every
// template here is compiled, as in an app.
//
// Not ported: DOM specifics (refs to DOM nodes, attributes on DOM elements), class components
// (same code path as function components here), and the "untyped JavaScript" cases that pass
// definitions held in variables (those cannot be compiled; the build step warns).
import { test } from "node:test";
import assert from "node:assert/strict";
import { Component, type FC, type ReactNode } from "react";
import { act, create } from "react-test-renderer";
import { tiwi, type VariantPropsOf } from "@rouge-kit/style";
import { tw } from "@rouge-kit/style/runtime";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

function render(el: ReactNode) {
  let r: any;
  act(() => { r = create(el); });
  return r;
}
/** The compiled style the first host element received. */
function styleOf(el: ReactNode): unknown {
  const j = render(el).toJSON();
  return j?.props?.tw;
}
const eq = (actual: unknown, expected: unknown) => assert.deepStrictEqual(actual ?? undefined, expected ?? undefined);

test("display name", () => {
  const Header = tiwi.view``;
  const MyComponent: FC<{ className?: string }> = () => <></>;
  const Styled = tiwi(MyComponent)``;
  assert.equal(Header.displayName, "tiwi.view");
  assert.equal(Styled.displayName, "tiwi(MyComponent)");
});

test("intrinsic with no class", () => eq(styleOf(<Header0 />), undefined));
const Header0 = tiwi.view``;

test("intrinsic with style", () => {
  const H = tiwi.text`
    text-amber-500
  `;
  eq(styleOf(<H />), tw`text-amber-500`);
});

test("intrinsic with class override (inline className last)", () => {
  const H = tiwi.text`
    bg-red-200
    text-amber-200
  `;
  eq(styleOf(<H className="text-amber-500" />), tw`bg-red-200 text-amber-500`);
});

test("intrinsic with inheritance", () => {
  const H = tiwi.text`text-amber-200`;
  const Big = tiwi(H)`text-lg`;
  eq(styleOf(<Big />), tw`text-amber-200 text-lg`);
});

test("extension overrides the base", () => {
  const Button = tiwi.view`rounded bg-blue-300`;
  const Red = tiwi(Button)`bg-red-300`;
  eq(styleOf(<Red />), tw`rounded bg-red-300`);
});

describeComponent();
function describeComponent() {
  const MyComponent: FC<{ className?: string; isDisabled?: boolean }> = ({ className, isDisabled }) => (
    <view className={className}><text>{isDisabled ? "disabled" : "enabled"}</text></view>
  );
  test("function component with style and own props", () => {
    const S = tiwi(MyComponent)`text-amber-300`;
    const r = render(<S isDisabled />).toJSON();
    eq(r.props.tw, tw`text-amber-300`);
    assert.equal(r.children[0].children[0], "disabled");
  });
  test("function component with legacy variants and a same-named prop", () => {
    const S = tiwi(MyComponent)`
      text-amber-300
      ${{ isDisabled: `text-amber-100` }}
    `;
    eq(render(<S variants={{ isDisabled: true }} isDisabled />).toJSON().props.tw, tw`text-amber-100`);
  });
  test("direct variant props are not forwarded", () => {
    let seen: Record<string, unknown> = {};
    const C: FC<{ className?: string }> = (p) => { seen = p; return <view className={p.className} />; };
    const S = tiwi(C)`${{ size: { small: `p-2`, large: `p-4` } }}`;
    eq(styleOf(<S $size="small" />), tw`p-2`);
    assert.equal("$size" in seen, false);
  });
  test("class component", () => {
    class K extends Component<{ className?: string }> {
      render() { return <view className={this.props.className} />; }
    }
    const S = tiwi(K)`text-amber-300`;
    eq(styleOf(<S />), tw`text-amber-300`);
  });
}

test("single boolean variant, off and on, legacy forms", () => {
  const H = tiwi.text`
    text-amber-500
    ${{ isDisabled: `
      text-amber-200
    ` }}
  `;
  for (const v of [undefined, false, [], {}, { isDisabled: false }] as any[]) eq(styleOf(<H variants={v} />), tw`text-amber-500`);
  for (const v of ["isDisabled", ["isDisabled"], { isDisabled: true }] as any[]) eq(styleOf(<H variants={v} />), tw`text-amber-200`);
  eq(styleOf(<H $isDisabled />), tw`text-amber-200`);
  eq(styleOf(<H variants="isDisabled" $isDisabled={false} />), tw`text-amber-500`);
});

test("grouped variant with direct prop", () => {
  const B = tiwi.view`
    p-1
    ${{ size: { small: `p-2`, large: `p-4 bg-red-100` } }}
  `;
  eq(styleOf(<B />), tw`p-1`);
  eq(styleOf(<B $size="small" />), tw`p-2`);
  eq(styleOf(<B $size="large" />), tw`p-4 bg-red-100`);
});

test("multi variants with overlap: later declared wins", () => {
  const H = tiwi.text`
    text-amber-200
    ${{ color1: `text-amber-300`, color2: `text-amber-400` }}
  `;
  eq(styleOf(<H variants="color1" />), tw`text-amber-300`);
  eq(styleOf(<H variants={["color2", "color1"]} />), tw`text-amber-400`);
  eq(styleOf(<H variants={{ color1: true, color2: true }} />), tw`text-amber-400`);
});

test("multi variants overwrite order: template order, base text after a variant wins over it", () => {
  const H = tiwi.text`
    text-amber-200
    ${{ color1: `text-amber-300` }}
    text-amber-400
    ${{ color2: `text-amber-500` }}
  `;
  eq(styleOf(<H />), tw`text-amber-400`);
  eq(styleOf(<H variants="color1" />), tw`text-amber-400`);
  eq(styleOf(<H variants="color2" />), tw`text-amber-500`);
});

test("README: density declared after size wins, whatever the JSX order", () => {
  const B = tiwi.view`
    p-2
    ${{ size: { large: `p-4 rounded-lg` }, density: { comfortable: `p-6 gap-4` } }}
  `;
  eq(styleOf(<B $size="large" $density="comfortable" />), tw`rounded-lg p-6 gap-4`);
  eq(styleOf(<B $density="comfortable" $size="large" />), tw`rounded-lg p-6 gap-4`);
});

test("explicit variant types", () => {
  type V = "small" | "large";
  const H = tiwi.view<V>`
    p-0
    bg-amber-200
    ${{ small: `p-2`, large: `p-3` }}
  `;
  eq(styleOf(<H variants="small" />), tw`bg-amber-200 p-2`);
  eq(styleOf(<H variants="large" />), tw`bg-amber-200 p-3`);
});

test("variants with inheritance and more variants", () => {
  const H = tiwi.text`text-amber-200 ${{ isDisabled: `text-amber-300` }}`;
  const T = tiwi(H)`text-lg ${{ isFocused: `bg-red-100` }}`;
  eq(styleOf(<T variants="isDisabled" />), tw`text-amber-300 text-lg`);
  eq(styleOf(<T variants={["isFocused", "isDisabled"]} />), tw`text-amber-300 text-lg bg-red-100`);
});

test("grouped variants with inheritance", () => {
  const H = tiwi.view`p-1 ${{ size: { small: `p-2`, large: `p-4` } }}`;
  const T = tiwi(H)`${{ size: { medium: `p-3` } }}`;
  eq(styleOf(<T $size="large" />), tw`p-4`);
  eq(styleOf(<T $size="medium" />), tw`p-3`);
});

test("legacy variants mixed with direct props", () => {
  const B = tiwi.view`
    p-1 opacity-100
    ${{ isDisabled: `opacity-50`, size: { small: `p-2`, large: `p-4` } }}
  `;
  eq(styleOf(<B variants="isDisabled" $size="large" />), tw`opacity-50 p-4`);
  eq(styleOf(<B variants="isDisabled" $isDisabled={false} $size="small" />), tw`opacity-100 p-2`);
  eq(styleOf(<B variants={false} $isDisabled $size="large" />), tw`opacity-50 p-4`);
});

test("direct variants in template order, then className", () => {
  const Box = tiwi.view`
    p-1
    ${{ size: { small: `p-2` } }}
    p-3
    ${{ density: { compact: `p-4` } }}
  `;
  eq(styleOf(<Box $size="small" $density="compact" />), tw`p-4`);
  eq(styleOf(<Box $size="small" $density="compact" className="p-5" />), tw`p-5`);
});

test("native prop and variant prop of the same name stay apart", () => {
  const Input = tiwi.input`${{ multiline: { small: `text-sm`, large: `text-lg` } }}`;
  const j = render(<Input multiline $multiline="large" />).toJSON();
  eq(j.props.tw, tw`text-lg`);
  assert.equal(j.props.multiline, true);
  assert.equal("$multiline" in j.props, false);
});

test("invalid values from untyped callers are ignored", () => {
  const B = tiwi.view`p-1 ${{ isDisabled: `opacity-50`, size: { small: `p-2`, large: `p-4` } }}`;
  const j = render(<B variants={"size" as any} {...({ $isDisabled: "true", $size: "toString", $unknown: true } as any)} />).toJSON();
  eq(j.props.tw, tw`p-1`);
  assert.equal(Object.keys(j.props).some((k) => k.startsWith("$")), false);
});

test("boolean and grouped definitions sharing a name", () => {
  const Box = tiwi.view`${{ mode: `opacity-50` }} ${{ mode: { compact: `p-2`, spacious: `p-4` } }}`;
  eq(styleOf(<Box $mode />), tw`opacity-50`);
  eq(styleOf(<Box $mode="compact" />), tw`p-2`);
});

test("old and new variants through inheritance", () => {
  const B = tiwi.text`text-base ${{ isDisabled: `text-neutral-400`, size: { small: `p-2`, large: `p-4` } }}`;
  const E = tiwi(B)`${{ isFocused: `bg-blue-100`, size: { large: `p-6` } }}`;
  eq(styleOf(<E variants={["isDisabled", "isFocused"]} $isDisabled={false} $size="large" />), tw`text-base bg-blue-100 p-6`);
});

test("defaults: applied when omitted or undefined, overridden by props, disabled by null", () => {
  const B = tiwi.view`
    ${{
      $defaultVariants: { size: "small", tone: "primary", isDisabled: true },
      size: { small: `p-2`, large: `p-4` },
      tone: { primary: `bg-blue-500`, secondary: `bg-gray-500` },
      isDisabled: `opacity-50`,
    }}
  `;
  eq(styleOf(<B />), tw`p-2 bg-blue-500 opacity-50`);
  eq(styleOf(<B $size={undefined} $tone={undefined} $isDisabled={undefined} />), tw`p-2 bg-blue-500 opacity-50`);
  eq(styleOf(<B $size="large" $isDisabled={false} />), tw`p-4 bg-blue-500`);
  eq(styleOf(<B $size={null} $tone={null} $isDisabled={null} />), undefined);
});

test("defaults with legacy variants", () => {
  const B = tiwi.view`${{ $defaultVariants: { size: "small", isDisabled: false }, size: { small: `p-2`, large: `p-4` }, isDisabled: `opacity-50` }}`;
  eq(styleOf(<B variants="isDisabled" />), tw`p-2 opacity-50`);
  eq(styleOf(<B variants="isDisabled" $isDisabled={null} />), tw`p-2`);
  const D = tiwi.view`${{ $defaultVariants: { isDisabled: true }, isDisabled: `opacity-50` }}`;
  eq(styleOf(<D variants={{ isDisabled: false }} />), undefined);
  eq(styleOf(<D variants={[]} />), tw`opacity-50`);
});

test("defaults in template order and before className", () => {
  const Box = tiwi.view`p-1 ${{ $defaultVariants: { size: "small" }, size: { small: `p-2` } }} p-3`;
  eq(styleOf(<Box />), tw`p-3`);
  eq(styleOf(<Box className="p-4" />), tw`p-4`);
});

test("latest default for a repeated variant, component-wide", () => {
  const Box = tiwi.view`
    ${{ $defaultVariants: { size: "small" }, size: { small: `p-2`, large: `p-4` } }}
    ${{ $defaultVariants: { size: "large" }, size: { small: `gap-1`, large: `gap-3` } }}
  `;
  eq(styleOf(<Box />), tw`p-4 gap-3`);
});

test("defaults stay local across nested components", () => {
  const Base = tiwi.view`${{ $defaultVariants: { size: "compact" }, size: { compact: `p-2`, spacious: `p-4` } }}`;
  const Ext = tiwi(Base)`${{ $defaultVariants: { size: "large" }, size: { small: `gap-1`, large: `gap-3` } }}`;
  eq(styleOf(<Ext />), tw`p-2 gap-3`);
  eq(styleOf(<Ext $size={null} />), undefined);
});

test("memoised: unrelated prop changes give the same style object", () => {
  const B = tiwi.view`p-1 ${{ isDisabled: `opacity-50` }}`;
  let r: any;
  act(() => { r = create(<B testID="one" $isDisabled />); });
  const first = r.toJSON().props.tw;
  act(() => { r.update(<B testID="two" $isDisabled />); });
  assert.equal(r.toJSON().props.tw, first);
  act(() => { r.update(<B testID="two" />); });
  eq(r.toJSON().props.tw, tw`p-1`);
});

// Our additions to Tiwi's tests: what property-level merging has to get right.

test("context: a shadow colour in a variant colours the base's shadow", () => {
  const Card = tiwi.view`p-2 shadow-md shadow-neutral-200 ${{ isUrgent: `shadow-red-200` }}`;
  eq(styleOf(<Card />), tw`p-2 shadow-md shadow-neutral-200`);
  eq(styleOf(<Card $isUrgent />), tw`p-2 shadow-md shadow-red-200`);
});

test("context: gradient stops and ring colour in variants", () => {
  const Bar = tiwi.view`bg-linear-to-r from-violet-500 to-pink-500 focus:ring-2 ring-accent ${{ tone: { warm: `from-amber-400`, cool: `to-sky-500 ring-sky-500` } }}`;
  eq(styleOf(<Bar $tone="warm" />), tw`bg-linear-to-r from-amber-400 to-pink-500 focus:ring-2 ring-accent`);
  eq(styleOf(<Bar $tone="cool" />), tw`bg-linear-to-r from-violet-500 to-sky-500 focus:ring-2 ring-sky-500`);
});

test("context: a gradient's positions in variants, for the base's gradient (T700)", () => {
  const Bar = tiwi.view`bg-linear-to-r from-violet-500 via-sky-500 to-pink-500 ${{ at: { from: `from-10%`, via: `dark:via-45%`, to: `to-90%` } }}`;
  eq(styleOf(<Bar $at="from" />), tw`bg-linear-to-r from-violet-500 via-sky-500 to-pink-500 from-10%`);
  eq(styleOf(<Bar $at="via" />), tw`bg-linear-to-r from-violet-500 via-sky-500 to-pink-500 dark:via-45%`);
  eq(styleOf(<Bar $at="to" />), tw`bg-linear-to-r from-violet-500 via-sky-500 to-pink-500 to-90%`);
});

test("context: a dark ring color in a variant, for the base's ring (T679)", () => {
  const Field = tiwi.view`focus:ring-2 ring-sky-500 ${{ isWrong: `ring-red-500 dark:ring-red-300` }}`;
  eq(styleOf(<Field $isWrong />), tw`focus:ring-2 ring-red-500 dark:ring-red-300`);
});

test("context: a spring in a variant wins over the base's transition, and the reverse (T614)", () => {
  const A = tiwi.view`transition duration-300 ${{ isSprung: `spring-bouncy` }}`;
  eq(styleOf(<A $isSprung />), tw`spring-bouncy`);
  const B = tiwi.view`spring-bouncy ${{ isMoving: `transition`, isStill: `transition-none` }}`;
  eq(styleOf(<B $isMoving />), tw`spring-bouncy`);
  eq(styleOf(<B $isStill />), tw`transition-none`);
});

test("state and dark parts merge per property", () => {
  const B = tiwi.view`bg-surface hover:bg-raised dark:bg-black ${{ isPrimary: `bg-accent hover:bg-violet-600` }}`;
  eq(styleOf(<B $isPrimary />), tw`bg-surface hover:bg-raised dark:bg-black bg-accent hover:bg-violet-600`);
});

test("types: VariantPropsOf", () => {
  const B = tiwi.view`${{ isDisabled: `opacity-50`, size: { small: `p-2`, large: `p-4` } }}`;
  const p: VariantPropsOf<typeof B> = { $isDisabled: true, $size: "large" };
  eq(styleOf(<B {...p} />), tw`opacity-50 p-4`);
});
