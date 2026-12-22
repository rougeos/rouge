// A group of rows on a page (T545), in the Settings design's look (T372, formGroup.tsx): its
// title above in the primary ink, its rows on a rounded panel of fill-1 with a hairline between
// them.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";

//
// Props.
//

interface PageGroupProps {
  readonly title: string | undefined;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1.5
  w-full
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
  px-1
`;

const Panel = tiwi(Column)`
  w-full
  px-3
  rounded-lg
  corner-continuous
  bg-fill-1
  overflow-hidden
`;

//
// Component.
//

export const PageGroup: FC<PageGroupProps> = props => {
  const { title, testID, children } = props;

  return (
    <Layout role="group" aria-label={title} testID={testID}>
      {title === undefined ? null : <Title role="heading">{title}</Title>}
      <Panel role="none">{children}</Panel>
    </Layout>
  );
};
