// Checkbox: not in the reference (inventory.md); ours, drawn in the same language as the switch,
// with classic macOS behaviour. A 14 px box, radius 4, in a 26 px row; the label is part of the
// target (a click on it toggles), Space toggles. Off: surface fill and a line-2 edge; on and
// mixed: the accent with a white check or dash (stroke 3 on the 24 grid, so about 1.75 px at
// 14 px). Pressed: off darkens one rung, on turns accent-active. A proposal for the owner to judge
// in the canvas.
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
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface CheckboxProps {
  /** The accessible name when there is no visible label. */
  readonly label?: Text;
  /** The visible label; it is part of the click target. Too long for its row, it wraps. */
  readonly children?: string;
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
  checked:border-accent
  checked:group-active:bg-accent-active
  checked:group-active:border-accent-active

  dark:checked:bg-accent
  dark:checked:group-active:bg-accent-active

  focus-visible:ring-2
  ring-focus-ring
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
  const isFilled = isChecked || !!isMixed;
  const m = useMetrics(useControlSize(sizeGiven));
  const host = usePressable({ isDisabled, forceState, testID, label: label ?? children, role: "checkbox", onPress: () => setIsChecked(isMixed ? true : !isChecked) });
  const glyph = m.box - 2;
  const stroke = (3 * glyph) / 24;

  return (
    <CheckRow style={{ min_h: m.height, radius: m.radius, size: m.text, lh: m.line, gap: m.gap }} {...host} forceState={undefined} aria-checked={isMixed ? "mixed" : isChecked}>
      <PressableContext.Provider value={undefined}>
        <BoxLine style={{ h: m.height }} role="none">
          <CheckBox style={{ w: m.box, h: m.box }} aria-checked={isFilled} role="none" forceState={forced.forceState} testID={testID && `${testID}-box`}>
            {isMixed ? <Dash style={{ w: (14 * glyph) / 24 + stroke, h: stroke }} role="none" /> : isChecked ? <Icon icon={check} size={glyph} stroke={3} /> : undefined}
          </CheckBox>
        </BoxLine>
        {children ? <Label style={wrappingLabelStyle(m)}>{children}</Label> : undefined}
      </PressableContext.Provider>
    </CheckRow>
  );
};
