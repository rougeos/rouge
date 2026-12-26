// Small blurs at rest (T1714): one panel of text at blurs from nothing to two points. An entrance
// with a blur passes through all of them on its way to sharp, so each has to look like a step
// between its neighbors, and the smallest like no blur at all.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";

//
// Constants.
//

const BLURS = ["0", "0.02", "0.1", "0.25", "0.5", "1", "2"] as const;

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  p-2
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Points = tiwi.text`
  text-sm
  text-secondary
  w-[60px]
`;

const Panel = tiwi(Column)`
  justify-center
  w-[260px]
  h-[64px]
  px-3
  border-hairline
  border-line-1
  rounded-xl
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  shadow-menu

  ${{
    blur: {
      "0": ``,
      "0.02": `blur-[0.02px]`,
      "0.1": `blur-[0.1px]`,
      "0.25": `blur-[0.25px]`,
      "0.5": `blur-[0.5px]`,
      "1": `blur-[1px]`,
      "2": `blur-[2px]`,
    },
  }}
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Detail = tiwi.text`
  text-sm
  text-secondary
`;

//
// Component.
//

const SmallBlursPage: FC = () => (
  <Page>
    {BLURS.map((blur) => (
      <Line key={blur}>
        <Points>{`${blur} pt`}</Points>
        <Panel $blur={blur} testID={`sb-${blur}`}>
          <Title>Reminder</Title>
          <Detail>Call the workshop at four</Detail>
        </Panel>
      </Line>
    ))}
  </Page>
);

//
// Entries.
//

export const SmallBlurs = entry("Small blurs, at rest", () => <SmallBlursPage />, { group: "Foundations/Motion", size: "content", keywords: ["blur"] });
