// A destructive action's button (LOCAL, for T279: "the destructive button"): the base button's
// shape with its words in the danger color.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable } from "@rouge-kit/components";

//
// Props.
//

interface DangerButtonProps {
  readonly label: string;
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
  shrink-0
  items-center
  h-6
  px-2.5
  rounded-md
  corner-continuous
  bg-fill-2
  active:bg-fill-3
`;

const Label = tiwi.text`
  text-xs
  text-danger
`;

//
// Component.
//

export const DangerButton: FC<DangerButtonProps> = props => {
  const { label, testID, onPress } = props;

  return (
    <Layout label={label} testID={testID} onPress={onPress}>
      <Label>{label}</Label>
    </Layout>
  );
};
