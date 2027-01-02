// SegmentedControl: not in the reference (inventory.md); ours, drawn in the same language as the
// switch, with classic macOS behaviour. A 26 px fill-2 track with a 2 px inset; the selected
// segment is a raised surface-1 (dark: fill-4) pill with shadow-xs, radius 8 inside the track's
// 10, so the corners stay concentric. The pill moves to the segment chosen (segmentedPill.tsx).
// Arrow keys move focus between segments; Space selects
// (macOS: selection does not follow focus in a segmented control; Return stays the window's
// default button). A proposal for the owner to judge in the canvas.
import type { Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { useIsMotionReduced } from "@rouge-kit/react";
import { useOnMaterial } from "./material-context.ts";
import { PressableContext, usePressable } from "./usePressable.ts";
import { useMetrics, useControlSize, segmentStyle, type ControlSize } from "./scale.ts";
import { useInToolbar } from "./toolbar-context.ts";
import { useControlled } from "./useControlled.ts";
import { SegmentedPill } from "./segmentedPill.tsx";
import { SegmentContent, type SegmentInk } from "./segmentContent.tsx";
import { CrossFade } from "./crossFade.tsx";
import { sourceOf, useLocale, type Text } from "@rouge-kit/intl";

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
  /** Other options given to the control cross-fade in place (CrossFade), and the track takes
   *  their width on a spring; with Reduce Motion, words and width change at once. Not with
   *  `hasEqualSegments`. */
  readonly isCrossFading?: boolean;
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
  readonly isCrossFading: boolean;
  readonly size: ControlSize;
  readonly force?: ("press" | "focus")[];
  /** What the control is made of: with another, what it shows is drawn anew, where it is now. */
  readonly shape: string;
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
  corner-continuous
  bg-fill-2
  shrink-0
  disabled:opacity-disabled

  ${{
    // The room around the segments and between them; where they cross-fade, their own row has it.
    padded: `
      p-0.5
      gap-0.5
    `,
    equal: `flex-1`,
    // While labels cross-fade, what leaves, blurs or arrives is cut at the track, which is on its
    // way to its new width. The spring is the track's own: without it the track takes its width at
    // once wherever nothing around it has a spring for it to take.
    crossFading: `
      overflow-hidden
      motion-resize
    `,
    // On a window's material (material-context.ts; T185): in dark the track is a button there
    // (button.tsx), its selected segment raised on it; in light today's track.
    material: `
      dark:bg-material-control
      dark:shadow-material-control
    `,
  }}
`;

// The segments that cross-fade, with their own pill, so that both leave and arrive together.
const SegRow = tiwi.view`
  relative
  flex
  flex-row
  items-stretch
  p-0.5
  gap-0.5
`;

// The chosen segment has no fill of its own: the pill under it shows it.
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
    // A label that blurs as it cross-fades stays in its segment.
    crossFading: `overflow-hidden`,
  }}
`;

//
// Component.
//

export function SegmentedControl<V extends string>(props: SegmentedControlProps<V>) {
  const { label, options, value, defaultValue, isDisabled, hasEqualSegments, isCrossFading, size: sizeGiven, forceOptionState, testID, onChange } = props;
  const [selected, setSelected] = useControlled<V | undefined>(value, defaultValue, onChange as (v: V | undefined) => void);
  const size = useControlSize(sizeGiven);
  const m = useMetrics(size);
  const isOnMaterial = useOnMaterial();
  const index = options.findIndex((o) => o.value === selected);
  const { language } = useLocale();
  // Other options, another size or another language draw the pill and the letters anew, at rest: nothing travels.
  const shape = [language, size, !!hasEqualSegments, ...options.map((o) => `${o.value}:${sourceOf(o.label)}:${!!o.isIconOnly}`)].join(" ");

  // With Reduce Motion the track takes its new width at once, so the words do too: old ones left to
  // fade would be cut by the new width.
  const isMotionReduced = useIsMotionReduced();
  const doesCrossFade = !!isCrossFading && !hasEqualSegments && !isMotionReduced;
  const segments = (
    <>
      {index >= 0 ? <SegmentedPill key={shape} options={options} index={index} hasEqualSegments={hasEqualSegments} size={size} testID={testID} /> : undefined}
      <PressableContext.Provider value={undefined}>
        {options.map((o) => (
          <SegmentItem key={o.value} isCrossFading={doesCrossFade} option={o} isSelected={selected === o.value} isDisabled={isDisabled || o.isDisabled} isOff={!isDisabled && !!o.isDisabled} hasEqualSegments={hasEqualSegments} size={size} force={forceOptionState?.[o.value]} shape={shape} testID={testID && `${testID}-${o.value}`} onPick={() => setSelected(o.value)} />
        ))}
      </PressableContext.Provider>
    </>
  );

  // A group is not one control: what a parent gives a pressable reaches none of its segments.
  return (
    <SegBox>
      <SegTrack
        style={{ h: m.height, radius: m.radius }}
        $padded={!doesCrossFade}
        $equal={hasEqualSegments}
        $material={isOnMaterial}
        $crossFading={doesCrossFade}
        role="radiogroup"
        aria-label={label}
        focusGroup
        disabled={isDisabled}
        testID={testID}
      >
        {doesCrossFade ? (
          <CrossFade contentKey={shape} align="center">
            <SegRow role="none" style={{ h: m.height }}>{segments}</SegRow>
          </CrossFade>
        ) : segments}
      </SegTrack>
    </SegBox>
  );
}

function SegmentItem<V extends string>(props: SegmentItemProps<V>) {
  const { option, isSelected, isDisabled, isOff, hasEqualSegments, isCrossFading, size, force, shape, testID, onPick } = props;
  const isInToolbar = useInToolbar();
  const host = usePressable({ label: option.label, role: "radio", isDisabled, forceState: force, onPress: onPick, testID });
  const m = useMetrics(size);
  const isOnMaterial = useOnMaterial();

  const dim: SegmentInk = !isInToolbar ? "chosen" : isOnMaterial ? "dimMaterial" : "dim";
  const ink: SegmentInk = isOff ? "off" : isSelected ? dim : isOnMaterial ? "restMaterial" : "rest";

  return (
    <Segment style={segmentStyle(m)} $equal={hasEqualSegments} $crossFading={isCrossFading} {...host} aria-checked={isSelected} aria-selected={isSelected}>
      <SegmentContent key={shape} option={option} size={size} ink={ink} />
    </Segment>
  );
}
