// What this person can still use, in words, and a bar of their own account split by what uses it: a
// copy of the card of the storage design (T802), at this page's type sizes. The bar is the account's
// folder and nothing else, so its parts add up; the disk's size is said apart from it, since the two
// do not subtract. A part that has not been measured is in "Everything Else", never a zero. The bar's
// colors are this picture's own (fixed, as a chart's are), not tokens.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { AccountSpace } from "./useSystem.ts";
import { SplitBar } from "./splitBar.tsx";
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

const More = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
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
    <SplitBar headline={headline} aside={strings.diskCapacity(strings.size(diskSize))} over={strings.yourAccount(strings.size(capacity))} testID={testID}
      note={growth != null ? strings.spaceGrowth(strings.size(free), strings.size(growth)) : strings.spaceGrowthUnknown}
      parts={shown.map((p) => ({ tone: p.tone, label: strings.spacePart(p.name, strings.size(p.amount)), share: p.amount / capacity }))}>
      {rest > 0 ? <More>{strings.everythingElseNote}</More> : null}
    </SplitBar>
  );
};
