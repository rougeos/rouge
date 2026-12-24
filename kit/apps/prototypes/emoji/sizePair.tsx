// One control twice (T131), a dev-only trial on its branch, not to land as it is: with emoji at
// the old size, then at the new one. The control is given once and drawn in both columns; only
// the font role around it differs (useBothSizes.ts).
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";

//
// Props.
//

interface SizePairProps {
  readonly title: ReactNode;
  readonly detail: ReactNode;
  /** The control to compare. */
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

const Words = tiwi(Column)`
  w-[130px]
  gap-0.5
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Detail = tiwi.text`
  text-xs
  text-secondary
`;

const NewSize = tiwi(Column)`
  w-[340px]
`;

// The code role, which holds the old size.
const OldSize = tiwi(NewSize)`
  font-mono
`;

//
// Component.
//

export const SizePair: FC<SizePairProps> = props => {
  const { title, detail, children } = props;

  return (
    <Layout>
      <Words>
        <Title>{title}</Title>
        <Detail>{detail}</Detail>
      </Words>
      <OldSize>{children}</OldSize>
      <NewSize>{children}</NewSize>
    </Layout>
  );
};
