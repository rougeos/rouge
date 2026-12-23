// The bar divides the current account only. Growth, other accounts and
// system space are outside it. No amount is derived from physical free space.
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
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

const Bar = tiwi(Row)`
  h-3
  rounded-full
  corner-continuous
  overflow-hidden
`;

// Same chart palette as the storage bar in T372.
const Segment = tiwi.view`
  h-full

  ${{
    tone: {
      files: "bg-[#3d8ef7]",
      apps: "bg-[#6f6cf0]",
      rest: "bg-[#8b8d98]",
      free: "bg-fill-3",
    },
    dot: `
      size-2
      rounded-full
    `,
  }}
`;

const Key = tiwi(Row)`
  gap-4
  flex-wrap
`;

const KeyItem = tiwi(Row)`
  items-center
  gap-1.5
`;

//
// Component.
//

export const StorageCapacity: FC<StorageCapacityProps> = props => {
  const { report, testID } = props;
  const { capacity, free, growth, rest, parts } = report.account;
  const disk = storageSize(report.diskCapacity);
  const accountSize = storageSize(capacity);
  const inside = storageSize(free);
  const extra = growth === undefined ? undefined : storageSize(growth);
  const available = report.account.available === undefined ? undefined : storageSize(report.account.available);

  return (
    <Layout role="group" aria-label={t`Account storage`} testID={testID}>
      <Line role="none">
        <Headline>{available === undefined ? <Tr>{inside} free in your account</Tr> : <Tr>{available} available to you</Tr>}</Headline>
        <Note><Tr>Disk capacity · {disk}</Tr></Note>
      </Line>
      <Note>{extra === undefined
        ? <Tr>How much more your account can grow isn’t known yet.</Tr>
        : <Tr>{inside} free now, with room to grow by {extra}.</Tr>}</Note>
      {capacity > 0 && rest >= 0 ? (
        <>
          <Headline><Tr>Your account · {accountSize}</Tr></Headline>
          <Bar role="none">
            {parts.map(part => (
              <Segment key={part.tone} role="none" $tone={part.tone} style={{ w: `${100 * part.bytes / capacity}%` }} />
            ))}
          </Bar>
          <Key role="none">
            {parts.map(part => {
              const amount = storageSize(part.bytes);
              const category = part.tone === "files" ? t`Your Files` : part.tone === "apps" ? t`App Data`
                : part.tone === "rest" ? t`Everything Else` : t`Free`;
              return (
                <KeyItem key={part.tone} role="none">
                  <Segment role="none" $tone={part.tone} $dot />
                  <Note><Tr>{category} · {amount}</Tr></Note>
                </KeyItem>
              );
            })}
          </Key>
        </>
      ) : <Note><Tr>The measurements don’t add up yet.</Tr></Note>}
      {rest > 0 && <Note><Tr>Everything Else includes space that hasn’t been identified yet.</Tr></Note>}
    </Layout>
  );
};
