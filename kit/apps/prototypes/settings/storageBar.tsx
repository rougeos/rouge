// The disk at a glance: how much is free in words, one bar split by what uses it (apps, your
// files, the system, file history), and a key under it. The bar's colors are this picture's
// own (fixed, as a chart's are), not tokens.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import type { DiskUse } from "./useSystem.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface StorageBarProps {
  readonly total: number;
  readonly used: readonly DiskUse[];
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

const Headline = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Bar = tiwi(Row)`
  h-3
  w-full
  rounded-full
  overflow-hidden
  bg-fill-3
`;

const Part = tiwi.view`
  h-full

  ${{
    tone: {
      apps: "bg-[#6f6cf0]",
      files: "bg-[#3d8ef7]",
      system: "bg-[#8b8d98]",
      history: "bg-[#30a46c]",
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
      apps: "bg-[#6f6cf0]",
      files: "bg-[#3d8ef7]",
      system: "bg-[#8b8d98]",
      history: "bg-[#30a46c]",
    },
  }}
`;

const KeyText = tiwi.text`
  text-[12px]
  text-secondary
`;

//
// Component.
//

export const StorageBar: FC<StorageBarProps> = props => {
  const { total, used, testID } = props;
  const free = total - used.reduce((n, u) => n + u.gigabytes, 0);

  return (
    <Layout role="group" aria-label={strings.diskFree(free, total)} testID={testID}>
      <Headline>{strings.diskFree(free, total)}</Headline>
      <Bar role="none">
        {used.map((u) => <Part key={u.tone} role="none" $tone={u.tone} style={{ w: `${(u.gigabytes / total) * 100}%` }} />)}
      </Bar>
      <Key role="none">
        {used.map((u) => (
          <KeyItem key={u.tone} role="none">
            <Dot role="none" $tone={u.tone} />
            <KeyText>{`${u.label}, ${u.gigabytes} GB`}</KeyText>
          </KeyItem>
        ))}
      </Key>
    </Layout>
  );
};
