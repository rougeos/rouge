// One control of the spacing review (T454), drawn twice: as the library draws it and by the
// recipes, the same content in both, each under a line that says what to look at; and, where there is
// a second answer to give, once more.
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
  readonly proposed: Text;
  /** What to look at in the other answer (the `edge16` side), drawn third. */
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
      third: "w-[405px]",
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
  const { title, today, proposed, other, children } = props;
  const width = other === undefined ? "half" : "third";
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
        <SideContext.Provider value="proposed">
          <Drawing $width={width}>
            <Line><Name><Tr>Proposed</Tr></Name><Note>{proposed}</Note></Line>
            {children}
          </Drawing>
        </SideContext.Provider>
        {other === undefined ? undefined : (
          <SideContext.Provider value="edge16">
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
