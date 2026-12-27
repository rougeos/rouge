// T1893, a design round: a copy of SegmentedControl in which the selection moves, for the owner to
// choose how (segmentedMotion.canvas.tsx). Not exported and not for apps; the library's control is
// unchanged. The form chosen is then built into segmentedControl.tsx and this file goes.
//
// How the pill learns its place without measuring ("slide" and "stretch"): under the segments lies
// a second row of the same segments, not seen, in which one element, the pill, holds the segment
// that was chosen. The layout places it, and it moves on its spring from where it was drawn to
// where the layout puts it, keeping its speed when it is turned around.
import { useEffect, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "./icon.tsx";
import { useOnMaterial } from "./material-context.ts";
import { PressableContext, usePressable } from "./usePressable.ts";
import { useMetrics, useControlSize, controlStyle, labelStyle, type ControlSize } from "./scale.ts";
import { useInToolbar } from "./toolbar-context.ts";
import { useControlled } from "./useControlled.ts";
import type { SegmentOption } from "./segmentedControl.tsx";

//
// Types.
//

/** "slide": one pill travels. "stretch": it reaches toward the new segment, then closes up.
 *  "fade": no travel; the old pill fades as the new one comes. */
export type SegmentedMotionForm = "slide" | "stretch" | "fade";

//
// Constants.
//

/** How long "stretch" holds the pill reaching over both places, as a share of the spring's time. */
const REACH = 0.1;

//
// Props.
//

export interface SegmentedMotionProps {
  readonly label: string;
  readonly options: SegmentOption<string>[];
  readonly form: SegmentedMotionForm;
  /** The spring's time in seconds. */
  readonly duration: number;
  readonly value?: string;
  readonly defaultValue?: string;
  readonly isDisabled?: boolean;
  readonly hasEqualSegments?: boolean;
  readonly size?: ControlSize;
  readonly testID?: string;
}

interface SegmentItemProps {
  readonly option: SegmentOption<string>;
  readonly form: SegmentedMotionForm;
  readonly duration: number;
  readonly isSelected: boolean;
  readonly isDisabled?: boolean;
  readonly isOff?: boolean;
  readonly hasEqualSegments?: boolean;
  readonly size: ControlSize;
  readonly testID?: string;
  readonly onPick: () => void;
}

interface SegmentContentProps {
  readonly option: SegmentOption<string>;
  readonly size: ControlSize;
  /** The text's and the icon's color and the motion it moves on; none in the unseen row. */
  readonly ink?: string;
}

interface PillRowProps {
  readonly options: SegmentOption<string>[];
  readonly form: SegmentedMotionForm;
  readonly index: number;
  readonly duration: number;
  /** The first and last segment the pill lies over. */
  readonly from: number;
  readonly to: number;
  readonly hasEqualSegments?: boolean;
  readonly size: ControlSize;
  readonly testID?: string;
}

//
// Style.
//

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
    material: `
      dark:bg-material-control
      dark:shadow-material-control
    `,
  }}
`;

// The row under the segments: the same box as the track's content.
const UnderRow = tiwi.view`
  absolute
  inset-0
  flex
  flex-row
  items-stretch
  p-0.5
  gap-0.5
`;

const Place = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  corner-continuous

  ${{
    equal: `
      flex-1
      min-w-0
    `,
  }}
`;

const Pill = tiwi.view`
  flex
  flex-row
  items-stretch
  gap-0.5
  corner-continuous
  bg-surface-1
  shadow-xs
  dark:bg-fill-4
  motion-resize

  ${{
    equal: `
      flex-1
      min-w-0
    `,
    material: `
      bg-material-segment
      shadow-material-control
      dark:bg-material-segment
      dark:shadow-material-control
    `,
  }}
`;

const Unseen = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  opacity-0
`;

// "fade": every place has its own pill, seen under the chosen segment alone.
const FadePill = tiwi.view`
  absolute
  inset-0
  corner-continuous
  bg-surface-1
  shadow-xs
  dark:bg-fill-4
  opacity-0
  motion-state

  ${{
    shown: `opacity-100`,
    material: `
      bg-material-segment
      shadow-material-control
      dark:bg-material-segment
      dark:shadow-material-control
    `,
  }}
`;

// The chosen segment shows no fill of its own: the pill under it does.
const Segment = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  corner-continuous

  active:bg-fill-2
  selected:active:bg-transparent

  focus-visible:ring-2
  ring-focus-ring
  ring-inset

  ${{
    equal: `
      flex-1
      min-w-0
    `,
  }}
`;

const Label = tiwi.text`
  truncate
`;

// The ink's colors. They are on the text and the icon themselves, with the motion: a color
// that a child only inherits lands at once.
const INK = {
  on: "text-primary",
  rest: "text-secondary",
  off: "text-tertiary",
  dim: "inactive:text-tertiary",
};

//
// Component.
//

