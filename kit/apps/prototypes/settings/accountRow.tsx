// The sidebar's first row (owner, T372: "accounts might need to be first, with maybe your own
// account info being very first like on mac"): the person's picture and name, over the words that
// say what the row opens. The selected row is the areas' neutral fill.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable } from "@rouge-kit/components";
import { PersonDisc } from "./personDisc.tsx";

//
// Props.
//

interface AccountRowProps {
  readonly name: string;
  readonly initials: string;
  /** What the row opens: the area's title. */
  readonly title: string;
  readonly isSelected: boolean;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Layout = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-2
  mx-2.5
  px-1.5
  py-1.5
  rounded-md
  corner-continuous

  ${{
    selected: "bg-fill-3",
  }}
`;

const Texts = tiwi(Column)`
  grow
  shrink
`;

const Name = tiwi.text`
  text-xs
  font-semibold
  text-primary
  truncate
`;

const Title = tiwi.text`
  text-[11px]
  leading-[14px]
  text-secondary
  truncate
`;

//
// Component.
//

export const AccountRow: FC<AccountRowProps> = props => {
  const { name, initials, title, isSelected, testID, onPress } = props;

  return (
    <Layout label={`${name}, ${title}`} $selected={isSelected} testID={testID} onPress={onPress}>
      <PersonDisc initials={initials} size="medium" />
      <Texts role="none">
        <Name>{name}</Name>
        <Title>{title}</Title>
      </Texts>
    </Layout>
  );
};
