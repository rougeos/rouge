// The bar divides the current account only. Growth, other accounts and
// system space are outside it. No amount is derived from physical free space.
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { StorageChart } from "./storageChart.tsx";
import { storageSize } from "./storageSize.ts";
import type { StorageReport } from "./useStorage.ts";

//
// Props.
//

interface StorageCapacityProps {
  readonly report: StorageReport;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  gap-2
  rounded-lg
  corner-continuous
  bg-fill-1
  p-3
`;

const Line = tiwi(Row)`
  items-center
  justify-between
  gap-2
  flex-wrap
`;

const Headline = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const StorageCapacity: FC<StorageCapacityProps> = props => {
  const { report, testID } = props;
  const { capacity, free, used, shared } = report.account;
  const disk = storageSize(report.diskCapacity);
  const accountSize = storageSize(capacity);
  const inside = storageSize(free);
  const extra = shared === undefined ? undefined : storageSize(shared);

  return (
    <Layout role="group" aria-label={t`Account storage`} testID={testID}>
      <Line role="none">
        <Headline><Tr>{inside} free in your account</Tr></Headline>
        <Note><Tr>Disk capacity · {disk}</Tr></Note>
      </Line>
      <Note>{extra === undefined
        ? <Tr>How much more your account can grow isn’t known yet.</Tr>
        : <Tr>Your account can grow by up to {extra} from shared space.</Tr>}</Note>
      <Headline><Tr>Your account · {accountSize}</Tr></Headline>
      <StorageChart total={capacity} parts={[
        { label: t`Used`, bytes: used, tone: "blue" },
        { label: t`Free`, bytes: free, tone: "free" },
      ]} />
    </Layout>
  );
};
