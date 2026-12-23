// A Storage row in the T372 item list. Totals have no press target.
import type { FC, ReactNode } from "react";
import { Column, Icon, Pressable, Row } from "@rouge-kit/components";
import { chevronRight, type Icon as Glyph } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface StorageRowProps {
  readonly title: Text;
  readonly detail?: Text;
  readonly value?: Text;
  readonly icon?: Glyph;
  readonly hue?: "indigo" | "blue" | "green" | "silver" | "pink";
  readonly isFirst?: boolean;
  readonly testID: string;
}

interface StorageRowLinkProps {
  readonly label: Text;
  readonly isFirst?: boolean;
  readonly testID: string;
  readonly onOpen: () => void;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-2.5
  grow
  min-h-10
  py-1.5

  ${{
    rule: `
      border-t
      border-line-0
    `,
  }}
`;

const Open = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  w-full
  items-center
  gap-2.5
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring

  ${{
    rule: `
      border-t
      border-line-0
    `,
  }}
`;

const Tile = tiwi(Row)`
  items-center
  justify-center
  shrink-0
  size-7
  rounded-[7px]
  corner-continuous
  text-white
  bg-linear-to-b

  ${{
    hue: {
      indigo: "from-[#828FFE] to-[#6047C8]",
      blue: "from-[#509CFE] to-[#2D54D3]",
      green: "from-[#6CD9AF] to-[#0C9C83]",
      silver: "from-[#B9C0C8] to-[#7E858E]",
      pink: "from-[#FF92C9] to-[#D3407E]",
    },
  }}
`;

const Labels = tiwi(Column)`
  flex-1
`;

const Title = tiwi.text`
  text-xs
  text-primary
  truncate
`;

const Detail = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Value = tiwi.text`
  text-xs
  text-secondary
  shrink-0
  tabular-nums
`;

const Chevron = tiwi.view`
  text-tertiary
  shrink-0
`;

//
// Component.
//

export const StorageRow: FC<StorageRowProps> = props => {
  const { title, detail, value, icon, hue = "silver", isFirst, testID } = props;

  return (
    <Layout role="none" $rule={!isFirst} testID={testID}>
      {icon && <Tile role="none" $hue={hue}><Icon icon={icon} size={17} /></Tile>}
      <Labels role="none">
        <Title>{title}</Title>
        {detail && <Detail>{detail}</Detail>}
      </Labels>
      {value && <Value>{value}</Value>}
    </Layout>
  );
};

export const StorageRowLink: FC<StorageRowLinkProps> = props => {
  const { label, isFirst, testID, onOpen, children } = props;

  return (
    <Open label={label} $rule={!isFirst} testID={testID} onPress={onOpen}>
      {children}
      <Chevron role="none"><Icon icon={chevronRight} size={14} /></Chevron>
    </Open>
  );
};
