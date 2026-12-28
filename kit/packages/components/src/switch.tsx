// Switch: the reference's (components.md, section 9).
//
// Turning on or off, the thumb travels on the reference's curve, 250 ms of
// cubic-bezier(0.34, 1.4, 0.64, 1) (--motion-toggle, `ease-overshoot`: about 5% past its rest,
// then back), the same both ways (owner, 2026-12-18), and the track's colour fades between the
// off fill and the accent over the same 250 ms, with no bounce: the thumb may overshoot, a
// colour must not pass the accent (owner, 2026-12-16: "the accent color of the switch should
// fade"), whether by pointer or keyboard. The thumb moves by its inline-start inset, not a
// translation: the renderer moves its frame at paint without laying out again, and an inset
// follows the reading direction where a translation would not. A press shows on the thumb only,
// at once: it turns knob-pressed while the switch (its track, or the row with its label) is
// pressed; the track's colour does not change (owner, 2026-12-16; macOS measured in the test VM:
// only the knob changes). The track and the labelled row are groups (`group`), the thumb follows
// their press (`group-active:`, group_press in the core).
//
// A label that does not fit its row wraps and the row grows, as a checkbox's and a radio's do
// (T870). The track stays on the label's first line.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { PressableContext, usePressable } from "./usePressable.ts";
import { useForced, type ForcedState } from "./preview.tsx";
import { useMetrics, useControlSize, wrappingLabelStyle, type ControlSize } from "./scale.ts";
import { useControlled } from "./useControlled.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface SwitchProps {
  /** Names the setting; required when there is no visible label. */
  readonly label?: Text;
  /** A visible label before the switch, part of its click target (as a checkbox's). Too long for
   *  its row, it wraps. */
  readonly children?: string;
  readonly isChecked?: boolean;
  readonly isInitiallyChecked?: boolean;
  /** Takes no input, is skipped by Tab, and fades. */
  readonly isDisabled?: boolean;
  /** The switch's picture alone, at `isChecked`: for a row that is itself the switch, with its
   *  name, its state and its press (a menu's). */
  readonly isDrawnOnly?: boolean;
  /** The control scale (scale.ts): with a label, the row's height and text. The switch itself
   *  keeps one size. */
  readonly size?: ControlSize;
  /** Previews only: paint as pressed or keyboard focused (see preview.tsx). */
  readonly forceState?: ForcedState[];
  readonly testID?: string;
  readonly onChange?: (isChecked: boolean) => void;
}

//
// Style.
//

const Track = tiwi.view`
  group
  w-[38px]
  h-5
  shrink-0
  rounded-full
  corner-continuous
  bg-fill-4
  transition
  duration-250
  ease-out
  checked:bg-accent
  focus-visible:ring-2
  ring-focus-ring
  disabled:opacity-disabled
`;

const Thumb = tiwi.view`
  absolute
  top-0.5
  inset-s-0.5
  w-[22px]
  h-4
  rounded-full
  corner-continuous
  bg-knob
  group-active:bg-knob-pressed
  shadow-sm
  transition
  duration-250
  ease-overshoot

  ${{
    on: `inset-s-3.5`,
  }}
`;

// The labelled switch: the row is the pressable (its label is part of the target), so it is a
// group and the thumb inside it shows the row's press.
const LabelledRow = tiwi.view`
  group
  flex
  flex-row
  items-start
  min-w-0
  justify-between
  disabled:opacity-disabled
  text-primary
`;

// As tall as a one-line row, so that the track is centred on the label's first line.
const TrackLine = tiwi.view`
  flex
  items-center
  shrink-0
`;

// The label takes its text's width and wraps in a row too narrow for it; the row's free space goes
// between the label and the track, which ends the row (a settings list). A growing label is not
// used: a growing element starts from no width, so in a row sized to its content the label had none.
const Label = tiwi.text`
  shrink
  min-w-0
  whitespace-normal
`;

//
// Component.
//

export const Switch: FC<SwitchProps> = props => {
  const { label, children, isChecked: isCheckedGiven, isInitiallyChecked = false, isDisabled, isDrawnOnly, size: sizeGiven, forceState, testID, onChange } = props;
  const [isChecked, setIsChecked] = useControlled(isCheckedGiven, isInitiallyChecked, onChange);
  const forced = useForced(forceState);
  const m = useMetrics(useControlSize(sizeGiven));
  const host = usePressable({ isDisabled, forceState, testID, label: label ?? children, role: "switch", onPress: () => setIsChecked(!isChecked) });

  if (isDrawnOnly) {
    return (
      <Track role="none" aria-checked={isChecked} testID={testID}>
        <Thumb $on={isChecked} />
      </Track>
    );
  }

  if (!children) {
    return (
      <Track {...host} aria-checked={isChecked}>
        <Thumb $on={isChecked} testID={testID && `${testID}-thumb`} />
      </Track>
    );
  }

  return (
    <LabelledRow style={{ min_h: m.height, radius: m.radius, size: m.text, lh: m.line, gap: m.gap }} {...host} forceState={undefined} aria-checked={isChecked}>
      <PressableContext.Provider value={undefined}>
        <Label style={wrappingLabelStyle(m)}>{children}</Label>
      </PressableContext.Provider>
      <TrackLine style={{ h: m.height }} role="none">
        <Track aria-checked={isChecked} role="none" forceState={forced.forceState} testID={testID && `${testID}-track`}>
          <Thumb $on={isChecked} testID={testID && `${testID}-thumb`} />
        </Track>
      </TrackLine>
    </LabelledRow>
  );
};
