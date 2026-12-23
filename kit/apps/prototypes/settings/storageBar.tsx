// What this person can still use, in words, and a bar of their own account split by what uses it: a
// copy of the card of the storage design (T802), at this page's type sizes. The bar is the account's
// folder and nothing else, so its parts add up; the disk's size is said apart from it, since the two
// do not subtract. A part that has not been measured is in "Everything Else", never a zero. The bar's
// colors are this picture's own (fixed, as a chart's are), not tokens.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import type { AccountSpace } from "./useSystem.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface StorageBarProps {
  readonly account: AccountSpace;
  readonly diskSize: number;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
  w-full
  py-3
`;

const Head = tiwi(Row)`
  items-center
  justify-between
  gap-2
`;

const Headline = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const NoteText = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Bar = tiwi(Row)`
  h-3
  w-full
  rounded-full
  overflow-hidden
`;

const Part = tiwi.view`
  h-full

  ${{
    tone: {
      files: "bg-[#3d8ef7]",
      apps: "bg-[#6f6cf0]",
      rest: "bg-[#8b8d98]",
      free: "bg-fill-3",
    },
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

const Dot = tiwi.view`
  size-2
  rounded-full

  ${{
    tone: {
      files: "bg-[#3d8ef7]",
      apps: "bg-[#6f6cf0]",
      rest: "bg-[#8b8d98]",
      free: "bg-fill-3",
    },
  }}
`;

//
// Component.
//

export const StorageBar: FC<StorageBarProps> = props => {
  const { account, diskSize, testID } = props;
  const { capacity, free, growth, files, appData } = account;
  const rest = capacity - free - (files ?? 0) - (appData ?? 0);
  const parts = [
    { tone: "files", name: strings.yourFiles, amount: files ?? 0 },
    { tone: "apps", name: strings.appData, amount: appData ?? 0 },
    { tone: "rest", name: strings.everythingElse, amount: rest },
    { tone: "free", name: strings.freeSpace, amount: free },
  ] as const;
  const shown = parts.filter((p) => p.amount > 0);
  const headline = growth != null ? strings.spaceAvailable(strings.size(free + growth)) : strings.spaceFree(strings.size(free));

  return (
    <Layout role="group" aria-label={headline} testID={testID}>
      <Head role="none">
        <Headline>{headline}</Headline>
        <NoteText>{strings.diskCapacity(strings.size(diskSize))}</NoteText>
      </Head>
      <NoteText>{growth != null ? strings.spaceGrowth(strings.size(free), strings.size(growth)) : strings.spaceGrowthUnknown}</NoteText>
      <Headline>{strings.yourAccount(strings.size(capacity))}</Headline>
      <Bar role="none">
        {shown.map((p) => <Part key={p.tone} role="none" $tone={p.tone} style={{ w: `${(p.amount / capacity) * 100}%` }} />)}
      </Bar>
      <Key role="none">
        {shown.map((p) => (
          <KeyItem key={p.tone} role="none">
            <Dot role="none" $tone={p.tone} />
            <NoteText>{strings.spacePart(p.name, strings.size(p.amount))}</NoteText>
          </KeyItem>
        ))}
      </Key>
      {rest > 0 ? <NoteText>{strings.everythingElseNote}</NoteText> : null}
    </Layout>
  );
};
