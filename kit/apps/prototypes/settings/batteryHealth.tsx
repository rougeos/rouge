// The battery's health, where the battery reports it: a plain sentence first ("Normal", or
// "Service Recommended"), then what it is made of: the charge it holds now against when it was
// new, as a bar, and the charge cycles counted so far.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import type { Battery } from "./useSystem.ts";
import { FormRow } from "./formRow.tsx";
import { strings } from "./strings.ts";

//
// Props.
//

interface BatteryHealthProps {
  readonly health: NonNullable<Battery["health"]>;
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
  const { health, testID } = props;
  const isWorn = health.capacity < 80;

  return (
    <Layout role="group" aria-label={strings.batteryHealth} testID={testID}>
      <FormRow label={strings.batteryCondition} description={isWorn ? strings.wornNote : strings.normalNote(health.capacity)} isFirst testID={`${testID}-condition`}>
        <Value $warning={isWorn}>{health.condition}</Value>
      </FormRow>
      <FormRow label={strings.capacity} description={health.wattHours} testID={`${testID}-capacity`}>
        <Meter role="none">
          <Track role="none"><Fill role="none" style={{ w: `${health.capacity}%` }} /></Track>
          <Value>{`${health.capacity}%`}</Value>
        </Meter>
      </FormRow>
      <FormRow label={strings.cycles} description={undefined} testID={`${testID}-cycles`}>
        <Value>{String(health.cycles)}</Value>
      </FormRow>
    </Layout>
  );
};
