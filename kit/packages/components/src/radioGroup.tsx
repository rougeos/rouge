// RadioGroup: not in the reference (inventory.md); ours, drawn in the same language as the
// switch, with classic macOS behaviour. 14 px circles in 26 px rows. On: the accent with a 6 px
// white dot. Arrow keys move the selection (selection follows focus, as in macOS radio groups),
// Tab enters at the selected one. A proposal for the owner to judge in the canvas.
// A label that does not fit its row wraps and the row grows: an option is never cut, since it
// has to be read to be chosen. The circle stays on the label's first line.
//
// A row is the pressable (its label is part of the target), so it is a group and the circle
// inside it shows the row's press (`group-active:`).
import { tiwi } from "@rouge-kit/style";
import { PressableContext, usePressable } from "./usePressable.ts";
import { useForced } from "./preview.tsx";
import { useMetrics, useControlSize, wrappingLabelStyle, type ControlSize } from "./scale.ts";
import { useControlled } from "./useControlled.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface RadioOption<V extends string> {
  readonly value: V;
  readonly label: Text;
  readonly isDisabled?: boolean;
}

export interface RadioGroupProps<V extends string> {
  /** Names the group. */
  readonly label: Text;
  readonly options: RadioOption<V>[];
  readonly value?: V;
  readonly defaultValue?: V;
  /** Takes no input, is skipped by Tab, and fades. */
  readonly isDisabled?: boolean;
  /** The control scale (scale.ts): the rows' height and the labels' text. */
  readonly size?: ControlSize;
  /** The options' labels can be selected and copied, for options that are content (a question
   *  someone asked). A press on a label still picks its option. */
  readonly hasSelectableLabels?: boolean;
  /** Previews only: per option value, states to force (each as a control's `forceState`). */
  readonly forceOptionState?: Partial<Record<V, ("press" | "focus")[]>>;
  readonly testID?: string;
  readonly onChange?: (value: V) => void;
}

interface RadioRowProps<V extends string> {
  readonly option: RadioOption<V>;
  readonly isChecked: boolean;
  readonly isDisabled?: boolean;
  readonly size: ControlSize;
  readonly force?: ("press" | "focus")[];
  readonly isSelectable?: boolean;
  readonly testID?: string;
  readonly onPick: () => void;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-col
`;

const OptionRow = tiwi.view`
  group
  flex
  flex-row
  items-start
  min-w-0
  disabled:opacity-disabled
  text-primary
`;

// As tall as a one-line row, so that the circle is centred on the label's first line.
const CircleLine = tiwi.view`
  flex
  items-center
  shrink-0
`;

const RadioCircle = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  rounded-full

  bg-surface-1
  dark:bg-fill-3
  border
  border-line-2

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

// The dot scales with the circle: 3/7 of it, to the half point (6 in 14, as before).
const RadioDot = tiwi.view`
  rounded-full
  bg-on-accent
`;

const Label = tiwi.text`
  shrink
  min-w-0
  whitespace-normal

  ${{
    selectable: "select-text",
  }}
`;

//
// Component.
//

export function RadioGroup<V extends string>(props: RadioGroupProps<V>) {
  const { label, options, value, defaultValue, isDisabled, size: sizeGiven, forceOptionState, hasSelectableLabels, testID, onChange } = props;
  const size = useControlSize(sizeGiven);
  const [selected, setSelected] = useControlled<V | undefined>(value, defaultValue, onChange as (v: V | undefined) => void);

  // A group is not one control: what a parent gives a pressable reaches none of its options.
  return (
    <Layout role="radiogroup" aria-label={label} focusGroup focusFollows testID={testID}>
      <PressableContext.Provider value={undefined}>
        {options.map((o) => (
          <RadioRow key={o.value} option={o} isChecked={selected === o.value} isDisabled={isDisabled || o.isDisabled} size={size} isSelectable={hasSelectableLabels} force={forceOptionState?.[o.value]} testID={testID && `${testID}-${o.value}`} onPick={() => setSelected(o.value)} />
        ))}
      </PressableContext.Provider>
    </Layout>
  );
}

function RadioRow<V extends string>(props: RadioRowProps<V>) {
  const { option, isChecked, isDisabled, size, force, isSelectable, testID, onPick } = props;
  const forced = useForced(force);
  const host = usePressable({ label: option.label, role: "radio", isDisabled, forceState: force, onPress: onPick, testID });
  const m = useMetrics(size);
  const dot = Math.round((m.box * 3) / 7 * 2) / 2;

  return (
    <OptionRow style={{ min_h: m.height, radius: m.radius, size: m.text, lh: m.line, gap: m.gap }} {...host} forceState={undefined} aria-checked={isChecked}>
      <CircleLine style={{ h: m.height }} role="none">
        <RadioCircle style={{ w: m.box, h: m.box }} aria-checked={isChecked} role="none" forceState={forced.forceState} testID={testID && `${testID}-circle`}>
          {isChecked ? <RadioDot style={{ w: dot, h: dot }} /> : undefined}
        </RadioCircle>
      </CircleLine>
      <Label $selectable={isSelectable} style={wrappingLabelStyle(m)}>{option.label}</Label>
    </OptionRow>
  );
}
