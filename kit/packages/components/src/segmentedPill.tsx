// The raised segment of a SegmentedControl: one pill, which moves to the segment that is chosen.
// It stretches toward where it goes, then closes up behind (T1893; the owner, 2026-12-28: "Yes
// for: 0.2s, option B.").
//
// How it learns its place without measuring: under the segments lies a second row of the same
// segments, not seen, in which the pill holds the segment that was chosen. The layout places it,
// and it moves on its spring from where it is drawn to where the layout puts it, keeping its speed
// when it is turned around.
import { useEffect, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { useIsMotionReduced } from "@rouge-kit/react";
import { useOnMaterial } from "./material-context.ts";
import { useMetrics, controlStyle, type ControlSize } from "./scale.ts";
import { SegmentContent } from "./segmentContent.tsx";
import type { SegmentOption } from "./segmentedControl.tsx";

//
// Constants.
//

/** How long the pill lies over both the old place and the new one before it closes up, in
 *  milliseconds: a tenth of its spring (motion-state, 0.2 s). One spring moves both its edges, so
 *  the edge behind starts this much later than the edge ahead. */
const REACH = 20;

//
// Props.
//

interface SegmentedPillProps {
  readonly options: SegmentOption<string>[];
  /** The chosen segment's place among the options. */
  readonly index: number;
  readonly hasEqualSegments?: boolean;
  readonly size: ControlSize;
  readonly testID?: string;
}

//
// Style.
//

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
  motion-state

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

  ${{
    equal: `
      flex-1
      min-w-0
    `,
  }}
`;

//
// Component.
//

export const SegmentedPill: FC<SegmentedPillProps> = props => {
  const { options, index, hasEqualSegments, size, testID } = props;
  const m = useMetrics(size);
  const isOnMaterial = useOnMaterial();
  const isMotionReduced = useIsMotionReduced();
  // Where the pill closed up last. It follows the choice a moment later.
  const [closed, setClosed] = useState(index);
  useEffect(() => {
    const timer = setTimeout(() => setClosed(index), REACH);
    return () => clearTimeout(timer);
  }, [index]);
  // With Reduce Motion nothing travels, so it never reaches: it is one segment wide at all times.
  const other = isMotionReduced ? index : closed;
  const from = Math.min(index, other);
  const to = Math.max(index, other);

  const place = { ...controlStyle(m), h: undefined, radius: m.radius - 2 };
  const unseen = (option: SegmentOption<string>): ReactNode => (
    <Unseen key={option.value} style={place} $equal={hasEqualSegments}>
      <SegmentContent option={option} size={size} ink={undefined} />
    </Unseen>
  );
  const cells: ReactNode[] = [];
  options.forEach((option, i) => {
    if (i === from) {
      cells.push(
        <Pill key="pill" style={{ radius: m.radius - 2, grow: hasEqualSegments ? to - from + 1 : undefined }} $equal={hasEqualSegments} $material={isOnMaterial} testID={testID && `${testID}-pill`}>
          {options.slice(from, to + 1).map(unseen)}
        </Pill>,
      );
    } else if (i < from || i > to) {
      cells.push(
        <Place key={option.value} $equal={hasEqualSegments}>
          {unseen(option)}
        </Place>,
      );
    }
  });

  return <UnderRow aria-hidden>{cells}</UnderRow>;
};
