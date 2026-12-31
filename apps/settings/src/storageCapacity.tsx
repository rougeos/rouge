// The disk is the common scale. Only the account can say how much of it
// is free to use now and how much more this account could grow.
import type { FC } from "react";
import { Column, Row, Section } from "@rouge-kit/components";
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
  const occupied = storageSize(used);
  const extra = shared === undefined ? undefined : storageSize(shared);

  return (
    <Section testID={testID}>
      <Layout role="group" aria-label={t`Disk storage`}>
        <Line role="none">
          <Headline><Tr>{inside} free in your account</Tr></Headline>
          <Note><Tr>Disk capacity · {disk}</Tr></Note>
        </Line>
        <StorageChart report={report} />
        <Note>{extra === undefined
          ? <Tr>You use {occupied} of {accountSize}. Some disk space couldn’t be identified.</Tr>
          : shared === 0 ? <Tr>You use {occupied} of {accountSize}.</Tr>
          : <Tr>You use {occupied} of {accountSize}. Your account can grow by up to {extra} from shared space.</Tr>}</Note>
      </Layout>
    </Section>
  );
};
