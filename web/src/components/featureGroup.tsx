import type {FC, ReactNode} from "react";
import tiwi from "tiwi";

//
// Props.
//

interface FeatureGroupProps {
  readonly title: string;
  readonly description?: string;
  readonly columns?: "2" | "3";
  readonly hasTopBorder?: boolean;
  readonly children: ReactNode;
}

interface FeatureGroupItemProps {
  readonly title: string;
  readonly description: string;
  readonly meta?: string;
}

//
// Style.
//

const Group = tiwi.div`
  space-y-6
  sm:space-y-8

  ${{
    bordered: `
      border-line-0
      border-t
      pt-8
      sm:pt-10
    `,
  }}
`;

const GroupHeader = tiwi.div`
  max-w-2xl
  space-y-2
`;

const GroupTitle = tiwi.h2`
  text-primary
  text-lg
  font-semibold
  sm:text-xl
`;

const GroupDescription = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

const ItemsGrid = tiwi.div`
  grid
  grid-cols-1
  gap-x-8
  gap-y-6
  sm:gap-y-7

  ${{
    $defaultVariants: {
      columns: "3",
    },
    columns: {
      "2": `
        sm:grid-cols-2
      `,
      "3": `
        sm:grid-cols-2
        lg:grid-cols-3
      `,
    },
  }}
`;

const Item = tiwi.div`
  min-w-0
  space-y-2
`;

const ItemHeader = tiwi.div`
  flex
  flex-wrap
  items-baseline
  justify-between
  gap-2
`;

const ItemTitle = tiwi.h3`
  text-primary
  text-sm
  font-semibold
`;

const ItemMeta = tiwi.span`
  text-code-xs
  text-secondary-solid
`;

const ItemDescription = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

//
// Component.
//

export const FeatureGroup: FC<FeatureGroupProps> = props => {
  const {title, description, columns, hasTopBorder, children} = props;

  return (
    <Group $bordered={hasTopBorder}>
      <GroupHeader>
        <GroupTitle>{title}</GroupTitle>
        {description !== undefined ? (
          <GroupDescription>{description}</GroupDescription>
        ) : undefined}
      </GroupHeader>
      <ItemsGrid $columns={columns}>{children}</ItemsGrid>
    </Group>
  );
};

export const FeatureGroupItem: FC<FeatureGroupItemProps> = props => {
  const {title, description, meta} = props;

  return (
    <Item>
      <ItemHeader>
        <ItemTitle>{title}</ItemTitle>
        {meta !== undefined ? <ItemMeta>{meta}</ItemMeta> : undefined}
      </ItemHeader>
      <ItemDescription>{description}</ItemDescription>
    </Item>
  );
};
