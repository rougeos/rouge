// What used the battery, for the range or the hour or day chosen in the chart above: each app
// with its share and what it did (on screen, in the background, with the camera), then the share
// no app can be given, said plainly as the screen and the system's.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { appWindow } from "@rouge-kit/icons";
import { Column } from "@rouge-kit/components";
import type { Hue } from "./catalog.ts";
import type { BatteryRecord } from "./useSystem.ts";
import { powerGlyph } from "./glyphs.ts";
import { ItemRows } from "./itemRows.tsx";
import { strings } from "./strings.ts";

//
// Props.
//

interface BatteryUsageProps {
  readonly record: BatteryRecord;
  readonly range: "day" | "days";
  readonly selected: number | undefined;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
`;

const When = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  pt-2.5
`;

//
// Component.
//

const HUES: readonly Hue[] = ["green", "sky", "indigo", "pink", "violet", "amber"];

export const BatteryUsage: FC<BatteryUsageProps> = props => {
  const { record, range, selected, testID } = props;
  const hour = selected != null ? (17 + selected) % 24 : undefined;
  const isAfternoon = hour != null && hour >= 13 && hour <= 16;
  const shares = range === "days" ? record.usage.days : isAfternoon ? record.usage.afternoon : record.usage.day;
  const when = range === "days"
    ? (selected != null ? strings.onDay(record.days.labels[selected] ?? "") : strings.inLast10Days)
    : hour != null ? strings.fromHour(hour) : strings.inLast24Hours;

  return (
    <Layout role="group" aria-label={strings.whatUsedBattery} testID={testID}>
      <When role="heading">{when}</When>
      <ItemRows testID={`${testID}-list`} items={shares.map((s, i) => ({
        id: s.name,
        title: s.name,
        detail: s.detail,
        value: `${s.percent}%`,
        tile: s.isSystem ? { icon: powerGlyph, hue: "graphite" as Hue } : { icon: appWindow, hue: HUES[i % HUES.length]! },
      }))} />
    </Layout>
  );
};
