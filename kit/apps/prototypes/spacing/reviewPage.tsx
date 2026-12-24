// One family of controls in the spacing review (T454): its pairs, under a switch that draws their
// spaces in color. The switch is off when the page opens: the look is judged first.
import { useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr } from "@rouge-kit/intl";
import { Column, Row, Switch } from "@rouge-kit/components";
import { SpacesShownContext } from "./measures.ts";

//
// Props.
//

interface ReviewPageProps {
  /** For the pictures: opens with the spaces drawn. */
  readonly isInitiallyShown?: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-6
`;

const Bar = tiwi(Row)`
  items-center
  gap-6
  h-6
`;

const Legend = tiwi.text`
  text-xs

  ${{
    tone: {
      changed: `
        text-[#c2410c]
        dark:text-[#fdba74]
      `,
      same: `
        text-[#1d4ed8]
        dark:text-[#93c5fd]
      `,
    },
  }}
`;

//
// Component.
//

export const ReviewPage: FC<ReviewPageProps> = props => {
  const { isInitiallyShown = false, children } = props;
  const [isShown, setIsShown] = useState(isInitiallyShown);
  return (
    <SpacesShownContext.Provider value={isShown ? "changes" : "hidden"}>
      <Layout>
        <Bar>
          <Row><Switch isChecked={isShown} onChange={setIsShown}>Show the spaces</Switch></Row>
          {isShown ? (
            <>
              <Legend $tone="changed"><Tr>Orange: changes</Tr></Legend>
              <Legend $tone="same"><Tr>Blue: stays</Tr></Legend>
            </>
          ) : undefined}
        </Bar>
        {children}
      </Layout>
    </SpacesShownContext.Provider>
  );
};
