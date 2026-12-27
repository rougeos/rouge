// Each segment and its label represent the same part of the disk, in order.
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { storageAppBytes, storageSize } from "./storageSize.ts";
import type { StorageReport } from "./useStorage.ts";

//
// Constants.
//

const FOLDER_TONES = ["blue", "green", "gold", "orange"] as const;

//
// Types.
//

interface Part {
  readonly label: Text;
  readonly bytes: number;
  readonly tone: typeof FOLDER_TONES[number] | "apps" | "people" | "system" | "pool" | "free" | "unknown";
}

//
// Props.
//

interface StorageChartProps {
  readonly report: StorageReport;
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
  h-4
  rounded-full
  corner-continuous
  overflow-hidden
`;

const Segment = tiwi.view`
  h-full

  ${{
    tone: {
      blue: "bg-[#3d8ef7]",
      apps: "bg-[#7762d4]",
      green: "bg-[#19a890]",
      gold: "bg-[#e99f33]",
      orange: "bg-[#e66946]",
      people: "bg-[#dd558b]",
      system: `
        bg-inverse
        opacity-60
      `,
      pool: "bg-fill-5",
      free: "bg-fill-3",
      unknown: "bg-line-3",
    },
    dot: `
      size-2
      rounded-full
    `,
  }}
`;

const Key = tiwi(Row)`
  flex-wrap
`;

const KeyItem = tiwi(Row)`
  items-center
  gap-1.5
  w-[33%]
  min-w-[156px]
  grow
  py-0.5
`;

const Caption = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const StorageChart: FC<StorageChartProps> = props => {
  const { report } = props;
  const { diskCapacity: total, account, folders, others, system, reserve, sharedPool } = report;
  const apps = storageAppBytes(report);
  const parts: Part[] = [];
  if (apps !== undefined) {
    parts.push({ label: t`Apps`, bytes: apps, tone: "apps" });
  }
  if (folders.length > FOLDER_TONES.length || folders.reduce((sum, folder) => sum + folder.bytes, 0) !== report.fileBytes) {
    parts.push({ label: t`Files`, bytes: report.fileBytes, tone: "blue" });
  } else {
    folders.forEach(({ name, bytes }, index) => {
      parts.push({ label: name, bytes, tone: FOLDER_TONES[index]! });
    });
  }
  if (others) {
    parts.push({ label: t`Other People`, bytes: others.total, tone: "people" });
  }
  if (system !== undefined && reserve !== undefined) {
    parts.push({ label: t`System`, bytes: system + reserve, tone: "system" });
  }
  if (sharedPool !== undefined) {
    parts.push({ label: t`Shared Space`, bytes: sharedPool, tone: "pool" });
  }
  // Only the unclassified remainder is inferred. Free is a direct reading.
  const unknown = total - account.free - parts.reduce((sum, part) => sum + part.bytes, 0);
  if (unknown > 0) {
    parts.push({ label: t`Unclassified`, bytes: unknown, tone: "unknown" });
  }
  parts.push({ label: t`Free for You`, bytes: account.free, tone: "free" });

  return (
    <Chart role="none">
      {total > 0 && unknown >= 0 && (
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
