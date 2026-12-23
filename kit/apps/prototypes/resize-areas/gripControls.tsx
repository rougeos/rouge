// The resize areas' values to tune (T448), each within the compositor's own maximum (grips.rs):
// the tint's switch, the five values, the corners' tips (cornerTips.ts, a trial on the rule), a reset to the defaults, and the values as one line for the
// compositor's control socket, to apply what is settled here to the real one word for word.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Switch } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { CORNER_INSIDE_MAX, INSIDE_MAX, OUT_MAX, REACH_MAX, setGripsLine, type Grips } from "./grips.ts";
import { GripSlider } from "./gripSlider.tsx";
import { WINDOW_RADIUS } from "./windows.ts";

//
// Props.
//

interface GripControlsProps {
  readonly grips: Grips;
  /** The corners' areas have their square tips, as the compositor's have. */
  readonly hasTips: boolean;
  /** The areas are tinted. */
  readonly isShown: boolean;
  readonly testID: string;
  readonly onGrips: (grips: Grips) => void;
  readonly onTips: (hasTips: boolean) => void;
  readonly onShown: (isShown: boolean) => void;
  readonly onReset: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
  p-3
  rounded-xl
  corner-continuous
  bg-surface-1
  border-hairline
  border-line-1
`;

const SwitchRow = tiwi(Row)`
  items-center
  gap-2
`;

const SwitchLabel = tiwi.text`
  grow
  text-xs
  text-primary
`;

const Legend = tiwi.text`
  whitespace-normal
  text-xs
  text-secondary
`;

const Divider = tiwi.view`
  h-px
  bg-line-1
`;

const LineTitle = tiwi.text`
  whitespace-normal
  text-xs
  text-secondary
`;

const Line = tiwi.text`
  whitespace-normal
  text-xs
  font-mono
  text-primary
  select-text
`;

//
// Component.
//

export const GripControls: FC<GripControlsProps> = props => {
  const { grips, hasTips, isShown, testID, onGrips, onTips, onShown, onReset } = props;
  const isAlongCurve = grips.corner_reach === undefined;
  // With the curve's span, the reach the window's corner gets (grips.rs, `reach`, on a window
  // larger than three times it).
  const curveReach = Math.max(1.25 * WINDOW_RADIUS, grips.corner_min);

  return (
    <Layout testID={testID}>
      <SwitchRow>
        <SwitchLabel><Tr>Show Areas</Tr></SwitchLabel>
        <Switch label={t`Show Areas`} isChecked={isShown} testID={`${testID}-show`} onChange={onShown} />
      </SwitchRow>
      <Legend><Tr>Tinted as the compositor tints them: an edge blue, a corner orange.</Tr></Legend>
      <Divider />
      <GripSlider name="out" label={t`outside the outline`} value={grips.out} max={OUT_MAX} testID={`${testID}-out`}
        onChange={(out) => onGrips({ ...grips, out })} />
      <GripSlider name="inside" label={t`inside, along an edge`} value={grips.inside} max={INSIDE_MAX} testID={`${testID}-inside`}
        onChange={(inside) => onGrips({ ...grips, inside })} />
      <GripSlider name="corner_inside" label={t`inside the curve`} value={grips.corner_inside} max={CORNER_INSIDE_MAX} testID={`${testID}-corner-inside`}
        onChange={(cornerInside) => onGrips({ ...grips, corner_inside: cornerInside })} />
      <SwitchRow>
        <SwitchLabel><Tr>Corners Reach Along the Curve</Tr></SwitchLabel>
        <Switch label={t`Corners Reach Along the Curve`} isChecked={isAlongCurve} testID={`${testID}-curve`}
          onChange={(isOn) => onGrips({ ...grips, corner_reach: isOn ? undefined : curveReach })} />
      </SwitchRow>
      <GripSlider name="corner_reach" label={t`fixed reach`} value={grips.corner_reach ?? curveReach} max={REACH_MAX} isDisabled={isAlongCurve}
        testID={`${testID}-corner-reach`} onChange={(reach) => onGrips({ ...grips, corner_reach: reach })} />
      <GripSlider name="corner_min" label={t`least reach`} value={grips.corner_min} max={REACH_MAX} isDisabled={!isAlongCurve}
        testID={`${testID}-corner-min`} onChange={(cornerMin) => onGrips({ ...grips, corner_min: cornerMin })} />
      <SwitchRow>
        <SwitchLabel><Tr>Square Corner Tips</Tr></SwitchLabel>
        <Switch label={t`Square Corner Tips`} isChecked={hasTips} testID={`${testID}-tips`} onChange={onTips} />
      </SwitchRow>
      <Button size="small" testID={`${testID}-reset`} onPress={onReset}><Tr>Reset to the Defaults</Tr></Button>
      <Divider />
      <LineTitle><Tr>For the compositor's control socket:</Tr></LineTitle>
      <Line testID={`${testID}-line`}>{setGripsLine(grips)}</Line>
      {hasTips ? undefined : <LineTitle><Tr>Corners without tips are not one of these values: they need a change to the compositor's rule.</Tr></LineTitle>}
    </Layout>
  );
};
