// Both bars use complete, disjoint readings. File rows and app estimates can overlap.
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { storageSize } from "./storageSize.ts";

//
// Props.
//

interface StorageChartProps {
  readonly total: number;
  readonly parts: readonly { readonly label: Text; readonly bytes: number; readonly tone: "blue" | "indigo" | "green" | "gold" | "free" }[];
}

//
// Style.
//

const Chart = tiwi(Column)`
  w-full
  gap-2
`;

const Bar = tiwi(Row)`
  w-full
  h-3
  rounded-full
  corner-continuous
  overflow-hidden
`;

const Segment = tiwi.view`
  h-full

  ${{
    tone: {
      blue: "bg-[#3d8ef7]",
      indigo: "bg-[#7762d4]",
      green: "bg-[#19a890]",
      gold: "bg-[#e99f33]",
      free: "bg-fill-3",
    },
    dot: `
      size-2
      rounded-full
    `,
  }}
`;

const Key = tiwi(Row)`
  gap-3
  flex-wrap
`;

const KeyItem = tiwi(Row)`
  items-center
  gap-1.5
  min-w-[126px]
`;

const Caption = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
`;

//
// Component.
//

export const StorageChart: FC<StorageChartProps> = props => {
  const { total, parts } = props;

  return (
    <Chart role="none">
      {total > 0 && (
        <Bar role="none">
          {parts.map(part => (
            <Segment key={part.tone} role="none" $tone={part.tone} style={{ w: `${100 * part.bytes / total}%` }} />
          ))}
        </Bar>
      )}
      <Key role="none">
        {parts.map(({ label, bytes, tone }) => {
          const size = storageSize(bytes);
          return (
            <KeyItem key={tone} role="none">
              <Segment role="none" $tone={tone} $dot />
              <Caption><Tr>{label} · {size}</Tr></Caption>
            </KeyItem>
          );
        })}
      </Key>
    </Chart>
  );
};
