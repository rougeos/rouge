// The battery's health, where the battery reports it: a plain sentence first ("Normal", or
// "Service Recommended"), then what it is made of: the charge it holds now against when it was
// new, as a bar, and the charge cycles counted so far. A figure the battery does not give has no
// row; with neither, the page leaves the whole part out (shown.ts).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { FormRow } from "./formRow.tsx";
import { strings } from "./strings.ts";

//
// Props.
//

interface BatteryHealthProps {
  readonly capacity: number | undefined;
  readonly cycles: number | undefined;
  readonly wattHours: string | undefined;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
`;

const Value = tiwi.text`
  text-xs
  text-secondary

  ${{
    warning: "text-danger",
  }}
`;

const Meter = tiwi(Row)`
  items-center
  gap-2
`;

const Track = tiwi.view`
  w-[140px]
  h-1.5
  rounded-full
  bg-fill-3
`;

const Fill = tiwi.view`
  h-full
  rounded-full
  bg-[#30B158]
`;

//
// Component.
//

export const BatteryHealth: FC<BatteryHealthProps> = props => {
  const { capacity, cycles, wattHours, testID } = props;
  const isWorn = capacity != null && capacity < 80;

  return (
    <Layout role="group" aria-label={strings.batteryHealth} testID={testID}>
      {capacity != null ? (
        <FormRow label={strings.batteryCondition} description={isWorn ? strings.wornNote : strings.normalNote(Math.round(capacity))} isFirst testID={`${testID}-condition`}>
          <Value $warning={isWorn}>{isWorn ? strings.conditionWorn : strings.conditionNormal}</Value>
        </FormRow>
      ) : null}
      {capacity != null ? (
        <FormRow label={strings.capacity} description={wattHours} testID={`${testID}-capacity`}>
          <Meter role="none">
            <Track role="none"><Fill role="none" style={{ w: `${Math.min(100, capacity)}%` }} /></Track>
            <Value>{`${Math.round(capacity)}%`}</Value>
          </Meter>
        </FormRow>
      ) : null}
      {cycles != null ? (
        <FormRow label={strings.cycles} description={undefined} isFirst={capacity == null} testID={`${testID}-cycles`}>
          <Value>{String(cycles)}</Value>
        </FormRow>
      ) : null}
    </Layout>
  );
};
