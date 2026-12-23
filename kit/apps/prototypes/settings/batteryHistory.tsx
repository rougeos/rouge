// The battery over time, under the battery's state: the last 24 hours (the level every half
// hour, charging marked in a lighter green, low in amber; the minutes the screen was on each
// hour) or the last 10 days (the battery used each day, where 100% is one full charge; the hours
// the screen was on). Pressing an hour or a day selects it, and the list of what used the battery
// below follows; pressing it again shows the whole range. With nothing recorded yet, one line in
// the graph's place says that it fills by itself.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import type { BatteryRecord } from "./useSystem.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { BarChart, type Bar } from "./barChart.tsx";
import { strings } from "./strings.ts";

//
// Props.
//

interface BatteryHistoryProps {
  readonly record: BatteryRecord | undefined;
  readonly range: "day" | "days";
  readonly selected: number | undefined;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
  w-full
  py-3
`;

const Head = tiwi(Row)`
  items-center
  justify-between
  gap-3
`;

const Title = tiwi.text`
  text-xs
  text-primary
`;

const Caption = tiwi(Row)`
  items-center
  gap-3
`;

const CaptionText = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
`;

const Key = tiwi(Row)`
  items-center
  gap-1
`;

const Swatch = tiwi.view`
  size-2
  rounded-[2px]

  ${{
    tone: {
      battery: "bg-[#30B158]",
      charging: "bg-[#9EDDB2]",
      low: "bg-[#E39A01]",
    },
  }}
`;

//
// Component.
//

/** The hour a half-hour bar's unit starts at: the day starts at 5 PM yesterday. */
const hourOf = (unit: number) => (17 + unit) % 24;

export const BatteryHistory: FC<BatteryHistoryProps> = props => {
  const { record, range, selected, testID, onChange } = props;
  const select = (u: number | undefined) => onChange("battery.selected", u ?? -1);

  if (record == null) {
    return (
      <Layout role="group" aria-label={strings.batteryOverTime} testID={testID}>
        <Title role="heading">{strings.batteryLevel}</Title>
        <CaptionText role="status">{strings.historyEmpty}</CaptionText>
      </Layout>
    );
  }

  const levelBars: readonly Bar[] = record.day.levels.map((level, i) => ({
    value: level / 100,
    tone: record.day.charging[i] ? "charging" : level < 20 ? "low" : "battery",
  }));
  const screenBars: readonly Bar[] = record.day.screenMinutes.map((m) => ({ value: m / 60, tone: "screen" }));
  const usedBars: readonly Bar[] = record.days.used.map((u) => ({ value: u / 200, tone: "used" }));
  const screenDayBars: readonly Bar[] = record.days.screenHours.map((h) => ({ value: h / 8, tone: "screen" }));

  const screenTotal = range === "day"
    ? strings.duration(record.day.screenMinutes.reduce((a, b) => a + b, 0))
    : strings.duration(Math.round((record.days.screenHours.reduce((a, b) => a + b, 0) / 10) * 60));
  const dayTicks = [{ at: 2, label: "6 PM" }, { at: 14, label: "12 AM" }, { at: 26, label: "6 AM" }, { at: 38, label: "12 PM" }];
  const hourTicks = dayTicks.map((t) => ({ at: t.at / 2, label: t.label }));
  const daysTicks = record.days.labels.map((label, at) => ({ at, label }));

  return (
    <Layout role="group" aria-label={strings.batteryOverTime} testID={testID}>
      <Head role="none">
        <Title role="heading">{range === "day" ? strings.batteryLevel : strings.batteryUsedDaily}</Title>
        <SegmentedControl label={strings.batteryRange} size="small" value={range} testID={`${testID}-range`}
          onChange={(v) => { onChange("battery.range", v); select(undefined); }}
          options={[{ value: "day", label: strings.last24Hours }, { value: "days", label: strings.last10Days }]} />
      </Head>
      {range === "day" ? (
        <BarChart label={strings.batteryLevel} bars={levelBars} unit={2} selected={selected} scale={["100%", "50%", "0%"]} ticks={dayTicks} size="tall"
          unitLabel={(u) => strings.hourSpan(hourOf(u), record.day.levels[u * 2 + 1] ?? 0)} testID={`${testID}-level`} onSelect={select} />
      ) : (
        <BarChart label={strings.batteryUsedDaily} bars={usedBars} unit={1} selected={selected} scale={["200%", "100%", "0%"]} ticks={daysTicks} size="tall"
          unitLabel={(u) => `${record.days.labels[u]}, ${record.days.used[u]}%`} testID={`${testID}-used`} onSelect={select} />
      )}
      {range === "day" ? (
        <Caption role="none">
          <Key role="none"><Swatch role="none" $tone="battery" /><CaptionText>{strings.onBattery}</CaptionText></Key>
          <Key role="none"><Swatch role="none" $tone="charging" /><CaptionText>{strings.charging}</CaptionText></Key>
          <Key role="none"><Swatch role="none" $tone="low" /><CaptionText>{strings.lowBattery}</CaptionText></Key>
        </Caption>
      ) : (
        <CaptionText>{strings.usedNote}</CaptionText>
      )}
      <Head role="none">
        <Title role="heading">{strings.screenOn}</Title>
        <CaptionText>{range === "day" ? strings.screenOnTotal(screenTotal) : strings.screenOnAverage(screenTotal)}</CaptionText>
      </Head>
      {range === "day" ? (
        <BarChart label={strings.screenOn} bars={screenBars} unit={1} selected={selected} scale={["60 min", "0"]} ticks={hourTicks} size="short"
          unitLabel={(u) => `${strings.hourName(hourOf(u))}, ${record.day.screenMinutes[u]} min`} testID={`${testID}-screen`} onSelect={select} />
      ) : (
        <BarChart label={strings.screenOn} bars={screenDayBars} unit={1} selected={selected} scale={["8 h", "0"]} ticks={daysTicks} size="short"
          unitLabel={(u) => `${record.days.labels[u]}, ${record.days.screenHours[u]} h`} testID={`${testID}-screen-days`} onSelect={select} />
      )}
    </Layout>
  );
};