export const SegmentedMotion: FC<SegmentedMotionProps> = props => {
  const { label, options, form, duration, value, defaultValue, isDisabled, hasEqualSegments, size: sizeGiven, testID } = props;
  const [selected, setSelected] = useControlled<string | undefined>(value, defaultValue);
  const size = useControlSize(sizeGiven);
  const m = useMetrics(size);
  const isOnMaterial = useOnMaterial();
  const index = options.findIndex((o) => o.value === selected);
  // "stretch": where the pill closed up last. It follows the choice a moment later.
  const [rest, setRest] = useState(index);
  useEffect(() => {
    const timer = setTimeout(() => setRest(index), duration * REACH * 1000);
    return () => clearTimeout(timer);
  }, [index, duration]);
  const other = form === "stretch" && rest >= 0 && rest < options.length ? rest : index;
  // Other options, another size: another row, which appears in place and does not travel there.
  const shape = `${size} ${hasEqualSegments} ${options.map((o) => `${o.value}:${o.label}`).join(" ")}`;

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
        {index >= 0 ? <PillRow key={shape} form={form} index={index} options={options} duration={duration} from={Math.min(index, other)} to={Math.max(index, other)} hasEqualSegments={hasEqualSegments} size={size} testID={testID} /> : undefined}
        <PressableContext.Provider value={undefined}>
          {options.map((o) => (
            <SegmentItem key={o.value} option={o} form={form} duration={duration} isSelected={selected === o.value} isDisabled={isDisabled || o.isDisabled} isOff={!isDisabled && !!o.isDisabled} hasEqualSegments={hasEqualSegments} size={size} testID={testID && `${testID}-${o.value}`} onPick={() => setSelected(o.value)} />
          ))}
        </PressableContext.Provider>
      </SegTrack>
    </SegBox>
  );
};

const PillRow: FC<PillRowProps> = props => {
  const { options, form, index, duration, from, to, hasEqualSegments, size, testID } = props;
  const m = useMetrics(size);
  const isOnMaterial = useOnMaterial();
  const place = { ...controlStyle(m), h: undefined, radius: m.radius - 2 };
  const unseen = (o: SegmentOption<string>): ReactNode => (
    <Unseen key={o.value} style={{ ...place }} className={hasEqualSegments ? "flex-1 min-w-0" : undefined}>
      <SegmentContent option={o} size={size} />
    </Unseen>
  );
  const cells: ReactNode[] = [];
  options.forEach((o, i) => {
    if (form === "fade") {
      cells.push(
        <Place key={o.value} $equal={hasEqualSegments}>
          <FadePill spring={[duration, 0]} style={{ radius: m.radius - 2 }} $shown={i === index} $material={isOnMaterial} />
          {unseen(o)}
        </Place>,
      );
    } else if (i === from) {
      cells.push(
        <Pill key="pill" spring={[duration, 0]} style={{ radius: m.radius - 2 }} $equal={hasEqualSegments} $material={isOnMaterial} testID={testID && `${testID}-pill`}>
          {options.slice(from, to + 1).map(unseen)}
        </Pill>,
      );
    } else if (i < from || i > to) {
      cells.push(
        <Place key={o.value} $equal={hasEqualSegments}>
          {unseen(o)}
        </Place>,
      );
    }
  });

  return <UnderRow aria-hidden>{cells}</UnderRow>;
};

const SegmentContent: FC<SegmentContentProps> = props => {
  const { option, size, ink } = props;
  const m = useMetrics(size);

  return (
    <>
      {option.icon ? <Icon icon={option.icon} size={m.icon} className={ink} /> : undefined}
      {option.isIconOnly && option.icon ? undefined : <Label style={labelStyle(m)} className={ink}>{option.label}</Label>}
    </>
  );
};

const SegmentItem: FC<SegmentItemProps> = props => {
  const { option, form, duration, isSelected, isDisabled, isOff, hasEqualSegments, size, testID, onPick } = props;
  const isInToolbar = useInToolbar();
  const host = usePressable({ label: option.label, role: "radio", isDisabled, onPress: onPick, testID });
  const m = useMetrics(size);
  const isOnMaterial = useOnMaterial();
  // On the pill's own spring (0.3 s is `motion-resize`, 0.2 s `motion-state`), so that the ink
  // is never ahead of the pill.
  const motion = form !== "fade" && duration > 0.2 ? "motion-resize" : "motion-state";
  const color = isOff ? INK.off : isSelected ? INK.on : INK.rest;
  const ink = `${motion} ${color}${isInToolbar ? ` ${INK.dim}` : ""}`;

  return (
    <Segment style={{ ...controlStyle(m), h: undefined, radius: m.radius - 2 }} $equal={hasEqualSegments} {...host} aria-checked={isSelected} aria-selected={isSelected}>
      <SegmentContent option={option} size={size} ink={ink} />
    </Segment>
  );
};
