// The controls of a family that already follow the recipes (T454): the library's own, drawn once,
// because today and proposed are the same.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";

//
// Props.
//

interface ReviewSameProps {
  readonly title: Text;
  readonly note: Text;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
`;

const Line = tiwi(Row)`
  gap-2
`;

const Title = tiwi.text`
  shrink-0
  text-sm
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  leading-[17px]
  text-secondary
`;

const Controls = tiwi(Row)`
  items-start
  gap-10
`;

//
// Component.
//

export const ReviewSame: FC<ReviewSameProps> = props => {
  const { title, note, children } = props;
  return (
    <Layout>
      <Line><Title role="heading">{title}</Title><Note>{note}</Note></Line>
      <Controls>{children}</Controls>
    </Layout>
  );
};
