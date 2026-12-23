// Groups of emoji at one size, each a line of text that wraps, after the group's name in the
// interface font: the emoji trial (T131), a dev-only trial on its branch, not to land as it is.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import type { EmojiGroup } from "./sample.ts";

//
// Props.
//

export type EmojiSize = "pt13" | "pt16" | "pt20" | "pt28" | "pt64";

interface EmojiRunsProps {
  readonly groups: readonly EmojiGroup[];
  readonly size: EmojiSize;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
`;

const Line = tiwi(Row)`
  items-baseline
  gap-3
`;

const Name = tiwi.text`
  w-[150px]
  shrink-0
  text-xs
  text-secondary
`;

const Run = tiwi.text`
  min-w-0
  shrink
  whitespace-normal
  text-primary

  ${{
    size: {
      pt13: "text-[13px]",
      pt16: "text-[16px]",
      pt20: "text-[20px]",
      pt28: "text-[28px]",
      pt64: "text-[64px]",
    },
  }}
`;

//
// Component.
//

export const EmojiRuns: FC<EmojiRunsProps> = props => {
  const { groups, size } = props;

  return (
    <Layout>
      {groups.map((g) => (
        <Line key={g.name}>
          <Name>{g.name}</Name>
          <Run $size={size}>{`Aa ${g.emoji.join("")} xy`}</Run>
        </Line>
      ))}
    </Layout>
  );
};
