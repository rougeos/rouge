import type {FC, ReactNode} from "react";
import tiwi from "tiwi";

//
// Props.
//

interface BentoCardProps {
  readonly eyebrow?: string;
  readonly title: string;
  readonly description?: string;
  readonly surface?: "raised" | "well";
  readonly span?: "1" | "2" | "full";
  readonly isCompact?: boolean;
  readonly children?: ReactNode;
}

//
// Style.
//

const Card = tiwi.article`
  border-line-0
  flex
  min-w-0
  flex-col
  justify-between
  gap-5
  rounded-2xl
  border
  p-5
  sm:gap-6
  sm:rounded-3xl
  sm:p-7

  ${{
    $defaultVariants: {
      surface: "raised",
      span: "1",
    },
    surface: {
      raised: `
        bg-surface-2
      `,
      well: `
        bg-surface-3
      `,
    },
    span: {
      "1": `
        col-span-1
      `,
      "2": `
        sm:col-span-2
      `,
      full: `
        col-span-full
      `,
    },
    compact: `
      gap-4
      rounded-2xl
      p-4
      sm:p-5
    `,
  }}
`;

const Header = tiwi.div`
  space-y-2
`;

const CardEyebrow = tiwi.p`
  text-secondary
  text-xs
  font-medium
`;

const CardTitle = tiwi.h3`
  text-primary
  text-base
  font-semibold
  sm:text-lg
`;

const CardDescription = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

const Body = tiwi.div`
  min-w-0
`;

//
// Component.
//

export const BentoCard: FC<BentoCardProps> = props => {
  const {eyebrow, title, description, surface, span, isCompact, children} =
    props;

  return (
    <Card $surface={surface} $span={span} $compact={isCompact}>
      <Header>
        {eyebrow !== undefined ? (
          <CardEyebrow>{eyebrow}</CardEyebrow>
        ) : undefined}
        <CardTitle>{title}</CardTitle>
        {description !== undefined ? (
          <CardDescription>{description}</CardDescription>
        ) : undefined}
      </Header>
      {children !== undefined ? <Body>{children}</Body> : undefined}
    </Card>
  );
};
