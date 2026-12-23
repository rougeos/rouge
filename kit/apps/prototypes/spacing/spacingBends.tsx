// Where scales C (4, 8, 16, 24, 32) and D (4, 8, 12, 16, 24, 32) bend, for the spacing comparison (T454): the places
// inside the controls that no set moves (the control scale's 6 and 10 pt, scale.ts; the
// segmented control's 2 pt track, segmentedControl.tsx), drawn as they are today and as they
// would be if C or D held there too, rounded down and rounded up. Copies of the controls' look: the
// library's controls take their metrics from SCALE and do not change here.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t, type Text } from "@rouge-kit/intl";
import { Column, Icon, Row, SCALE, type ControlSize } from "@rouge-kit/components";
import { filePlus } from "@rouge-kit/icons";

//
// Types.
//

/** A control's side inset and icon-to-label gap, per size. */
type ControlSpacing = Readonly<Record<ControlSize, { readonly pad: number; readonly gap: number }>>;

interface Variant {
  readonly key: string;
  readonly label: Text;
  readonly controls: ControlSpacing;
  /** The segmented control's track: around and between its segments. */
  readonly track: number;
}

//
// Constants.
//

const SIZES: readonly ControlSize[] = ["small", "regular", "large"];

const VARIANTS: readonly Variant[] = [
  {
    key: "today",
    label: t`Today (and kept in every set): pad 6, 8, 10; icon to label 4, 6, 6; track 2`,
    controls: { small: { pad: 6, gap: 4 }, regular: { pad: 8, gap: 6 }, large: { pad: 10, gap: 6 } },
    track: 2,
  },
  {
    key: "down",
    label: t`D, rounded down: pad 4, 8, 8; icon to label 4, 4, 4; track 0 (no 2 in D)`,
    controls: { small: { pad: 4, gap: 4 }, regular: { pad: 8, gap: 4 }, large: { pad: 8, gap: 4 } },
    track: 0,
  },
  {
    key: "up",
    label: t`D, rounded up: pad 8, 8, 12; icon to label 4, 8, 8; track 4`,
    controls: { small: { pad: 8, gap: 4 }, regular: { pad: 8, gap: 8 }, large: { pad: 12, gap: 8 } },
    track: 4,
  },
];

//
// Style.
//

const Panel = tiwi(Column)`
  w-[540px]
  gap-3
  p-4
  rounded-xl
  bg-surface-1
  ring-1
  ring-line-1
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Line = tiwi(Column)`
  gap-2
`;

const LineLabel = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Controls = tiwi(Row)`
  items-center
  gap-3
`;

const Pill = tiwi(Row)`
  items-center
  shrink-0
  corner-continuous
  bg-fill-2
  text-primary
`;

const Track = tiwi(Row)`
  items-stretch
  shrink-0
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const Segment = tiwi(Row)`
  items-center
  h-5
  px-2.5
  rounded-md
  corner-continuous
  text-xs
  text-secondary
`;

const SelectedSegment = tiwi(Segment)`
  text-primary
  bg-surface-1
  shadow-xs
  dark:bg-fill-4
`;

//
// Component.
//

export const SpacingBends: FC = () => {
  return (
    <Panel>
      <Title><Tr>Where C and D bend: inside the controls</Tr></Title>
      <Note>
        <Tr>C and D have no 2, 6 or 10. Every set above keeps the controls' own spacing (the control scale, settled in T035), so under C or D the controls are an exception. If the scale held there too, the controls would change as below; each row is one choice for all three sizes.</Tr>
      </Note>
      {VARIANTS.map(v => (
        <Line key={v.key}>
          <LineLabel>{v.label}</LineLabel>
          <Controls>
            {SIZES.map(size => {
              const m = SCALE.sizes[size];
              const c = v.controls[size];
              return (
                <Pill key={size} style={{ h: m.height, radius: m.radius, size: m.text, lh: m.line, pl: c.pad, pr: c.pad, gap: c.gap }}>
                  <Icon icon={filePlus} size={m.icon} />
                  <Tr>New file</Tr>
                </Pill>
              );
            })}
            <Track style={{ pt: v.track, pb: v.track, pl: v.track, pr: v.track, gap: v.track }}>
              <SelectedSegment><Tr>List</Tr></SelectedSegment>
              <Segment><Tr>Grid</Tr></Segment>
              <Segment><Tr>Columns</Tr></Segment>
            </Track>
          </Controls>
        </Line>
      ))}
    </Panel>
  );
};
