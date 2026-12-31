// Checkbox: not in the reference (inventory.md); ours, drawn in the same language as the switch,
// with classic macOS behaviour. A box of the control scale's box size (scale.ts), radius 4; the label is part of the
// target (a click on it toggles), Space toggles. Off: flat, surface fill and a line-2 edge. On and
// mixed: the accent lit from above, a little lighter at the top than at the bottom, with no shadow
// under it and no border, a faint edge (in dark a light top edge instead), and a check or dash in
// the accent's ink (stroke 3 on the 24 grid). The owner chose it (T1870): "Let's go for lit no
// shadow". Pressed: off darkens one rung, on turns accent-active. On a row selected in the accent
// (OnAccent, selection-look.ts) the on box has a 1 pt inner edge, or it half vanishes there.
//
// A label that does not fit its row wraps and the row grows, as a radio's does: what a person agrees
// to is never cut (T870). The box stays on the label's first line, and every line is the target.
//
// The row takes the control scale's height, text and gap; the box its box size (scale.ts). The
// row is the pressable (its label is part of the target), so it is a group and the box inside it
// shows the row's press (`group-active:`, at once; a press on the label shows on the box as a
// press on the box does).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { check } from "@rouge-kit/icons";
import { Icon } from "./icon.tsx";
import { PressableContext, usePressable } from "./usePressable.ts";
import { useForced, type ForcedState } from "./preview.tsx";
import { useMetrics, useControlSize, wrappingLabelStyle, type ControlSize } from "./scale.ts";
import { useControlled } from "./useControlled.ts";
import { useOnAccent } from "./selection-look.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface CheckboxProps {
  /** The accessible name when there is no visible label. */
  readonly label?: Text;
  /** The visible label; it is part of the click target. Too long for its row, it wraps. */
  readonly children?: Text;
  readonly isChecked?: boolean;
  readonly isInitiallyChecked?: boolean;
  /** Neither on nor off (some of a group); a press turns it on. */
  readonly isMixed?: boolean;
  /** Takes no input, is skipped by Tab, and fades. */
  readonly isDisabled?: boolean;
  /** The control scale (scale.ts): the row's height and the label's text. */
  readonly size?: ControlSize;
  /** Previews only: paint as pressed or keyboard focused (see preview.tsx). */
  readonly forceState?: ForcedState[];
  readonly testID?: string;
  readonly onChange?: (isChecked: boolean) => void;
}

//
// Style.
//

const CheckRow = tiwi.view`
  group
  flex
  flex-row
  items-start
  min-w-0
  disabled:opacity-disabled
  text-primary
`;

// As tall as a one-line row, so that the box is centred on the label's first line.
const BoxLine = tiwi.view`
  flex
  items-center
  shrink-0
`;

const CheckBox = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  rounded-box
  corner-continuous

  bg-surface-1
  dark:bg-fill-3
  border
  border-line-2
  text-on-accent

  group-active:bg-fill-3
  dark:group-active:bg-fill-4
  checked:bg-accent
  checked:bg-linear-to-b
  checked:from-[rgb(255_255_255/0.08)]
  checked:to-[rgb(0_0_0/0.06)]
  checked:border-0
  checked:shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.1)]
  checked:group-active:bg-accent-active

  dark:checked:bg-accent
  dark:checked:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.3)]
  dark:checked:group-active:bg-accent-active

  focus-visible:ring-2
  ring-focus-ring

  ${{
    onAccent: `
      checked:shadow-[inset_0_0_0_1px_rgb(0_0_0/0.14)]
      dark:checked:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.3),inset_0_0_0_1px_rgb(0_0_0/0.22)]
    `,
  }}
`;

// The mixed state's dash: the minus glyph's line (14 of 24 units long, stroke 3, round caps) as
// a box, so its fill snaps to whole device pixels. Drawn as a stroked glyph it straddled two pixel
// rows at scale 1 (a 1.5 pt line centred on a pixel edge) and showed pale; as a box it is two
// solid rows at scale 1 and the same three at scale 2.
const Dash = tiwi.view`
  rounded-full
  corner-continuous
  bg-on-accent
  shrink-0
`;

const Label = tiwi.text`
  shrink
  min-w-0
  whitespace-normal
`;

//
// Component.
//

export const Checkbox: FC<CheckboxProps> = props => {
  const { label, children, isChecked: isCheckedGiven, isInitiallyChecked = false, isMixed, isDisabled, size: sizeGiven, forceState, testID, onChange } = props;
  const [isChecked, setIsChecked] = useControlled(isCheckedGiven, isInitiallyChecked, onChange);
  const forced = useForced(forceState);
  const isOnAccent = useOnAccent();
  const isFilled = isChecked || !!isMixed;
  const m = useMetrics(useControlSize(sizeGiven));
  const host = usePressable({ isDisabled, forceState, testID, label: label ?? children, role: "checkbox", onPress: () => setIsChecked(isMixed ? true : !isChecked) });
  const glyph = m.box - 2;
  const stroke = (3 * glyph) / 24;

  return (
    <CheckRow style={{ min_h: m.height, radius: m.radius, size: m.text, lh: m.line, gap: m.gap }} {...host} forceState={undefined} aria-checked={isMixed ? "mixed" : isChecked}>
      <PressableContext.Provider value={undefined}>
        <BoxLine style={{ h: m.height }} role="none">
          <CheckBox $onAccent={isOnAccent} style={{ w: m.box, h: m.box }} aria-checked={isFilled} role="none" forceState={forced.forceState} testID={testID && `${testID}-box`}>
            {isMixed ? <Dash style={{ w: (14 * glyph) / 24 + stroke, h: stroke }} role="none" /> : isChecked ? <Icon icon={check} size={glyph} stroke={3} /> : undefined}
          </CheckBox>
        </BoxLine>
        {children ? <Label style={wrappingLabelStyle(m)}>{children}</Label> : undefined}
      </PressableContext.Provider>
    </CheckRow>
  );
};
