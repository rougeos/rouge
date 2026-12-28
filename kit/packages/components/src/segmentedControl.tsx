// SegmentedControl: not in the reference (inventory.md); ours, drawn in the same language as the
// switch, with classic macOS behaviour. A 26 px fill-2 track with a 2 px inset; the selected
// segment is a raised surface-1 (dark: fill-4) pill with shadow-xs, radius 8 inside the track's
// 10, so the corners stay concentric. Arrow keys move focus between segments; Space selects
// (macOS: selection does not follow focus in a segmented control; Return stays the window's
// default button). A proposal for the owner to judge in the canvas.
import type { Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "./icon.tsx";
import { useOnMaterial } from "./material-context.ts";
import { PressableContext, usePressable } from "./usePressable.ts";
import { useMetrics, useControlSize, controlStyle, labelStyle, type ControlSize } from "./scale.ts";
import { useInToolbar } from "./toolbar-context.ts";
import { useControlled } from "./useControlled.ts";
import type { Text } from "@rouge-kit/intl";

//
// Constants.
//

/** The track's inset round its segments (SegTrack's p-0.5). */
const TRACK = 2;

//
// Props.
//

export interface SegmentOption<V extends string> {
  readonly value: V;
  /** The text, or the accessible name of an icon segment. */
  readonly label: Text;
  readonly icon?: IconData;
  /** Show only the icon (the label names it). */
  readonly isIconOnly?: boolean;
  /** This segment cannot be chosen (the rest of the control can): its ink turns to the disabled one,
   *  as AppKit draws a disabled segment's (the whole control disabled fades instead). */
  readonly isDisabled?: boolean;
}

export interface SegmentedControlProps<V extends string> {
  readonly label: Text;
  readonly options: SegmentOption<V>[];
  readonly value?: V;
  readonly defaultValue?: V;
  /** Takes no input, is skipped by Tab, and fades. */
  readonly isDisabled?: boolean;
  /** Segments share the control's width equally; the control fills its container's width. */
  readonly hasEqualSegments?: boolean;
  /** The control scale (scale.ts). */
  readonly size?: ControlSize;
  /** Previews only: per option value, states to force (each as a control's `forceState`). */
  readonly forceOptionState?: Partial<Record<V, ("press" | "focus")[]>>;
  readonly testID?: string;
  readonly onChange?: (value: V) => void;
}

interface SegmentItemProps<V extends string> {
  readonly option: SegmentOption<V>;
  readonly isSelected: boolean;
  readonly isDisabled?: boolean;
  /** This segment alone is disabled: its ink turns to the disabled one. */
  readonly isOff?: boolean;
  readonly hasEqualSegments?: boolean;
  readonly size: ControlSize;
  readonly force?: ("press" | "focus")[];
  readonly testID?: string;
  readonly onPick: () => void;
}

//
// Style.
//

// The box keeps the track at its own width in a column and centred on a row's centre line (a
// track that set its own alignment would override the row's).
const SegBox = tiwi.view`
  flex
  flex-row
  shrink-0
`;

const SegTrack = tiwi.view`
  flex
  flex-row
  items-stretch
  p-0.5
  gap-0.5
  corner-continuous
  bg-fill-2
  shrink-0
  disabled:opacity-disabled

  ${{
    equal: `flex-1`,
    // On a window's material (material-context.ts; T185): in dark the track is a button there
    // (button.tsx), its selected segment raised on it; in light today's track.
    material: `
      dark:bg-material-control
      dark:shadow-material-control
    `,
  }}
`;

const Segment = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  corner-continuous

  text-secondary
  active:bg-fill-2

  selected:text-primary
  selected:bg-surface-1
  selected:shadow-xs
  dark:selected:bg-fill-4
  selected:active:bg-surface-1
  dark:selected:active:bg-fill-4

  focus-visible:ring-2
  ring-focus-ring
  ring-inset

  ${{
    equal: `
      flex-1
      min-w-0
    `,
    dim: {
      chrome: `selected:inactive:text-secondary`,
      material: `selected:inactive:text-secondary-material`,
    },
    // On a window's material (T185): the selected segment white in light, white 20% over the
    // track in dark, with the material's shadow in place of shadow-xs and its dark ring.
    material: `
      text-secondary-material
      selected:bg-material-segment
      selected:active:bg-material-segment
      selected:shadow-material-control
      dark:selected:bg-material-segment
      dark:selected:active:bg-material-segment
      dark:selected:shadow-material-control
    `,
    off: `text-disabled`,
  }}
`;

const Label = tiwi.text`
  truncate-fade
`;

//
// Component.
//

export function SegmentedControl<V extends string>(props: SegmentedControlProps<V>) {
  const { label, options, value, defaultValue, isDisabled, hasEqualSegments, size: sizeGiven, forceOptionState, testID, onChange } = props;
  const [selected, setSelected] = useControlled<V | undefined>(value, defaultValue, onChange as (v: V | undefined) => void);
  const size = useControlSize(sizeGiven);
  const m = useMetrics(size);
  const isOnMaterial = useOnMaterial();

  // A group is not one control: what a parent gives a pressable reaches none of its segments.
  return (
    <SegBox>
      <SegTrack
        style={{ h: m.height, radius: m.radius }}
        $equal={hasEqualSegments}
        $material={isOnMaterial}
        role="radiogroup"
        aria-label={label}
        focusGroup
        disabled={isDisabled}
        testID={testID}
      >
        <PressableContext.Provider value={undefined}>
          {options.map((o) => (
            <SegmentItem key={o.value} option={o} isSelected={selected === o.value} isDisabled={isDisabled || o.isDisabled} isOff={!isDisabled && !!o.isDisabled} hasEqualSegments={hasEqualSegments} size={size} force={forceOptionState?.[o.value]} testID={testID && `${testID}-${o.value}`} onPick={() => setSelected(o.value)} />
          ))}
        </PressableContext.Provider>
      </SegTrack>
    </SegBox>
  );
}

function SegmentItem<V extends string>(props: SegmentItemProps<V>) {
  const { option, isSelected, isDisabled, isOff, hasEqualSegments, size, force, testID, onPick } = props;
  const isInToolbar = useInToolbar();
  const host = usePressable({ label: option.label, role: "radio", isDisabled, forceState: force, onPress: onPick, testID });
  const m = useMetrics(size);
  const isOnMaterial = useOnMaterial();
  // The label stands the scale's side padding from the control's edge, the track's inset counted
  // (T454).
  const side = m.pad - TRACK;

  return (
    <Segment style={{ ...controlStyle(m), h: undefined, radius: m.radius - TRACK, pl: side, pr: side }} $equal={hasEqualSegments} $dim={!isInToolbar ? undefined : isOnMaterial ? "material" : "chrome"} $material={isOnMaterial} $off={isOff} {...host} aria-checked={isSelected} aria-selected={isSelected}>
      {option.icon ? <Icon icon={option.icon} size={m.icon} /> : undefined}
      {option.isIconOnly && option.icon ? undefined : <Label style={labelStyle(m)}>{option.label}</Label>}
    </Segment>
  );
}
