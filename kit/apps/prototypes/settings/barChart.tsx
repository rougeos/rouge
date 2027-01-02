// A bar chart (LOCAL: the framework has no chart; see AREAS.md, what T279 and the library would
// need). Bars from the start of a span to its end, each a share of the chart's height, in one of
// a few tones; words for the vertical scale at the end, words under the bars where the caller
// puts them. Bars are pressed in units (two half hours make an hour): pressing a unit selects it,
// pressing it again clears the choice. Nothing moves or changes under the pointer.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Row } from "@rouge-kit/components";

//
// Props.
//

export type BarTone = "battery" | "charging" | "low" | "screen" | "used";

export interface Bar {
  /** From 0 to 1, a share of the chart's height. */
  readonly value: number;
  readonly tone: BarTone;
}

interface BarChartProps {
  readonly label: string;
  readonly bars: readonly Bar[];
  /** How many bars make one unit that can be selected. */
  readonly unit: number;
  /** Names each unit, for the screen reader: "3 PM to 4 PM, 58%". */
  readonly unitLabel: (unit: number) => string;
  readonly selected: number | undefined;
  /** The scale's words, from the top to the bottom. */
  readonly scale: readonly string[];
  /** Words under the bars: each from a bar's index to the next one's. */
  readonly ticks: readonly { readonly at: number; readonly label: string }[];
  readonly size: "tall" | "short";
  readonly testID: string;
  readonly onSelect: (unit: number | undefined) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1
  w-full
`;

const Plot = tiwi(Row)`
  gap-2
  w-full

  ${{
    size: {
      tall: "h-[120px]",
      short: "h-[56px]",
    },
  }}
`;

const Bars = tiwi(Row)`
  grow
  shrink
  min-w-0
  h-full
  items-end
  gap-px
  border-b
  border-line-1
`;

const BarSlot = tiwi(Pressable)`
  flex
  flex-col
  grow
  w-0
  h-full
  justify-end
`;

const BarFill = tiwi.view`
  w-full
  rounded-t-[2px]

  ${{
    tone: {
      battery: "bg-[#30B158]",
      charging: "bg-[#9EDDB2]",
      low: "bg-[#E39A01]",
      screen: "bg-[#0A9AD7]",
      used: "bg-[#30B158]",
    },
    faded: "opacity-35",
  }}
`;

const Scale = tiwi(Column)`
  shrink-0
  w-[34px]
  h-full
  justify-between
`;

const ScaleText = tiwi.text`
  text-[11px]
  leading-[12px]
  text-secondary
`;

const Ticks = tiwi(Row)`
  w-full
  pe-[42px]
`;

const TickSpace = tiwi.view`
  shrink-0
`;

const Tick = tiwi.text`
  text-[11px]
  leading-[14px]
  text-secondary
  truncate
`;

//
// Component.
//

export const BarChart: FC<BarChartProps> = props => {
  const { label, bars, unit, unitLabel, selected, scale, ticks, size, testID, onSelect } = props;
  const n = bars.length;
  const first = ticks[0]?.at ?? 0;

  return (
    <Layout role="group" aria-label={label} testID={testID}>
      <Plot role="none" $size={size}>
        <Bars role="none">
          {bars.map((bar, i) => {
            const u = Math.floor(i / unit);
            return (
              <BarSlot key={i} label={unitLabel(u)} testID={`${testID}-bar-${i}`} onPress={() => onSelect(selected === u ? undefined : u)}>
                <BarFill role="none" $tone={bar.tone} $faded={selected != null && selected !== u} style={{ h: `${Math.max(2, Math.round(bar.value * 100))}%` }} />
              </BarSlot>
            );
          })}
        </Bars>
        <Scale role="group">
          {scale.map((s) => <ScaleText key={s}>{s}</ScaleText>)}
        </Scale>
      </Plot>
      <Ticks role="none">
        {first > 0 ? <TickSpace role="none" style={{ w: `${(first / n) * 100}%` }} /> : null}
        {ticks.map((t, i) => {
          const end = ticks[i + 1]?.at ?? n;
          return <Tick key={t.label} style={{ w: `${((end - t.at) / n) * 100}%` }}>{t.label}</Tick>;
        })}
      </Ticks>
    </Layout>
  );
};
