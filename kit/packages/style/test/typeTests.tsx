// Tiwi's type tests (src/__tests__/typeTests.tsx, github.com/baqhub/tiwi 4.0.0, MIT), ported to
// our intrinsic elements. Checked by `tsc -p test/tsconfig.json`: every @ts-expect-error must
// be an error, everything else must be clean. typeErrors.tsx (not type-checked in the build)
// holds the same mistakes without the markers, to record the messages a developer sees.
import type { ComponentProps, FC } from "react";
import { tiwi, type TiwiVariantDefinition, type VariantPropsOf, type VariantsOf } from "@rouge-kit/style";

// Props of the intrinsic element are kept.
{
  const Field = tiwi.input``;
  const _ok = <Field placeholder="Name" multiline />;
  // @ts-expect-error Unsupported prop on <view>.
  const _bad = <tiwi.view placeholder="x" />;
}

// Components with and without className.
{
  const C = (_: { className?: string }) => <></>;
  const _T = tiwi(C);
  const D = () => <></>;
  // @ts-expect-error No className.
  const _U = tiwi(D);
  const E = (_: { className?: number }) => <></>;
  // @ts-expect-error className cannot take a string.
  const _V = tiwi(E);
}

// Required props of a wrapped component stay required.
{
  const C: FC<{ className?: string; isEnabled: boolean }> = () => <></>;
  const S = tiwi(C)``;
  const _ok = <S isEnabled />;
  // @ts-expect-error Missing prop.
  const _bad = <S />;
}

// Direct boolean and grouped variant props are inferred.
{
  const Button = tiwi.view`
    ${{ isDisabled: `opacity-50`, size: { small: `p-2`, large: `p-4` } }}
  `;
  const _a = <Button $isDisabled $size="small" />;
  const _b = <Button $isDisabled={false} $size="large" />;
  type P = ComponentProps<typeof Button>;
  const _p: P = { $size: "small" };
  type VP = VariantPropsOf<typeof Button>;
  const _vp: VP = { $isDisabled: true, $size: "large" };
  type V = VariantsOf<typeof Button>;
  const _v: V = "isDisabled";
  // @ts-expect-error Unsupported size.
  const _c = <Button $size="huge" />;
  // @ts-expect-error Variants use their prefixed prop.
  const _d = <Button size="small" />;
  // @ts-expect-error Grouped variants do not take booleans.
  const _e = <Button $size />;
  // @ts-expect-error Boolean variants do not take strings.
  const _f = <Button $isDisabled="true" />;
}

// Inherited group values merge; unknown ones are errors.
{
  const Button = tiwi.view`${{ size: { small: `p-2`, large: `p-4` } }}`;
  const Ext = tiwi(Button)`${{ size: { medium: `p-3` } }}`;
  const _a = <Ext $size="small" />;
  const _b = <Ext $size="medium" />;
  // @ts-expect-error Unsupported inherited size.
  const _c = <Ext $size="extra-large" />;
}

// Annotated reusable definitions.
{
  const definition: TiwiVariantDefinition = { size: { small: `p-2`, large: `p-4` } };
  const B = tiwi.view`${definition}`;
  const _ok = <B $size="small" />;
}

// Defaults are checked against the sibling variants.
{
  const _ok = tiwi.view`${{ $defaultVariants: { size: "small", isDisabled: true }, size: { small: `p-2`, large: `p-4` }, isDisabled: `opacity-50` }}`;
  // @ts-expect-error Defaults must reference a sibling variant.
  const _k = tiwi.view`${{ $defaultVariants: { tone: "primary" }, size: { small: `p-2` } }}`;
  // @ts-expect-error Grouped defaults must use a defined option.
  const _g = tiwi.view`${{ $defaultVariants: { size: "medium" }, size: { small: `p-2`, large: `p-4` } }}`;
  // @ts-expect-error Boolean defaults must be booleans.
  const _b = tiwi.view`${{ $defaultVariants: { isDisabled: "true" }, isDisabled: `opacity-50` }}`;
}

// Our elements: text, input, scroll builders exist; DOM elements do not.
{
  const _T = tiwi.text`text-sm`;
  const _S = tiwi.scroll`grow`;
  // @ts-expect-error No DOM elements on our entry.
  const _D = tiwi.div`p-2`;
}
