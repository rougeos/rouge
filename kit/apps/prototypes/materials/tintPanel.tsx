// The panel of T612's tinted desktop (tintDesktop.tsx): one switch a line, each with its name,
// over the wallpaper in the material, clear of the windows.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t, type Text } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { MATERIAL } from "./material.ts";
import {
  CHROME_CHOICES, EDGE_CHOICES, SCOPE_CHOICES, SOURCE_CHOICES, STRENGTH_CHOICES, WALLPAPER_CHOICES, type TintSwitches,
} from "./tint-switches.ts";

//
// Props.
//

interface TintPanelProps {
  readonly switches: TintSwitches;
  /** The sample each window takes, as a hex colour, or none: shown under the switches. */
  readonly samples: readonly { readonly name: Text; readonly hex?: string }[];
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1.5
  px-3
  py-2.5
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
`;

const Line = tiwi(Row)`
  items-center
  gap-2
`;

const Label = tiwi.text`
  w-[68px]
  shrink-0
  text-xs
  text-secondary
`;

const Samples = tiwi(Row)`
  items-center
  gap-3
  pt-1
`;

const Sample = tiwi(Row)`
  items-center
  gap-1.5
`;

const Chip = tiwi.view`
  size-3
  rounded-full
  border-hairline
  border-line-2
`;

const SampleText = tiwi.text`
  text-xs
  text-secondary
  tabular-nums
`;

//
// Component.
//

export const TintPanel: FC<TintPanelProps> = props => {
  const { switches, samples, testID } = props;
  const { choices, set } = switches;
  return (
    <Layout testID={testID} style={MATERIAL}>
      <Line>
        <Label><Tr>Wallpaper</Tr></Label>
        <SegmentedControl options={WALLPAPER_CHOICES} value={choices.wallpaper} onChange={set("wallpaper")} label={t`Wallpaper`} size="small" testID={`${testID}-wallpaper`} />
      </Line>
      <Line>
        <Label><Tr>Tint from</Tr></Label>
        <SegmentedControl options={SOURCE_CHOICES} value={choices.source} onChange={set("source")} label={t`Tint from`} size="small" testID={`${testID}-source`} />
      </Line>
      <Line>
        <Label><Tr>Strength</Tr></Label>
        <SegmentedControl options={STRENGTH_CHOICES} value={choices.strength} onChange={set("strength")} label={t`Strength`} size="small" testID={`${testID}-strength`} />
      </Line>
      <Line>
        <Label><Tr>Tinted</Tr></Label>
        <SegmentedControl options={SCOPE_CHOICES} value={choices.scope} onChange={set("scope")} label={t`Tinted surfaces`} size="small" testID={`${testID}-scope`} />
      </Line>
      <Line>
        <Label><Tr>Windows</Tr></Label>
        <SegmentedControl options={CHROME_CHOICES} value={choices.chrome} onChange={set("chrome")} label={t`Window chrome`} size="small" testID={`${testID}-chrome`} />
      </Line>
      <Line>
        <Label><Tr>Light line</Tr></Label>
        <SegmentedControl options={EDGE_CHOICES} value={choices.edge} onChange={set("edge")} label={t`Outside line in light`} size="small" testID={`${testID}-edge`} />
      </Line>
      <Samples>
        {samples.map((s, i) => (
          <Sample key={i}>
            <Chip style={s.hex ? { fill: s.hex } : undefined} />
            <SampleText>{s.name}</SampleText>
            <SampleText>{s.hex ?? "—"}</SampleText>
          </Sample>
        ))}
      </Samples>
    </Layout>
  );
};
