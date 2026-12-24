// A segmented control for the spacing review (T454): a still copy of the library's
// (segmentedControl.tsx), the second segment selected. The first label stands its size's side
// padding from the control's edge, as a button's does, or 2 pt further in as today, because the
// library adds the padding to the track.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Icon, Row, useMetrics, type ControlSize } from "@rouge-kit/components";
import type { Icon as IconData } from "@rouge-kit/icons";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Types.
//

export interface CopySegment {
  readonly key: string;
  readonly label: Text;
  /** Drawn in the label's place. */
  readonly icon?: IconData;
}

//
// Constants.
//

const TRACK = 2;

//
// Props.
//

interface CopySegmentsProps {
  readonly segments: readonly CopySegment[];
  readonly size: ControlSize;
  /** On a window's material: its colors there. */
  readonly isOnMaterial?: boolean;
}

//
// Style.
//

const Box = tiwi(Row)`
  relative
  shrink-0
`;

const Track = tiwi(Row)`
  items-stretch
  p-0.5
  gap-0.5
  corner-continuous
  bg-fill-2

  ${{
    material: `
      dark:bg-material-control
      dark:shadow-material-control
    `,
  }}
`;

const Segment = tiwi(Row)`
  items-center
  justify-center
  corner-continuous
  text-secondary

  ${{
    look: {
      rest: "",
      selected: `
        text-primary
        bg-surface-1
        shadow-xs
        dark:bg-fill-4
      `,
      selectedOnMaterial: `
        text-primary
        bg-material-segment
        shadow-material-control
      `,
    },
  }}
`;

const Label = tiwi.text`
  truncate
`;

//
// Component.
//

export const CopySegments: FC<CopySegmentsProps> = props => {
  const { segments, size, isOnMaterial = false } = props;
  const m = useMetrics(size);
  const edge = m.pad + useMeasures().segmentExtra;
  return (
    <Box>
      <Track role="none" $material={isOnMaterial} style={{ h: m.height, radius: m.radius }}>
        {segments.map((segment, i) => (
          <Segment key={segment.key} role="none" $look={i !== 1 ? "rest" : isOnMaterial ? "selectedOnMaterial" : "selected"} style={{ radius: m.radius - TRACK, size: m.text, lh: m.line, pl: edge - TRACK, pr: edge - TRACK }}>
            {segment.icon ? <Icon icon={segment.icon} size={m.icon} /> : <Label style={m.lower > 0 ? { pt: m.lower * 2 } : { pb: -m.lower * 2 }}>{segment.label}</Label>}
          </Segment>
        ))}
      </Track>
      <SpaceMark value={edge} change="segmentExtra" left={0} top={0} width={edge} height={m.height} number={isOnMaterial ? undefined : "above"} />
      <SpaceMark value={edge} change="segmentExtra" right={0} top={0} width={edge} height={m.height} number={isOnMaterial ? undefined : "above"} />
    </Box>
  );
};
