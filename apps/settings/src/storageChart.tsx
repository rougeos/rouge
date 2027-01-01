// Each segment and its label represent the same part of the disk, in order. Pointing at either
// lights both.
import { useState, type FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { storageCategories, type CategoryTone } from "./storageCategories.ts";
import { storageAppBytes, storageSize } from "./storageSize.ts";
import type { StorageReport } from "./useStorage.ts";

//
// Types.
//

interface Part {
  readonly label: Text;
  readonly bytes: number;
  readonly id: string;
  readonly tone: CategoryTone | "apps" | "people" | "system" | "pool" | "free" | "unknown";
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
    highlighted: `
      ring-2
      ring-inset
      ring-line-3
    `,
    muted: "opacity-40",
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
  px-1
  rounded-md
  corner-continuous

  ${{
    highlighted: "bg-fill-3",
  }}
`;

const Caption = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
  min-w-0

  ${{
    highlighted: "text-primary",
  }}
`;

//
// Component.
//

export const StorageChart: FC<StorageChartProps> = props => {
  const { report } = props;
  const { diskCapacity: total, account, others, system, reserve, sharedPool } = report;
  const [highlight, setHighlight] = useState<string>();
  const apps = storageAppBytes(report);
  const parts: Part[] = [];
  if (system !== undefined && reserve !== undefined) {
    parts.push({ id: "system", label: t`System`, bytes: system + reserve, tone: "system" });
  }
  if (others?.total !== undefined) {
    parts.push({ id: "people", label: t`Other People`, bytes: others.total, tone: "people" });
  }
  const categories = storageCategories(report);
  if (categories.length === 0) {
    parts.push({ id: "files", label: t`Your Files`, bytes: report.fileBytes, tone: "blue" });
  } else {
    categories.forEach(({ id, name, bytes, tone }) => {
      parts.push({ id: `folder-${id}`, label: name, bytes, tone });
    });
  }
  if (apps !== undefined) {
    parts.push({ id: "apps", label: t`Apps`, bytes: apps, tone: "apps" });
  }
  if (sharedPool !== undefined && sharedPool > 0) {
    parts.push({ id: "pool", label: t`Shared Space`, bytes: sharedPool, tone: "pool" });
  }
  // Only the unclassified remainder is inferred. Free is a direct reading.
  const unknown = total - account.free - parts.reduce((sum, part) => sum + part.bytes, 0);
  if (unknown > 0) {
    parts.push({ id: "unknown", label: t`Unclassified`, bytes: unknown, tone: "unknown" });
  }
  parts.push({ id: "free", label: t`Free for You`, bytes: account.free, tone: "free" });
  // Leaving one part may be told after entering the next: it only clears its own light.
  const pointAt = (id: string) => (isOver: boolean) =>
    setHighlight(previous => isOver ? id : previous === id ? undefined : previous);

  return (
    <Chart role="none">
      {total > 0 && unknown >= 0 && (
        <Bar role="none">
          {parts.map(part => (
            <Segment key={part.id} role="none" $tone={part.tone} $highlighted={highlight === part.id}
              $muted={highlight !== undefined && highlight !== part.id} style={{ w: `${100 * part.bytes / total}%` }}
              onHoverChange={pointAt(part.id)} />
          ))}
        </Bar>
      )}
      <Key role="none">
        {parts.map(({ id, label, bytes, tone }) => {
          const size = storageSize(bytes);
          return (
            <KeyItem key={id} role="none" $highlighted={highlight === id} onHoverChange={pointAt(id)}>
              <Segment role="none" $tone={tone} $dot />
              <Caption $highlighted={highlight === id}><Tr>{label} · {size}</Tr></Caption>
            </KeyItem>
          );
        })}
      </Key>
    </Chart>
  );
};
