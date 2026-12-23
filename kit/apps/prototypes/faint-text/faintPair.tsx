// One screen of the faint text comparison (T862) drawn twice, side by side: as the library draws it
// and as proposed, each with a line that gives its contrast.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import type { FaintLook } from "./faint-look.ts";

//
// Props.
//

interface FaintPairProps {
  readonly title: Text;
  readonly today: Text;
  readonly proposed: Text;
  readonly render: (look: FaintLook) => ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Sides = tiwi(Row)`
  gap-6
`;

const Side = tiwi(Column)`
  gap-2
  w-[620px]
  shrink-0
`;

const Note = tiwi(Row)`
  gap-1.5
`;

const Name = tiwi.text`
  text-xs
  font-semibold
  text-primary
  shrink-0
`;

const Numbers = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const FaintPair: FC<FaintPairProps> = props => {
  const { title, today, proposed, render } = props;
  return (
    <Layout>
      <Title role="heading">{title}</Title>
      <Sides>
        <Side>
          <Note><Name><Tr>Today</Tr></Name><Numbers>{today}</Numbers></Note>
          {render("today")}
        </Side>
        <Side>
          <Note><Name><Tr>Proposed</Tr></Name><Numbers>{proposed}</Numbers></Note>
          {render("proposed")}
        </Side>
      </Sides>
    </Layout>
  );
};
