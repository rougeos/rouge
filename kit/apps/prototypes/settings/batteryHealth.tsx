// The battery's health, where the battery reports it: a plain sentence first ("Normal", or
// "Service Recommended"), then what it is made of: the charge it holds now against when it was
// new, as a bar, and the charge cycles counted so far. A figure the battery does not give has no
// row; with neither, the page leaves the whole part out (shown.ts).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row, SectionRow, SectionRows } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Props.
//

interface BatteryHealthProps {
  readonly capacity: number | undefined;
  readonly cycles: number | undefined;
  readonly wattHours: string | undefined;
  readonly isMarked: boolean;
  readonly testID: string;
}

//
// Style.
//

const Value = tiwi.text`
  text-xs
  text-secondary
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
  const { capacity, cycles, wattHours, isMarked, testID } = props;
  const isWorn = capacity != null && capacity < 80;

  return (
    <SectionRows>
      {capacity != null && (
        <SectionRow label={strings.batteryCondition} detail={isWorn ? strings.wornNote : strings.normalNote(Math.round(capacity))} value={isWorn ? strings.conditionWorn : strings.conditionNormal}
          isWarning={isWorn} isMarked={isMarked} testID={`${testID}-condition`} />
      )}
      {capacity != null && (
        <SectionRow label={strings.capacity} detail={wattHours} isMarked={isMarked} testID={`${testID}-capacity`}>
          <Meter role="none">
            <Track role="none"><Fill role="none" style={{ w: `${Math.min(100, capacity)}%` }} /></Track>
            <Value>{`${Math.round(capacity)}%`}</Value>
          </Meter>
        </SectionRow>
      )}
      {cycles != null && <SectionRow label={strings.cycles} value={String(cycles)} isMarked={isMarked} testID={`${testID}-cycles`} />}
    </SectionRows>
  );
};
