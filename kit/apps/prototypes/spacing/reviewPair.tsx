// One control of the spacing review (T454), drawn as the library draws it and by the recipes, the
// same content in both, each under a line that says what to look at. A question has another answer
// to give, drawn last; where the pick is to change nothing, there is only that one beside today.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { SideContext } from "./measures.ts";

//
// Props.
//

interface ReviewPairProps {
  readonly title: Text;
  readonly today: Text;
  readonly proposed?: Text;
  /** The owner has said yes to what is proposed. */
  readonly isAgreed?: boolean;
  /** What to look at in the other answer to a question. */
  readonly other?: Text;
  readonly children: ReactNode;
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
  items-start
  gap-6
`;

const Drawing = tiwi(Column)`
  items-start
  gap-3
  shrink-0

  ${{
    width: {
      half: "w-[620px]",
      // A dialog, and more than the reach of its shadow (80 pt) to the next one with the gap.
      third: "w-[444px]",
    },
  }}
`;

const Line = tiwi(Row)`
  gap-1.5
`;

const Name = tiwi.text`
  shrink-0
  text-xs
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const ReviewPair: FC<ReviewPairProps> = props => {
  const { title, today, proposed, isAgreed, other, children } = props;
  const width = proposed === undefined || other === undefined ? "half" : "third";
  return (
    <Layout>
      <Title role="heading">{title}</Title>
      <Sides>
        <SideContext.Provider value="today">
          <Drawing $width={width}>
            <Line><Name><Tr>Today</Tr></Name><Note>{today}</Note></Line>
            {children}
          </Drawing>
        </SideContext.Provider>
        {proposed === undefined ? undefined : (
          <SideContext.Provider value="proposed">
            <Drawing $width={width}>
              <Line><Name>{isAgreed ? <Tr>Agreed</Tr> : <Tr>Proposed</Tr>}</Name><Note>{proposed}</Note></Line>
              {children}
            </Drawing>
          </SideContext.Provider>
        )}
        {other === undefined ? undefined : (
          <SideContext.Provider value="other">
            <Drawing $width={width}>
              <Line><Name><Tr>Or</Tr></Name><Note>{other}</Note></Line>
              {children}
            </Drawing>
          </SideContext.Provider>
        )}
      </Sides>
    </Layout>
  );
};
