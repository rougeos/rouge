// A part of the area that is open, as a row under it in the sidebar (the "sidebar" page layout,
// structures.ts): its name alone, starting where the areas' names do. The chosen part has the
// areas' neutral fill, and the area over it has none.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable } from "@rouge-kit/components";

//
// Props.
//

interface PartRowProps {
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
  h-7
  mx-2.5
  pl-[34px]
  pr-1.5
  rounded-md
  corner-continuous

  ${{
    selected: "bg-fill-3",
  }}
`;

const Title = tiwi.text`
  text-xs
  text-primary
  truncate
`;

//
// Component.
//

export const PartRow: FC<PartRowProps> = props => {
  const { title, isSelected, testID, onPress } = props;

  return (
    <Layout label={title} $selected={isSelected} testID={testID} onPress={onPress}>
      <Title>{title}</Title>
    </Layout>
  );
};
