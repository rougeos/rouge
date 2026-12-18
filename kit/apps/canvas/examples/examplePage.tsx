// A code examples page (examples.canvas.tsx): the frame, as wide as two code columns, and the
// texts every page writes.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** One page's width: two code columns of about 88 characters each. */
const PAGE_WIDTH = 1440;

//
// Props.
//

interface ExamplePageProps {
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Frame = tiwi.view`
  flex
  flex-col
  gap-10
  p-10
  bg-surface-1
`;

export const ExamplePageTitle = tiwi.text`
  text-xl
  font-semibold
  text-primary
`;

export const ExamplePageProse = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

export const ExamplePageHeading = tiwi.text`
  text-lg
  font-semibold
  text-primary
`;

//
// Component.
//

export const ExamplePage: FC<ExamplePageProps> = props => {
  const { testID, children } = props;
  return (
    <Frame style={{ w: PAGE_WIDTH }} testID={testID}>
      {children}
    </Frame>
  );
};
