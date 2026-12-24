// One control three times (T131), a dev-only trial on its branch, not to land as it is: with emoji
// at the old size, at the new one and at the Mac's. The control is given once; only the font role
// or the weight around it differs, which picks the emoji font (dev/emoji-roles.py).
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";

//
// Props.
//

interface ThreeSizesProps {
  readonly title: ReactNode;
  readonly detail: ReactNode;
  /** Text of 24 pt or more, where the Mac's size is the new one. */
  readonly isLargeText?: boolean;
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
  w-[100px]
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
  w-[280px]
`;

// The code role, which holds the old size.
const OldSize = tiwi(NewSize)`
  font-mono
`;

// The weight that takes the family's other face, whose emoji are the Mac's size in small text.
const MacSize = tiwi(NewSize)`
  ${{
    small: "font-[401]",
  }}
`;

//
// Component.
//

export const ThreeSizes: FC<ThreeSizesProps> = props => {
  const { title, detail, isLargeText = false, children } = props;

  return (
    <Layout>
      <Words>
        <Title>{title}</Title>
        <Detail>{detail}</Detail>
      </Words>
      <OldSize>{children}</OldSize>
      <NewSize>{children}</NewSize>
      <MacSize $small={!isLargeText}>{children}</MacSize>
    </Layout>
  );
};
