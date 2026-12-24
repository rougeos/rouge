// One recipe of the spacing page (T454): the place, its value in points, why, and a small example with
// the space drawn on it. The same words are in kit/docs/spacing.md.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";

//
// Props.
//

interface RecipeCardProps {
  readonly place: Text;
  /** In points: a number, or the few that the rule chooses between. */
  readonly value: string;
  readonly why: Text;
  readonly children: ReactNode;
}

//
// Style.
//

const Card = tiwi(Column)`
  gap-2
  w-[304px]
  h-[236px]
  p-3
  rounded-xl
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-1
`;

const Head = tiwi(Row)`
  items-baseline
  justify-between
  gap-2
`;

const Place = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Value = tiwi.text`
  shrink-0
  text-base
  font-semibold
  text-primary
  tabular-nums
`;

const Why = tiwi.text`
  h-8
  text-xs
  text-secondary
  whitespace-normal
`;

const Example = tiwi(Row)`
  grow
  items-center
  justify-center
`;

//
// Component.
//

export const RecipeCard: FC<RecipeCardProps> = props => {
  const { place, value, why, children } = props;
  return (
    <Card>
      <Head><Place role="heading">{place}</Place><Value>{value}</Value></Head>
      <Why>{why}</Why>
      <Example>{children}</Example>
    </Card>
  );
};
